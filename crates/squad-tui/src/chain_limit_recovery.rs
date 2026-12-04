//! Explicit resource-block renewal. This never changes models or retries work.
use crate::{
    app::App,
    now_what::Action,
    widgets::menu::{Menu, OptionRow},
};
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};
const LIMIT_TITLE: &str = "Plan-chain limit reached; saved work is kept.";

/// The same defaults enforced by the shared backend budget, shown before consent.
pub(crate) fn start_consent() -> String {
    format!(
        "Plan-chain ceiling: {} provider requests / {} minutes. Saved work is kept at the ceiling; continuing needs explicit approval. The chosen price class stays fixed.",
        squad_core::router::chain_limits::REQUEST_LIMIT,
        squad_core::router::chain_limits::ELAPSED_SECONDS / 60
    )
}

#[derive(Clone)]
struct Limit {
    question: EventId,
    cursor: Cursor,
    contest: Option<ContestId>,
    text: String,
}
struct Pending {
    request: EventId,
    limit: Limit,
}
#[derive(Default)]
pub struct State {
    pending: Option<Pending>,
    suppressed: BTreeMap<EventId, Cursor>,
    renewed: Option<Limit>,
    error: Option<String>,
}

impl App {
    fn chain_limit_questions(&self) -> BTreeSet<EventId> {
        let Some(result) = &self.now_what.result else {
            return BTreeSet::new();
        };
        let initial = result
            .repeat
            .as_ref()
            .map(|source| source.question)
            .into_iter()
            .chain(
                result
                    .chain
                    .as_ref()
                    .and_then(|chain| chain.references.as_ref())
                    .map(|refs| refs.question),
            );
        initial
            .map(|mut question| {
                let mut seen = BTreeSet::new();
                while seen.insert(question) {
                    let Some(event) = self
                        .session
                        .snapshot
                        .events
                        .iter()
                        .find(|event| event.base.id == question)
                    else {
                        break;
                    };
                    let next = match &event.content {
                        EnvelopePayload::UserMessage(message) => {
                            saved_followup_source(message.input.text.as_str())
                                .map(|source| source.question)
                        }
                        EnvelopePayload::BassAckwardsPrdSetup(setup) => setup
                            .settings
                            .get("savedFollowup")
                            .and_then(|value| {
                                value
                                    .as_str()
                                    .and_then(|text| {
                                        serde_json::from_str::<SavedFollowup>(text).ok()
                                    })
                                    .or_else(|| {
                                        serde_json::from_value::<SavedFollowup>(value.clone()).ok()
                                    })
                            })
                            .map(|source| source.question),
                        _ => None,
                    };
                    match next {
                        Some(next) => question = next,
                        None => break,
                    }
                }
                question
            })
            .collect()
    }
    fn active_chain_limit(&self) -> Option<Limit> {
        let result = self.now_what.result.as_ref()?;
        let roots = self.chain_limit_questions();
        let mut renewed = BTreeSet::new();
        for event in self.session.snapshot.events.iter().rev() {
            let EnvelopePayload::SystemNotice(notice) = &event.content else {
                continue;
            };
            if event.base.sender != Actor::System {
                continue;
            }
            if let Some(question) = notice
                .code
                .as_str()
                .strip_prefix("CHAIN_BUDGET_RENEWED:")
                .and_then(|text| text.parse::<EventId>().ok())
            {
                renewed.insert(question);
            }
            let Some(question) = notice
                .code
                .as_str()
                .strip_prefix("CHAIN_LIMIT_REACHED:")
                .and_then(|text| text.parse::<EventId>().ok())
            else {
                continue;
            };
            let belongs = if roots.is_empty() {
                notice.contest_id == Some(result.id)
            } else {
                roots.contains(&question)
            };
            if belongs
                && !renewed.contains(&question)
                && self
                    .now_what
                    .chain_limits
                    .suppressed
                    .get(&question)
                    .is_none_or(|cursor| event.commit.seq > *cursor)
            {
                return Some(Limit {
                    question,
                    cursor: event.commit.seq,
                    contest: notice.contest_id,
                    text: notice.text.to_string(),
                });
            }
        }
        None
    }
    pub(crate) fn chain_limit_menu(&self) -> Option<Menu<Action>> {
        // Another request owns its ACK/quote until it settles. Replacing that
        // price panel early could let a late quote relabel these safe choices.
        if self.awaiting_ack && self.now_what.chain_limits.pending.is_none() {
            return None;
        }
        let (limit, renewed) = if let Some(limit) = self.active_chain_limit() {
            (limit, false)
        } else if let Some(pending) = &self.now_what.chain_limits.pending {
            (pending.limit.clone(), false)
        } else {
            let limit = self.now_what.chain_limits.renewed.clone()?;
            let roots = self.chain_limit_questions();
            if !roots.contains(&limit.question)
                && !(roots.is_empty()
                    && self
                        .now_what
                        .result
                        .as_ref()
                        .is_some_and(|result| limit.contest == Some(result.id)))
            {
                return None;
            }
            (limit, true)
        };
        let pending = self.now_what.chain_limits.pending.is_some();
        let mut title=vec![if renewed {"100 more requests / 60 minutes approved; no work restarted.".into()}else{LIMIT_TITLE.into()},
            if renewed {format!("Previous stop: {}",limit.text.split(" [r]").next().unwrap_or(&limit.text))} else {limit.text.split(" [r]").next().unwrap_or(&limit.text).into()},
            "The chosen price class and spending limits stay unchanged. Paid work still needs its separate quote and approval.".into()];
        if pending {
            title.push("Approving the extra allowance; no model request starts. Wait, inspect saved work, or keep it and leave.".into())
        }
        if let Some(error) = &self.now_what.chain_limits.error {
            title.push(format!("Allowance was not renewed: {error}"))
        }
        let mut menu = Menu::new(
            title,
            vec![
                OptionRow {
                    key: 'q',
                    label: "Keep saved work and stop (recommended)".into(),
                    compact_label: None,
                    description:
                        "Return to the room with every completed result and checkpoint kept.".into(),
                    price: Some("$0".into()),
                    action: Action::Leave,
                },
                OptionRow {
                    key: 'r',
                    label: if renewed {
                        "Review retry choices".into()
                    } else {
                        "Approve 100 more requests for 60 minutes".into()
                    },
                    compact_label: None,
                    description: if renewed {
                        "Open the saved step's recovery choices. Choose an actual retry and review its usual quote separately.".into()
                    } else {
                        "Extend only the resource allowance. Nothing retries automatically and no models or prices change.".into()
                    },
                    price: Some("no model call".into()),
                    action: Action::Rematch,
                },
                OptionRow {
                    key: 'v',
                    label: "Inspect saved work".into(),
                    compact_label: None,
                    description: "Read the saved result; Esc returns to these choices.".into(),
                    price: Some("$0".into()),
                    action: Action::Read,
                },
            ],
            0,
        );
        menu.folded_primary = Some(0);
        menu.hint =
            "↓ Enter · r explicit approval/retry · v inspect · q/Esc keep work and stop".into();
        if pending {
            menu.unavailable.insert(1,"Approval is already pending. Wait for its result, inspect saved work, or q/Esc keep work and leave.".into());
        }
        Some(menu)
    }
    /// Returns true only when this menu consumed the action.
    pub(crate) fn choose_chain_limit(&mut self, action: Action) -> bool {
        let active = self.active_chain_limit();
        let limit = active
            .clone()
            .or_else(|| self.now_what.chain_limits.renewed.clone())
            .or_else(|| {
                self.now_what
                    .chain_limits
                    .pending
                    .as_ref()
                    .map(|pending| pending.limit.clone())
            });
        let Some(limit) = limit else { return false };
        if !matches!(
            action,
            Action::Rematch | Action::Read | Action::Leave | Action::Back
        ) {
            return false;
        }
        if matches!(action, Action::Leave | Action::Back) {
            // Leaving closes this menu, but an explicit later inspection of
            // the stopped result must still offer renewal. Only an accepted
            // renewal is evidence that the old limit notice is obsolete.
            self.now_what.chain_limits.renewed = None;
            return false;
        }
        if action == Action::Read {
            if self
                .now_what
                .result
                .as_ref()
                .is_some_and(|result| result.saved.is_none())
            {
                let result = self.now_what.result.as_ref().expect("checked result");
                self.transient = Some(format!(
                    "Saved chain work\n\n{}\n\n{}\n\nCompleted replies and local checkpoints remain in this session.\n\nEsc: back to choices · F7: call details · Ctrl+C: quit",
                    result
                        .plan
                        .as_deref()
                        .unwrap_or("No finished document exists yet."),
                    result.findings.as_deref().unwrap_or("")
                ));
                self.status_scroll = 0;
                self.dirty = true;
                return true;
            }
            return false;
        }
        if self.now_what.chain_limits.pending.is_some() {
            return true;
        }
        if active.is_none() {
            self.now_what.chain_limits.renewed = None;
            self.rebuild_now_what();
            if let Some(menu) = &mut self.now_what.menu {
                menu.title.insert(0, "Allowance approved. Choose the actual retry below; model choices and quote approvals still apply.".into());
                menu.selected = menu.exit;
                menu.folded_primary = Some(menu.selected);
            }
            self.dirty = true;
            return true;
        }
        if self.awaiting_ack {
            return true;
        }
        let request_id = EventId::new();
        self.now_what.chain_limits.error = None;
        self.now_what.chain_limits.pending = Some(Pending {
            request: request_id,
            limit: limit.clone(),
        });
        self.queue(Request::ExtendChainBudget {
            request_id,
            question: limit.question,
        });
        if !matches!(self.pending, Some(Request::ExtendChainBudget { request_id: queued, .. }) if queued == request_id)
        {
            self.now_what.chain_limits.pending = None;
            self.now_what.chain_limits.error = Some(
                "The approval was not sent. Return to the room or retry from these choices.".into(),
            );
        }
        self.rebuild_now_what();
        true
    }
    pub(crate) fn finish_chain_limit_extension(&mut self, result: &RequestResult) {
        let Some(pending) = self.now_what.chain_limits.pending.as_ref() else {
            return;
        };
        let request = match result {
            RequestResult::Accepted { request_id, .. }
            | RequestResult::Rejected { request_id, .. } => *request_id,
            _ => return,
        };
        if request != pending.request {
            return;
        }
        let Some(pending) = self.now_what.chain_limits.pending.take() else {
            return;
        };
        // This hook runs before App's generic ACK cleanup. Our matching
        // request is already settled, so the rebuilt menu can take ownership.
        self.awaiting_ack = false;
        let roots = self.chain_limit_questions();
        let same_result = roots.contains(&pending.limit.question)
            || (roots.is_empty()
                && self
                    .now_what
                    .result
                    .as_ref()
                    .is_some_and(|result| pending.limit.contest == Some(result.id)));
        let show_result =
            same_result
                && self.guided.screen.is_none()
                && self.now_what.menu.as_ref().is_some_and(|menu| {
                    menu.title.first().is_some_and(|title| title == LIMIT_TITLE)
                });
        match result {
            RequestResult::Accepted { .. } => {
                self.now_what
                    .chain_limits
                    .suppressed
                    .insert(pending.limit.question, pending.limit.cursor);
                if show_result {
                    self.now_what.chain_limits.renewed = Some(pending.limit);
                    if self.session.error_payload.as_ref().is_some_and(|error| {
                        error.code == ErrorCode::WORK_CANCELLED
                            && error
                                .recovery
                                .as_ref()
                                .is_some_and(|recovery| recovery.details["chainBudget"].is_object())
                    }) {
                        self.session.dismiss_error();
                    }
                }
            }
            RequestResult::Rejected { error, .. } => {
                self.now_what.chain_limits.error = Some(error.text.to_string())
            }
            _ => {}
        }
        if show_result {
            self.rebuild_now_what();
        }
        self.dirty = true;
    }
}
