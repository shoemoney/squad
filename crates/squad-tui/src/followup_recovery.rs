//! Visible alternatives when an offered stored-result action cannot start.
use crate::{
    app::App,
    now_what::Action,
    widgets::menu::{Menu, OptionRow},
};
use squad_protocol::*;
use std::collections::BTreeSet;
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PrdRecoveryState {
    pub source: Option<SavedFollowup>,
    pub rebind_participants: bool,
    pub refusals: std::collections::BTreeMap<String, PrdRefusal>,
    pub current: Option<String>,
    pub recovering: bool,
    /// Selection alone never approves a paid call; it enables the exact quote path.
    pub finalization_paid_quote: bool,
}
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PrdRefusal {
    pub visits: u32,
    pub chosen: BTreeSet<String>,
}
#[derive(Clone, Debug)]
pub struct Overrides {
    pub action: Action,
    pub excluded: BTreeSet<MemberNick>,
    pub summary: bool,
}
impl App {
    fn retained_prd_stage_notice(&self) -> Option<&SystemNotice> {
        let result = self.now_what.result.as_ref().filter(|result| {
            result.kind == ContestKind::BassAckwardsPrd
                && result.status == crate::session::LifecycleStatus::Failed
        })?;
        self.session
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(|event| {
                let EnvelopePayload::SystemNotice(notice) = &event.content else {
                    return None;
                };
                (notice.contest_id == Some(result.id)
                    && matches!(
                        notice.code.as_str(),
                        "PRD_STAGE_STOPPED" | "PRD_STAGE_RECOVERED"
                    ))
                .then_some(notice)
            })
            .filter(|notice| notice.code.as_str() == "PRD_STAGE_STOPPED")
    }

    pub fn failed_prd_finalization(&self) -> bool {
        // Keep the public entry point used by the existing quote/picker path.
        if self.retained_prd_stage_notice().is_some() {
            return true;
        }
        let Some(result) = self.now_what.result.as_ref().filter(|result| {
            result.kind == ContestKind::BassAckwardsPrd
                && result.status == crate::session::LifecycleStatus::Failed
        }) else {
            return false;
        };
        if self.session.snapshot.events.iter().any(|event| matches!(&event.content, EnvelopePayload::SystemNotice(notice) if notice.contest_id == Some(result.id) && notice.code.as_str() == "PRD_FINALIZATION_RECOVERED")) { return false; }
        let stopped =
            self.session
                .snapshot
                .events
                .iter()
                .any(|event| match &event.content {
                    EnvelopePayload::SystemNotice(notice) => {
                        notice.contest_id == Some(result.id)
                            && notice.code.as_str() == "PRD_FINALIZATION_STOPPED"
                    }
                    EnvelopePayload::BassAckwardsPrdState(state) => state.contest_id == result.id
                        && state.state
                            == squad_protocol::bass_ackwards_prd::BassAckwardsPrdStatus::Finalizing,
                    _ => false,
                });
        stopped && !self.session.snapshot.events.iter().any(|event| matches!(&event.content, EnvelopePayload::ContestArtifact(artifact) if artifact.contest_id == result.id && artifact.artifact_kind.as_str() == "bass_ackwards_prd.finalize"))
    }

    /// A human checkpoint has no failed provider seat: reopening it is local.
    pub fn retained_prd_human_review(&self) -> bool {
        if self.retained_prd_stage_notice().is_none() {
            return false;
        }
        let Some(result) = &self.now_what.result else {
            return false;
        };
        self.session
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(|event| {
                let EnvelopePayload::ContestArtifact(artifact) = &event.content else {
                    return None;
                };
                (artifact.contest_id == result.id
                    && artifact.artifact_kind.as_str() == "bass_ackwards_prd.recovery")
                    .then(|| {
                        artifact
                            .body
                            .as_ref()
                            .and_then(|body| body["stage"].as_str())
                    })
            })
            .flatten()
            == Some("AWAITING_HUMAN")
    }

    pub(crate) fn is_local_prd_human_restore(&self, request: &Request) -> bool {
        if !self.retained_prd_human_review() {
            return false;
        }
        let Request::FollowupStart { source, .. } = request else {
            return false;
        };
        let Some(result) = &self.now_what.result else {
            return false;
        };
        let original = result
            .repeat
            .clone()
            .filter(|source| source.mode == FollowupMode::Prd)
            .or_else(|| {
                crate::followup_sources::prd_setup_source(
                    &self.session.snapshot.events,
                    result.id,
                    false,
                )
            });
        original.as_ref() == Some(source)
    }

