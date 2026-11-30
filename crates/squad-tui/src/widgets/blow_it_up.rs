//! blow_it_up view projection belongs here.
use squad_protocol::*;
pub fn lines(state: &BlowItUpState) -> Vec<String> {
    vec![
        "BLOW IT UP".into(),
        squad_protocol::human::label(&state.state),
    ]
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub state: Option<BlowItUpState>,
    pub artifacts: std::collections::BTreeMap<EventId, ContestArtifact>,
    pub killed_expanded: bool,
}
impl View {
    pub fn apply(&mut self, event: EventId, payload: &EnvelopePayload) {
        match payload {
            EnvelopePayload::BlowItUpState(s)
            | EnvelopePayload::ContestState(ContestState::BlowItUp(s)) => {
                self.state = Some(s.clone())
            }
            EnvelopePayload::ContestArtifact(a) if a.kind == Some(ContestKind::BlowItUp) => {
                self.artifacts.insert(event, a.clone());
            }
            _ => {}
        }
    }
}
impl View {
    pub fn toggle_killed(&mut self) {
        self.killed_expanded = !self.killed_expanded;
    }
}
pub fn render(view: &View) -> Vec<String> {
    let mut out = view
        .state
        .as_ref()
        .map(lines)
        .unwrap_or_else(|| vec!["BLOW IT UP".into()]);
    if let Some(report) = latest_report_artifact(view)
        .and_then(|a| a.body.clone())
        .and_then(|b| {
            squad_protocol::validation::decode::<squad_protocol::blow_it_up::BlowItUpReport>(&b)
                .ok()
        })
    {
        out.extend(
            squad_core::export::blow_it_up::report_text(&report, view.killed_expanded)
                .lines()
                .skip_while(|line| *line != "WHAT SURVIVED")
                .map(str::to_owned),
        );
    }
    out
}
pub fn severity_color(severity: squad_protocol::blow_it_up::Severity) -> ratatui::style::Color {
    severity_color_with_palette(severity, super::survey::palette())
}
pub fn severity_color_with_palette(
    severity: squad_protocol::blow_it_up::Severity,
    palette: &crate::fx::Palette,
) -> ratatui::style::Color {
    use crate::fx::Role;
    palette.role(match severity {
        squad_protocol::blow_it_up::Severity::Critical => Role::Error,
        squad_protocol::blow_it_up::Severity::High => Role::Warning,
        squad_protocol::blow_it_up::Severity::Medium => Role::Accent,
        squad_protocol::blow_it_up::Severity::Low => Role::Muted,
    })
}
/// Accepted report rows, preserving severity and the evidence expansion control.
pub fn terminal_report(view: &View) -> Vec<ratatui::text::Line<'static>> {
    let Some(report) = latest_report_artifact(view)
        .and_then(|a| a.body.as_ref())
        .and_then(|body| validation::decode::<blow_it_up::BlowItUpReport>(body).ok())
    else {
        return vec![];
    };
    squad_core::export::blow_it_up::report_text(&report, view.killed_expanded)
        .lines()
        .skip_while(|line| *line != "WHAT SURVIVED")
        .map(|text| style_line(text.to_owned()))
        .collect()
}
pub fn styled_lines(view: &View) -> Vec<ratatui::text::Line<'static>> {
    render(view).into_iter().map(style_line).collect()
}
fn style_line(text: String) -> ratatui::text::Line<'static> {
    use squad_protocol::blow_it_up::Severity;
    let severity = [
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
    ]
    .into_iter()
    .find(|s| text.starts_with(&format!("### {}", squad_protocol::human::label(s))));
    if let Some(s) = severity {
        ratatui::text::Line::styled(text, ratatui::style::Style::default().fg(severity_color(s)))
    } else {
        ratatui::text::Line::raw(text)
    }
}

fn latest_report_artifact(view: &View) -> Option<&ContestArtifact> {
    let is_report = |a: &&ContestArtifact| {
        a.artifact_kind.as_str() == "blow_it_up.report"
            && view
                .state
                .as_ref()
                .is_none_or(|s| a.contest_id == s.contest_id)
    };
    view.state
        .as_ref()
        .and_then(|s| {
            s.artifact_event_ids
                .iter()
                .rev()
                .filter_map(|id| view.artifacts.get(id))
                .find(is_report)
        })
        .or_else(|| view.artifacts.values().rev().find(is_report))
}
