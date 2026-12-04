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
    recommended: usize,
    enter_runs: bool,
    changing: Option<(EventId, Change)>,
}
impl Review {
    pub(crate) fn disclosure_id(&self) -> crate::paid_disclosure::ReviewId {
        crate::paid_disclosure::ReviewId::Guided(
            crate::widgets::preflight::PreflightView {
                plan: self.plan.clone(),
                pending: false,
            }
            .plan_id(),
        )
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
            // A recommendation does not move selection or approve a new class.
            // Preserve an explicit paid preset; otherwise free keeps the brief.
            recommended: if self.guided_chain_price_class.is_some() {
                if enter_runs { 2 } else { 3 }
            } else {
                0
            },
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
                self.prd_free_scan_requested = matches!(change, Change::Free);
                self.guided_chain_price_class =
                    matches!(change, Change::Cheap).then_some(PaidPriceClass::Cheap);
                self.picker_requested = true;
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
        if key.kind == KeyEventKind::Release {
            return true;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return false;
        }
        let review = self.guided_chain_review.as_mut().expect("checked review");
        if review.changing.is_some() {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('q')) {
                // The paid preview cancellation already in flight still finishes.
                // Removing this continuation prevents a late ack opening a picker.
                self.guided_chain_review = None;
                self.notice = Some("Model change cancelled; the brief is kept. Waiting for the paid preview cancellation to finish.".into());
                self.dirty = true;
            }
            return true;
        }
        review.enter_runs = crate::widgets::preflight::PreflightView {
            plan: review.plan.clone(),
            pending: false,
        }
        .enter_runs(self.confirmation_limit_usd);
        let action = match key.code {
            KeyCode::Up => {
                review.selected = review.selected.saturating_sub(1);
                None
            }
            KeyCode::Down => {
                review.selected = (review.selected + 1).min(3);
                None
            }
            KeyCode::Enter => Some(if review.enter_runs {
                review.selected
            } else {
                3
            }),
            KeyCode::Char('f') | KeyCode::Char('1') => Some(0),
            KeyCode::Char('c') | KeyCode::Char('2') => Some(1),
            KeyCode::Char('t') | KeyCode::Char('3') => Some(2),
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
                    "{}{details}\n1/f Choose free models ($0); explicitly replace the chosen roster\n2/c Choose cheaper paid models\n3/t Keep chosen models; explicitly approve this tournament, then quote each later stage\nAbove your confirmation limit or without one: Enter cancels; use 3/t to approve.\n4/q/Esc Cancel and keep the brief",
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
) -> bool {
    if review.changing.is_some() {
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            "Whole guided path · before paid work",
            &[
                ("Esc/q", "Cancel model change"),
                ("Ctrl+C", "Cancel pending work"),
            ],
        );
        Paragraph::new("Wait (recommended): cancelling the paid preview before changing models. Esc/q cancels the model change and keeps the brief; the preview cancellation still finishes. Ctrl+C cancels pending work.").wrap(Wrap { trim: false }).render(body, buffer);
        return false;
    }
    let footer = [
        ("↑/↓", "Highlight"),
        (
            "Enter",
            if review.enter_runs {
                "Use selected"
            } else {
                "Back; 3/t approves"
            },
        ),
        ("Esc/q", "Cancel"),
        ("F1", "Help"),
    ];
    let body = crate::wizard::frame_body(theme, area, &footer);
    let mut lines = vec![Line::raw(match review.forecast.reserved_usd {
        Some(reserve) => format!(
            "Session remaining ${:.6} · full path at most ${reserve:.6}.",
            review.forecast.remaining_usd
        ),
        None => format!(
            "Session remaining ${:.6}. This roster cannot quote the full path.",
            review.forecast.remaining_usd
        ),
    })];
    if let PendingPreflight::Contest(plan) = &review.plan {
        lines.insert(
            0,
            Line::raw(format!(
                "Tournament: Likely ${:.6}; at most ${:.6}",
                plan.estimate.estimated_usd, plan.estimate.reserved_usd
            )),
        );
    }
    lines.push(Line::raw(format!(
        "Session limit: {}",
        crate::widgets::preflight::SESSION_LIMIT_SCOPE
    )));
    if !review.forecast.affordable {
        lines.push(Line::styled(
            match review.forecast.reserved_usd {
                Some(bound) => format!(
                    "Whole path worst case ${bound:.6} exceeds available session funds ${:.6}; quote stages separately.",
                    review.forecast.remaining_usd
                ),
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
    if !review.enter_runs {
        lines.push(Line::raw(
            "Explicit paid approval required: Enter goes back; 3/t approves this plan.",
        ));
    }
    let labels = [
        "1/f Free models · $0; keep the brief",
        "2/c Choose cheaper paid models; keep the brief",
        if review.forecast.affordable {
            "3/t Continue to the paid tournament"
        } else {
            "3/t Keep chosen models · run stage by stage"
        },
        "4/q Cancel · keep the brief",
    ];
    for (index, label) in labels.iter().enumerate() {
        lines.push(Line::styled(
            format!(
                "{} {label}{}",
                if review.selected == index { ">" } else { " " },
                if index == review.recommended {
                    " (recommended)"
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
    for stage in &review.forecast.stages {
        lines.push(Line::raw(
            match (stage.first_pass_bound_usd, stage.reserved_usd) {
                (Some(first), Some(all)) => format!(
                    "{}: first-pass ${first:.6}; all attempts ${all:.6}",
                    stage.stage
                ),
                _ => format!(
                    "{}: cannot quote with this roster; choose models",
                    stage.stage
                ),
            },
        ));
    }
    if review
        .forecast
        .stages
        .iter()
        .any(|stage| stage.context_warning.is_some())
    {
        lines.push(Line::raw("Future maximum inputs may need a summary or different model; actual source is checked before each stage. F1: details."));
    }
    lines.push(Line::raw(
        "F1: assumptions and projections; each later stage is quoted again.",
    ));
    if review.changing.is_some() {
        lines.insert(
            0,
            Line::styled(
                "Cancelling the paid preview before changing models…",
                theme.chrome(),
            ),
        );
    }
    use unicode_width::UnicodeWidthStr;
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