    pub fn restore_prd_human_review(&mut self) -> Result<(), String> {
        let result = self
            .now_what
            .result
            .as_ref()
            .ok_or("Saved human review is unavailable")?
            .clone();
        // Use the frozen request, never a picker overlay or the current roster.
        let source = result
            .repeat
            .clone()
            .filter(|source| source.mode == FollowupMode::Prd)
            .or_else(|| {
                crate::followup_sources::prd_setup_source(
                    &self.session.snapshot.events,
                    result.id,
                    false,
                )
            })
            .ok_or(
                "The saved review source is unavailable. Keep saved work and return to the room.",
            )?;
        let request = Request::FollowupStart {
            request_id: EventId::new(),
            source: source.clone(),
        };
        self.now_what.prd_recovery.source = Some(source);
        self.now_what.prd_recovery.rebind_participants = false;
        self.now_what.prd_recovery.finalization_paid_quote = false;
        self.now_what.lineage = Some((result, Action::Rematch));
        self.now_what.pending_request = Some(request.clone());
        if let Err(error) = self.persist_plan_chains() {
            self.now_what.lineage = None;
            self.now_what.pending_request = None;
            return Err(error);
        }
        self.now_what.confirmation = None;
        self.now_what.quoted_stage = None;
        self.now_what.quoted_cost = None;
        self.now_what.quote_pending = false;
        self.now_what.menu = None;
        self.queue(request);
        Ok(())
    }

    pub(crate) fn recorded_failure_attempts(&self, contest: ContestId) -> String {
        let mut failed = std::collections::BTreeMap::<WorkId, u32>::new();
        for event in &self.session.snapshot.events {
            if let EnvelopePayload::WorkState(work) = &event.content
                && work.contest_id == Some(contest)
                && work.status == WorkStatus::Failed
            {
                failed
                    .entry(work.work_id)
                    .and_modify(|attempt| *attempt = (*attempt).max(work.attempt))
                    .or_insert(work.attempt);
            }
        }
        let attempts: u64 = failed.values().map(|attempt| u64::from(*attempt)).sum();
        if failed.is_empty() {
            "0 recorded work attempts in this view; the earlier attempt count is unavailable."
                .into()
        } else {
            format!(
                "{attempts} recorded work attempts across {} failed work items. Receipt replays are counted once.",
                failed.len()
            )
        }
    }

