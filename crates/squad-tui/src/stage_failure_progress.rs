//! Durable progression for every stage's failure menu, independent of provider error wording.
use crate::{
    app::App,
    now_what::{Action, ResultPlan},
    session::LifecycleStatus,
    widgets::menu::Menu,
};
use sha2::{Digest, Sha256};
use squad_protocol::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FailureProgress {
    requests: BTreeMap<String, FailureAttempts>,
    observed: BTreeMap<ContestId, String>,
}
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct FailureAttempts {
    attempts: BTreeSet<ContestId>,
    chosen: BTreeSet<Action>,
}
fn failed(result: &ResultPlan) -> bool {
    !matches!(
        result.status,
        LifecycleStatus::Complete
            | LifecycleStatus::CompleteWithOpenItems
            | LifecycleStatus::Unjudged
    )
}
impl App {
    fn failure_request_key(&self, result: &ResultPlan) -> String {
        // IDs, timestamps, transient provider prose and scan spend are deliberately
        // absent: none makes the same request safe to repeat. Physical bindings do.
        let retry = result
            .action
            .filter(|action| matches!(action, Action::Patch | Action::Ask))
            .unwrap_or(Action::Rematch);
        let next =
            crate::followup_sources::source(result, retry, &self.session.snapshot.context).ok();
        let participants = next
            .as_ref()
            .map_or(&self.session.snapshot.context.roster, |source| {
                &source.participants
            });
        let mut members: Vec<_> = participants
            .iter()
            .map(|nick| {
                self.session
                    .snapshot
                    .models
                    .iter()
                    .find(|model| model.nick == Actor::Member(nick.clone()))
                    .map(|model| format!("{}:{}", model.resolved_slug, model.context_length))
                    .unwrap_or_else(|| format!("unresolved:{nick}"))
            })
            .collect();
        members.sort(); // Cosmetic nick changes and room ordering are not new authors.
        let judge = self
            .session
            .snapshot
            .models
            .iter()
            .find(|model| model.nick == Actor::Judge)
            .map(|model| (&model.resolved_slug, model.context_length));
        let original = result.repeat.clone().or_else(|| {
            let action = if result.kind == ContestKind::BlowItUp {
                Action::BlowUp
            } else {
                retry
            };
            crate::followup_sources::source(result, action, &self.session.snapshot.context).ok()
        });
        let admitted = original.and_then(|source| resolve_saved_followup(&source, |id|
                self.session.snapshot.events.iter().find(|event| event.base.id == id)
                    .map(|event| event.content.clone())).ok().map(|content|
                        serde_json::json!({"mode":source.mode,"material":content.material(source.mode, source.summary)})));
        let material = serde_json::json!({"kind":result.kind,
            "input":admitted.unwrap_or_else(|| serde_json::json!({"question":result.question,"draft":result.rematch_prompt})),
            "members":members,"judge":judge,"settings":self.session.snapshot.context.vars});
        format!("{:x}", Sha256::digest(material.to_string().as_bytes()))
    }
    pub(crate) fn remember_failure_choice(&mut self, action: Action) -> Result<(), String> {
        if !matches!(action, Action::Models | Action::Prd | Action::EditPlan) {
            return Ok(());
        }
        let Some(result) = self
            .now_what
            .result
            .as_ref()
            .filter(|result| failed(result))
        else {
            return Ok(());
        };
        let key = self.failure_request_key(result);
        self.now_what
            .failure_progress
            .requests
            .entry(key)
            .or_default()
            .chosen
            .insert(action);
        self.persist_plan_chains()
    }
    pub(crate) fn apply_stage_failure_progress(&mut self, menu: &mut Menu<Action>) {
        let Some(result) = self
            .now_what
            .result
            .as_ref()
            .filter(|result| failed(result))
        else {
            return;
        };
        // Preserve the existing multi-author automatic policy: an untried
        // physical Patch binding is a changed request, not a repeated failure.
        let untried_patch = result.action == Some(Action::Patch)
            && self
                .followup_preview(result, Action::Patch)
                .is_ok_and(|(source, _)| self.patch_automatic_stop_reason(&source).is_none());
        let key = self.failure_request_key(result);
        let changed = self
            .now_what
            .failure_progress
            .observed
            .get(&result.id)
            .is_some_and(|original| original != &key);
        if !changed {
            self.now_what
                .failure_progress
                .observed
                .entry(result.id)
                .or_insert_with(|| key.clone());
        }
        let state = self
            .now_what
            .failure_progress
            .requests
            .entry(key)
            .or_default();
        if !changed {
            state.attempts.insert(result.id);
        }
        let attempts = state.attempts.len();
        let models_tried = state.chosen.contains(&Action::Models);
        let prd_tried = state.chosen.contains(&Action::Prd);
        let bounded_attack_failed = !changed
            && result.kind == ContestKind::BlowItUp
            && result.repeat.as_ref().is_some_and(|source| source.summary);
        let repeated = attempts > 1 || bounded_attack_failed || changed && attempts > 0;
        let partial_attack = result.kind == ContestKind::BlowItUp
            && result
                .chain
                .as_ref()
                .is_some_and(|chain| chain.surviving() > 0);
        if partial_attack {
            for row in &mut menu.options {
                if row.action == Action::Patch {
                    row.label = "Continue with the partial findings".into();
                    row.compact_label = Some(row.label.clone());
                    row.description = "Keep the usable attacks and patch the plan. Other members did not produce usable findings; this is partial coverage.".into();
                }
            }
        }
        if repeated {
            if attempts > 1 {
                menu.title.push(format!("The same request failed {attempts} times. Repeating it unchanged will not repair it."));
            } else {
                menu.title.push("The shorter attack failed too. Choose a different recovery instead of repeating it.".into());
            }
            for (index, row) in menu.options.iter_mut().enumerate() {
                if row.action == Action::Rematch
                    && !crate::followup_sources::prd_action(result, row.action)
                {
                    menu.unavailable.insert(index, "This request already failed with these models. Change models, keep partial findings, or edit the plan first.".into());
                }
                if row.action == Action::Models {
                    row.description = "The same request failed. Choose different models; the saved plan and usable findings are kept.".into();
                }
            }
        } else if result.kind == ContestKind::BlowItUp {
            for row in &mut menu.options {
                if row.action == Action::Rematch {
                    row.label = "Retry a shorter attack".into();
                    row.compact_label = Some(row.label.clone());
                    row.description = "Attack an extractive outline instead of repeating the failed input. Partial input coverage; the complete plan stays saved.".into();
                }
            }
        }
        let enabled = |action| {
            menu.options
                .iter()
                .enumerate()
                .find(|(index, row)| row.action == action && !menu.unavailable.contains_key(index))
                .map(|(index, _)| index)
        };
        let selected = if partial_attack {
            enabled(Action::Patch)
        } else if untried_patch {
            None
        } else if repeated || models_tried {
            if !models_tried {
                enabled(Action::Models)
            } else if !prd_tried && result.kind != ContestKind::BassAckwardsPrd {
                enabled(Action::Prd)
            } else {
                enabled(Action::EditPlan)
            }
        } else {
            None
        };
        if let Some(selected) = selected {
            menu.selected = selected;
        }
        if changed && !repeated {
            menu.title.push("The model bindings changed. Retry uses the new selection and the kept source; completed work remains saved.".into());
        }
        if models_tried {
            menu.title.push("The model chooser was already offered for this request. The next option uses another recovery path.".into());
        }
    }
}
