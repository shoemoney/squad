//! Census presentation uses committed report arithmetic without deriving estimates.
use super::tournament::paint::Painter;
use crate::fx::Palette;
use ratatui::{buffer::Buffer, layout::Rect, style::Style};
use squad_protocol::*;
#[derive(Debug, Clone, Default)]
pub struct CensusView {
    pub setup: Option<CensusSetup>,
    pub details_expanded: bool,
    pub hunts: Vec<CensusHunt>,
    pub state: Option<CensusState>,
    pub plans: Vec<CensusPlan>,
    pub reports: Vec<CensusReport>,
}
impl CensusView {
    pub fn text(&self) -> String {
        let mut out = String::from("CENSUS\n");
        if let Some(s) = &self.setup {
            out.push_str(&format!(
                "Members: {} · {} passes · {} normal calls · {} reserved attempts\n",
                s.participants
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                s.passes,
                s.normal_calls(),
                s.reserved_calls()
            ));
        }
        if let Some(s) = &self.state {
            out.push_str(&format!(
                "Pass {} · plan version {} · {}\n",
                s.pass,
                s.plan_version,
                squad_protocol::human::label(&s.status)
            ));
            if let Some(reason) = &s.terminal_reason {
                let shown = if reason.as_str().chars().any(char::is_whitespace)
                    && !reason.as_str().contains('_')
                {
                    reason.to_string()
                } else {
                    squad_protocol::human::humanize(reason.as_str())
                };
                out.push_str(&format!("{shown}\n"));
            }
        }
        for plan in &self.plans {
            out.push_str(&format!(
                "Plan {}: {}\nSources: {} committed events\n",
                plan.version,
                plan.text,
                plan.source_event_ids.len()
            ));
        }
        for hunt in &self.hunts {
            out.push_str(&format!(
                "Pass {} · @{} · lens {} · {} findings\n",
                hunt.pass,
                hunt.member,
                hunt.lens,
                hunt.output.gaps.len()
            ));
        }
        for report in &self.reports {
            out.push_str(&squad_core::export::census::report_text_with_details(
                report,
                self.details_expanded,
            ));
        }
        if self
            .state
            .as_ref()
            .is_some_and(|s| s.status == CensusStatus::WaitingForPlan)
        {
            out.push_str("/continue keeps this plan; /continue \"replacement plan\" patches it. /stop releases the contest claim.\n");
        }
        out
    }
}
#[derive(Debug, Clone, Default)]
pub struct CensusRects {
    pub banner: Rect,
    pub estimate_graphic: Rect,
    pub content_height: usize,
}
pub fn render(view: &CensusView, area: Rect, buf: &mut Buffer, palette: &Palette) -> CensusRects {
    let mut p = Painter::new(area, buf, 0);
    let banner = p.text("CENSUS", Style::default().fg(palette.chrome()));
    // The committed report below owns the estimate, including unavailable cases.
    let estimate_graphic = Rect::default();
    let text = view.text();
    let content = text.lines().skip(1).collect::<Vec<_>>().join("\n");
    let content_height = 1 + if content.is_empty() {
        0
    } else {
        ratatui::widgets::Paragraph::new(content.clone())
            .wrap(ratatui::widgets::Wrap { trim: false })
            .line_count(area.width)
    };
    // Match the measured wrapping instead of the painter's independent wrapper.
    use ratatui::widgets::Widget;
    let body_y = area.y.saturating_add(1).min(area.bottom());
    ratatui::widgets::Paragraph::new(content)
        .wrap(ratatui::widgets::Wrap { trim: false })
        .render(
            Rect::new(
                area.x,
                body_y,
                area.width,
                area.bottom().saturating_sub(body_y),
            ),
            buf,
        );
    CensusRects {
        banner,
        estimate_graphic,
        content_height,
    }
}

#[cfg(test)]
mod mode_b_review_tests {
    use super::*;
    #[test]
    fn terminal_census_reason_uses_words_instead_of_wire_code() {
        let mut view = CensusView {
            state: Some(CensusState {
                contest_id: ContestId::new(),
                state_version: 1,
                status: CensusStatus::Failed,
                pass: 1,
                plan_version: 1,
                step_id: None,
                artifact_event_ids: vec![],
                unfinished_work_ids: vec![],
                terminal_reason: Some("insufficient_attacks".parse().unwrap()),
            }),
            ..Default::default()
        };
        let text = view.text();
        assert!(text.contains("Too few members supplied usable findings."));
        assert!(!text.contains("insufficient_attacks"));
        assert!(!text.contains("/continue keeps this plan"));
        let state = view.state.as_mut().unwrap();
        state.status = CensusStatus::Complete;
        state.terminal_reason = Some("Pass limit reached".parse().unwrap());
        assert!(view.text().contains("Pass limit reached"));
    }
}