    pub fn finalization_recovery_menu(&self) -> Option<Menu<Action>> {
        if !self.failed_prd_finalization() {
            return None;
        }
        let retained_stage = self.retained_prd_stage_notice();
        let saved = self.now_what.result.as_ref()?.saved.is_some();
        // A stage before document assembly retains inputs rather than a PRD file.
        // A failed final-document save still belongs to the existing save retry.
        if !saved && retained_stage.is_none() {
            return None;
        }
        if self.retained_prd_human_review() {
            let mut menu = Menu::new(vec![
                "Human review is saved; no model request is needed to restore it.".into(),
                "Original models and price policy stay fixed. Paid remaining work requires its quote and approval before review resumes.".into(),
            ], vec![
                OptionRow { key:'r', label:"Restore saved human review (recommended)".into(), compact_label:None, description:"Reopen the saved question and notes. Paid remaining work opens its approval first; no model runs or price class changes automatically.".into(), price:Some("$0".into()), action:Action::Rematch },
                OptionRow { key:'v', label:"Inspect saved work".into(), compact_label:None, description:"Read the saved PRD before deciding. Esc returns to these choices.".into(), price:Some("$0".into()), action:Action::Read },
                OptionRow { key:'q', label:"Keep saved work and stop".into(), compact_label:None, description:"Return to the room; the human checkpoint stays saved.".into(), price:Some("$0".into()), action:Action::Leave },
            ], 2);
            menu.hint = "Enter/r restore review · v inspect · q/Esc keep work and stop".into();
            return Some(menu);
        }
        let result_id = self.now_what.result.as_ref()?.id;
        let mut failed = BTreeSet::new();
        for error in self.session.contest_work_errors(result_id).chain(
            self.session
                .error_payload
                .iter()
                .filter(|error| error.contest_id == Some(result_id)),
        ) {
            if let Some(recovery) = &error.recovery {
                if let Some(model) = recovery.details["prdFailedJudgeModel"].as_str() {
                    failed.insert(model.to_owned());
                }
                if let Some(models) = recovery.details["failedJudgeModels"].as_array() {
                    failed.extend(
                        models
                            .iter()
                            .filter_map(|model| model.as_str().map(str::to_owned)),
                    );
                }
            }
        }
        // The current checkpoint is authoritative. Earlier phases can fail on
        // models that are still untried for this logical seat.
        let retained_seats = self.session.snapshot.events.iter().rev().find_map(|event| {
            let EnvelopePayload::ContestArtifact(artifact) = &event.content else {
                return None;
            };
            (artifact.contest_id == result_id
                && artifact.artifact_kind.as_str() == "bass_ackwards_prd.recovery")
                .then_some(artifact.body.as_ref())
                .flatten()
                .and_then(|body| body["seats"].as_array())
                .filter(|seats| !seats.is_empty())
        });
        let fresh_free = retained_seats.map_or_else(
            || {
                self.session
                    .snapshot
                    .models
                    .iter()
                    .any(|model| model.free() && !failed.contains(model.resolved_slug.as_str()))
            },
            |seats| {
                seats.iter().all(|seat| {
                    seat["failedModels"].as_array().is_some_and(|failed| {
                        self.session.snapshot.models.iter().any(|model| {
                            model.free()
                                && !failed
                                    .iter()
                                    .any(|slug| slug.as_str() == Some(model.resolved_slug.as_str()))
                        })
                    })
                })
            },
        );
        let options = if retained_stage.is_some() {
            vec![
                OptionRow { key:'r', label:"Try again: run the retained PRD step with another free model".into(), compact_label:Some("Try again with a free model".into()), description:"Use an untried free model. Completed sibling replies and the failed seat's exact inputs stay kept; no completed work repeats.".into(), price:Some("$0".into()), action:Action::Rematch },
                OptionRow { key:'h', label:"Review a paid PRD step quote".into(), compact_label:None, description:"Explicitly choose a paid model, then review the saved-step and remaining-work quote. Back cancels; choosing this never starts a paid request.".into(), price:None, action:Action::ChangeJudge },
                OptionRow { key:'q', label:if saved {"Keep what exists: saved partial PRD; stop".into()} else {"Keep what exists: saved inputs and replies; stop".into()}, compact_label:None, description:if saved {"The incomplete PRD names what is missing. Return to the room; saved work stays available.".into()} else {"No PRD document has been assembled yet. Return to the room; completed replies and exact stage inputs remain saved for later.".into()}, price:Some("$0".into()), action:Action::Leave },
            ]
        } else {
            vec![
            OptionRow { key:'r', label:"Try again: finalize with a stronger free model".into(), compact_label:None, description:"Use an untried free judge with the largest advertised context. Only the retained finalization runs; no earlier stage repeats.".into(), price:Some("$0".into()), action:Action::Rematch },
            OptionRow { key:'h', label:"Review a paid finalization quote".into(), compact_label:None, description:"Choose a paid judge explicitly, then review its exact saved-stage quote before any finalization request. Back cancels the quote.".into(), price:None, action:Action::ChangeJudge },
            OptionRow { key:'q', label:"Keep what exists: saved partial PRD; stop".into(), compact_label:None, description:"Final must-have decisions are missing. Return to the room; the clearly marked incomplete file stays saved.".into(), price:Some("$0".into()), action:Action::Leave },
        ]
        };
        let mut title = if let Some(notice) = retained_stage {
            vec![
                notice.text.to_string(),
                "Completed work and exact step inputs are kept. Choose the next step.".into(),
            ]
        } else {
            vec![
                "Finalization stopped; your last validated PRD is saved.".into(),
                "Final must-have decisions were not applied. Choose the next step.".into(),
            ]
        };
        title.push(self.recorded_failure_attempts(result_id));
        title.push("Automatic recovery stops after at most 4 model generation attempts per failed seat: one original model and one replacement, with one format repair each. Transport retries share the 100-request / 60-minute chain ceiling.".into());
        let mut menu = Menu::new(title, options, 2);
        menu.selected = 2;
        menu.options[menu.selected].label.push_str(" (recommended)");
        if !fresh_free {
            menu.unavailable.insert(0, "No untried free model remains in this room. Keep the saved work, return to the room and choose a different free model before retrying.".into());
        }
        menu.groups = vec![(0, "Ways forward".into())];
        menu.hint = if retained_stage.is_some() {
            "↓ Enter · r free retry · h paid quote · q/Esc keep work and stop".into()
        } else {
            "↓ Enter · r free retry · h paid quote · q/Esc keep partial and stop".into()
        };
        Some(menu)
    }

    pub fn prepare_finalization_retry(&mut self, free_only: bool) -> Result<(), String> {
        let result = self
            .now_what
            .result
            .as_ref()
            .ok_or("Saved PRD result is unavailable; return to the room")?;
        let (mut source, _) = self.followup_preview(result, Action::Rematch)?;
        source.mode = FollowupMode::Prd;
        source.prd_free_roster = free_only;
        self.now_what.prd_recovery.source = Some(source);
        self.now_what.prd_recovery.rebind_participants = false;
        self.now_what.prd_recovery.finalization_paid_quote = !free_only;
        self.persist_plan_chains()
    }

    pub fn remember_prd_source(&mut self, source: &SavedFollowup) {
        if source.mode == FollowupMode::Prd {
            self.now_what.prd_recovery.source = Some(source.clone());
            self.now_what.prd_recovery.rebind_participants = false;
        }
    }

    pub fn prepare_prd_model_change(&mut self) -> Result<(), String> {
        let source = self
            .now_what
            .prd_recovery
            .source
            .clone()
            .or_else(|| {
                self.now_what
                    .result
                    .as_ref()?
                    .repeat
                    .clone()
                    .filter(|source| source.mode == FollowupMode::Prd)
            })
            .or_else(|| {
                let result = self
                    .now_what
                    .result
                    .as_ref()
                    .filter(|result| result.kind == ContestKind::BassAckwardsPrd)?;
                self.followup_preview(result, Action::Prd)
                    .ok()
                    .map(|(source, _)| source)
            });
        if let Some(mut source) = source {
            source.prd_free_roster = false;
            self.remember_prd_source(&source);
            self.now_what.prd_recovery.rebind_participants = true;
            if matches!(&self.now_what.pending_request, Some(Request::FollowupStart { source, .. } | Request::FollowupApprove {source,..} | Request::FollowupQuote { source, .. }) if source.mode == FollowupMode::Prd)
            {
                self.now_what.pending_request = None;
            }
            self.persist_plan_chains()?;
        }
        Ok(())
    }

