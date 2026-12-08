//! Project canonical event identities for the next saved-result action.
use crate::{
    app::App,
    now_what::{Action, ResultPlan},
};
use serde::{Deserialize, Serialize};
use squad_protocol::*;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChainReferences {
    pub question: EventId,
    pub plan: Option<EventId>,
    pub final_entries: Vec<EventId>,
    pub findings: Vec<EventId>,
}

fn belongs(e: &EnvelopePayload, id: ContestId) -> bool {
    match e {
        EnvelopePayload::UserMessage(m) => {
            m.contest_id == Some(id)
                || m.debate_id.is_some_and(|d| d.to_string() == id.to_string())
                || m.case_id.is_some_and(|c| c.to_string() == id.to_string())
        }
        EnvelopePayload::BassAckwardsPrdSetup(s) => s.contest_id == id,
        EnvelopePayload::CensusSetup(s) => s.contest_id == id,
        EnvelopePayload::TournamentSetup(s) => s.contest_id == id,
        EnvelopePayload::DebateSetup(s) => s.debate_id.to_string() == id.to_string(),
        payload => stored_script_setup(payload).is_some_and(|setup| setup.contest_id == id),
    }
}
impl App {
    pub fn refresh_chain_references(&mut self) {
        let Some(result) = &mut self.now_what.result else {
            return;
        };
        if result.chain.is_none() {
            result.chain = Some(crate::plan_chain::PlanChain {
                references: None,
                id: EventId::new(),
                question: result.question.clone(),
                files: vec![],
                plan: result.plan.clone().unwrap_or_default(),
                plan_label: "plan".into(),
                findings: vec![],
            });
        }
        let chain = result.chain.as_mut().expect("chain initialized");
        let events = &self.session.snapshot.events;
        if chain.references.is_none() {
            let question = events
                .iter()
                .rev()
                .find(|e| belongs(&e.content, result.id) && stored_question(&e.content).is_some())
                .or_else(|| {
                    events.iter().rev().find(|e| {
                        stored_question(&e.content).as_deref() == Some(chain.question.as_str())
                    })
                });
            if let Some(question) = question {
                chain.question = stored_question(&question.content).expect("selected question");
                chain.references = Some(ChainReferences {
                    question: question.base.id,
                    plan: None,
                    final_entries: vec![],
                    findings: vec![],
                });
            }
        }
        let Some(refs) = &mut chain.references else {
            return;
        };
        let root = events
            .iter()
            .find(|e| e.base.id == refs.question)
            .and_then(|e| match &e.content {
                EnvelopePayload::CensusSetup(s) => Some(s.contest_id),
                EnvelopePayload::TournamentSetup(s) => Some(s.contest_id),
                EnvelopePayload::UserMessage(m) => m.contest_id.or_else(|| {
                    m.debate_id
                        .map(|id| id.to_string().parse().expect("same UUID"))
                }),
                EnvelopePayload::DebateSetup(s) => {
                    Some(s.debate_id.to_string().parse().expect("same UUID"))
                }
                _ => None,
            });
        let competition = matches!(result.kind, ContestKind::Tournament | ContestKind::Debate);
        if (refs.final_entries.is_empty() || competition)
            && let Some(root) = if competition { Some(result.id) } else { root }
        {
            let mut latest: BTreeMap<_, _> = self
                .session
                .snapshot
                .archived_tournament_entries
                .get(&root)
                .into_iter()
                .flatten()
                .map(|(member, (_, id))| (member.clone(), *id))
                .collect();
            for e in events {
                if let EnvelopePayload::TournamentEntry(entry) = &e.content
                    && entry.contest_id == root
                    && matches!(entry.outcome, DebateTurnOutcome::Completed { .. })
                {
                    latest.insert(entry.entrant.clone(), e.base.id);
                }
                if let EnvelopePayload::DebateTurn(turn) = &e.content
                    && turn.debate_id.to_string() == root.to_string()
                    && matches!(turn.outcome, DebateTurnOutcome::Completed { .. })
                {
                    latest.insert(turn.speaker.clone(), e.base.id);
                }
            }
            if !latest.is_empty() {
                refs.final_entries = latest.into_values().collect();
            }
        }
        let patch_reply = matches!(result.action, Some(Action::Patch | Action::Ask));
        let selected = if patch_reply {
            events.iter().rev().find(|e|matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.completed.generation.message_id.to_string()==result.id.to_string() || m.in_reply_to_message_id.to_string()==result.id.to_string()))
        } else if result.kind == ContestKind::Tournament {
            result.champion.as_ref().and_then(|champion|events.iter().rev().find(|e|matches!(&e.content,EnvelopePayload::TournamentEntry(t) if t.contest_id==result.id && t.entrant.as_str()==champion && matches!(t.outcome,DebateTurnOutcome::Completed{..}))))
        } else if result.kind == ContestKind::Debate {
            result.champion.as_ref().and_then(|champion|events.iter().rev().find(|e|matches!(&e.content,EnvelopePayload::DebateTurn(t) if t.debate_id.to_string()==result.id.to_string() && t.speaker.as_str()==champion && matches!(t.outcome,DebateTurnOutcome::Completed{..}))))
        } else {
            events.iter().rev().find(|e| match &e.content {
                EnvelopePayload::ContestArtifact(a) => {
                    a.contest_id == result.id && stored_plan(&e.content).is_some()
                }
                EnvelopePayload::ContestReport(r) => {
                    r.contest_id == result.id && stored_plan(&e.content).is_some()
                }
                EnvelopePayload::NegativeNancyState(s) => {
                    s.contest_id == result.id && s.finished.is_some()
                }
                EnvelopePayload::GrillPlan(p) => p.contest_id == result.id,
                EnvelopePayload::CensusReport(r) => r.contest_id == result.id,
                EnvelopePayload::CrosscheckReport(r) => r.contest_id == result.id,
                EnvelopePayload::SurveyReport(r) => r.contest_id == result.id,
                EnvelopePayload::ProbeReport(r) => r.contest_id == result.id,
                _ => false,
            })
        };
        if refs.plan.is_none() && result.kind == ContestKind::BlowItUp
            && let Some(e) = events.iter().find(|e| {
                matches!(&e.content, EnvelopePayload::BlowItUpSetup(setup) if setup.contest_id == result.id)
            }) {
            refs.plan = Some(e.base.id);
            if let Some(plan) = stored_plan(&e.content) {
                chain.plan = plan;
                result.plan = Some(chain.plan.clone());
            }
        }
        if let Some(e) = selected {
            if !matches!(result.action, Some(Action::Ask | Action::BlowUp))
                && result.kind != ContestKind::BlowItUp
                || result.action == Some(Action::Patch)
            {
                refs.plan = Some(e.base.id);
                if let Some(plan) = stored_plan(&e.content) {
                    chain.plan = plan;
                    result.plan = Some(chain.plan.clone());
                }
            }
            if stored_findings(&e.content).is_some() && !refs.findings.contains(&e.base.id) {
                refs.findings.push(e.base.id);
            }
        }
        for e in events {
            let contest = match &e.content {
                EnvelopePayload::ContestArtifact(a) => Some(a.contest_id),
                EnvelopePayload::ContestReport(r) => Some(r.contest_id),
                _ => None,
            };
            if contest == Some(result.id)
                && stored_findings(&e.content).is_some()
                && !refs.findings.contains(&e.base.id)
            {
                refs.findings.push(e.base.id);
            }
        }
        result.question = chain.question.clone();
    }
    /// Match durable failed work to the canonical retained material and historical
    /// physical model. A reused nick with a new model remains eligible.
    fn patch_failure_history(&self, source: &SavedFollowup) -> std::collections::BTreeSet<String> {
        let events = &self.session.snapshot.events;
        let mut states = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let mut models = BTreeMap::<WorkId, std::collections::BTreeSet<&str>>::new();
        for event in events {
            match &event.content {
                EnvelopePayload::WorkState(work) => {
                    states.insert(work.work_id, work);
                }
                EnvelopePayload::UserMessage(message) => {
                    if let Some(previous) = saved_followup_source(message.input.text.as_str()) {
                        sources.insert(event.base.id, previous);
                    }
                }
                EnvelopePayload::UsageRecord(usage) => {
                    models
                        .entry(usage.work_id)
                        .or_default()
                        .insert(usage.model.as_str());
                }
                _ => {}
            }
        }
        let mut failed = std::collections::BTreeSet::new();
        for work in states
            .values()
            .filter(|work| work.status == WorkStatus::Failed)
        {
            if !sources
                .get(&work.trigger_event_id)
                .is_some_and(|previous| source.same_patch_material(previous))
            {
                continue;
            }
            if let Some(recovery) = work
                .error
                .as_ref()
                .and_then(|error| error.recovery.as_ref())
                && let Some(model) = recovery
                    .details
                    .get("patchFailedModel")
                    .and_then(|value| value.as_str())
            {
                failed.insert(model);
            }
            failed.extend(models.get(&work.work_id).into_iter().flatten().copied());
        }
        failed.into_iter().map(str::to_owned).collect()
    }
    pub(crate) fn patch_automatic_stop_reason(&self, source: &SavedFollowup) -> Option<String> {
        let events = &self.session.snapshot.events;
        let sources: BTreeMap<_, _> = events
            .iter()
            .filter_map(|event| {
                let EnvelopePayload::UserMessage(message) = &event.content else {
                    return None;
                };
                saved_followup_source(message.input.text.as_str())
                    .map(|source| (event.base.id, source))
            })
            .collect();
        events
            .iter()
            .rev()
            .find_map(|event| {
                let EnvelopePayload::WorkState(work) = &event.content else {
                    return None;
                };
                (work.status == WorkStatus::Failed
                    && sources
                        .get(&work.trigger_event_id)
                        .is_some_and(|previous| source.same_patch_material(previous)))
                .then_some(work)
            })
            .and_then(|work| {
                let details = &work.error.as_ref()?.recovery.as_ref()?.details;
                if let Some(stopped) = details
                    .get("patchAutomaticStopModels")
                    .and_then(|value| value.as_array())
                {
                    let failed = self.patch_failure_history(source);
                    let stopped = stopped
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .collect::<std::collections::BTreeSet<_>>();
                    let current = self
                        .session
                        .snapshot
                        .models
                        .iter()
                        .filter(|model| matches!(model.nick, Actor::Member(_)))
                        .map(|model| model.resolved_slug.as_str())
                        .collect::<std::collections::BTreeSet<_>>();
                    // Checkbox repair may keep only already-seated untried models.
                    // A changed physical roster retires the old recommendation;
                    // failed bindings remain excluded by their material history.
                    if current != stopped && current.iter().any(|model| !failed.contains(*model)) {
                        return None;
                    }
                }
                details
                    .get("patchAutomaticStop")?
                    .as_str()
                    .map(str::to_owned)
            })
    }
    /// Failed physical attackers for the current material only; probe health stays unchanged.
    pub(crate) fn failed_attack_bindings(
        &self,
        contest: ContestId,
    ) -> std::collections::BTreeSet<String> {
        let mut states = BTreeMap::new();
        let mut models = BTreeMap::<WorkId, std::collections::BTreeSet<String>>::new();
        let mut attack_work = std::collections::BTreeSet::new();
        for event in &self.session.snapshot.events {
            match &event.content {
                EnvelopePayload::WorkState(work) if work.contest_id == Some(contest) => {
                    states.insert(work.work_id, work);
                }
                EnvelopePayload::UsageRecord(usage) => {
                    models
                        .entry(usage.work_id)
                        .or_default()
                        .insert(usage.model.to_string());
                }
                EnvelopePayload::ContestStep(step)
                    if step.contest_id == contest
                        && step.ordinal == 1
                        && step.script_version.as_str() == "blow_it_up-v1" =>
                {
                    attack_work.extend(
                        step.assignments
                            .iter()
                            .filter_map(|assignment| assignment.work_id),
                    );
                }
                _ => {}
            }
        }
        let mut failed = std::collections::BTreeSet::new();
        for work in states.values().filter(|work| {
            work.status == WorkStatus::Failed && matches!(work.target, Target::Member(_))
        }) {
            let details = work
                .error
                .as_ref()
                .and_then(|error| error.recovery.as_ref())
                .map(|recovery| &recovery.details);
            let stage = details
                .and_then(|details| details.get("failedStage"))
                .and_then(|stage| stage.as_str());
            if stage != Some("blow_it_up.attack")
                && !(stage.is_none() && attack_work.contains(&work.work_id))
            {
                continue;
            }
            if let Some(model) = details
                .and_then(|details| details.get("failedModel"))
                .and_then(|model| model.as_str())
            {
                failed.insert(model.to_owned());
            } else {
                failed.extend(models.get(&work.work_id).into_iter().flatten().cloned());
            }
        }
        failed
    }
    pub(crate) fn failed_patch_bindings(
        &self,
        source: &SavedFollowup,
    ) -> std::collections::BTreeSet<String> {
        self.patch_failure_history(source)
    }
    pub fn rebind_patch_retry(&self, source: &mut SavedFollowup) -> Result<(), String> {
        let failed = self.patch_failure_history(source);
        if failed.is_empty() {
            return Ok(());
        }
        let available = |nick: &&MemberNick| {
            self.session.snapshot.models.iter().any(|model| {
                model.nick == Actor::Member((*nick).clone())
                    && !failed.contains(model.resolved_slug.as_str())
            })
        };
        if source.leader.as_ref().filter(available).is_none() {
            let next = self.session.snapshot.context.roster.iter().find(available)
                .ok_or("Every current Patch author has failed for this saved material. Choose different models, keep the saved result, or leave.")?;
            source.leader = Some(next.clone());
            source.participants = vec![next.clone()];
        }
        Ok(())
    }
    pub(crate) fn checked_followup_source(
        &self,
        result: &ResultPlan,
        action: Action,
    ) -> Result<SavedFollowup, String> {
        if let Some(source) = self.archived_forge_source(result, action) {
            return Ok(source);
        }
        self.followup_preview(result, action)
            .map(|(source, _)| source)
    }

    pub(crate) fn archived_forge_source(
        &self,
        result: &ResultPlan,
        action: Action,
    ) -> Option<SavedFollowup> {
        if action != Action::Forge || result.kind != ContestKind::Tournament {
            return None;
        }
        let snapshot = &self.session.snapshot;
        let archived = snapshot.archived_tournament_entries.get(&result.id)?;
        let mut source = source(result, action, &snapshot.context).ok()?;
        self.apply_followup_overrides(action, &mut source);
        // Core validates, loads and prices the original material from these identities.
        archived
            .values()
            .any(|(_, id)| source.plan == Some(*id) || source.final_entries.contains(id))
            .then_some(source)
    }

    pub fn followup_preview(
        &self,
        result: &ResultPlan,
        action: Action,
    ) -> Result<(SavedFollowup, FollowupContent), String> {
        let mut source =
            source(result, action, &self.session.snapshot.context).or_else(|error| {
                if !prd_action(result, action) {
                    return Err(error);
                }
                prd_setup_source(&self.session.snapshot.events, result.id, false)
                    .or_else(|| {
                        (result.kind == ContestKind::BassAckwardsPrd)
                            .then(|| self.now_what.prd_recovery.source.clone())
                            .flatten()
                    })
                    .or_else(|| prd_setup_source(&self.session.snapshot.events, result.id, true))
                    .ok_or(error)
            })?;
        if source.mode == FollowupMode::Prd
            && let Some(retained) = &self.now_what.prd_recovery.source
            && (source.question == retained.question
                && source.plan == retained.plan
                && source.findings == retained.findings
                || self.now_what.prd_recovery.rebind_participants
                    && result.kind == ContestKind::BassAckwardsPrd)
        {
            source = retained.clone();
        }
        if source.mode == FollowupMode::Prd
            && (self.now_what.prd_recovery.rebind_participants
                || source
                    .participants
                    .iter()
                    .any(|nick| !self.session.snapshot.context.roster.contains(nick)))
        {
            source.participants = self.session.snapshot.context.roster.clone();
            source.leader = source.participants.first().cloned();
            source.prd_free_roster = false;
        }
        if source.mode == FollowupMode::Patch {
            self.rebind_patch_retry(&mut source)?;
        }
        self.apply_followup_overrides(action, &mut source);
        let mut content = resolve_saved_followup(&source, |id| {
            self.session
                .snapshot
                .events
                .iter()
                .find(|e| e.base.id == id)
                .map(|e| e.content.clone())
        })?;
        project_native_prd_goal(&source, &self.session.snapshot.events, &mut content);
        Ok((source, content))
    }
}
/// Match the engine's bare-native goal while retaining canonical source IDs.
pub(crate) fn project_native_prd_goal(
    source: &SavedFollowup,
    events: &[CommittedEnvelope],
    content: &mut FollowupContent,
) {
    if source.mode == FollowupMode::Prd
        && source.plan.is_none()
        && source.findings.is_empty()
        && source.final_entries.is_empty()
        && let Some(goal) = native_prd_goal(events, source.question)
    {
        content.question = goal.to_owned();
    }
}
fn native_prd_goal(events: &[CommittedEnvelope], question: EventId) -> Option<&str> {
    native_prd_settings(events, question)?
        .get("endResult")?
        .as_str()
}
pub(crate) fn native_prd_settings(
    events: &[CommittedEnvelope],
    question: EventId,
) -> Option<&serde_json::Value> {
    let event = events.iter().find(|event| event.base.id == question)?;
    let setup = match &event.content {
        EnvelopePayload::BassAckwardsPrdSetup(setup) => setup,
        EnvelopePayload::UserMessage(message)
            if !message
                .input
                .text
                .as_str()
                .starts_with(SAVED_FOLLOWUP_PREFIX) =>
        {
            let contest = message.contest_id?;
            events
                .iter()
                .filter_map(|event| match &event.content {
                    EnvelopePayload::BassAckwardsPrdSetup(setup) if setup.contest_id == contest => {
                        Some((event.commit.seq, setup))
                    }
                    _ => None,
                })
                .min_by_key(|(seq, _)| *seq)?
                .1
        }
        _ => return None,
    };
    Some(&setup.settings)
}
pub(crate) fn rematch_roster_changed(result: &ResultPlan, context: &parser::ParseContext) -> bool {
    if let Some(repeat) = &result.repeat {
        repeat
            .participants
            .iter()
            .any(|nick| !context.roster.contains(nick))
    } else {
        result
            .members
            .iter()
            .any(|old| !context.roster.iter().any(|nick| nick.as_str() == old))
    }
}
pub(crate) fn prd_setup_source(
    events: &[CommittedEnvelope],
    id: ContestId,
    legacy: bool,
) -> Option<SavedFollowup> {
    events.iter().rev().find_map(|event| {
        let EnvelopePayload::BassAckwardsPrdSetup(setup) = &event.content else {
            return None;
        };
        if setup.contest_id != id {
            return None;
        }
        let saved = setup.settings.get("savedFollowup").and_then(|value| {
            value
                .as_str()
                .and_then(|raw| serde_json::from_str::<SavedFollowup>(raw).ok())
                .or_else(|| serde_json::from_value::<SavedFollowup>(value.clone()).ok())
        });
        if let Some(mut source) = saved {
            source.mode = FollowupMode::Prd;
            return Some(source);
        }
        legacy.then(|| SavedFollowup {
            mode: FollowupMode::Prd,
            question: event.base.id,
            plan: None,
            final_entries: vec![],
            findings: vec![],
            participants: setup.participants.clone(),
            leader: setup.participants.first().cloned(),
            summary: false,
            prd_staged: false,
            prd_free_roster: false,
        })
    })
}

