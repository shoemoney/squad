//! Admission retirement is scoped to a canonical PRD recipe and its durable order.
use super::*;

type MaterialKey = (EventId, Option<EventId>, Vec<EventId>, Vec<EventId>);
#[derive(Default)]
pub(crate) struct PrdStageRetirement {
    pub contests: BTreeSet<ContestId>,
    pub requests: BTreeSet<EventId>,
    completed: Vec<(MaterialKey, Cursor)>,
}
fn prd_state(payload: &EnvelopePayload) -> Option<&BassAckwardsPrdState> {
    match payload {
        EnvelopePayload::BassAckwardsPrdState(state)
        | EnvelopePayload::ContestState(ContestState::BassAckwardsPrd(state)) => Some(state),
        _ => None,
    }
}
fn setup_source(event: &CommittedEnvelope) -> Option<SavedFollowup> {
    let EnvelopePayload::BassAckwardsPrdSetup(setup) = &event.content else {
        return None;
    };
    if let Some(value) = setup.settings.get("savedFollowup")
        && let Some(source) = value
            .as_str()
            .and_then(|raw| serde_json::from_str(raw).ok())
            .or_else(|| serde_json::from_value(value.clone()).ok())
    {
        return Some(source);
    }
    Some(SavedFollowup {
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
}
fn material_key(events: &[CommittedEnvelope], source: &SavedFollowup) -> Option<MaterialKey> {
    let mut source = source.clone();
    for _ in 0..32 {
        if source.plan.is_some() || !source.findings.is_empty() || !source.final_entries.is_empty()
        {
            return Some((
                source.question,
                source.plan,
                source.final_entries,
                source.findings,
            ));
        }
        let event = events.iter().find(|event| event.base.id == source.question);
        match event.map(|event| &event.content) {
            Some(EnvelopePayload::BassAckwardsPrdSetup(setup)) => {
                if let Some(value) = setup.settings.get("savedFollowup") {
                    source = value
                        .as_str()
                        .and_then(|raw| serde_json::from_str(raw).ok())
                        .or_else(|| serde_json::from_value(value.clone()).ok())?;
                    continue;
                }
            }
            Some(EnvelopePayload::UserMessage(message))
                if !message
                    .input
                    .text
                    .as_str()
                    .starts_with(SAVED_FOLLOWUP_PREFIX) =>
            {
                if let Some(contest) = message.contest_id
                    && let Some(setup) = events.iter().filter(|event| matches!(&event.content, EnvelopePayload::BassAckwardsPrdSetup(setup) if setup.contest_id == contest)).min_by_key(|event| event.commit.seq) {
                    source.question = setup.base.id;
                    continue;
                }
            }
            _ => {}
        }
        return Some((
            source.question,
            source.plan,
            source.final_entries,
            source.findings,
        ));
    }
    None
}
impl Session {
    fn superseded_prd_admissions(&self) -> BTreeSet<ContestId> {
        let events = &self.snapshot.events;
        let setups: BTreeMap<_, _> = events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::BassAckwardsPrdSetup(setup) => Some((setup.contest_id, event)),
                _ => None,
            })
            .collect();
        let mut admitted = BTreeMap::new();
        for event in events {
            if let Some(state) = prd_state(&event.content)
                && state.state != BassAckwardsPrdStatus::Preflight
                && !state.state.is_terminal()
            {
                admitted.entry(state.contest_id).or_insert(event.commit.seq);
            }
        }
        let mut superseded = BTreeSet::new();
        for (id, setup) in &setups {
            if admitted.contains_key(id) || !self.contests.get(id).and_then(|view| view.state.as_ref())
                .is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(state) if state.state == BassAckwardsPrdStatus::Failed)) { continue; }
            let Some(key) = setup_source(setup).and_then(|source| material_key(events, &source))
            else {
                continue;
            };
            if admitted.iter().any(|(replacement, seq)| {
                setup.commit.seq < *seq
                    && setups
                        .get(replacement)
                        .and_then(|setup| setup_source(setup))
                        .and_then(|source| material_key(events, &source))
                        .is_some_and(|replacement| replacement == key)
            }) {
                superseded.insert(*id);
            }
        }
        superseded
    }
    pub(crate) fn prd_stage_retirement(&self) -> PrdStageRetirement {
        let events = &self.snapshot.events;
        let setups: BTreeMap<_, _> = events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::BassAckwardsPrdSetup(setup) => Some((setup.contest_id, event)),
                _ => None,
            })
            .collect();
        let mut completed = Vec::new();
        for event in events {
            if let Some(state) = prd_state(&event.content)
                && state.state == BassAckwardsPrdStatus::Complete
                && self.contests.get(&state.contest_id).and_then(|view| view.state.as_ref()).is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(state) if state.state == BassAckwardsPrdStatus::Complete))
                && let Some(source) = setups.get(&state.contest_id).and_then(|setup| setup_source(setup))
                && let Some(key) = material_key(events, &source)
            { completed.push((key, event.commit.seq)); }
        }
        let mut scope = PrdStageRetirement {
            completed,
            ..Default::default()
        };
        for (contest, setup) in setups {
            if !self.contests.get(&contest).and_then(|view| view.state.as_ref()).is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(state) if state.state.is_terminal())) { continue; }
            let Some(terminal) = events
                .iter()
                .filter(|event| {
                    prd_state(&event.content).is_some_and(|state| {
                        state.contest_id == contest && state.state.is_terminal()
                    })
                })
                .map(|event| event.commit.seq)
                .max()
            else {
                continue;
            };
            let Some(key) = setup_source(setup).and_then(|source| material_key(events, &source))
            else {
                continue;
            };
            if scope.completed.iter().any(|(completed, seq)| {
                completed == &key && terminal <= *seq && setup.commit.seq <= *seq
            }) {
                scope.contests.insert(contest);
            }
        }
        scope.contests.extend(self.superseded_prd_admissions());
        for event in events {
            let contest = match &event.content {
                EnvelopePayload::BassAckwardsPrdSetup(setup) => Some(setup.contest_id),
                EnvelopePayload::ContestPreflight(plan) => Some(plan.contest_id),
                EnvelopePayload::ContestPreflightResult(result) => Some(result.contest_id),
                EnvelopePayload::UserMessage(message) => message.contest_id,
                payload => prd_state(payload).map(|state| state.contest_id),
            };
            if contest.is_some_and(|contest| scope.contests.contains(&contest)) {
                scope.requests.insert(event.base.correlation_id);
            }
        }
        scope
    }
    pub(crate) fn prd_source_retired(
        &self,
        source: &SavedFollowup,
        scope: &PrdStageRetirement,
    ) -> bool {
        source.mode == FollowupMode::Prd
            && material_key(&self.snapshot.events, source).is_some_and(|key| {
                scope
                    .completed
                    .iter()
                    .any(|(completed, _)| completed == &key)
            })
    }
    pub(crate) fn prd_review_after_completion(
        &self,
        source: &SavedFollowup,
        after: Option<Cursor>,
        scope: &PrdStageRetirement,
    ) -> bool {
        let Some(after) = after else {
            return false;
        };
        material_key(&self.snapshot.events, source).is_some_and(|key| {
            scope
                .completed
                .iter()
                .filter(|(completed, _)| completed == &key)
                .map(|(_, seq)| *seq)
                .max()
                .is_some_and(|completed| after >= completed)
        })
    }
    pub(crate) fn prd_error_retired(&self, scope: &PrdStageRetirement) -> bool {
        let Some(error) = &self.error_payload else {
            return false;
        };
        let owner = error.contest_id.or_else(|| {
            error
                .work_id
                .and_then(|work| self.work_states.get(&work))
                .and_then(|(_, work)| work.contest_id)
        });
        if let Some(owner) = owner {
            return scope.contests.contains(&owner)
                && self
                    .error_request
                    .is_none_or(|request| scope.requests.contains(&request));
        }
        if let Some(request) = self.error_request {
            return scope.requests.contains(&request);
        }
        error
            .recovery
            .as_ref()
            .and_then(|recovery| recovery.details.get("savedFollowupSource"))
            .cloned()
            .and_then(|value| serde_json::from_value::<SavedFollowup>(value).ok())
            .is_some_and(|source| self.prd_source_retired(&source, scope))
    }
    pub(crate) fn retire_prd_preflights(&mut self) {
        let superseded = self.superseded_prd_admissions();
        if self.superseded_prd_refusals != superseded {
            self.superseded_prd_refusals = superseded;
            self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
        }
        self.snapshot.preflights.retain(|preflight| !matches!(preflight, PendingPreflight::Contest(plan)
            if self.contests.get(&plan.contest_id).and_then(|view| view.state.as_ref()).is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(state) if state.state != BassAckwardsPrdStatus::Preflight))));
        if let Some(ContestState::BassAckwardsPrd(active)) = &self.snapshot.context.active_contest
            && let Some(state @ ContestState::BassAckwardsPrd(_)) = self
                .contests
                .get(&active.contest_id)
                .and_then(|view| view.state.as_ref())
        {
            self.snapshot.context.active_contest = contest_active(state).then(|| state.clone());
        }
        let scope = self.prd_stage_retirement();
        self.snapshot
            .cancelled_admissions
            .retain(|contest, _| !scope.contests.contains(contest));
    }
}