    pub fn prepare_prd_judge_change(&mut self) -> Result<(), String> {
        let free_policy = self
            .now_what
            .prd_recovery
            .source
            .as_ref()
            .or_else(|| {
                self.now_what
                    .result
                    .as_ref()
                    .and_then(|result| result.repeat.as_ref())
            })
            .map(|source| source.prd_free_roster)
            .or_else(|| {
                self.now_what
                    .result
                    .as_ref()
                    .and_then(|result| self.followup_preview(result, Action::Prd).ok())
                    .map(|(source, _)| source.prd_free_roster)
            })
            .unwrap_or(false);
        self.prepare_prd_model_change()?;
        if let Some(source) = &mut self.now_what.prd_recovery.source {
            source.prd_free_roster = free_policy;
        }
        // Replacing the judge cannot change the paid subset that already wrote trees.
        self.now_what.prd_recovery.rebind_participants = false;
        if matches!(&self.pending, Some(Request::FollowupStart { source, .. } | Request::FollowupApprove {source,..} | Request::FollowupQuote { source, .. }) if source.mode == FollowupMode::Prd)
        {
            self.pending = None;
        }
        self.now_what.quote_pending = false;
        self.now_what.confirmation = None;
        let mut failed = BTreeSet::new();
        if let Some(judge) = self
            .session
            .snapshot
            .models
            .iter()
            .find(|model| model.nick == Actor::Judge)
        {
            failed.insert(judge.resolved_slug.to_string());
        }
        if let Some(result) = &self.now_what.result {
            for error in self.session.contest_work_errors(result.id).chain(
                self.session
                    .error_payload
                    .iter()
                    .filter(|error| error.contest_id == Some(result.id)),
            ) {
                if let Some(recovery) = &error.recovery {
                    if let Some(model) = recovery.details["prdFailedJudgeModel"].as_str() {
                        failed.insert(model.to_owned());
                    }
                    if let Some(models) = recovery.details["failedJudgeModels"].as_array() {
                        failed.extend(
                            models
                                .iter()
                                .filter_map(|model| model.as_str().map(str::to_owned)),
                        );
                    }
                }
            }
        }
        self.prd_judge_repair = Some(failed.into_iter().collect());
        self.persist_plan_chains()?;
        Ok(())
    }

