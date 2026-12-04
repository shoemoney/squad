//! Deferred OneShot dispatch; recovery and provider workers remain engine-owned.
use crate::{
    args::Send,
    output::Output,
    room_api::{Admission, RoomApi, RoomError as CliError},
};
use squad_agents::{openrouter::OpenRouterClient, resolver::ResolutionSnapshot};
use squad_core::{
    bus::InProcessBus,
    room::{RoomError, RoomFuture, RoomHandle, RoomRuntime, RuntimeLauncher, default_launcher},
};
use squad_protocol::*;
use squad_store::Store;
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct Held {
    runtime: Option<Box<dyn RoomRuntime>>,
    pending: Vec<WorkId>,
    allowed: bool,
    store: Option<Store>,
    snapshot: Option<ResolutionSnapshot>,
}
#[derive(Clone, Default)]
pub struct Gate(Arc<Mutex<Held>>);
impl Gate {
    pub fn pending(&self) -> Vec<WorkId> {
        self.0
            .lock()
            .expect("deferred runtime ownership invariant")
            .pending
            .clone()
    }
    pub fn allow(&self, selected: Option<&[WorkId]>) {
        let mut held = self.0.lock().expect("deferred runtime ownership invariant");
        let ids = selected
            .map(<[WorkId]>::to_vec)
            .unwrap_or_else(|| std::mem::take(&mut held.pending));
        held.allowed = true;
        held.runtime
            .as_ref()
            .expect("deferred runtime ownership invariant")
            .wake(&ids);
    }
}
struct Launcher {
    gate: Gate,
    recover: bool,
}
struct Deferred(Gate);
impl RuntimeLauncher for Launcher {
    fn recover_on_open_mode(
        &self,
        store: &Store,
        mode: OpenMode,
        now: DateTime,
    ) -> Result<(), RoomError> {
        default_launcher().recover_on_open_mode(
            store,
            if self.recover {
                OpenMode::Interactive
            } else {
                mode
            },
            now,
        )
    }
    fn start_with_mode(
        &self,
        config: &SquadConfig,
        store: Store,
        bus: InProcessBus,
        client: OpenRouterClient,
        resolution: ResolutionSnapshot,
        mode: OpenMode,
    ) -> Result<Box<dyn RoomRuntime>, RoomError> {
        self.gate
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .store = Some(store.clone());
        self.gate
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .snapshot = Some(resolution.clone());
        let runtime =
            default_launcher().start_with_mode(config, store, bus, client, resolution, mode)?;
        self.gate
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .runtime = Some(runtime);
        Ok(Box::new(Deferred(self.gate.clone())))
    }
}
impl RoomRuntime for Deferred {
    fn ready(&mut self) -> RoomFuture<'_, ()> {
        let mut runtime = self
            .0
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .runtime
            .take()
            .expect("deferred runtime ownership invariant");
        let gate = self.0.clone();
        Box::pin(async move {
            let result = runtime.ready().await;
            gate.0
                .lock()
                .expect("deferred runtime ownership invariant")
                .runtime = Some(runtime);
            result
        })
    }
    fn wake(&self, ids: &[WorkId]) {
        let mut held = self
            .0
            .0
            .lock()
            .expect("deferred runtime ownership invariant");
        if held.allowed {
            held.runtime
                .as_ref()
                .expect("deferred runtime ownership invariant")
                .wake(ids)
        } else {
            held.pending.extend(ids);
        }
    }
    fn pause(&mut self) -> RoomFuture<'_, ()> {
        self.0.hold();
        let mut runtime = self
            .0
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .runtime
            .take()
            .expect("deferred runtime ownership invariant");
        let gate = self.0.clone();
        Box::pin(async move {
            let result = runtime.pause().await;
            gate.0
                .lock()
                .expect("deferred runtime ownership invariant")
                .runtime = Some(runtime);
            result
        })
    }
    fn reset(&mut self) -> RoomFuture<'_, ()> {
        self.0.hold();
        let mut runtime = self
            .0
            .0
            .lock()
            .expect("deferred runtime ownership invariant")
            .runtime
            .take()
            .expect("deferred runtime ownership invariant");
        let gate = self.0.clone();
        Box::pin(async move {
            let result = runtime.reset().await;
            gate.0
                .lock()
                .expect("deferred runtime ownership invariant")
                .runtime = Some(runtime);
            result
        })
    }
    fn shutdown(self: Box<Self>) -> RoomFuture<'static, ()> {
        let runtime = {
            let mut state = self
                .0
                .0
                .lock()
                .expect("deferred runtime ownership invariant");
            state.store = None;
            state.runtime.take()
        };
        Box::pin(async move {
            if let Some(runtime) = runtime {
                runtime.shutdown().await?;
            }
            Ok(())
        })
    }
}

