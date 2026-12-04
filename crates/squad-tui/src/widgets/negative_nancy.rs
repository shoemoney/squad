//! negative_nancy view projection belongs here.
use squad_protocol::*;
pub fn lines(state: &NegativeNancyState) -> Vec<String> {
    let mut out = vec![
        "Reasons this will fail".into(),
        format!(
            "{} · step {}",
            squad_protocol::human::label(&state.state),
            state.round
        ),
    ];
    if let Some(reason) = &state.terminal_reason {
        out.push(squad_protocol::human::humanize(reason.as_str()));
    }
    out.push(
        if state.state.is_terminal() {
            "Next: > /save keep · /export negative_nancy evidence · Ctrl+C when idle: leave"
        } else {
            "Next: > wait for replies · /stop end run · Ctrl+C cancel work; Ctrl+C when idle: leave"
        }
        .into(),
    );
    out.into_iter()
        .map(|line| crate::markdown::sanitize(&line))
        .collect()
}

/// Keep the previous failure visible while a revision retries. The latest work
/// card replaces its failed attempt, but the committed event remains evidence.
pub fn revision_retry_notice(session: &crate::session::Session) -> Option<String> {
    session.contests.values().find_map(|view| {
        let Some(ContestState::NegativeNancy(state)) = &view.state else {
            return None;
        };
        if state.state != negative_nancy::NegativeNancyStatus::Revising {
            return None;
        }
        view.work.values().find_map(|current| {
            if current.attempt < 2
                || !matches!(current.status, WorkStatus::Queued | WorkStatus::Running)
            {
                return None;
            }
            session.snapshot.events.iter().rev().find_map(|event| {
                let EnvelopePayload::WorkState(previous) = &event.content else {
                    return None;
                };
                if previous.work_id != current.work_id
                    || previous.contest_id != Some(state.contest_id)
                    || previous.attempt + 1 != current.attempt
                    || previous.status != WorkStatus::Failed
                {
                    return None;
                }
                let error = previous.error.as_ref()?;
                let cause = if error.code == ErrorCode::PROVIDER_TIMEOUT {
                    "timed out".to_owned()
                } else {
                    squad_core::contest_failure::reason(error)
                };
                Some(format!(
                    "{} revision attempt {} failed: {cause}; retry {} {}. /stop cancels.",
                    current.target,
                    previous.attempt,
                    current.attempt,
                    if current.status == WorkStatus::Queued {
                        "queued"
                    } else {
                        "running"
                    },
                ))
            })
        })
    })
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub state: Option<NegativeNancyState>,
    pub artifacts: std::collections::BTreeMap<EventId, ContestArtifact>,
    pub details_expanded: bool,
}
impl View {
    pub fn apply(&mut self, event: EventId, payload: &EnvelopePayload) {
        match payload {
            EnvelopePayload::NegativeNancyState(s)
            | EnvelopePayload::ContestState(ContestState::NegativeNancy(s)) => {
                self.state = Some(s.clone())
            }
            EnvelopePayload::ContestArtifact(a) if a.kind == Some(ContestKind::NegativeNancy) => {
                self.artifacts.insert(event, a.clone());
            }
            _ => {}
        }
    }
}
impl View {
    pub fn toggle_details(&mut self) {
        self.details_expanded = !self.details_expanded;
    }
}
pub fn render(view: &View) -> Vec<String> {
    let mut out = view
        .state
        .as_ref()
        .map(lines)
        .unwrap_or_else(|| vec!["Reasons this will fail".into()]);
    if let Some(report) = latest_report_artifact(view)
        .and_then(|a| a.body.clone())
        .and_then(|b| {
            squad_protocol::validation::decode::<
                    squad_protocol::negative_nancy::NegativeNancyReport,
                >(&b)
                .ok()
        })
    {
        out.extend(
            squad_core::export::negative_nancy::report_text(&report, view.details_expanded)
                .lines()
                .skip_while(|line| *line != "Reasons this will fail")
                .map(report_line),
        );
    }
    out.into_iter()
        .map(|line| crate::markdown::sanitize(&line))
        .collect()
}
fn report_line(text: &str) -> String {
    if let Some(path) = text.strip_prefix("Saved report: ") {
        format!(
            "Saved report: {}",
            crate::startup::path_line(std::path::Path::new(path), 40)
        )
    } else {
        text.to_owned()
    }
}
pub fn severity_color(severity: squad_protocol::negative_nancy::Severity) -> ratatui::style::Color {
    severity_color_with_palette(severity, super::survey::palette())
}
pub fn severity_color_with_palette(
    severity: squad_protocol::negative_nancy::Severity,
    palette: &crate::fx::Palette,
) -> ratatui::style::Color {
    use crate::fx::Role;
    palette.role(match severity {
        squad_protocol::negative_nancy::Severity::Critical => Role::Error,
        squad_protocol::negative_nancy::Severity::High => Role::Warning,
        squad_protocol::negative_nancy::Severity::Medium => Role::Accent,
        squad_protocol::negative_nancy::Severity::Low => Role::Muted,
    })
}
/// Accepted report rows, preserving severity and the evidence expansion control.
pub fn terminal_report(view: &View) -> Vec<ratatui::text::Line<'static>> {
    let Some(report) = latest_report_artifact(view)
        .and_then(|a| a.body.as_ref())
        .and_then(|body| validation::decode::<negative_nancy::NegativeNancyReport>(body).ok())
    else {
        return vec![];
    };
    squad_core::export::negative_nancy::report_text(&report, view.details_expanded)
        .lines()
        .skip_while(|line| *line != "Reasons this will fail")
        .map(|text| style_line(report_line(text)))
        .collect()
}
pub fn styled_lines(view: &View) -> Vec<ratatui::text::Line<'static>> {
    render(view).into_iter().map(style_line).collect()
}
fn style_line(text: String) -> ratatui::text::Line<'static> {
    let text = crate::markdown::sanitize(&text);
    use squad_protocol::negative_nancy::Severity;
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
        a.artifact_kind.as_str() == "negative_nancy.report"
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

#[cfg(test)]
mod mode_b_review_tests {
    use super::*;
    #[test]
    fn terminal_nancy_reason_uses_words_and_does_not_keep_waiting() {
        let state = NegativeNancyState {
            contest_id: ContestId::new(),
            state_version: 1,
            state: negative_nancy::NegativeNancyStatus::Failed,
            step_id: None,
            round: 1,
            artifact_event_ids: vec![],
            terminal_reason: Some("judge_failed".parse().unwrap()),
            finished: None,
        };
        let text = lines(&state).join("\n");
        assert!(text.contains("The judge could not finish this step."));
        assert!(!text.contains("judge_failed"));
        assert!(!text.contains("wait for replies"));
    }
}