    pub fn observe_prd_refusal(&mut self) {
        let Some(error) = self.session.error_payload.as_ref() else {
            return;
        };
        if error.work_id.is_some() {
            return;
        }
        if !error
            .recovery
            .as_ref()
            .is_some_and(|recovery| recovery.details["prdProgression"].is_object())
            && self.now_what.blocked_action != Some(Action::Prd)
            && self.now_what.confirmation != Some(Action::Prd)
            && !matches!(&self.now_what.pending_request, Some(Request::FollowupStart { source, .. } | Request::FollowupApprove {source,..} | Request::FollowupQuote { source, .. }) if source.mode == FollowupMode::Prd)
        {
            return;
        }
        let source = error
            .recovery
            .as_ref()
            .and_then(|recovery| recovery.details.get("savedFollowupSource"))
            .cloned()
            .and_then(|source| serde_json::from_value::<SavedFollowup>(source).ok())
            .or_else(|| self.now_what.prd_recovery.source.clone())
            .or_else(|| {
                self.now_what
                    .pending_request
                    .as_ref()
                    .and_then(|request| match request {
                        Request::FollowupStart { source, .. }
                        | Request::FollowupApprove { source, .. }
                        | Request::FollowupQuote { source, .. }
                            if source.mode == FollowupMode::Prd =>
                        {
                            Some(source.clone())
                        }
                        _ => None,
                    })
            });
        let Some(source) = source.filter(|source| source.mode == FollowupMode::Prd) else {
            return;
        };
        let material = resolve_saved_followup(&source, |id| {
            self.session
                .snapshot
                .events
                .iter()
                .find(|event| event.base.id == id)
                .map(|event| event.content.clone())
        })
        .ok()
        .map(|mut content| {
            crate::followup_sources::project_native_prd_goal(
                &source,
                &self.session.snapshot.events,
                &mut content,
            );
            content
        });
        let failure = error.recovery.as_ref().and_then(|recovery| recovery.details["prdStateKey"].as_str()).filter(|key| !key.is_empty()).map_or_else(
            || serde_json::json!({"code":error.code,"text":error.text,"quotedFailure":error.recovery.as_ref().map(|recovery| &recovery.details["quotedFailure"])}),
            |key| serde_json::json!({"prdStateKey":key}),
        );
        let fingerprint = prd_fingerprint(&serde_json::json!({
            "source":source,
            "material":material.map(|content| serde_json::json!({"question":content.question,"plan":content.plan,"findings":content.findings,"entries":content.final_entries})),
            "failure":failure,
        }));
        let Ok(fingerprint) = fingerprint else {
            return;
        };
        let state = &mut self.now_what.prd_recovery;
        state.source = Some(source);
        if state.current.as_ref() == Some(&fingerprint) && !state.recovering {
            return;
        }
        state.current = Some(fingerprint.clone());
        state.recovering = false;
        let refusal = state.refusals.entry(fingerprint).or_default();
        refusal.visits = refusal.visits.saturating_add(1);
        if refusal.visits > 1
            && let Some(recovery) = self
                .session
                .error_payload
                .as_mut()
                .and_then(|error| error.recovery.as_mut())
        {
            let selected = ["staged", "free_proven_roster", "edit"]
                .iter()
                .find_map(|stage| {
                    recovery
                        .options
                        .iter()
                        .enumerate()
                        .find(|(index, option)| {
                            recovery.details["prdProgression"][index.to_string()] == *stage
                                && recovery.details["disabled"]
                                    .get(index.to_string())
                                    .is_none()
                                && !refusal.chosen.contains(&prd_choice_signature(option))
                        })
                        .map(|(index, _)| index)
                })
                .or_else(|| {
                    recovery
                        .options
                        .iter()
                        .position(|option| option.action == RecoveryAction::Edit)
                });
            if let Some(selected) = selected {
                for (index, option) in recovery.options.iter_mut().enumerate() {
                    option.selected = index == selected;
                }
                recovery.details["prdLoopGuard"] =
                    serde_json::json!({"recurrences":refusal.visits,"selected":selected});
                self.recovery_menu_view = None;
            }
        }
        if self.now_what.prd_recovery.refusals.len() > 64 {
            let current = self.now_what.prd_recovery.current.as_ref();
            let oldest = self
                .now_what
                .prd_recovery
                .refusals
                .keys()
                .find(|key| Some(*key) != current)
                .cloned();
            if let Some(oldest) = oldest {
                self.now_what.prd_recovery.refusals.remove(&oldest);
            }
        }
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
        }
    }

    pub fn record_prd_recovery_choice(&mut self, option: &RecoveryOption) {
        if option.action == RecoveryAction::Cancel
            || !self
                .session
                .error_payload
                .as_ref()
                .and_then(|error| error.recovery.as_ref())
                .is_some_and(|recovery| recovery.details["prdProgression"].is_object())
                && self.now_what.blocked_action != Some(Action::Prd)
                && self.now_what.confirmation != Some(Action::Prd)
        {
            return;
        }
        let state = &mut self.now_what.prd_recovery;
        if let Some(current) = &state.current
            && let Some(refusal) = state.refusals.get_mut(current)
        {
            refusal.chosen.insert(prd_choice_signature(option));
            state.recovering = true;
        }
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
        }
    }

    pub fn edit_prd_recovery(&mut self) -> bool {
        let Some(source) = &self.now_what.prd_recovery.source else {
            return false;
        };
        let Ok(mut content) = resolve_saved_followup(source, |id| {
            self.session
                .snapshot
                .events
                .iter()
                .find(|event| event.base.id == id)
                .map(|event| event.content.clone())
        }) else {
            return false;
        };
        crate::followup_sources::project_native_prd_goal(
            source,
            &self.session.snapshot.events,
            &mut content,
        );
        let native = (source.mode == FollowupMode::Prd
            && source.plan.is_none()
            && source.findings.is_empty()
            && source.final_entries.is_empty())
        .then(|| {
            crate::followup_sources::native_prd_settings(
                &self.session.snapshot.events,
                source.question,
            )
        })
        .flatten();
        let updates = native
            .and_then(|settings| settings.get("variableUpdates"))
            .cloned()
            .map(serde_json::from_value::<Vec<VariableUpdate>>)
            .transpose();
        let updates = match updates {
            Ok(updates)
                if updates.as_ref().is_none_or(|updates| {
                    updates.iter().all(|update| {
                        squad_protocol::envelopes::variable_value(&update.name, update.value)
                    })
                }) =>
            {
                updates.unwrap_or_default()
            }
            _ => {
                self.notice = Some("The original PRD settings are damaged. Choose another recovery option or go back.".into());
                return false;
            }
        };
        let flags = updates
            .iter()
            .map(|update| format!("${}={} ", update.name.as_str(), update.value))
            .collect::<String>();
        let prefix = format!("@all {flags}$bass_ackwards_prd ");
        let material = native
            .and_then(|settings| settings.get("endResult"))
            .and_then(|goal| goal.as_str())
            .filter(|_| !source.summary)
            .map(str::to_owned)
            .unwrap_or_else(|| content.material(FollowupMode::Prd, source.summary));
        let suffix = native
            .and_then(|settings| settings.get("today"))
            .and_then(|today| today.as_str())
            .filter(|today| !today.trim().is_empty())
            .map(|today| format!("\n--\n{}", crate::now_what::literal(today)))
            .unwrap_or_default();
        let draft = format!("{prefix}{}{suffix}", crate::now_what::literal(&material));
        let shortened = crate::widgets::input::validate_input(&draft).is_err();
        let draft = if shortened {
            format!(
                "{prefix}{}{suffix}",
                crate::now_what::literal(
                    &content.context_summary(FollowupMode::Prd, constants::MAX_MESSAGE_BYTES / 2)
                )
            )
        } else {
            draft
        };
        if crate::widgets::input::validate_input(&draft).is_err() {
            return false;
        }
        self.input.save_for_replacement();
        self.input.restore_submission(&draft);
        self.now_what.menu = None;
        self.now_what.confirmation = None;
        self.now_what.blocked_action = None;
        self.guided.screen = None;
        self.guided.admission_origin = None;
        self.submitted_draft = None;
        self.focus_input = true;
        self.notice = Some(format!(
            "{}Enter: review the edited PRD goal · Esc: choices · Ctrl+C: exit. Full source plan and findings remain saved.",
            if shortened {
                "Editing a bounded outline (partial coverage). "
            } else {
                "PRD goal and plan are ready to edit. "
            }
        ));
        self.refresh_preview();
        true
    }

    pub fn apply_followup_overrides(&self, action: Action, source: &mut SavedFollowup) {
        if let Some(o) = &self.now_what.overrides
            && o.action == action
        {
            source.participants.retain(|n| !o.excluded.contains(n));
            source.summary |= o.summary;
        }
        if source.mode != FollowupMode::Ask
            && source
                .leader
                .as_ref()
                .is_none_or(|n| !source.participants.contains(n))
        {
            source.leader = source.participants.first().cloned();
        }
    }
    pub fn show_followup_recovery(&mut self, action: Action, reason: String) {
        self.now_what.blocked_action = Some(action);
        self.now_what.confirmation = None;
        let options = vec![
            choice('m', "Choose different models".into(), Action::Models),
            choice('q', "Back to this result".into(), Action::Back),
        ];
        let exit = options.len() - 1;
        let mut menu = Menu::new(
            vec!["This step cannot start as configured".into(), reason],
            options,
            exit,
        );
        // No local heuristic may advertise an unchecked executor configuration.
        // Context/budget alternatives come from the authoritative admission quote.
        menu.selected = 0;
        menu.groups = vec![(0, "Ways forward".into())];
        menu.folded_primary = Some(menu.selected);
        menu.hint = "↓ Enter · q/Esc back · Ctrl+C quit · F1 help · $/@ prompt".into();
        self.session.dismiss_error();
        self.now_what.menu = Some(menu);
        self.dirty = true;
    }
}
fn prd_fingerprint(value: &impl serde::Serialize) -> serde_json::Result<String> {
    use sha2::{Digest, Sha256};
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(value)?)))
}