impl Gate {
    pub fn hold(&self) {
        let mut state = self.0.lock().expect("deferred runtime ownership invariant");
        state.allowed = false;
        state.pending.clear();
    }
    pub fn snapshot(&self) -> ResolutionSnapshot {
        self.0
            .lock()
            .expect("deferred runtime ownership invariant")
            .snapshot
            .clone()
            .expect("ready runtime")
    }
    fn store(&self) -> Result<Store, CliError> {
        self.0
            .lock()
            .expect("deferred runtime ownership invariant")
            .store
            .clone()
            .ok_or_else(|| {
                crate::cost::error(
                    ErrorCode::NOT_READY,
                    "Room is closed; reopen the saved job.",
                )
            })
    }
    pub fn idle(&self) -> Result<bool, CliError> {
        self.store()?
            .call(|db| {
                Ok(db.query_row(
                    "SELECT NOT EXISTS(SELECT 1 FROM work WHERE status IN ('queued','running'))",
                    [],
                    |r| r.get(0),
                )?)
            })
            .map_err(|e| {
                crate::cost::error(
                    e.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),
                    e.to_string(),
                )
            })
    }
    pub async fn owned(&self, room: &RoomHandle, id: EventId) -> Result<Vec<WorkId>, CliError> {
        let state = RoomApi::state(room).await;
        let mut events = BTreeSet::from([id.to_string()]);
        let mut contests = BTreeSet::new();
        let mut work = BTreeSet::new();
        fn visit(
            v: &serde_json::Value,
            contests: &mut BTreeSet<String>,
            work: &mut BTreeSet<String>,
        ) {
            if let Some(map) = v.as_object() {
                for (k, v) in map {
                    if matches!(k.as_str(), "contestId" | "debateId") {
                        if let Some(id) = v.as_str() {
                            contests.insert(id.into());
                        }
                    } else if matches!(k.as_str(), "workId" | "replacementWorkId") {
                        if let Some(id) = v.as_str() {
                            work.insert(id.into());
                        }
                    } else if v.is_object() {
                        visit(v, contests, work);
                    }
                }
            }
        }
        let related = crate::causal::related(&state.events, id);
        for e in state.events.iter().filter(|e| related.contains(&e.base.id)) {
            events.insert(e.base.id.to_string());
            visit(
                &serde_json::to_value(&e.content).expect("protocol serializes"),
                &mut contests,
                &mut work,
            );
        }
        self.store()?
            .call(move |db| {
                let mut q = db.prepare("SELECT work_id,trigger_event_id,contest_id FROM work")?;
                let rows = q
                    .query_map([], |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, Option<String>>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                rows.into_iter()
                    .filter(|(w, e, c)| {
                        work.contains(w)
                            || events.contains(e)
                            || c.as_ref().is_some_and(|c| contests.contains(c))
                    })
                    .map(|(w, _, _)| w.parse().map_err(|_| squad_store::StoreError::Unavailable))
                    .collect()
            })
            .map_err(|e| {
                crate::cost::error(
                    e.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),
                    e.to_string(),
                )
            })
    }
    pub fn unfinished(&self) -> Result<Vec<WorkId>, CliError> {
        self.store()?
            .call(|db| {
                let mut q =
                    db.prepare("SELECT work_id FROM work WHERE status IN ('queued','running')")?;
                q.query_map([], |r| r.get::<_, String>(0))?
                    .map(|r| r?.parse().map_err(|_| squad_store::StoreError::Unavailable))
                    .collect()
            })
            .map_err(|e| {
                crate::cost::error(
                    e.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),
                    e.to_string(),
                )
            })
    }
    pub fn attempt_status(&self, ids: Vec<WorkId>) -> Result<(i64, i64), CliError> {
        self.store()?.call(move|db|Ok(db.query_row("SELECT COUNT(*),COALESCE(SUM(unresolved),0) FROM attempts WHERE work_id IN (SELECT value FROM json_each(?))",[serde_json::to_string(&ids)?],|r|Ok((r.get(0)?,r.get(1)?)))?)).map_err(|e|crate::cost::error(e.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),e.to_string()))
    }
}
pub struct DeferredRoom {
    pub room: RoomHandle,
    pub gate: Gate,
    pub config: SquadConfig,
    pub threshold: f64,
}
impl DeferredRoom {
    pub async fn open(config: SquadConfig, recover: bool) -> Result<Self, CliError> {
        Self::open_with_policy(config, recover, true).await
    }
    pub async fn open_for_send(config: SquadConfig, bounded_mode: bool) -> Result<Self, CliError> {
        Self::open_with_policy(config, false, bounded_mode).await
    }
    async fn open_with_policy(
        config: SquadConfig,
        recover: bool,
        force_mode_review: bool,
    ) -> Result<Self, CliError> {
        if config.agents.iter().any(|a| a.model.starts_with('~'))
            || config.judge.model.starts_with('~')
        {
            return Err(crate::cost::error(
                ErrorCode::COST_UNKNOWN,
                "A model alias may require a paid identity probe before it can be priced. Use concrete model IDs (recommended): squad setup, then rerun the priced job. Keep data: cancel without requests. Run without a ceiling: use ordinary send --yes-paid only if you authorize its model checks.",
            ));
        }
        let client=OpenRouterClient::from_config(&config).map_err(|_|crate::cost::error(ErrorCode::CONFIG_INVALID,"Cannot configure the provider client. Repair credentials (recommended): squad setup. Cancel: retain the saved job."))?;
        Self::open_with_client_policy(config, recover, client, force_mode_review).await
    }
    pub async fn open_with_client(
        config: SquadConfig,
        recover: bool,
        client: OpenRouterClient,
    ) -> Result<Self, CliError> {
        Self::open_with_client_policy(config, recover, client, true).await
    }
    async fn open_with_client_policy(
        config: SquadConfig,
        recover: bool,
        client: OpenRouterClient,
        force_mode_review: bool,
    ) -> Result<Self, CliError> {
        if config.agents.iter().any(|a| a.model.starts_with('~'))
            || config.judge.model.starts_with('~')
        {
            return Err(crate::cost::unknown());
        }
        let threshold = config.budget.debate_confirm_usd;
        let mut opening = config.clone();
        opening.ping.enabled = false;
        opening.ping.force = false;
        if force_mode_review {
            opening.budget.debate_confirm_usd = 0.0;
        }
        let gate = Gate::default();
        let room = RoomHandle::open_with_launcher(
            opening,
            "main",
            OpenMode::OneShot,
            client,
            &Launcher {
                gate: gate.clone(),
                recover,
            },
        )
        .await
        .map_err(crate::adapter::error)?;
        Ok(Self {
            room,
            gate,
            config,
            threshold,
        })
    }
}
impl RoomApi for DeferredRoom {
    type State = <RoomHandle as RoomApi>::State;
    fn startup_checks(&self) -> Option<squad_core::ping::PingReport> {
        RoomApi::startup_checks(&self.room)
    }
    async fn submit(&self, r: Request) -> RequestResult {
        let confirms_question = matches!(r, Request::QuestionConfirm { confirm: true, .. });
        let result = self.room.submit(r).await;
        if confirms_question && matches!(result, RequestResult::Accepted { .. }) {
            self.gate.allow(None);
        }
        result
    }
    async fn submit_commit_only(&self, r: Request) -> RequestResult {
        self.room.submit_commit_only(r).await
    }
    async fn submit_admitted(
        &self,
        r: Request,
        args: &Send,
        output: &mut Output<'_>,
    ) -> Result<Admission, CliError> {
        crate::cost::bounded_send(self, r, args, output).await
    }
    fn subscribe(&self) -> tokio::sync::broadcast::Receiver<FeedItem> {
        self.room.subscribe()
    }
    async fn page_events(
        &self,
        b: Option<Cursor>,
        n: usize,
    ) -> Result<Vec<CommittedEnvelope>, CliError> {
        RoomApi::page_events(&self.room, b, n).await
    }
    async fn state(&self) -> Self::State {
        RoomApi::state(&self.room).await
    }
    async fn export(&self, s: ExportScope, id: Option<ContestId>) -> Result<String, CliError> {
        RoomApi::export(&self.room, s, id).await
    }
    async fn shutdown(&self) -> Result<(), CliError> {
        RoomApi::shutdown(&self.room).await
    }
    fn parse_context(s: &Self::State) -> parser::ParseContext {
        <RoomHandle as RoomApi>::parse_context(s)
    }
    fn progress(s: &Self::State, id: EventId) -> crate::room_api::Progress {
        <RoomHandle as RoomApi>::progress(s, id)
    }
    fn relevant(s: &Self::State, id: EventId, e: &CommittedEnvelope) -> bool {
        <RoomHandle as RoomApi>::relevant(s, id, e)
    }
}
