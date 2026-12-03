//! Shared default for committed human pauses. The parser still validates every choice.
use squad_protocol::{ContestState, census::CensusStatus, parser::ParseContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuation {
    pub label: String,
    pub command: String,
}

pub fn continuation(context: &ParseContext) -> Option<Continuation> {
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
                label: format!("Use {}", names.join(" ")),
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
    None
}

pub fn default_row(context: &ParseContext) -> Option<String> {
    continuation(context).map(|next| {
        format!(
            "> [Enter] {} · or type {} · /stop cancels",
            next.label, next.command
        )
    })
}