fn prd_choice_signature(option: &RecoveryOption) -> String {
    prd_fingerprint(&serde_json::json!({"action":option.action,"draft":option.draft,"entryTokens":option.entry_tokens})).unwrap_or_else(|_| option.key.clone())
}
fn choice(key: char, label: String, action: Action) -> OptionRow<Action> {
    OptionRow {
        key,
        label,
        compact_label: None,
        description: String::new(),
        price: None,
        action,
    }
}

#[cfg(test)]
mod prd_loop_tests {
    use super::*;
    fn app() -> App {
        App::new(crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap())
    }
    fn source() -> SavedFollowup {
        serde_json::from_value(serde_json::json!({
            "mode":"prd","question":EventId::new(),"plan":null,"finalEntries":[],"findings":[],
            "participants":["a","b","c"],"leader":"a","summary":false
        }))
        .unwrap()
    }
    fn refusal(source: &SavedFollowup) -> ErrorPayload {
        let mut staged = source.clone();
        staged.prd_staged = true;
        let mut free = staged.clone();
        free.prd_free_roster = true;
        serde_json::from_value(serde_json::json!({
            "code":"CONTEXT_TOO_LARGE","text":"Fixture PRD quote still does not fit","retryable":false,
            "recovery":{"options":[
                {"key":"s","label":"Use staged PRD","selected":false,"action":"submit","draft":serde_json::to_string(&staged).unwrap()},
                {"key":"f","label":"Switch from paid to proven free models ($0.00)","selected":false,"action":"submit","draft":serde_json::to_string(&free).unwrap()},
                {"key":"m","label":"Choose models","selected":true,"action":"models"},
                {"key":"e","label":"Edit the PRD goal and plan","selected":false,"action":"edit"},
                {"key":"q","label":"Back","selected":false,"action":"cancel"}
            ],"details":{"preStart":true,"prdProgression":{"0":"staged","1":"free_proven_roster","3":"edit"}}}
        })).unwrap()
    }
    fn committed(id: EventId, content: EnvelopePayload) -> CommittedEnvelope {
        let now = std::time::SystemTime::now().into();
        CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: now,
            },
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: now,
                commit_index: 0,
                commit_size: 1,
            },
            content,
        }
    }
    #[test]
    fn final_prd_recovery_edit_opens_the_actual_saved_goal_and_plan() {
        let mut app = app();
        let mut source = source();
        source.plan = Some(EventId::new());
        let contest = ContestId::new();
        app.session.snapshot.events.push(committed(
            source.question,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new("Original editable goal").unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: "Original editable goal".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
        ));
        app.session.snapshot.events.push(committed(
            source.plan.unwrap(),
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: contest,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"body":"Actual canonical plan ready for editing"}),
            }),
        ));
        app.remember_prd_source(&source);
        let mut error = refusal(&source);
        for (index, option) in error
            .recovery
            .as_mut()
            .unwrap()
            .options
            .iter_mut()
            .enumerate()
        {
            option.selected = index == 3;
        }
        app.session.error_payload = Some(error);
        assert!(crate::recovery::key(
            &mut app,
            &crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Enter,
                crossterm::event::KeyModifiers::NONE
            )
        ));
        assert!(app.input.text().contains("Original editable goal"));
        assert!(
            app.input
                .text()
                .contains("Actual canonical plan ready for editing")
        );
        assert!(app.input.text().contains("$bass_ackwards_prd"));
        assert!(app.pending.is_none());
    }
    #[test]
    fn legacy_prd_recovery_edit_opens_native_goal_instead_of_placeholder() {
        const GOAL: &str = "Actual saved PRD goal for an offline marketplace";
        let mut app = app();
        let source = source();
        let contest = ContestId::new();
        app.session.snapshot.context.roster = source.participants.clone();
        app.session.snapshot.events.push(committed(
            source.question,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new("@all $bass_ackwards_prd placeholder").unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: "control placeholder".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: Some(contest),
            }),
        ));
        app.session.snapshot.events.push(committed(
            EventId::new(),
            EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                contest_id: contest,
                kind: ContestKind::BassAckwardsPrd,
                script_version: Text::new("fixture").unwrap(),
                participants: source.participants.clone(),
                source_event_ids: vec![],
                settings: serde_json::json!({"endResult":GOAL}),
            }),
        ));
        app.remember_prd_source(&source);
        app.session.error_payload = Some(refusal(&source));
        assert!(crate::recovery::key(
            &mut app,
            &crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('e'),
                crossterm::event::KeyModifiers::NONE
            )
        ));
        assert!(app.input.text().contains(GOAL));
        assert!(!app.input.text().contains("control placeholder"));
        assert_eq!(
            app.now_what.prd_recovery.source.as_ref().unwrap().question,
            source.question
        );
        assert!(app.pending.is_none());
    }
    #[test]
    fn identical_prd_refusal_advances_after_models_reopen_and_persistence() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = app();
        app.configure_plan_chains(directory.path());
        let source = source();
        let error = refusal(&source);
        app.remember_prd_source(&source);
        app.session.error_payload = Some(error.clone());
        app.observe_prd_refusal();
        app.record_prd_recovery_choice(&error.recovery.as_ref().unwrap().options[2]);
        let mut resumed = self::app();
        resumed.configure_plan_chains(directory.path());
        for expected in [0, 1, 3] {
            resumed.session.error_payload = Some(error.clone());
            resumed.observe_prd_refusal();
            let selected = resumed
                .session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .options
                .iter()
                .position(|option| option.selected)
                .unwrap();
            assert_eq!(
                selected, expected,
                "an identical model-recovery loop must offer a different checked progression"
            );
            let choice = resumed
                .session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .options[selected]
                .clone();
            resumed.record_prd_recovery_choice(&choice);
        }
    }
    #[test]
    fn repeated_prd_refusal_skips_a_disabled_staged_quote() {
        let mut app = app();
        let source = source();
        let mut error = refusal(&source);
        error.recovery.as_mut().unwrap().details["disabled"] =
            serde_json::json!({"0":"The staged quote still exceeds this context"});
        app.remember_prd_source(&source);
        app.session.error_payload = Some(error.clone());
        app.observe_prd_refusal();
        app.record_prd_recovery_choice(&error.recovery.as_ref().unwrap().options[2]);
        app.session.error_payload = Some(error);
        app.observe_prd_refusal();
        assert!(
            app.session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .options[1]
                .selected
        );
    }
    #[test]
    fn paid_scan_cost_drift_does_not_reset_the_same_authoritative_prd_recipe() {
        let mut app = app();
        let source = source();
        let mut error = refusal(&source);
        error.recovery.as_mut().unwrap().details["prdStateKey"] =
            serde_json::json!("fixture-quoted-recipe");
        app.remember_prd_source(&source);
        app.session.error_payload = Some(error.clone());
        app.observe_prd_refusal();
        app.record_prd_recovery_choice(&error.recovery.as_ref().unwrap().options[2]);
        error.text =
            Text::new("Same quoted PRD recipe; paid model scan left $4.10 instead of $4.12")
                .unwrap();
        error.recovery.as_mut().unwrap().details["remainingUsd"] = serde_json::json!(4.10);
        app.session.error_payload = Some(error.clone());
        app.observe_prd_refusal();
        assert!(
            app.session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .options[0]
                .selected
        );
        assert_eq!(app.now_what.prd_recovery.refusals.len(), 1);
        assert_eq!(
            app.now_what
                .prd_recovery
                .refusals
                .values()
                .next()
                .unwrap()
                .visits,
            2
        );
        error.recovery.as_mut().unwrap().details["prdStateKey"] =
            serde_json::json!("fixture-different-model-context");
        app.session.error_payload = Some(error);
        app.observe_prd_refusal();
        assert!(
            app.session
                .error_payload
                .as_ref()
                .unwrap()
                .recovery
                .as_ref()
                .unwrap()
                .options[2]
                .selected
        );
        assert_eq!(app.now_what.prd_recovery.refusals.len(), 2);
    }
    #[test]
    fn model_recovery_keeps_stages_but_clears_the_previous_free_overlay() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = app();
        app.configure_plan_chains(directory.path());
        let mut source = source();
        source.summary = true;
        source.prd_staged = true;
        source.prd_free_roster = true;
        app.remember_prd_source(&source);
        app.now_what.pending_request = Some(Request::FollowupStart {
            request_id: EventId::new(),
            source: source.clone(),
        });
        let mut error = refusal(&source);
        source.prd_free_roster = false;
        error.recovery.as_mut().unwrap().options[2].draft =
            Some(serde_json::to_string(&source).unwrap());
        app.session.error_payload = Some(error);
        assert!(crate::recovery::key(
            &mut app,
            &crossterm::event::KeyEvent::new(
                crossterm::event::KeyCode::Char('m'),
                crossterm::event::KeyModifiers::NONE
            )
        ));
        assert!(app.picker_requested && app.quit);
        assert!(app.now_what.pending_request.is_none());
        let mut resumed = self::app();
        resumed.configure_plan_chains(directory.path());
        let source = resumed.now_what.prd_recovery.source.as_ref().unwrap();
        assert!(source.summary && source.prd_staged);
        assert!(!source.prd_free_roster);
        assert!(resumed.now_what.prd_recovery.rebind_participants);
    }
    #[test]
    fn explicit_prd_free_scan_intent_crosses_the_room_handoff_once() {
        for force_free in [false, true] {
            let mut app = app();
            let mut error = refusal(&source());
            if force_free {
                error.recovery.as_mut().unwrap().details["prdFreeScan"] = true.into();
            }
            app.session.error_payload = Some(error);
            assert!(crate::recovery::key(
                &mut app,
                &crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Char('m'),
                    crossterm::event::KeyModifiers::NONE
                )
            ));
            assert!(app.picker_requested && app.quit);
            assert_eq!(app.prd_free_scan_requested, force_free);
            let draft = crate::room_adapter::RoomDraft::capture(&app);
            assert_eq!(draft.prd_free_scan, force_free);
            let mut reopened = self::app();
            draft.restore(&mut reopened);
            assert!(
                !reopened.prd_free_scan_requested,
                "a later generic model picker must not inherit the one-use free scan"
            );
        }
    }
    #[test]
    fn explicit_judge_repair_keeps_free_policy_until_save_then_honors_the_chosen_judge() {
        let directory = tempfile::tempdir().unwrap();
        let mut app = app();
        app.configure_plan_chains(directory.path());
        let mut original = source();
        original.prd_free_roster = true;
        original.summary = true;
        original.prd_staged = true;
        app.remember_prd_source(&original);
        app.prepare_prd_judge_change().unwrap();
        assert!(
            app.now_what
                .prd_recovery
                .source
                .as_ref()
                .unwrap()
                .prd_free_roster
        );
        assert!(!app.now_what.prd_recovery.rebind_participants);
        let cancelled = crate::room_adapter::RoomDraft::capture(&app);
        let mut resumed = self::app();
        resumed.configure_plan_chains(directory.path());
        cancelled.restore(&mut resumed);
        assert_eq!(
            resumed.now_what.prd_recovery.source.as_ref().unwrap(),
            &original,
            "opening or cancelling judge repair must leave execution policy and material intact"
        );
        let mut accepted = crate::room_adapter::RoomDraft::capture(&resumed);
        accepted.accepted_explicit_prd_judge = true;
        accepted.restore(&mut resumed);
        let selected = resumed.now_what.prd_recovery.source.as_ref().unwrap();
        assert!(
            !selected.prd_free_roster,
            "an accepted explicit judge must bypass the automatic free-judge overlay"
        );
        assert_eq!(selected.participants, original.participants);
        assert_eq!(selected.question, original.question);
        assert_eq!(selected.plan, original.plan);
        assert_eq!(selected.findings, original.findings);
        assert!(selected.summary && selected.prd_staged);
        let mut restarted = self::app();
        restarted.configure_plan_chains(directory.path());
        assert_eq!(
            restarted.now_what.prd_recovery.source.as_ref(),
            Some(selected)
        );
    }
}
