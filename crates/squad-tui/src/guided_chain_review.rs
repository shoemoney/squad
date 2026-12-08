//! A guided path is reviewed before approving its first paid tournament.
use crate::{actions, app::App, wizard::PaidPriceClass};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::Line,
    widgets::{Paragraph, Widget, Wrap},
};
use squad_core::router::guided_chain::Forecast;
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::*;
#[derive(Clone, Copy)]
enum Change {
    Free,
    Cheap,
}
pub struct Review {
    plan: PendingPreflight,
    pub forecast: Forecast,
    selected: usize,
    enter_runs: bool,
    changing: Option<(EventId, Change)>,
}
impl Review {
    pub(crate) fn disclosure_id(&self) -> crate::paid_disclosure::ReviewId {
        use crate::paid_disclosure::ReviewId;
        match (crate::widgets::preflight::PreflightView {
            plan: self.plan.clone(),
            pending: false,
        })
        .disclosure_id()
        {
            ReviewId::Preflight(id) => ReviewId::Guided(id),
            id => id,
        }
    }
}
impl App {
    pub(crate) fn guided_chain_forecast_required(&self, request: &Request) -> bool {
        self.guided.enabled
            && !self.free_room()
            && matches!(
                request,
                Request::UserMessage {
                    parsed: ParsedInput::Tournament { .. },
                    ..
                }
            )
    }
    pub(crate) fn prepare_guided_chain_request(&self, request: &mut Request) {
        if self.guided_chain_forecast_required(request)
            && let Request::UserMessage {
                input,
                parsed: ParsedInput::Tournament { .. },
                ..
            } = request
        {
            // Existing entry-ceiling consent forces a preview even below the paid threshold.
            input
                .tournament_entry_tokens
                .get_or_insert(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        }
    }
    pub(crate) fn ensure_guided_chain_review(&mut self) {
        // A confirmation may be completed outside this overlay. Retire its
        // local presentation once the authoritative snapshot no longer offers
        // that exact plan, before it can intercept another saved-menu action.
        if self.guided_chain_review.as_ref().is_some_and(|review| {
            review.changing.is_none()
                && !self.cost_review().is_some_and(|pending| {
                    matches!((&review.plan,pending),
                    (PendingPreflight::Contest(review),PendingPreflight::Contest(live))
                    if review.contest_id==live.contest_id && review.plan_id==live.plan_id)
                })
        }) {
            self.guided_chain_review = None;
        }
        if self.guided_chain_review.is_some() || self.awaiting_ack {
            return;
        }
        let Some(plan) = self.cost_review().cloned() else {
            return;
        };
        if let PendingPreflight::Contest(tournament) = &plan
            && tournament.kind == ContestKind::Tournament
            && !self.guided_chain_reviewed.contains(&tournament.plan_id)
        {
            self.observe_guided_chain_plan(&plan);
        }
    }
    pub(crate) fn observe_guided_chain_plan(&mut self, plan: &PendingPreflight) {
        let PendingPreflight::Contest(tournament) = plan else {
            return;
        };
        if !self.guided.enabled
            || tournament.kind != ContestKind::Tournament
            || tournament.estimate.reserved_usd == 0.
            || (tournament.settings["defaultField"].is_object() && self.guided.admission_origin.is_none())
            // The kind alone is not authority to replace a native review or
            // another guided editor. Only the planner's whole-chain contract
            // owns this overlay; legacy previews keep their normal controls.
            || !tournament.settings["guidedChain"].is_object()
        {
            return;
        }
        let forecast=serde_json::from_value(tournament.settings["guidedChain"].clone()).unwrap_or_else(|_|Forecast {
            stages:vec![],reserved_usd:None,remaining_usd:tournament.estimate.remaining_usd,affordable:false,next_stage_affordable:false,
            method:"The remaining guided stages could not be priced. Keep the chosen models and review each stage when it is reached; changing models remains an explicit choice.".into(),
        });
        let enter_runs = crate::widgets::preflight::PreflightView {
            plan: plan.clone(),
            pending: false,
        }
        .enter_runs(self.confirmation_limit_usd);
        self.guided_chain_review = Some(Review {
            plan: plan.clone(),
            selected: if enter_runs { 2 } else { 3 },
            enter_runs,
            forecast,
            changing: None,
        });
    }
    pub(crate) fn finish_guided_chain_change(&mut self, result: &RequestResult) {
        let Some((pending, change)) = self
            .guided_chain_review
            .as_ref()
            .and_then(|review| review.changing)
        else {
            return;
        };
        match result {
            RequestResult::Accepted { request_id, .. } if *request_id == pending => {
                self.guided_chain_review = None;
                if self.request_model_picker() {
                    self.prd_free_scan_requested = matches!(change, Change::Free);
                    self.guided_chain_price_class =
                        matches!(change, Change::Cheap).then_some(PaidPriceClass::Cheap);
                }
            }
            RequestResult::Rejected { request_id, .. } if *request_id == pending => {
                self.guided_chain_review = None;
            }
            _ => {}
        }
    }
    pub(crate) fn guided_chain_event(&mut self, event: &Event) -> bool {
        if self.paid_review_covered() || self.guided_chain_review.is_none() {
            return false;
        }
        let Event::Key(key) = event else {
            return true;
        };
        if key.kind != KeyEventKind::Press {
            return true;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return false;
        }
        // Only the named letter approval/help forms accept Shift. No other
        // modified key carries a paid choice or confirmation intent.
        let shifted_letter = key.modifiers == KeyModifiers::SHIFT
            && matches!(key.code, KeyCode::Char('t' | 'T' | '?'));
        if !key.modifiers.is_empty() && !shifted_letter {
            return true;
        }
        let review = self.guided_chain_review.as_mut().expect("checked review");
        if review.changing.is_some() {
            return true;
        }
        if matches!(key.code, KeyCode::Char('a' | 'm'))
            && self.choose_tournament_field(key.code == KeyCode::Char('a'))
        {
            return true;
        }
        let Some(review) = &mut self.guided_chain_review else {
            return true;
        };
        review.enter_runs = crate::widgets::preflight::PreflightView {
            plan: review.plan.clone(),
            pending: false,
        }
        .enter_runs(self.confirmation_limit_usd);
        let action = match key.code {
            KeyCode::Up => {
                review.selected = if review.enter_runs {
                    review.selected.saturating_sub(1)
                } else {
                    3
                };
                None
            }
            KeyCode::Down => {
                review.selected = if review.enter_runs {
                    (review.selected + 1).min(3)
                } else {
                    3
                };
                None
            }
            KeyCode::Enter => Some(if review.enter_runs {
                review.selected
            } else {
                3
            }),
            KeyCode::Char('f') | KeyCode::Char('1') => Some(0),
            KeyCode::Char('c') | KeyCode::Char('2') => Some(1),
            KeyCode::Char('t' | 'T') | KeyCode::Char('3') => Some(2),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('4') => Some(3),
            KeyCode::F(1) | KeyCode::Char('?') => {
                let mut help = crate::widgets::help::HelpState::read_only(
                    crate::help::HelpContext::GuidedMenus,
                );
                let details = review
                    .forecast
                    .stages
                    .iter()
                    .filter_map(|stage| {
                        stage
                            .unavailable
                            .as_ref()
                            .or(stage.source_coverage.as_ref())
                            .or(stage.context_warning.as_ref())
                            .map(|reason| format!("\n{}: {reason}", stage.stage))
                    })
                    .collect::<String>();
                help.notice = Some(format!(
                    "{}{details}\n1/f Choose free models ($0.00); explicitly replace the chosen roster\n2/c Choose cheaper paid models\n3/t/T Keep chosen models; explicitly approve this tournament, then quote each later stage\nWhen explicit approval is required: Enter cancels; use 3/t/T to approve.\n4/q/Esc Cancel and keep the brief",
                    review.forecast.method
                ));
                self.help = Some(help);
                None
            }
            _ => None,
        };
        if let Some(mut action) = action {
            if (action == 2 || key.code == KeyCode::Enter)
                && !self.price_was_drawn(
                    self.guided_chain_review
                        .as_ref()
                        .expect("review")
                        .disclosure_id(),
                )
            {
                if key.code == KeyCode::Enter {
                    action = 3;
                } else {
                    self.notice=Some("Read the complete price before approving. Resize if prompted; Enter/Esc/q Back · F1 Help.".into());
                    self.dirty = true;
                    return true;
                }
            }
            let plan = self
                .guided_chain_review
                .as_ref()
                .expect("checked review")
                .plan
                .clone();
            if let PendingPreflight::Contest(tournament) = &plan {
                self.guided_chain_reviewed.insert(tournament.plan_id);
            }
            if action == 2 {
                self.guided_chain_review = None;
                self.queue(actions::preflight(&plan, true));
            } else {
                let request = actions::preflight(&plan, false);
                self.preflight_cancel_pending = true;
                self.preflight_restore_pending = true;
                if action < 2 {
                    let id = squad_core::router::request_id(&request);
                    self.guided_chain_review
                        .as_mut()
                        .expect("checked review")
                        .changing = Some((
                        id,
                        if action == 0 {
                            Change::Free
                        } else {
                            Change::Cheap
                        },
                    ));
                } else {
                    self.guided_chain_review = None;
                }
                self.queue(request);
            }
        }
        self.dirty = true;
        true
    }
}
pub fn rect(area: Rect) -> Rect {
    area
}
pub fn render(
    review: &Review,
    theme: &crate::theme::Theme,
    area: Rect,
    buffer: &mut Buffer,
    limit_usd: f64,
) -> bool {
    let footer = [
        if review.enter_runs {
            ("↑/↓", "Highlight")
        } else {
            ("1/2", "Choose models")
        },
        (
            "Enter",
            if review.enter_runs {
                "Use selected"
            } else {
                "Back"
            },
        ),
        ("3/t/T", "Run"),
        ("Esc/q", "Cancel"),
        ("F1", "Help"),
    ];
    let body = crate::wizard::frame_body(theme, area, &footer);
    let raw_parts: Vec<_> = review
        .forecast
        .stages
        .iter()
        .filter_map(|stage| stage.reserved_usd.map(|n| (n, MoneyRounding::Up)))
        .collect();
    let linked = review
        .forecast
        .reserved_usd
        .filter(|_| raw_parts.len() == review.forecast.stages.len())
        .map(|total| {
            squad_protocol::human_money::sum_compare_usd(
                &raw_parts,
                (total, MoneyRounding::Up),
                (review.forecast.remaining_usd, MoneyRounding::Down),
            )
        });
    let full_prices = if let Some(group) = &linked {
        [group.1.clone(), group.2.clone()]
    } else if let Some(total) = review.forecast.reserved_usd {
        squad_protocol::human_money::compare_usd(
            (total, MoneyRounding::Up),
            (review.forecast.remaining_usd, MoneyRounding::Down),
        )
    } else {
        [
            "unavailable".into(),
            human_usd(review.forecast.remaining_usd, MoneyRounding::Down),
        ]
    };
    let PendingPreflight::Contest(plan) = &review.plan else {
        return false;
    };
    let Some(worst_case) = crate::widgets::preflight::contest_ceiling(plan) else {
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            "Tournament",
            &[("Enter/Esc/q", "Back")],
        );
        Paragraph::new("Tournament ceiling unavailable.\n> [Enter/Esc/q] Back (recommended)")
            .render(body, buffer);
        return false;
    };
    let prices = squad_protocol::human_money::quote_usd(
        plan.estimate.estimated_usd,
        worst_case,
        plan.estimate.remaining_usd,
    );
    // Reuse a repeated ceiling only when it belongs to this exact frozen
    // tournament amount, not a different projected roster or stage.
    let ceiling = review
        .forecast
        .stages
        .iter()
        .position(|stage| stage.stage == "tournament" && stage.reserved_usd == Some(worst_case))
        .and_then(|index| linked.as_ref()?.0.get(index))
        .unwrap_or(&prices[1]);
    let build = |compact: bool| -> Vec<Line<'static>> {
        let mut lines = vec![Line::raw(match review.forecast.reserved_usd {
            Some(_) => format!(
                "Session remaining {} · full path at most {}.",
                full_prices[1], full_prices[0]
            ),
            None => format!(
                "Session remaining {}. This roster cannot quote the full path.",
                human_usd(review.forecast.remaining_usd, MoneyRounding::Down)
            ),
        })];
        lines.insert(
            0,
            Line::raw(format!(
                "Tournament: Likely {}; at most {}",
                prices[0], ceiling
            )),
        );
        let view = crate::widgets::preflight::PreflightView {
            plan: review.plan.clone(),
            pending: false,
        };
        let breakdown = view.breakdown();
        let field = plan.settings["defaultField"].is_object();
        let compact_field = compact;
        let breakdown = if field {
            // The separate field controls show the default and available
            // member counts. Keep the call breakdown and fallback allowance.
            breakdown
                .split_once(" · default:")
                .map_or(breakdown.as_str(), |(calls, _)| calls)
                .replace("Participants judging", "Peer voting")
                .replace("honorary judge only if needed", "judge fallback")
                .replace("reserved attempts", "reserved calls")
        } else {
            breakdown
        };
        lines.insert(1, Line::raw(breakdown));
        if field {
            let members = plan
                .participants
                .iter()
                .map(squad_protocol::MemberNick::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            lines.insert(2, Line::raw(format!("Members: {members}")));
        }
        lines.push(Line::raw(if compact {
            "Session limit: this session only; resets each local day.".to_string()
        } else {
            format!(
                "Session limit: {}",
                crate::widgets::preflight::SESSION_LIMIT_SCOPE
            )
        }));
        let limit_line = format!(
            "Contest limit {} (SQUAD_DEBATE_CONFIRM_USD)",
            crate::widgets::preflight::limit_display(limit_usd)
        );
        let with_spend = format!("{limit_line} · 3/t/T spends up to {ceiling}");
        // The spend note is shown whenever it costs no extra row.
        lines.push(Line::raw(
            if compact || with_spend.chars().count() <= usize::from(body.width) {
                with_spend
            } else {
                format!("{limit_line}.")
            },
        ));
        if !review.forecast.affordable {
            lines.push(Line::styled(
            match review.forecast.reserved_usd {
                Some(bound) if bound > review.forecast.remaining_usd => format!("Whole path worst case {} exceeds available session funds {}; quote stages separately.",full_prices[0],full_prices[1]),
                Some(_) => "The full path is not ready for approval; quote stages separately.".into(),
                None => "Future stages could not be priced; keeping your models and quoting each stage. F1 shows the reason.".into(),
            },
            theme.warning(),
        ));
        }
        if review
            .forecast
            .stages
            .iter()
            .any(|stage| stage.source_coverage.is_some())
        {
            lines.push(Line::styled(
                "PRD projection uses partial source coverage; approval is required later.",
                theme.warning(),
            ));
        }
        if let PendingPreflight::Contest(plan) = &review.plan
            && let Some(field) = plan.settings.get("defaultField")
        {
            lines.push(Line::raw(format!(
                "{} models (selected) · [a] All {} models · [m] Choose… · [Esc] Back",
                field["selected"], field["available"]
            )));
        }
        if !review.enter_runs && !compact_field {
            lines.push(Line::raw(
                "Explicit paid approval required: Enter goes back; 3/t/T approves this plan.",
            ));
        }
        let labels = [
            "1/f Free models · $0.00; keep the brief",
            "2/c Choose cheaper paid models; keep the brief",
            if review.forecast.affordable {
                "3/t/T Run the paid tournament"
            } else {
                "3/t/T Keep chosen models · Run stage by stage"
            },
            "4/q Cancel · keep the brief",
        ];
        for (index, label) in labels.iter().enumerate() {
            lines.push(Line::styled(
                format!(
                    "{} {label}{}",
                    if review.selected == index { ">" } else { " " },
                    if index == if review.enter_runs { 2 } else { 3 } {
                        " (recommended)"
                    } else if compact_field && !review.enter_runs && index == 2 {
                        " (explicit approval)"
                    } else {
                        ""
                    }
                ),
                if review.selected == index {
                    theme.selected()
                } else {
                    theme.chrome()
                },
            ));
        }
        if compact {
            let all = review
                .forecast
                .stages
                .iter()
                .enumerate()
                .map(|(index, stage)| match stage.reserved_usd {
                    Some(all) => format!(
                        "{} {}",
                        stage.stage,
                        linked
                            .as_ref()
                            .and_then(|group| group.0.get(index))
                            .cloned()
                            .unwrap_or_else(|| human_usd(all, MoneyRounding::Up))
                    ),
                    None => format!("{} unquoted", stage.stage),
                })
                .collect::<Vec<_>>()
                .join(" · ");
            lines.push(Line::raw(format!(
                "Upper limits, not charges (all attempts): {all}. F1: details."
            )));
            return lines;
        }
        lines.push(Line::raw(
            "Planned full-attempt bounds: upper limits, not charges.",
        ));
        for (stage_index, stage) in review.forecast.stages.iter().enumerate() {
            lines.push(Line::raw(
                match (stage.first_pass_bound_usd, stage.reserved_usd) {
                    (Some(first), Some(all)) => {
                        let all_display = linked
                            .as_ref()
                            .and_then(|group| group.0.get(stage_index))
                            .cloned()
                            .unwrap_or_else(|| human_usd(all, MoneyRounding::Up));
                        let first_display = if first == all {
                            all_display.clone()
                        } else {
                            squad_protocol::human_money::compare_usd(
                                (first, MoneyRounding::Up),
                                (all, MoneyRounding::Up),
                            )[0]
                            .clone()
                        };
                        format!(
                            "{}: first-pass bound {}; all attempts {}",
                            stage.stage, first_display, all_display
                        )
                    }
                    _ => format!(
                        "{}: cannot quote with this roster; choose models",
                        stage.stage
                    ),
                },
            ));
        }
        if !compact_field {
            if review
                .forecast
                .stages
                .iter()
                .any(|stage| stage.context_warning.is_some())
            {
                lines.push(Line::raw(
                    "Later source may need a summary or a different model. F1: details.",
                ));
            } else {
                lines.push(Line::raw(
                    "F1: assumptions and projections; each later stage is quoted again.",
                ));
            }
        }
        if review.changing.is_some() {
            lines.insert(
                0,
                Line::styled(
                    "Cancelling the paid preview before changing models…",
                    theme.chrome(),
                ),
            );
        }
        lines
    };
    use unicode_width::UnicodeWidthStr;
    let mut lines = build(false);
    if area.height <= 24
        && Paragraph::new(lines.clone())
            .wrap(Wrap { trim: false })
            .line_count(body.width.max(1))
            > usize::from(body.height)
    {
        lines = build(true);
    }
    let longest = lines
        .iter()
        .map(ToString::to_string)
        .flat_map(|line| {
            line.split_whitespace()
                .filter(|word| word.contains('$'))
                .map(UnicodeWidthStr::width)
                .collect::<Vec<_>>()
        })
        .max()
        .unwrap_or(0);
    let required_width = (longest as u16)
        .saturating_add(area.width.saturating_sub(body.width))
        .max(crate::layout::MIN_WIDTH);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let rows = paragraph.line_count(body.width.max(1));
    if area.width < required_width
        || area.height < crate::layout::MIN_HEIGHT
        || rows > usize::from(body.height)
    {
        let height = (rows.min(usize::from(u16::MAX)) as u16)
            .saturating_add(area.height.saturating_sub(body.height))
            .saturating_add(1)
            .max(crate::layout::MIN_HEIGHT);
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            "Paid quote needs more room",
            &[("Enter/Esc/q", "Back (recommended)"), ("F1", "Help")],
        );
        Paragraph::new(format!("Window too small for this paid quote: needs {required_width}×{height}. Resize to read all prices; approval is disabled. Esc/q: Back · F1: Help."))
            .wrap(Wrap{trim:false}).render(body,buffer);
        return false;
    }
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Whole guided path · before paid work",
        &footer,
    );
    paragraph.render(body, buffer);
    true
}
