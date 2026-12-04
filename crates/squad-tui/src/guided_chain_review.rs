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
    changing: Option<(EventId, Change)>,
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
                && !self.session.snapshot.preflights.iter().any(|pending| {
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
        let Some(plan) = self.session.snapshot.preflights.first().cloned() else {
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
        self.guided_chain_review = Some(Review {
            plan: plan.clone(),
            selected: 2,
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
        if self.help.is_some() || self.guided_chain_review.is_none() {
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
        let action = match key.code {
            KeyCode::Up => {
                review.selected = review.selected.saturating_sub(1);
                None
            }
            KeyCode::Down => {
                review.selected = (review.selected + 1).min(3);
                None
            }
            KeyCode::Enter => Some(review.selected),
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
                    "{}{details}\n1/f Choose free models ($0); explicitly replace the chosen roster\n2/c Choose cheaper paid models\n3/t Keep chosen models (selected); approve this tournament, then quote each later stage\n4/q/Esc Cancel and keep the brief",
                    review.forecast.method
                ));
                self.help = Some(help);
                None
            }
            _ => None,
        };
        if let Some(action) = action {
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
    let width = area.width.min(104);
    let height = area.height.min(25);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}
pub fn render(review: &Review, theme: &crate::theme::Theme, area: Rect, buffer: &mut Buffer) {
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Whole guided path · before paid work",
        &[
            ("↑/↓", "Choose"),
            ("Enter", "Use selected"),
            ("Esc/q", "Cancel"),
            ("F1", "Help"),
        ],
    );
    let mut lines = vec![Line::raw(match review.forecast.reserved_usd {
        Some(reserve) => format!(
            "Remaining ${:.2}. Planned full-attempt bounds: ${reserve:.2}.",
            review.forecast.remaining_usd
        ),
        None => format!(
            "Remaining ${:.2}. This roster cannot quote the complete path.",
            review.forecast.remaining_usd
        ),
    })];
    if let PendingPreflight::Contest(plan) = &review.plan {
        lines.insert(
            0,
            Line::raw(format!(
                "Tournament · {} · likely ${:.2} · initial reserve ${:.2}",
                plan.participants
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                plan.estimate.estimated_usd,
                plan.estimate.reserved_usd
            )),
        );
        lines.insert(
            1,
            Line::raw(
                crate::widgets::preflight::PreflightView {
                    plan: review.plan.clone(),
                    pending: false,
                }
                .breakdown(),
            ),
        );
    }
    if !review.forecast.affordable {
        lines.push(Line::styled(
            match review.forecast.reserved_usd {
                Some(bound) => format!(
                    "The whole chain's worst case, ${bound:.2}, is above your ${:.2} limit; running one stage at a time.",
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
    if let PendingPreflight::Contest(plan) = &review.plan
        && let Some(field) = plan.settings.get("defaultField")
    {
        lines.push(Line::raw(format!(
            "{} models (recommended) · [a] All {} models · [m] Choose… · [Esc] Back",
            field["selected"], field["available"]
        )));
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
                "{} {label}",
                if review.selected == index { ">" } else { " " }
            ),
            if review.selected == index {
                theme.selected()
            } else {
                theme.chrome()
            },
        ));
    }
    lines.push(Line::raw(""));
    for stage in &review.forecast.stages {
        lines.push(Line::raw(
            match (stage.first_pass_bound_usd, stage.reserved_usd) {
                (Some(first), Some(all)) => format!(
                    "{}: first-pass bound ${first:.2}; all attempts ${all:.2}",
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
    lines.push(Line::raw("Future source sizes are projected from output ceilings; each stage is checked again. These are bounds, not charges."));
    if review.changing.is_some() {
        lines.insert(
            0,
            Line::styled(
                "Cancelling the paid preview before changing models…",
                theme.chrome(),
            ),
        );
    }
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(body, buffer);
}
