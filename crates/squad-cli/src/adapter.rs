//! Production binding of CLI requests to the core room.
use crate::room_api::{OpenPolicy, Progress, RoomApi, RoomError};
use serde::Serialize;
use squad_core::{room::RoomHandle, state::RoomState};
use squad_protocol::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub fn error(e: squad_core::room::RoomError) -> RoomError {
    RoomError {
        code: e.code,
        message: crate::onboarding::room_error(e.code, e.message),
        retryable: false,
    }
}
#[derive(Serialize)]
pub struct State {
    #[serde(flatten)]
    pub room: RoomState,
    #[serde(skip)]
    pub events: Vec<CommittedEnvelope>,
    #[serde(skip)]
    pub read_failed: bool,
}

// These keys identify executions and contests, not quoted/source material.
fn identities(event: &CommittedEnvelope) -> BTreeSet<String> {
    fn visit(value: &serde_json::Value, output: &mut BTreeSet<String>) {
        if let serde_json::Value::Object(map) = value {
            for (key, value) in map {
                if matches!(
                    key.as_str(),
                    "workId"
                        | "replacementWorkId"
                        | "triggerEventId"
                        | "contestId"
                        | "debateId"
                        | "caseId"
                        | "relatedEventId"
                ) {
                    if let Some(id) = value.as_str() {
                        output.insert(id.to_owned());
                    }
                } else if value.is_object() {
                    visit(value, output);
                }
            }
        }
    }
    let mut result = BTreeSet::new();
    visit(
        &serde_json::to_value(&event.content).expect("protocol serializes"),
        &mut result,
    );
    result
}
fn related(state: &State, request: EventId) -> BTreeSet<EventId> {
    let mut ids = BTreeSet::from([request.to_string()]);
    let mut events = BTreeSet::new();
    loop {
        let old = events.len();
        for event in &state.events {
            let links = identities(event);
            if ids.contains(&event.base.id.to_string())
                || event
                    .base
                    .causation_id
                    .is_some_and(|id| ids.contains(&id.to_string()))
                || !links.is_disjoint(&ids)
            {
                events.insert(event.base.id);
                ids.insert(event.base.id.to_string());
                ids.extend(links);
            }
        }
        if events.len() == old {
            return events;
        }
    }
}
fn invocation_start(state: &State, request: EventId) -> Option<Cursor> {
    state
        .events
        .iter()
        .filter(|e| e.base.id == request || e.base.causation_id == Some(request))
        .map(|e| e.commit.seq)
        .min()
}

pub(crate) fn invocation_events(
    state: &State,
    request: EventId,
) -> impl DoubleEndedIterator<Item = &CommittedEnvelope> {
    let related = related(state, request);
    let start = invocation_start(state, request);
    state.events.iter().filter(move |e| {
        related.contains(&e.base.id) && start.is_none_or(|start| e.commit.seq >= start)
    })
}

impl RoomApi for RoomHandle {
    type State = State;
    fn startup_checks(&self) -> Option<squad_core::ping::PingReport> {
        Some(RoomHandle::startup_checks(self).clone())
    }