pub(crate) fn prd_action(result: &ResultPlan, action: Action) -> bool {
    action == Action::Prd
        || action == Action::Rematch
            && (result.kind == ContestKind::BassAckwardsPrd
                || result
                    .repeat
                    .as_ref()
                    .is_some_and(|source| source.mode == FollowupMode::Prd))
}
pub fn source(
    result: &ResultPlan,
    action: Action,
    context: &parser::ParseContext,
) -> Result<SavedFollowup, String> {
    let failed = !matches!(
        result.status,
        crate::session::LifecycleStatus::Complete
            | crate::session::LifecycleStatus::CompleteWithOpenItems
            | crate::session::LifecycleStatus::Unjudged
    );
    if failed && action == Action::Rematch && result.kind == ContestKind::BlowItUp {
        // A failed attack's retry must change its material. Canonical saved
        // admission applies the summary; RepeatOriginal would silently ignore it.
        let mut retry = source(result, Action::BlowUp, context)?;
        if let Some(previous) = &result.repeat {
            retry.participants = previous
                .participants
                .iter()
                .filter(|nick| context.roster.contains(nick))
                .cloned()
                .collect();
            if retry.participants.len() < 3 {
                retry.participants = context.roster.clone();
            }
        }
        retry.leader = retry
            .leader
            .filter(|leader| retry.participants.contains(leader))
            .or_else(|| retry.participants.first().cloned());
        retry.summary = true;
        return Ok(retry);
    }
    if (action == Action::Rematch || action == Action::Prd && failed)
        && let Some(repeat) = &result.repeat
        && (action == Action::Rematch
            || repeat.mode == FollowupMode::Prd
            || result.kind == ContestKind::BassAckwardsPrd
                && repeat.mode == FollowupMode::RepeatOriginal)
    {
        let mut repeat = repeat.clone();
        if result.kind == ContestKind::BassAckwardsPrd
            && repeat.mode == FollowupMode::RepeatOriginal
        {
            repeat.mode = FollowupMode::Prd;
            if let Some(refs) = result
                .chain
                .as_ref()
                .and_then(|chain| chain.references.as_ref())
            {
                repeat.plan = repeat.plan.or(refs.plan);
                if repeat.findings.is_empty() {
                    repeat.findings = refs.findings.clone();
                }
            }
        }
        // Only the executor roster changes. The admitted material stays exact.
        if repeat
            .participants
            .iter()
            .any(|n| !context.roster.contains(n))
        {
            repeat.participants = context.roster.clone();
            repeat.prd_free_roster = false;
        }
        if repeat
            .leader
            .as_ref()
            .is_none_or(|n| !repeat.participants.contains(n))
        {
            repeat.leader = repeat.participants.first().cloned();
        }
        return Ok(repeat);
    }
    let refs = result
        .chain
        .as_ref()
        .and_then(|c| c.references.as_ref())
        .ok_or(
            "Wait for the saved result. If none was produced, retry or choose different models.",
        )?;
    let mode = match action {
        Action::BlowUp => FollowupMode::BlowItUp,
        Action::Nancy => FollowupMode::NegativeNancy,
        Action::Grill => FollowupMode::Grill,
        Action::Forge => FollowupMode::Forge,
        Action::Prd => FollowupMode::Prd,
        Action::Patch => FollowupMode::Patch,
        Action::Ask => FollowupMode::Ask,
        Action::Rematch => match result.kind {
            ContestKind::Tournament => FollowupMode::TournamentRematch,
            ContestKind::Debate => FollowupMode::DebateRematch,
            ContestKind::BassAckwardsPrd => FollowupMode::Prd,
            _ => FollowupMode::RepeatOriginal,
        },
        _ => return Err("Choose a saved-result action".into()),
    };
    if action == Action::Patch
        && result.findings.is_none()
        && result.chain.as_ref().is_none_or(|c| c.surviving() == 0)
    {
        return Err("No surviving findings yet. Run an attack, write the PRD, or leave.".into());
    }
    if action == Action::Ask && result.champion.is_none() {
        return Err(
            "No champion is available. Use @member at the prompt, write the PRD, or leave.".into(),
        );
    }
    let plan = if action == Action::Rematch || mode == FollowupMode::Prd {
        if mode == FollowupMode::Prd {
            refs.plan
        } else {
            None
        }
    } else {
        Some(
            refs.plan
                .or_else(|| {
                    (action == Action::Forge)
                        .then(|| refs.final_entries.first().copied())
                        .flatten()
                })
                .ok_or("No final plan was produced. Retry, choose models or leave.")?,
        )
    };
    let leader = result
        .champion
        .as_ref()
        .and_then(|n| n.parse::<MemberNick>().ok())
        .filter(|n| context.roster.contains(n));
    if action == Action::Ask && leader.is_none() {
        return Err("The champion is not seated. Choose models, use @member to discuss the saved plan, or leave.".into());
    }
    let mut leader = leader.or_else(|| context.roster.first().cloned());
    if action == Action::Patch
        && result.status == crate::session::LifecycleStatus::Failed
        && let Some(next) = context.roster.iter().find(|n| Some(*n) != leader.as_ref())
    {
        leader = Some(next.clone());
    }
    let participants = if matches!(action, Action::Ask | Action::Patch) {
        vec![leader.clone().ok_or("Choose a room member, or leave.")?]
    } else if action == Action::Rematch {
        let previous: Vec<MemberNick> = result
            .members
            .iter()
            .filter_map(|n| n.parse().ok())
            .collect();
        if previous.is_empty() || previous.iter().any(|n| !context.roster.contains(n)) {
            context.roster.clone()
        } else {
            previous
        }
    } else {
        context.roster.clone()
    };
    Ok(SavedFollowup {
        mode,
        question: refs.question,
        plan,
        final_entries: if action == Action::Forge {
            if refs.final_entries.is_empty() {
                plan.into_iter().collect()
            } else {
                refs.final_entries.clone()
            }
        } else {
            vec![]
        },
        findings: if mode == FollowupMode::Prd || matches!(action, Action::Patch | Action::Ask) {
            refs.findings.clone()
        } else {
            vec![]
        },
        participants,
        leader,
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    })
}

