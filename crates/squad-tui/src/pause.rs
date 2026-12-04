//! Shared default for committed human pauses. The parser still validates every choice.
use squad_protocol::{ContestState, census::CensusStatus, parser::ParseContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuation {
    pub label: String,
    pub command: String,
}

/// Safe default when a waiting phase has no committed review payload.
pub const UNAVAILABLE_LABEL: &str = "Cancel: review details unavailable";
pub const UNAVAILABLE_ROW: &str = "> [Enter] Cancel (recommended) · /stop or Ctrl+C cancels";

/// Waiting is committed lifecycle state, independent of whether its review payload
/// has arrived. Generic projections use the same protocol wire phases as typed ones.
pub fn is_human_wait(state: &ContestState) -> bool {
    match state {
        ContestState::Census(s) => s.status == CensusStatus::WaitingForPlan,
        ContestState::Readback(s) => {
            s.state == squad_protocol::readback::ReadbackStatus::AwaitingHuman
        }
        ContestState::Debugging(s) => {
            s.state == squad_protocol::debugging::DebuggingStatus::AwaitingHuman
        }
        ContestState::BassAckwardsPrd(s) => {
            s.state == squad_protocol::bass_ackwards_prd::BassAckwardsPrdStatus::AwaitingHuman
        }
        ContestState::Generic(s) => matches!(
            s.status
                .as_str()
                .replace('_', "")
                .to_ascii_lowercase()
                .as_str(),
            "waitingforplan" | "awaitinghuman" | "waitingforhuman" | "humanreview"
        ),
        _ => false,
    }
}

pub fn review_prompt(kind: squad_protocol::ContestKind) -> &'static str {
    use squad_protocol::ContestKind;
    match kind {
        ContestKind::Census => "Review the plan",
        ContestKind::Readback => "Review the readings",
        ContestKind::Debugging => "Report the test result",
        ContestKind::BassAckwardsPrd => "Review the requirements",
        _ => "Review the pending question",
    }
}

pub fn continuation(context: &ParseContext) -> Option<Continuation> {
    // A completed contest must never accept a stale human prompt.
    if context.active_contest.as_ref().is_some_and(|state| {
        crate::widgets::contest_status::outcome(state)
            != crate::widgets::contest_status::RunOutcome::Running
    }) {
        return None;
    }
    if let Some(pick) = &context.pending_pick {
        let count = match pick.mode {
            squad_protocol::parser::QuestionFirstMode::Debate => 2,
            squad_protocol::parser::QuestionFirstMode::Grill => 1,
        };
        let names = pick
            .eligible
            .iter()
            .take(count)
            .map(|n| format!("@{n}"))
            .collect::<Vec<_>>();
        return Some(if names.len() == count {
            Continuation {
                label: format!(
                    "Use {}",
                    names
                        .iter()
                        .map(|name| if name.len() > 10 {
                            format!("{}…", &name[..9])
                        } else {
                            name.clone()
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                command: names.join(" "),
            }
        } else {
            Continuation {
                label: "Cancel selection: not enough eligible participants".into(),
                command: "/stop".into(),
            }
        });
    }
    if let Some(pending) = &context.pending_human {
        let label = match pending.kind {
            squad_protocol::ContestKind::Readback => "Continue with unanswered readings open",
            squad_protocol::ContestKind::Debugging => "Continue with an unknown test result",
            squad_protocol::ContestKind::BassAckwardsPrd => "Accept this review and continue",
            _ => "Continue this step",
        };
        return Some(Continuation {
            label: label.into(),
            command: "/continue".into(),
        });
    }
    if matches!(&context.active_contest, Some(ContestState::Census(state)) if state.status == CensusStatus::WaitingForPlan)
    {
        return Some(Continuation {
            label: "Accept the current plan".into(),
            command: "/continue".into(),
        });
    }
    if context.active_contest.as_ref().is_some_and(is_human_wait) {
        // Without the committed question, Enter cannot invent an answer or accept
        // a plan. Cancellation is the only safe executable default.
        return Some(Continuation {
            label: UNAVAILABLE_LABEL.into(),
            command: "/stop".into(),
        });
    }
    None
}

pub fn default_row(context: &ParseContext) -> Option<String> {
    continuation(context).map(|next| {
        if next.label == UNAVAILABLE_LABEL {
            return UNAVAILABLE_ROW.into();
        }
        let label = match next.label.as_str() {
            "Continue with unanswered readings open" => "Continue; readings OPEN",
            "Continue with an unknown test result" => "Continue; test unknown",
            "Accept this review and continue" => "Accept review",
            "Accept the current plan" => "Accept plan",
            "Cancel selection: not enough eligible participants" => "Cancel: too few participants",
            label => label,
        };
        format!("> [Enter] {label} (recommended) · /stop cancels")
    })
}

/// Meaning of the default, shared by the committed card and F1.
pub fn continuation_explanation(kind: squad_protocol::ContestKind) -> &'static str {
    use squad_protocol::ContestKind;
    match kind {
        ContestKind::Readback => {
            "/continue leaves unanswered entries OPEN and proceeds with the review."
        }
        ContestKind::Debugging => {
            "/continue records an unknown test result and advances the investigation."
        }
        ContestKind::BassAckwardsPrd => {
            "/continue advances this review; at final review it saves the PRD. /answer adds your constraints first."
        }
        _ => "/continue resumes the pending step.",
    }
}