    async fn submit(&self, request: Request) -> RequestResult {
        self.submit(request).await
    }
    async fn submit_commit_only(&self, request: Request) -> RequestResult {
        self.submit_commit_only(request).await
    }
    fn subscribe(&self) -> tokio::sync::broadcast::Receiver<FeedItem> {
        self.subscribe()
    }
    async fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> Result<Vec<CommittedEnvelope>, RoomError> {
        self.page_events(before, limit).await.map_err(error)
    }
    async fn state(&self) -> State {
        let events = squad_tui::room_adapter::history(self).await;
        let room = self.try_state().await;
        let read_failed = events.is_err() || room.is_err();
        State {
            room: match room {
                Ok(state) => state,
                Err(_) => self.state().await,
            },
            events: events.unwrap_or_default(),
            read_failed,
        }
    }
    async fn export(&self, scope: ExportScope, id: Option<ContestId>) -> Result<String, RoomError> {
        self.export(scope, id).await.map_err(error)
    }
    async fn saved_room_document(&self) -> Result<String, RoomError> {
        RoomHandle::saved_room_document(self).await.map_err(error)
    }
    async fn shutdown(&self) -> Result<(), RoomError> {
        self.shutdown().await.map_err(error)
    }
    fn parse_context(state: &State) -> parser::ParseContext {
        squad_tui::room_adapter::snapshot(&state.room, state.events.clone()).context
    }
    fn progress(state: &State, request: EventId) -> Progress {
        if state.read_failed {
            return Progress::Failed;
        }
        let related = related(state, request);
        let pending = parser::restore_pending_human(&state.events);
        if pending.as_ref().is_some_and(|p| {
            state.events.iter().any(|e| {
                related.contains(&e.base.id)
                    && match &e.content {
                        EnvelopePayload::ContestHumanRequested(v) => {
                            v.pending.contest_id == p.contest_id
                        }
                        _ => false,
                    }
            })
        }) {
            return Progress::AwaitingHuman;
        }

        // Causal relevance may reach earlier material (for example regeneration).
        // Only transitions at or after this invocation can determine its result.
        let start = invocation_start(state, request);
        let mut work = BTreeMap::new();
        let mut tournaments = std::collections::BTreeMap::new();
        let mut debates = BTreeMap::new();
        let mut census = BTreeMap::new();
        let mut crosschecks = BTreeMap::new();
        let mut surveys = BTreeMap::new();
        let mut probes = BTreeMap::new();
        let mut scripted = BTreeMap::new();
        let mut addressed = BTreeSet::new();
        let mut terminal = BTreeSet::new();
        // Work that Squad failed over to another member: its replacement is
        // tracked as its own work id, so the original failure is not the outcome.
        let mut superseded = BTreeSet::new();
        let mut failed = false;
        let unscored_cases: BTreeSet<_> = state
            .events
            .iter()
            .filter_map(|e| match &e.content {
                EnvelopePayload::DebateRoundScore(s) if s.scores.is_none() => Some(s.case_id),
                _ => None,
            })
            .collect();
        for event in state.events.iter().filter(|e| {
            related.contains(&e.base.id) && start.is_none_or(|start| e.commit.seq >= start)
        }) {
            match &event.content {
                EnvelopePayload::UserMessage(m) if event.base.id == request => {
                    addressed.extend(event.base.recipients.iter().filter_map(|r| match r {
                        Recipient::Member(n) => Some(n.to_string()),
                        Recipient::Judge => Some("judge".into()),
                        _ => None,
                    }));
                    if m.case_id.is_some() {
                        addressed.insert("judge".into());
                    }
                }
                EnvelopePayload::SystemNotice(n) if n.code.as_str() == "MODEL_FAILOVER" => {
                    superseded.extend(n.work_id);
                }
                EnvelopePayload::MessageSuperseded(s) => {
                    work.entry(s.replacement_work_id)
                        .or_insert(WorkStatus::Queued);
                }
                EnvelopePayload::CaseOpened(c) => {
                    if let Some(id) = c.work_id {
                        work.entry(id).or_insert(WorkStatus::Queued);
                    }
                }
                EnvelopePayload::CaseFollowup(c) => {
                    work.entry(c.work_id).or_insert(WorkStatus::Queued);
                }
                EnvelopePayload::MessageFinal(c) | EnvelopePayload::AgentReply(c) => {
                    work.insert(c.completed.generation.work_id, WorkStatus::Completed);
                    if let Actor::Member(n) = &event.base.sender {
                        terminal.insert(n.to_string());
                    }
                }
                EnvelopePayload::CaseRuling(c) => {
                    work.insert(c.completed.generation.work_id, WorkStatus::Completed);
                    terminal.insert("judge".into());
                }
                EnvelopePayload::WorkState(w) => {
                    let unscored = w.target == Target::Judge
                        && w.case_id.is_some_and(|id| unscored_cases.contains(&id));
                    let status = if unscored && w.status == WorkStatus::Failed {
                        WorkStatus::Completed
                    } else {
                        w.status.clone()
                    };
                    if matches!(
                        status,
                        WorkStatus::Completed | WorkStatus::Failed | WorkStatus::Cancelled
                    ) {
                        terminal.insert(match &w.target {
                            Target::Member(n) => n.to_string(),
                            Target::Judge => "judge".into(),
                        });
                    }
                    work.insert(w.work_id, status);
                }
                EnvelopePayload::Error(e) => {
                    failed |= e.work_id.is_none()
                        && !e.retryable
                        && !e.case_id.is_some_and(|id| unscored_cases.contains(&id));
                    if e.code == ErrorCode::AGENT_QUEUE_FULL {
                        for nick in &addressed {
                            if e.text.as_str().contains(&format!("@{nick} ")) {
                                terminal.insert(nick.clone());
                            }
                        }
                    }
                }
                EnvelopePayload::ContestHumanAnswered(answer) if answer.complete => {
                    // The answer commits before the driver schedules its next step.
                    // Keep the invocation alive across that gap, including /continue
                    // with no choices, which still needs to produce a final report.
                    scripted.insert(
                        answer.contest_id,
                        squad_tui::widgets::contest_status::RunOutcome::Running,
                    );
                }
                EnvelopePayload::TournamentState(t) => {
                    tournaments.insert(t.contest_id, t.state.clone());
                }
                EnvelopePayload::CensusState(s) => {
                    census.insert(s.contest_id, s.status);
                }
                EnvelopePayload::GrillState(s) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Grill(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::CrosscheckState(s) => {
                    crosschecks.insert(s.contest_id, s.status);
                }
                EnvelopePayload::SurveyState(s) => {
                    surveys.insert(s.contest_id, s.state);
                }
                EnvelopePayload::ForgeState(s)
                | EnvelopePayload::ContestState(ContestState::Forge(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Forge(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::ForecastState(s)
                | EnvelopePayload::ContestState(ContestState::Forecast(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Forecast(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::DecideState(s)
                | EnvelopePayload::ContestState(ContestState::Decide(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Decide(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::NegotiateState(s)
                | EnvelopePayload::ContestState(ContestState::Negotiate(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Negotiate(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::BlowItUpState(s)
                | EnvelopePayload::ContestState(ContestState::BlowItUp(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::BlowItUp(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::NegativeNancyState(s)
                | EnvelopePayload::ContestState(ContestState::NegativeNancy(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::NegativeNancy(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::ReadbackState(s)
                | EnvelopePayload::ContestState(ContestState::Readback(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Readback(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::DebuggingState(s)
                | EnvelopePayload::ContestState(ContestState::Debugging(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Debugging(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::TraceState(s)
                | EnvelopePayload::ContestState(ContestState::Trace(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Trace(
                            s.clone(),
                        )),
                    );
                }
                EnvelopePayload::RankState(s)
                | EnvelopePayload::ContestState(ContestState::Rank(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Rank(s.clone())),
                    );
                }
                EnvelopePayload::TuneState(s)
                | EnvelopePayload::ContestState(ContestState::Tune(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(&ContestState::Tune(s.clone())),
                    );
                }
                EnvelopePayload::BassAckwardsPrdState(s)
                | EnvelopePayload::ContestState(ContestState::BassAckwardsPrd(s)) => {
                    scripted.insert(
                        s.contest_id,
                        squad_tui::widgets::contest_status::outcome(
                            &ContestState::BassAckwardsPrd(s.clone()),
                        ),
                    );
                }
                EnvelopePayload::ProbeState(p) => {
                    probes.insert(p.contest_id, p.state);
                }
                EnvelopePayload::DebateState(d) => {
                    debates.insert(d.debate_id, d.state.clone());
                }
                _ => (),
            }
        }
        if !scripted.is_empty() {
            use squad_tui::widgets::contest_status::RunOutcome;
            return if scripted.values().any(|v| *v == RunOutcome::Running) {
                Progress::Running
            } else if scripted.values().all(|v| *v == RunOutcome::Complete) {
                Progress::Succeeded
            } else {
                Progress::Failed
            };
        }
        if !probes.is_empty() {
            return if probes.values().any(|s| !s.is_terminal()) {
                Progress::Running
            } else if probes.values().all(|s| *s == ProbeStatus::Complete) {
                Progress::Succeeded
            } else {
                Progress::Failed
            };
        }
        // Native terminal state is authoritative even for older sessions whose
        // expired assignments were not accompanied by a terminal work event.
        if !crosschecks.is_empty() && crosschecks.values().all(|s| s.is_terminal()) {
            return if crosschecks
                .values()
                .all(|s| *s == CrosscheckStatus::Complete)
            {
                Progress::Succeeded
            } else {
                Progress::Failed
            };
        }
        if !surveys.is_empty() && surveys.values().all(|s| s.is_terminal()) {
            return if surveys.values().all(|s| *s == SurveyStatus::Complete) {
                Progress::Succeeded
            } else {
                Progress::Failed
            };
        }
        if !census.is_empty() {
            return if census
                .values()
                .any(|s| matches!(s, CensusStatus::Failed | CensusStatus::Stopped))
            {
                Progress::Failed
            } else if census
                .values()
                .all(|s| matches!(s, CensusStatus::WaitingForPlan | CensusStatus::Complete))
            {
                Progress::Succeeded
            } else {
                Progress::Running
            };
        }
        if tournaments.values().any(|s| !s.is_terminal())
            || crosschecks.values().any(|s| !s.is_terminal())
            || surveys.values().any(|s| !s.is_terminal())
            || !addressed.is_subset(&terminal)
            || work
                .values()
                .any(|s| matches!(s, WorkStatus::Queued | WorkStatus::Running))
            || debates.values().any(|s| {
                matches!(
                    s,
                    DebateStatus::Preparing
                        | DebateStatus::WaitingForDebaters
                        | DebateStatus::RoundRunning
                        | DebateStatus::RoundCommitting
                        | DebateStatus::Judging
                        | DebateStatus::Stopping
                )
            })
        {
            return Progress::Running;
        }
        if !tournaments.is_empty() {
            // An entrant can forfeit while the tournament still produces a champion.
            return if tournaments
                .values()
                .all(|s| *s == TournamentStatus::Complete)
            {
                Progress::Succeeded
            } else {
                Progress::Failed
            };
        }
        if failed
            || crosschecks
                .values()
                .any(|s| matches!(s, CrosscheckStatus::Failed | CrosscheckStatus::Stopped))
            || work.iter().any(|(id, s)| {
                matches!(s, WorkStatus::Failed | WorkStatus::Cancelled) && !superseded.contains(id)
            })
            || debates.values().any(|s| {
                matches!(
                    s,
                    DebateStatus::Failed
                        | DebateStatus::CompleteUnjudged
                        | DebateStatus::Stopped
                        | DebateStatus::Cancelled
                        | DebateStatus::Rejected
                        | DebateStatus::Expired
                )
            })
        {
            return Progress::Failed;
        }
        Progress::Succeeded
    }
    fn relevant(state: &State, request: EventId, event: &CommittedEnvelope) -> bool {
        related(state, request).contains(&event.base.id)
    }
}
impl<R: RoomApi> RoomApi for Arc<R> {
    type State = R::State;
    fn startup_checks(&self) -> Option<squad_core::ping::PingReport> {
        (**self).startup_checks()
    }
    async fn submit(&self, request: Request) -> RequestResult {
        (**self).submit(request).await
    }
    async fn submit_commit_only(&self, request: Request) -> RequestResult {
        (**self).submit_commit_only(request).await
    }
    fn subscribe(&self) -> tokio::sync::broadcast::Receiver<FeedItem> {
        (**self).subscribe()
    }
    async fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> Result<Vec<CommittedEnvelope>, RoomError> {
        (**self).page_events(before, limit).await
    }
    async fn state(&self) -> Self::State {
        (**self).state().await
    }
    async fn export(&self, scope: ExportScope, id: Option<ContestId>) -> Result<String, RoomError> {
        (**self).export(scope, id).await
    }
    async fn saved_room_document(&self) -> Result<String, RoomError> {
        (**self).saved_room_document().await
    }
    async fn shutdown(&self) -> Result<(), RoomError> {
        (**self).shutdown().await
    }
    fn parse_context(state: &Self::State) -> parser::ParseContext {
        R::parse_context(state)
    }
    fn progress(state: &Self::State, request: EventId) -> Progress {
        R::progress(state, request)
    }
    fn relevant(state: &Self::State, request: EventId, event: &CommittedEnvelope) -> bool {
        R::relevant(state, request, event)
    }
}
// Startup stays strict; a room being reopened must keep configuration failures in recovery.
fn reopening_configuration_report(
    config: &mut SquadConfig,
    failure: &squad_core::room::RoomError,
) -> Option<squad_core::ping::PingReport> {
    if failure.code != ErrorCode::CONFIG_INVALID {
        return None;
    }
    let mut notice = failure.message.clone();
    if let Some(binding) = failure.message.strip_prefix("Unknown OpenRouter model in ")
        && let Some((variable, model)) = binding.strip_suffix('.').and_then(|v| v.split_once(": "))
    {
        config.agents.retain(|agent| {
            variable != format!("SQUAD_MODEL_{}", agent.nick.as_str().to_uppercase())
                || agent.model != model
        });
        config
            .judge
            .conflict_fallbacks
            .retain(|nick| config.agents.iter().any(|agent| agent.nick == *nick));
        if variable == "SQUAD_JUDGE_MODEL" && config.judge.model == model {
            config.judge.model = config
                .agents
                .first()
                .map(|a| a.model.clone())
                .unwrap_or_default();
        }
        notice = format!(
            "Dropped unavailable binding {variable}: {model}. Choose models, retry, or go back."
        );
    }
    Some(squad_core::ping::PingReport {
        models: vec![squad_core::ping::PingResult {
            readiness: None,
            nick: "setup".into(),
            model: String::new(),
            free: false,
            price_known: false,
            ok: false,
            detail: notice.clone(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
        }],
        notice: Some(notice),
    })
}
pub struct Runtime {
    pub config: SquadConfig,
}
impl Runtime {
    pub async fn interactive_started(
        &self,
        mut config: SquadConfig,
        mut startup: squad_tui::startup::StartupSession,
        mut session_id: Option<String>,
        environment: &std::collections::BTreeMap<String, String>,
    ) -> Result<(u8, Option<String>), RoomError> {
        let guided_override = config.guided_menus;
        let mut draft = None;
        let mut reopening_room = session_id.is_some();
        'room: loop {
            let (room, guard, terminal) = loop {
                let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                let progress = |seat: &squad_agents::resolver::PinnedModel| {
                    let _ = tx.send(squad_tui::startup::SeatProgress {
                        free: seat.free,
                        nick: seat.nick.clone(),
                        result: seat
                            .model
                            .as_ref()
                            .map(|model| {
                                format!(
                                    "{}{}",
                                    seat.error.as_ref().unwrap_or(&model.id),
                                    if seat.free { " [free]" } else { "" }
                                )
                            })
                            .ok_or_else(|| {
                                seat.error
                                    .clone()
                                    .or_else(|| {
                                        seat.probes
                                            .iter()
                                            .rev()
                                            .find_map(|probe| probe.error.clone())
                                    })
                                    .unwrap_or_else(|| "No validated concrete target".into())
                            }),
                    });
                };
                let opening = RoomHandle::open_with_progress(
                    config.clone(),
                    "main",
                    OpenPolicy::interactive().mode,
                    &progress,
                );
                let started = squad_tui::startup::wait(startup, opening, rx).await;
                if let Err(error) = &started
                    && let Some(signal) = error
                        .get_ref()
                        .and_then(|e| e.downcast_ref::<squad_tui::startup::Interrupted>())
                {
                    return Ok(((128 + signal.0) as u8, session_id));
                }
                let Some((room, guard, terminal)) = started.map_err(|_| RoomError {
                    code: ErrorCode::INTERNAL_ERROR,
                    message: "Terminal application failed.".into(),
                    retryable: false,
                })?
                else {
                    return Ok((130, session_id));
                };
                match room {
                    Ok(room) => {
                        if let Err(failure) = crate::sessions::remember_config(&config) {
                            let _ = room.shutdown().await;
                            return Err(error(failure));
                        }
                        squad_tui::terminal::set_startup_exit_cleanup(None);
                        let _ = std::fs::remove_file(config.data_dir.join(".startup-pending"));
                        break (Arc::new(room), guard, terminal);
                    }
                    Err(e) => {
                        let report =
                            serde_json::from_str::<squad_core::ping::PingReport>(&e.message)
                                .ok()
                                .or_else(|| {
                                    reopening_room
                                        .then(|| reopening_configuration_report(&mut config, &e))
                                        .flatten()
                                });
                        if let Some(report) = report {
                            let (action, next) =
                                squad_tui::startup::recover(&report, guard, terminal, &config)
                                    .await
                                    .map_err(|_| RoomError {
                                        code: ErrorCode::INTERNAL_ERROR,
                                        message: "Terminal application failed.".into(),
                                        retryable: false,
                                    })?;
                            match action {
                                squad_tui::startup::Recovery::Interrupted => {
                                    return Ok((130, session_id));
                                }
                                squad_tui::startup::Recovery::Quit => {
                                    drop(next);
                                    println!(
                                        "Your saved settings were kept. Run squad again when you are ready."
                                    );
                                    return Ok((0, session_id));
                                }
                                squad_tui::startup::Recovery::Continue => {
                                    config.agents.retain(|a| {
                                        report
                                            .models
                                            .iter()
                                            .any(|m| m.nick == a.nick.as_str() && m.ok)
                                    });
                                    config.judge.conflict_fallbacks.retain(|nick| {
                                        config.agents.iter().any(|a| a.nick == *nick)
                                    });
                                }
                                squad_tui::startup::Recovery::ChooseModels => {
                                    drop(next);
                                    let cwd = std::env::current_dir().map_err(|e| RoomError {
                                        code: ErrorCode::UNAVAILABLE,
                                        message: e.to_string(),
                                        retryable: false,
                                    })?;
                                    let mut options =
                                        squad_protocol::config::LoadOptions::from_environment(
                                            cwd,
                                            environment,
                                        );
                                    options.env_file = config.env_file.clone();
                                    options.data_dir = Some(config.data_dir.clone());
                                    let saved = crate::wizard::run(
                                        &options,
                                        environment,
                                        Some(&config),
                                        true,
                                    )
                                    .await
                                    .map_err(|message| RoomError {
                                        code: ErrorCode::CONFIG_INVALID,
                                        message,
                                        retryable: false,
                                    })?;
                                    let Some(saved) = saved else {
                                        if crate::wizard::quit_exit_code() != 0 {
                                            return Ok((
                                                crate::wizard::quit_exit_code(),
                                                session_id,
                                            ));
                                        }
                                        // Cancelling the picker returns to its caller; only
                                        // an explicit quit on that root screen exits Squad.
                                        startup =
                                            squad_tui::startup::StartupSession::begin(&config)
                                                .map_err(|e| RoomError {
                                                    code: ErrorCode::INTERNAL_ERROR,
                                                    message: e.to_string(),
                                                    retryable: false,
                                                })?;
                                        continue;
                                    };
                                    {
                                        options.env_file = Some(saved.path);
                                        config = SquadConfig::load_with_env(
                                            &options,
                                            &saved.environment,
                                        )
                                        .map_err(|e| RoomError {
                                            code: ErrorCode::CONFIG_INVALID,
                                            message: e.to_string(),
                                            retryable: false,
                                        })?;
                                    }
                                    startup = squad_tui::startup::StartupSession::begin(&config)
                                        .map_err(|e| RoomError {
                                            code: ErrorCode::INTERNAL_ERROR,
                                            message: e.to_string(),
                                            retryable: false,
                                        })?;
                                    continue;
                                }
                                squad_tui::startup::Recovery::Retry => (),
                            }
                            startup = next;
                            continue;
                        }
                        drop(terminal);
                        drop(guard);
                        return Err(error(e));
                    }
                };
            };
            let navigation = config
                .data_dir
                .parent()
                .filter(|parent| parent.file_name().is_some_and(|name| name == "sessions"))
                .and_then(std::path::Path::parent)
                .map(|root| {
                    std::sync::Arc::new(crate::sessions::Navigation {
                        config: config.clone(),
                        root: root.to_owned(),
                    })
                        as std::sync::Arc<dyn squad_tui::session_picker::SessionNavigation>
                });
            let result = squad_tui::room_adapter::run_started_navigable(
                config.clone(),
                room.clone(),
                guard,
                terminal,
                session_id.clone(),
                navigation,
                draft.take(),
            )
            .await
            .map_err(|error| RoomError {
                code: ErrorCode::INTERNAL_ERROR,
                message: format!("Terminal application failed: {error}"),
                retryable: false,
            });
            let exit_deadline = squad_tui::terminal::exit_deadline(None);
            let shutdown = tokio::time::timeout(std::time::Duration::from_secs(2), room.shutdown())
                .await
                .unwrap_or(Ok(()));
            drop(exit_deadline);
            match result {
                Ok((picker, final_session, final_config, final_draft)) => {
                    config = final_config;
                    session_id = final_session.clone();
                    shutdown?;
                    if picker {
                        reopening_room = true;
                        let prd_free_scan = final_draft.prd_free_scan;
                        let prd_judge_repair = final_draft.prd_judge_repair.clone();
                        let paid_price_class = final_draft.paid_price_class;
                        let exhausted_patch_models = final_draft.exhausted_patch_models.clone();
                        let member_recovery_task = final_draft.member_recovery_task.clone();
                        draft = Some(final_draft);
                        let cwd = std::env::current_dir().map_err(|_| RoomError {
                            code: ErrorCode::UNAVAILABLE,
                            message: "Cannot resolve setup directory.".into(),
                            retryable: false,
                        })?;
                        let mut options =
                            squad_protocol::config::LoadOptions::from_environment(cwd, environment);
                        options.env_file = config.env_file.clone();
                        options.data_dir = Some(config.data_dir.clone());
                        let mut member_recovery_exhausted = false;
                        let saved = if let Some(failed) = &prd_judge_repair {
                            crate::wizard::run_prd_judge_recovery(
                                &options,
                                environment,
                                &config,
                                failed,
                            )
                            .await
                        } else if !exhausted_patch_models.is_empty() {
                            crate::wizard::run_member_model_recovery(
                                &options,
                                environment,
                                &config,
                                &exhausted_patch_models,
                                member_recovery_task.as_deref().unwrap_or("Patch"),
                            )
                            .await
                            .map(|(saved, exhausted)| {
                                member_recovery_exhausted = exhausted;
                                saved
                            })
                        } else if let Some(class) = paid_price_class {
                            crate::wizard::run_paid_price_recovery(
                                &options,
                                environment,
                                &config,
                                class,
                            )
                            .await
                        } else if prd_free_scan {
                            crate::wizard::run_prd_free_recovery(&options, environment, &config)
                                .await
                        } else if draft.as_ref().is_some_and(|draft| {
                            draft.guided_origin.as_ref().is_some_and(|(_, mode, _, _)| {
                                matches!(mode.as_str(), "$probe" | "$negotiate")
                            }) || draft
                                .input
                                .text()
                                .split_whitespace()
                                .any(|word| matches!(word, "$probe" | "$negotiate"))
                        }) {
                            crate::wizard::run_participant_recovery(
                                &options,
                                environment,
                                &config,
                                draft.as_ref().and_then(|draft| draft.minimum_model_context),
                            )
                            .await
                        } else {
                            crate::wizard::run_with_min_context(
                                &options,
                                environment,
                                Some(&config),
                                true,
                                draft.as_ref().and_then(|draft| draft.minimum_model_context),
                            )
                            .await
                        }
                        .map_err(|message| RoomError {
                            code: ErrorCode::CONFIG_INVALID,
                            message,
                            retryable: false,
                        })?;
                        if saved.is_none() && crate::wizard::quit_exit_code() != 0 {
                            return Ok((crate::wizard::quit_exit_code(), session_id));
                        }
                        if saved.is_none()
                            && !member_recovery_exhausted
                            && prd_judge_repair.is_none()
                            && let Some(draft) = &mut draft
                        {
                            draft.edit_after_cancelled_model_repair();
                        }
                        let next = if let Some(saved) = saved {
                            if prd_judge_repair.is_some()
                                && let Some(draft) = &mut draft
                            {
                                draft.accepted_explicit_prd_judge = true;
                            }
                            options.env_file = Some(saved.path);
                            if let Some(config) = saved.session_config {
                                config
                            } else {
                                SquadConfig::load_with_env(&options, &saved.environment).map_err(
                                    |e| RoomError {
                                        code: ErrorCode::CONFIG_INVALID,
                                        message: e.to_string(),
                                        retryable: false,
                                    },
                                )?
                            }
                        } else {
                            config
                        };
                        startup =
                            squad_tui::startup::StartupSession::begin(&next).map_err(|_| {
                                RoomError {
                                    code: ErrorCode::INTERNAL_ERROR,
                                    message: "Cannot reopen terminal.".into(),
                                    retryable: false,
                                }
                            })?;
                        config = next;
                        config.guided_menus = guided_override;
                        continue 'room;
                    }
                    return Ok((0, final_session));
                }
                Err(e) => {
                    let _ = shutdown;
                    return Err(e);
                }
            }
        }
    }
}
impl crate::lifecycle::Runtime for Runtime {
    type Room = Arc<RoomHandle>;
    async fn interactive(&self, config: SquadConfig) -> Result<u8, RoomError> {
        let startup =
            squad_tui::startup::StartupSession::begin(&config).map_err(|error| RoomError {
                code: ErrorCode::INTERNAL_ERROR,
                message: format!("Terminal application failed: {error}"),
                retryable: false,
            })?;
        self.interactive_started(
            config,
            startup,
            None,
            &squad_protocol::config::snapshot_environment(std::env::vars_os()).0,
        )
        .await
        .map(|(code, _)| code)
    }
    async fn open(&self, config: SquadConfig, policy: OpenPolicy) -> Result<Self::Room, RoomError> {
        RoomHandle::open(config, "main", policy.mode)
            .await
            .map(Arc::new)
            .map_err(error)
    }
    async fn tui(&self, room: &Self::Room) -> Result<(), RoomError> {
        squad_tui::run(self.config.clone(), room.clone())
            .await
            .map_err(|error| RoomError {
                code: ErrorCode::INTERNAL_ERROR,
                message: format!("Terminal application failed: {error}"),
                retryable: false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reopening_drops_only_unknown_binding_and_keeps_recovery_available() {
        let root = tempfile::tempdir().unwrap();
        let options = squad_protocol::config::LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let environment = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture".into()),
            ("SQUAD_MODEL_STALE".into(), "fixture/gone".into()),
            ("SQUAD_MODEL_HEALTHY".into(), "fixture/healthy".into()),
            ("SQUAD_JUDGE_MODEL".into(), "fixture/healthy".into()),
        ]);
        let mut config = SquadConfig::load_with_env(&options, &environment).unwrap();
        let failure = squad_core::room::RoomError::new(
            ErrorCode::CONFIG_INVALID,
            "Unknown OpenRouter model in SQUAD_MODEL_STALE: fixture/gone.",
        );
        let report = reopening_configuration_report(&mut config, &failure).unwrap();
        assert!(report.failed());
        assert!(!report.can_continue());
        assert!(
            report
                .notice
                .unwrap()
                .contains("Dropped unavailable binding")
        );
        assert!(!config.agents.iter().any(|a| a.nick.as_str() == "stale"));
        assert!(config.agents.iter().any(|a| a.nick.as_str() == "healthy"));
        assert_eq!(config.judge.model, "fixture/healthy");
        let judge = squad_core::room::RoomError::new(
            ErrorCode::CONFIG_INVALID,
            "Unknown OpenRouter model in SQUAD_JUDGE_MODEL: fixture/healthy.",
        );
        assert!(reopening_configuration_report(&mut config, &judge).is_some());
        assert!(!config.judge.model.is_empty());
        let other = squad_core::room::RoomError::new(ErrorCode::INTERNAL_ERROR, "fixture");
        assert!(reopening_configuration_report(&mut config, &other).is_none());
    }

    fn state() -> State {
        State {
            room: RoomState {
                room: "main".into(),
                vars: squad_core::state::RoomVars {
                    rounds: 3,
                    grill_rounds: 3,
                    census_passes: 3,
                    negotiate_rounds: 3,
                    readback_rounds: 2,
                    debug_rounds: 3,
                    tune_generations: 3,
                    prd_human_review: 0,
                },
                participants: vec![],
                debates: vec![],
                pending_preflights: vec![],
                models: vec![],
                scoreboard: vec![],
                daily_spend: squad_core::state::DailySpend {
                    day: "2026-11-24".into(),
                    spent_usd: 0.,
                    reserved_usd: 0.,
                    limit_usd: 2.,
                    unknown_calls: 0,
                    has_unreconciled_charges: false,
                },
                trophies: BTreeMap::new(),
                active_contest: None,
            },
            events: vec![],
            read_failed: false,
        }
    }
    fn event(seq: i64, request: EventId, content: EnvelopePayload) -> CommittedEnvelope {
        CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: request,
                causation_id: Some(request),
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: std::time::SystemTime::now().into(),
            },
            commit: CommitFields {
                seq: Cursor::new(seq).unwrap(),
                accepted_at: std::time::SystemTime::now().into(),
                commit_index: 0,
                commit_size: 1,
            },
            content,
        }
    }
    fn work(request: EventId, nick: &str, status: WorkStatus) -> EnvelopePayload {
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: WorkId::new(),
            trigger_event_id: request,
            target: Target::Member(nick.parse().unwrap()),
            context_id: ContextId(nick.into()),
            attempt: 1,
            status,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        })
    }
    #[test]
    fn addressed_executions_wait_for_every_terminal_result_and_keep_failure() {
        let request = EventId::new();
        let mut state = state();
        let mut root = event(
            1,
            request,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    tournament_entry_tokens: None,
                    message_id: request.to_string().parse().unwrap(),
                    text: Text::new("@a @b question").unwrap(),
                    quote: None,
                    reply_to: None,
                },
                body: "question".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        root.base.id = request;
        root.base.recipients = vec![
            Recipient::Member("a".parse().unwrap()),
            Recipient::Member("b".parse().unwrap()),
        ];
        state.events.push(root);
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        state
            .events
            .push(event(2, request, work(request, "a", WorkStatus::Failed)));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        state
            .events
            .push(event(3, request, work(request, "b", WorkStatus::Completed)));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Failed);
    }
    #[test]
    fn relevance_follows_execution_identity_across_correlations() {
        let request = EventId::new();
        let mut state = state();
        let seed = event(1, request, work(request, "a", WorkStatus::Running));
        let mut linked = seed.clone();
        linked.base.id = EventId::new();
        linked.base.correlation_id = EventId::new();
        linked.base.causation_id = None;
        linked.commit.seq = Cursor::new(2).unwrap();
        let mut unrelated = event(
            3,
            request,
            EnvelopePayload::VarChange(VariableChange {
                name: VariableName::Rounds,
                value: 4,
                previous_value: 3,
            }),
        );
        unrelated.base.causation_id = None;
        state.events = vec![seed, linked.clone(), unrelated.clone()];
        assert!(RoomHandle::relevant(&state, request, &linked));
        assert!(!RoomHandle::relevant(&state, request, &unrelated));
    }
    #[test]
    fn unscored_round_judging_does_not_fail_the_submission() {
        let request = EventId::new();
        let case = CaseId::new();
        let mut state = state();
        let mut failed = match work(request, "a", WorkStatus::Failed) {
            EnvelopePayload::WorkState(w) => w,
            _ => unreachable!(),
        };
        failed.target = Target::Judge;
        failed.case_id = Some(case);
        state
            .events
            .push(event(1, request, EnvelopePayload::WorkState(failed)));
        state.events.push(event(
            2,
            request,
            EnvelopePayload::DebateRoundScore(DebateRoundScore {
                debate_id: ContestId::new(),
                case_id: case,
                round: 1,
                scores: None,
                tally: BTreeMap::new(),
                reason: Some(Text::new("unscored").unwrap()),
            }),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
    }
    #[test]
    fn regeneration_waits_for_replacement_without_inheriting_old_failure() {
        let old = EventId::new();
        let request = EventId::new();
        let replacement = WorkId::new();
        let mut state = state();
        state
            .events
            .push(event(1, old, work(old, "a", WorkStatus::Failed)));
        state.events.push(event(
            2,
            request,
            EnvelopePayload::MessageSuperseded(MessageSuperseded {
                superseded_event_id: EventId::new(),
                superseded_message_id: MessageId::new(),
                member: "a".parse().unwrap(),
                in_reply_to_message_id: MessageId::new(),
                replacement_work_id: replacement,
                replacement_message_id: MessageId::new(),
            }),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        let mut completed = match work(old, "a", WorkStatus::Completed) {
            EnvelopePayload::WorkState(w) => w,
            _ => unreachable!(),
        };
        completed.work_id = replacement;
        state
            .events
            .push(event(3, old, EnvelopePayload::WorkState(completed)));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
    }
    fn failed_over(request: EventId, code: ErrorCode, replacement: WorkStatus) -> State {
        fn with_id(
            request: EventId,
            nick: &str,
            id: WorkId,
            status: WorkStatus,
            code: Option<ErrorCode>,
        ) -> EnvelopePayload {
            match work(request, nick, status) {
                EnvelopePayload::WorkState(mut w) => {
                    w.work_id = id;
                    w.error = code.map(|code| {
                        serde_json::from_value(
                            serde_json::json!({"code": code, "text": "failed", "retryable": false}),
                        )
                        .unwrap()
                    });
                    EnvelopePayload::WorkState(w)
                }
                _ => unreachable!(),
            }
        }
        let (first, second) = (WorkId::new(), WorkId::new());
        let mut state = state();
        state.events.push(event(
            1,
            request,
            with_id(request, "a", first, WorkStatus::Failed, Some(code)),
        ));
        state.events.push(event(
            2,
            request,
            with_id(request, "b", second, WorkStatus::Queued, None),
        ));
        state.events.push(event(
            3,
            request,
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("MODEL_FAILOVER").unwrap(),
                text: Text::new("a could not answer. b is patching instead.").unwrap(),
                work_id: Some(first),
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        state.events.push(event(
            4,
            request,
            with_id(request, "b", second, replacement, None),
        ));
        state
    }
    #[test]
    fn a_stage_whose_failover_member_completes_has_succeeded() {
        for code in [ErrorCode::PROVIDER_ERROR, ErrorCode::MODE_INVALID_OUTPUT] {
            let request = EventId::new();
            let state = failed_over(request, code, WorkStatus::Completed);
            assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
        }
    }
    #[test]
    fn a_stage_whose_failover_member_also_fails_has_failed() {
        for code in [ErrorCode::PROVIDER_ERROR, ErrorCode::MODE_INVALID_OUTPUT] {
            let request = EventId::new();
            let state = failed_over(request, code, WorkStatus::Failed);
            assert_eq!(RoomHandle::progress(&state, request), Progress::Failed);
        }
    }
    #[test]
    fn crosscheck_waits_for_script_terminal_even_between_model_steps() {
        let request = EventId::new();
        let mut state = state();
        let mut crosscheck = CrosscheckState {
            contest_id: ContestId::new(),
            plan_id: PlanId::new(),
            plan_version: 1,
            grid_version: 1,
            state_version: 1,
            status: CrosscheckStatus::BuildingGrid,
            step_id: None,
            terminal_reason: None,
        };
        state.events.push(event(
            1,
            request,
            EnvelopePayload::CrosscheckState(crosscheck.clone()),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        crosscheck.status = CrosscheckStatus::Complete;
        crosscheck.state_version += 1;
        state.events.push(event(
            2,
            request,
            EnvelopePayload::CrosscheckState(crosscheck),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
    }
    #[test]
    fn crosscheck_terminal_state_ends_legacy_run_with_unpublished_failed_assignment() {
        let request = EventId::new();
        let mut state = state();
        let mut crosscheck = CrosscheckState {
            contest_id: ContestId::new(),
            plan_id: PlanId::new(),
            plan_version: 1,
            grid_version: 1,
            state_version: 1,
            status: CrosscheckStatus::BuildingGrid,
            step_id: None,
            terminal_reason: None,
        };
        state.events.push(event(
            1,
            request,
            EnvelopePayload::CrosscheckState(crosscheck.clone()),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        let mut stale = match work(request, "a", WorkStatus::Queued) {
            EnvelopePayload::WorkState(work) => work,
            _ => unreachable!(),
        };
        stale.contest_id = Some(crosscheck.contest_id);
        state
            .events
            .push(event(2, request, EnvelopePayload::WorkState(stale)));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        crosscheck.status = CrosscheckStatus::Complete;
        crosscheck.state_version += 1;
        state.events.push(event(
            3,
            request,
            EnvelopePayload::CrosscheckState(crosscheck),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
    }
    #[test]
    fn completed_human_answer_waits_for_the_next_script_transition() {
        let request = EventId::new();
        let contest = ContestId::new();
        let mut state = state();
        state.events.push(event(
            1,
            request,
            EnvelopePayload::ContestHumanAnswered(ContestHumanAnswered {
                contest_id: contest,
                step_id: StepId::new(),
                expected_state_version: 2,
                text: None,
                complete: true,
            }),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Running);
        state.events.push(event(
            2,
            request,
            EnvelopePayload::ReadbackState(ReadbackState {
                contest_id: contest,
                state_version: 4,
                state: ReadbackStatus::Complete,
                step_id: None,
                round: 1,
                artifact_event_ids: vec![],
                terminal_reason: Some("no_readings_chosen".parse().unwrap()),
            }),
        ));
        assert_eq!(RoomHandle::progress(&state, request), Progress::Succeeded);
    }
}