#[cfg(test)]
mod prd_repeat_tests {
    use super::*;
    fn committed(content: EnvelopePayload) -> CommittedEnvelope {
        let now = std::time::SystemTime::now().into();
        CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::Me,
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
    fn refused_prd() -> ResultPlan {
        let question = EventId::new();
        let plan = EventId::new();
        let finding = EventId::new();
        ResultPlan {
            chain: Some(crate::plan_chain::PlanChain {
                references: Some(ChainReferences {
                    question,
                    plan: Some(plan),
                    final_entries: vec![],
                    findings: vec![finding],
                }),
                id: EventId::new(),
                question: "Original question".into(),
                files: vec![],
                plan: "Canonical plan".into(),
                plan_label: "plan".into(),
                findings: vec![],
            }),
            repeat: None,
            id: ContestId::new(),
            kind: ContestKind::BassAckwardsPrd,
            question: "Original question".into(),
            rematch_prompt: "Raw setup must not become a rematch".into(),
            rematch_command: None,
            plan: Some("Canonical plan".into()),
            action: None,
            champion: None,
            members: vec!["a".into(), "b".into(), "c".into()],
            saved: None,
            root: None,
            findings: Some("Canonical finding".into()),
            status: crate::session::LifecycleStatus::Failed,
            error: None,
            can_save: false,
        }
    }
    #[test]
    fn refused_prd_rematch_retains_typed_canonical_plan_and_findings() {
        let result = refused_prd();
        let context = parser::ParseContext {
            roster: ["a", "b", "c"].map(|n| n.parse().unwrap()).into(),
            ..Default::default()
        };
        let source = source(&result, Action::Rematch, &context).unwrap();
        let refs = result.chain.as_ref().unwrap().references.as_ref().unwrap();
        assert_eq!(source.mode, FollowupMode::Prd);
        assert_eq!(source.question, refs.question);
        assert_eq!(source.plan, refs.plan);
        assert_eq!(source.findings, refs.findings);
    }
    #[test]
    fn write_prd_retry_preserves_the_explicit_summary_after_serde_resume() {
        let mut result = refused_prd();
        let context = parser::ParseContext {
            roster: ["a", "b", "c"].map(|n| n.parse().unwrap()).into(),
            ..Default::default()
        };
        let mut typed = source(&result, Action::Prd, &context).unwrap();
        typed.summary = true;
        typed.prd_staged = true;
        typed.prd_free_roster = true;
        result.repeat = Some(typed.clone());
        let resumed: ResultPlan =
            serde_json::from_str(&serde_json::to_string(&result).unwrap()).unwrap();
        assert_eq!(source(&resumed, Action::Prd, &context).unwrap(), typed);
        let mut legacy = resumed;
        legacy.repeat.as_mut().unwrap().mode = FollowupMode::RepeatOriginal;
        assert_eq!(source(&legacy, Action::Prd, &context).unwrap(), typed);
    }
    #[test]
    fn native_setup_retains_typed_prd_without_an_admitted_user_message() {
        let result = refused_prd();
        let context = parser::ParseContext {
            roster: ["a", "b", "c"].map(|n| n.parse().unwrap()).into(),
            ..Default::default()
        };
        let mut source = source(&result, Action::Prd, &context).unwrap();
        source.summary = true;
        source.prd_staged = true;
        let now = std::time::SystemTime::now().into();
        let event = CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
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
            content: EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                contest_id: result.id,
                kind: ContestKind::BassAckwardsPrd,
                script_version: Text::new("fixture").unwrap(),
                participants: source.participants.clone(),
                source_event_ids: vec![],
                settings: serde_json::json!({"endResult":"Raw setup projection","savedFollowup":source}),
            }),
        };
        let events: Vec<CommittedEnvelope> =
            serde_json::from_str(&serde_json::to_string(&vec![event]).unwrap()).unwrap();
        assert_eq!(prd_setup_source(&events, result.id, false).unwrap(), source);
    }
    #[test]
    fn refused_prd_keeps_write_and_retry_rows_with_typed_prd_quotes_and_starts() {
        for action in [Action::Prd, Action::Rematch] {
            let mut app = App::new(
                crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
            );
            app.session.snapshot.context.roster =
                ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
            let mut result = refused_prd();
            let question = committed(EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new("Original question").unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                body: "Original question".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: Some(result.id),
            }));
            let plan = committed(EnvelopePayload::ContestReport(ContestReport {
                contest_id: result.id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"body":"Canonical plan"}),
            }));
            let findings = committed(EnvelopePayload::ContestReport(ContestReport {
                contest_id: result.id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"findings":[{"finding":"Canonical finding"}]}),
            }));
            result.chain.as_mut().unwrap().references = Some(ChainReferences {
                question: question.base.id,
                plan: Some(plan.base.id),
                final_entries: vec![],
                findings: vec![findings.base.id],
            });
            let mut typed = source(&result, Action::Prd, &app.session.snapshot.context).unwrap();
            typed.summary = true;
            typed.prd_staged = true;
            typed.prd_free_roster = true;
            result.repeat = Some(typed.clone());
            app.session
                .snapshot
                .events
                .extend([question, plan, findings]);
            app.now_what.result = Some(result);
            app.rebuild_now_what();
            let menu = app.now_what.menu.as_ref().unwrap();
            let write = menu
                .options
                .iter()
                .find(|option| option.action == Action::Prd)
                .unwrap();
            assert_eq!(write.action, Action::Prd);
            assert_eq!(write.key, 'w');
            assert!(write.label.starts_with("Write PRD"));
            assert!(!write.label.contains("Rematch"));
            let retry = menu
                .options
                .iter()
                .find(|option| option.key == 'r')
                .unwrap();
            assert_eq!(retry.action, Action::Rematch);
            assert!(retry.label.starts_with("Write PRD"));
            assert!(!retry.label.contains("Rematch"));
            app.choose_now_what(action);
            let Some(Request::FollowupQuote {
                request_id: quote_id,
                source: quoted,
            }) = app.pending.take()
            else {
                panic!("{action:?} must quote its typed PRD source");
            };
            assert_eq!(quoted.mode, FollowupMode::Prd);
            assert_eq!(quoted, typed);
            app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                approval: Some(FollowupQuoteAuthority {
                    tournament: None,
                    quote_request_id: quote_id,
                    fingerprint: "ab".repeat(32),
                    disclosure: None,
                }),
                estimate: DebateEstimate {
                    estimated_usd: 0.,
                    reserved_usd: 0.,
                    remaining_usd: 10.,
                    model_calls: 9,
                },
            }));
            app.choose_now_what(action);
            let Some(Request::FollowupApprove {
                source: started,
                quote_request_id,
                fingerprint,
                ..
            }) = app.pending.take()
            else {
                panic!("{action:?} must start the same typed PRD source");
            };
            assert_eq!(quote_request_id, quote_id);
            assert_eq!(fingerprint, "ab".repeat(32));
            assert_eq!(started.mode, FollowupMode::Prd);
            assert_eq!(started, typed);
            assert!(started.summary && started.prd_staged && started.prd_free_roster);
        }
    }
    #[test]
    fn native_prd_original_word_count_uses_goal_instead_of_control_placeholder() {
        const GOAL: &str = "Deliver a usable offline marketplace with clear acceptance tests";
        for direct_setup in [false, true] {
            let mut app = App::new(
                crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
            );
            app.session.snapshot.context.roster =
                ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
            let mut result = refused_prd();
            let control = committed(EnvelopePayload::UserMessage(UserMessage {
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
                contest_id: Some(result.id),
            }));
            let setup = committed(EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                contest_id: result.id,
                kind: ContestKind::BassAckwardsPrd,
                script_version: Text::new("fixture").unwrap(),
                participants: app.session.snapshot.context.roster.clone(),
                source_event_ids: vec![],
                settings: serde_json::json!({"endResult":GOAL}),
            }));
            let source: SavedFollowup = serde_json::from_value(serde_json::json!({
                "mode":"prd","question":if direct_setup { setup.base.id } else { control.base.id },
                "plan":null,"finalEntries":[],"findings":[],"participants":["a","b","c"],"leader":"a",
                "summary":true,"prdStaged":true
            })).unwrap();
            result.repeat = Some(source.clone());
            app.session.snapshot.events.extend([control, setup]);
            let (preview_source, content) = app.followup_preview(&result, Action::Prd).unwrap();
            assert_eq!(
                preview_source, source,
                "disclosure must not rewrite canonical source identities"
            );
            assert_eq!(content.question, GOAL);
            assert_eq!(content.question.split_whitespace().count(), 9);
            assert!(content.plan.is_empty() && content.findings.is_empty());
            app.now_what.result = Some(result);
            app.choose_now_what(Action::Prd);
            assert!(
                app.now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .title
                    .join("\n")
                    .contains("original source word count: 9")
            );
        }
    }
    #[test]
    fn native_prd_edit_keeps_starting_point_and_inline_review_setting() {
        let mut app =
            App::new(crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.session.snapshot.context.roster =
            ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
        let setup = committed(EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
            contest_id: ContestId::new(),
            kind: ContestKind::BassAckwardsPrd,
            script_version: Text::new("fixture").unwrap(),
            participants: app.session.snapshot.context.roster.clone(),
            source_event_ids: vec![],
            settings: serde_json::json!({"endResult":"Exact native goal","today":"Exact native starting point","variableUpdates":[{"name":"PRD_HUMAN_REVIEW","value":1}]}),
        }));
        let source: SavedFollowup = serde_json::from_value(serde_json::json!({"mode":"prd","question":setup.base.id,"plan":null,"finalEntries":[],"findings":[],"participants":["a","b","c"],"leader":"a"})).unwrap();
        app.session.snapshot.events.push(setup);
        app.now_what.prd_recovery.source = Some(source);
        assert!(app.edit_prd_recovery());
        let parsed = parse(
            app.input.text(),
            &Default::default(),
            &app.session.snapshot.context,
        )
        .unwrap();
        let ParsedInput::BassAckwardsPrd {
            end_result,
            today,
            input,
            ..
        } = parsed
        else {
            panic!("editable native PRD");
        };
        assert_eq!(end_result, "Exact native goal");
        assert_eq!(today.as_deref(), Some("Exact native starting point"));
        assert!(
            input
                .variable_updates
                .iter()
                .any(|update| update.name == VariableName::PrdHumanReview && update.value == 1)
        );
    }
}
