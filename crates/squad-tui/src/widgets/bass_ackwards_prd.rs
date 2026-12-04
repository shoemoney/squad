//! Durable PRD view; trees remain collapsed in the transcript summary.
use squad_protocol::*;
pub fn lines(state: &BassAckwardsPrdState) -> Vec<String> {
    vec![
        "BASS ACKWARDS".into(),
        squad_protocol::human::label(&state.state),
    ]
}

/// Keep the rejecting check and next purpose while this exact PRD work runs.
/// A caller can attach its own elapsed/limit display using the returned work ID.
pub fn retry_notice(session: &crate::session::Session) -> Option<(WorkId, String)> {
    session.snapshot.events.iter().rev().find_map(|event| {
        let EnvelopePayload::SystemNotice(notice) = &event.content else {
            return None;
        };
        let work = notice.work_id?;
        if !matches!(notice.code.as_str(), "PRD_STEP_RETRY" | "PROVIDER_RETRY") || !session.work_in_flight(work) {
            return None;
        }
        let view = session.contests.get(&notice.contest_id?)?;
        matches!(&view.state, Some(ContestState::BassAckwardsPrd(state)) if !state.state.is_terminal())
            .then(|| (work, crate::markdown::sanitize(notice.text.as_str())))
    })
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub state: Option<BassAckwardsPrdState>,
    pub artifacts: std::collections::BTreeMap<EventId, ContestArtifact>,
}
impl View {
    pub fn apply(&mut self, event: EventId, payload: &EnvelopePayload) {
        match payload {
            EnvelopePayload::BassAckwardsPrdState(s)
            | EnvelopePayload::ContestState(ContestState::BassAckwardsPrd(s)) => {
                if self.state.as_ref().is_none_or(|old| {
                    old.contest_id != s.contest_id || old.state_version < s.state_version
                }) {
                    self.state = Some(s.clone());
                }
            }
            EnvelopePayload::ContestArtifact(a) if a.kind == Some(ContestKind::BassAckwardsPrd) => {
                self.artifacts.insert(event, a.clone());
            }
            _ => {}
        }
    }
}
pub fn render(view: &View) -> Vec<String> {
    let mut out = view
        .state
        .as_ref()
        .map(lines)
        .unwrap_or_else(|| vec!["BASS ACKWARDS".into()]);
    for divider in [
        "DONE FIRST",
        "BACKWARD TREES",
        "MERGED PRD",
        "REVIEW",
        "LAST MUST-HAVES",
        "CHECKS",
        "SAVED",
    ] {
        let start = out.len();
        match divider {
            "BACKWARD TREES" => {
                let count = view
                    .artifacts
                    .values()
                    .filter(|a| a.artifact_kind.as_str() == "bass_ackwards_prd.tree")
                    .count();
                if count > 0 {
                    out.push(format!("{count} trees (collapsed)"));
                }
            }
            "REVIEW" | "LAST MUST-HAVES" => {
                for a in view.artifacts.values() {
                    if a.artifact_kind.as_str()
                        == if divider == "REVIEW" {
                            "bass_ackwards_prd.revise"
                        } else {
                            "bass_ackwards_prd.finalize"
                        }
                        && let Some(entries) =
                            a.body.as_ref().and_then(|b| b["decisions"].as_array())
                    {
                        out.push("Decision | Ref | Reason".into());
                        for d in entries {
                            out.push(format!(
                                "{} | {} | {}",
                                match d["verdict"].as_str() {
                                    Some("accept") => "✓",
                                    Some("reject") => "✗",
                                    _ => "? unknown",
                                },
                                d["ref"].as_str().unwrap_or(""),
                                d["reason"].as_str().unwrap_or("")
                            ));
                        }
                    }
                }
            }
            "SAVED" => {
                for a in view.artifacts.values() {
                    if a.artifact_kind.as_str() == "bass_ackwards_prd.saved"
                        && let Some(path) = a.body.as_ref().and_then(|b| b["path"].as_str())
                    {
                        out.push(format!(
                            "PRD saved to {}",
                            crate::startup::path_line(std::path::Path::new(path), 40)
                        ));
                    }
                }
            }
            _ => {}
        }
        if out.len() > start {
            out.insert(start, divider.into());
        }
    }
    if view
        .state
        .as_ref()
        .is_some_and(|s| s.state == BassAckwardsPrdStatus::AwaitingHuman)
    {
        out.push("LAST LOOK".into());
        out.push("/answer your-note, or /continue to save".into());
    }
    if out.len() == 1 {
        out.push("Waiting for committed state".into());
    }
    out
}
