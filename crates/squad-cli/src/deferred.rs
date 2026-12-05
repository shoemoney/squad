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
fn question_receipt_within(
    db: &rusqlite::Connection,
    review: &QuestionPreflight,
    remaining_micros: u64,
) -> rusqlite::Result<bool> {
    if review.quote.upper_bound_micros > remaining_micros {
        return Ok(false);
    }
    let Ok(remaining) = i64::try_from(remaining_micros) else {
        return Ok(false);
    };
    db.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM room_questions q
            JOIN admission_runs r ON r.run_id=q.run_id
            JOIN admission_approvals a ON a.run_id=r.run_id AND a.job_id=q.run_id
            WHERE q.run_id=?1 AND q.status='pending_confirmation'
              AND json_extract(q.request_json,'$.budgetRunId')=r.run_id
              AND json_extract(q.request_json,'$.review.receiptId')=a.approval_id
              AND a.approval_id=?2 AND a.fingerprint=?3 AND a.quote_micros=?4
              AND a.accepted=0 AND a.consumed=0
              AND r.ceiling_micros<=?5
              AND a.quote_micros<=r.ceiling_micros-r.debited_micros
        )",
        rusqlite::params![
            review.run_id.to_string(),
            review.receipt_id,
            review.quote.fingerprint,
            review.quote.upper_bound_micros as i64,
            remaining
        ],
        |row| row.get(0),
    )
}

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
    pub(crate) fn question_receipt_within(
        &self,
        review: &QuestionPreflight,
        remaining_micros: u64,
    ) -> Result<bool, CliError> {
        let review = review.clone();
        self.store()?
            .call(move |db| Ok(question_receipt_within(db, &review, remaining_micros)?))
            .map_err(|error| {
                crate::cost::error(
                    error.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),
                    error.to_string(),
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
        if state.read_failed {
            return Err(crate::cost::error(
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                "Could not read saved work ownership.",
            ));
        }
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
    pub(crate) fn require_terminal_plan_stage(
        &self,
        state: &crate::adapter::State,
        id: EventId,
    ) -> Result<(), CliError> {
        if state.read_failed {
            return Err(crate::cost::error(
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                "Could not read the saved stage. Repair storage before resuming.",
            ));
        }
        let ids = crate::adapter::invocation_events(state, id)
            .map(|event| event.base.id)
            .collect::<Vec<_>>();
        let ids = serde_json::to_string(&ids).map_err(|_| crate::cost::unknown())?;
        let terminal = self
            .store()?
            .call(move |db| {
                Ok(db.query_row(
                "SELECT EXISTS(SELECT 1 FROM events WHERE id IN (SELECT value FROM json_each(?1)))
                     AND NOT EXISTS(SELECT 1 FROM work WHERE status IN ('queued','running'))
                     AND NOT EXISTS(SELECT 1 FROM contests WHERE active=1)
                     AND NOT EXISTS(SELECT 1 FROM room_questions
                                    WHERE status='pending_confirmation')",
                [ids],
                |row| row.get::<_, bool>(0),
            )?)
            })
            .map_err(|_| {
                crate::cost::error(
                    ErrorCode::DATA_DIR_NOT_WRITABLE,
                    "Could not verify saved stage termination. Repair storage before resuming.",
                )
            })?;
        if !terminal {
            return Err(crate::cost::error(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                "The prior stage is not confirmed terminal or still has queued or running work. Inspect the saved room (recommended): squad --resume. Stop the active work there before reviewing a replacement. Cancel: keep saved results.",
            ));
        }
        Ok(())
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
    pub(crate) fn unsettled_provider_micros(
        &self,
        ids: &[WorkId],
    ) -> Result<Option<u64>, CliError> {
        let ids = serde_json::to_string(ids).map_err(|_| crate::cost::unknown())?;
        self.store()?
            .call(move |db| {
                Ok(db.query_row(
                    "WITH owned(id) AS (SELECT value FROM json_each(?1)),
                     native AS (
                         SELECT generation_work_id, generation_attempt, state,
                                estimated, amount_micros
                         FROM admission_starts
                         WHERE generation_work_id IN owned OR work_id IN owned OR job_id IN owned
                     ),
                     uncertain AS (
                         SELECT amount_micros FROM native
                         WHERE state IN ('sending','unknown') OR (state='settled' AND estimated=1)
                         UNION ALL
                         SELECT COALESCE((SELECT SUM(r.amount_micros) FROM reservations r
                                          WHERE r.work_id=a.work_id AND r.attempt=a.attempt),0)
                         FROM attempts a
                         WHERE a.work_id IN owned AND (a.unresolved=1 OR a.outcome='unknown')
                           AND NOT EXISTS (SELECT 1 FROM native n
                               WHERE n.generation_work_id=a.work_id AND n.generation_attempt=a.attempt)
                         UNION ALL
                         SELECT 0 FROM work w WHERE w.work_id IN owned AND (
                             json_extract(w.scheduling_meta,'$.resultUnknown')=1
                             OR json_extract(w.error_json,'$.recovery.details.resultUnknown')=1
                             OR (w.provider_may_have_started=1
                                 AND NOT EXISTS (SELECT 1 FROM attempts a
                                     WHERE a.work_id=w.work_id AND a.attempt=w.attempt)
                                 AND NOT EXISTS (SELECT 1 FROM native n
                                     WHERE n.generation_work_id=w.work_id AND n.generation_attempt=w.attempt))
                         )
                     )
                     SELECT SUM(amount_micros) FROM uncertain",
                    [ids],
                    |row| row.get::<_, Option<i64>>(0),
                )?)
            })
            .map(|amount| amount.map(|micros| micros as u64))
            .map_err(|error| {
                crate::cost::error(
                    error.domain_code().unwrap_or(ErrorCode::UNAVAILABLE),
                    error.to_string(),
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
    pub replay_env_file: Option<std::path::PathBuf>,
    pub replay_no_catalog_update: bool,
    pub replay_skip_ping: bool,
    pub replay_raw_stdio: bool,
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
            replay_env_file: None,
            replay_no_catalog_update: false,
            replay_skip_ping: false,
            replay_raw_stdio: false,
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

#[cfg(test)]
mod question_receipt_tests {
    use super::*;

    #[test]
    fn plan_retry_distinguishes_prepared_sending_and_definite_no_charge() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path().join("squad.db")).unwrap();
        let gate = Gate::default();
        gate.0.lock().unwrap().store = Some(store.clone());
        let work = WorkId::new();
        store
            .call(move |db| {
                db.execute(
                    "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,
                    amount_micros,day,prepared_at,generation_work_id,generation_attempt)
                 VALUES ('start','run','job','scope','quote',600000,
                         '2026-12-05','2026-12-05T00:00:00Z',?1,1)",
                    [work.to_string()],
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(gate.unsettled_provider_micros(&[work]).unwrap(), None);
        store
            .call(|db| {
                db.execute(
                    "UPDATE admission_starts SET state='sending',sent_at=prepared_at",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(
            gate.unsettled_provider_micros(&[work]).unwrap(),
            Some(600_000)
        );
        store
            .call(|db| {
                db.execute(
                    "UPDATE admission_starts SET state='settled', settled_cost_micros=0,
                    outcome_status=429, generation_no_charge=1",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        assert_eq!(gate.unsettled_provider_micros(&[work]).unwrap(), None);
    }

    #[test]
    fn capped_stage_pauses_when_the_receipt_exceeds_remaining_chain_money() {
        let mut db = squad_store::open(":memory:").unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let review = QuestionPreflight {
            run_id: EventId::new(),
            receipt_id: "approval-receipt".into(),
            quote: AdmissionQuoteView {
                fingerprint: "frozen-quote".into(),
                upper_bound_micros: 600_000,
                price_class: AdmissionPriceClass::Paid,
            },
            work_ids: vec![],
            expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
            reason: QuestionReviewReason::AboveThreshold,
        };
        let run = review.run_id.to_string();
        db.execute(
            "INSERT INTO admission_runs(run_id, ceiling_micros) VALUES (?1,600000)",
            [&run],
        )
        .unwrap();
        db.execute("INSERT INTO admission_approvals(approval_id,run_id,job_id,fingerprint,quote_micros,price_class)
                    VALUES ('approval-receipt',?1,?1,'frozen-quote',600000,'paid')", [&run]).unwrap();
        db.execute("INSERT INTO room_questions(run_id,request_json,participants_json,estimated_usd,worst_case_usd,status,expires_at)
                    VALUES (?1,?2,'[]',0.6,0.6,'pending_confirmation',?3)",
            rusqlite::params![run, serde_json::json!({"budgetRunId":run,"review":review}).to_string(), review.expires_at.to_rfc3339()]).unwrap();

        assert!(question_receipt_within(&db, &review, 600_000).unwrap());
        assert!(!question_receipt_within(&db, &review, 599_999).unwrap());
        assert!(!question_receipt_within(&db, &review, 400_000).unwrap());

        db.execute("UPDATE admission_runs SET ceiling_micros=1000000", [])
            .unwrap();
        assert!(!question_receipt_within(&db, &review, 600_000).unwrap());
        db.execute("UPDATE admission_runs SET ceiling_micros=NULL", [])
            .unwrap();
        assert!(!question_receipt_within(&db, &review, 1_000_000).unwrap());
        assert_eq!(
            db.query_row("SELECT accepted FROM admission_approvals", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
