//! M1 open-mode harness. M3 can compose this with real executor factories.
use super::Router;
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitOutcome};
use std::collections::BTreeSet;

/// Durable startup state to expose before spawning executors. Epoch is restored;
/// ownership fences advance on every open. Only clear advances the room epoch.
#[derive(Debug)]
pub struct RecoveryReport {
    pub epoch: u64,
    pub boundaries: squad_store::events::Boundaries,
    pub interrupted: Vec<WorkId>,
    pub eligible: Vec<WorkRecord>,
    pub cases: Vec<CaseId>,
}

/// Call once after acquiring the room lock and resolving startup models, before
/// runtime construction. Runtime workers need not mutate recovery state.
pub fn recover_on_open(store: &squad_store::Store) -> Result<RecoveryReport> {
    recover_on_open_mode(store, OpenMode::Interactive, chrono::Utc::now())
}

/// Mode-aware startup for OneShot, with an injected clock for recovery tests.
pub fn recover_on_open_mode(
    store: &squad_store::Store,
    mode: OpenMode,
    now: DateTime,
) -> Result<RecoveryReport> {
    let report=store.call(move |db| {
        let recovery_id=EventId::new();
        let mut recovered_report=None;
        squad_store::commit::commit(db,recovery_id,"startup-recovery","startup-recovery",|tx,group| {
        super::bass_ackwards_prd::retire_historical_admissions(tx)?;
        crate::admission::restore_admission_in(tx)
            .map_err(|reason| StoreError::Domain(ErrorCode::UNAVAILABLE, reason.message()))?;
        let interrupted=squad_store::leases::recover(tx,true,now)?;
        for work_id in pending_unknown(tx)? { settle_unknown(tx,group,recovery_id,work_id)?; }
        if mode==OpenMode::OneShot {
            // Preserve the original flag across repeated OneShot invocations.
            tx.execute_batch("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.openModeDormant',runnable),runnable=0 WHERE status IN ('queued','running') AND json_type(scheduling_meta,'$.openModeDormant') IS NULL;")?;
        } else {
            tx.execute_batch("UPDATE work SET runnable=json_extract(scheduling_meta,'$.openModeDormant'),scheduling_meta=json_remove(scheduling_meta,'$.openModeDormant') WHERE json_type(scheduling_meta,'$.openModeDormant') IS NOT NULL;")?;
        }
        let mut q=tx.prepare("SELECT contest_id,kind FROM contests WHERE active=1")?;
        let modes=q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        drop(q);
        for (id,kind) in modes {let kind:ContestKind=serde_json::from_value(serde_json::Value::String(kind))?;
            if matches!(kind,ContestKind::Tune|ContestKind::BassAckwardsPrd|ContestKind::Forge|ContestKind::Forecast|ContestKind::Decide|ContestKind::Negotiate|ContestKind::BlowItUp|ContestKind::NegativeNancy|ContestKind::Readback|ContestKind::Debugging|ContestKind::Trace|ContestKind::Rank) {super::new_mode_recover(kind,tx,id.parse().map_err(|_|StoreError::Unavailable)?)?;}
        }
        if mode == OpenMode::Interactive { super::quota_limits::reopen(tx, group, recovery_id, now)?; }
        let epoch:i64=tx.query_row("SELECT epoch FROM room_meta",[],|r|r.get(0))?;
        let boundaries=squad_store::events::boundaries(tx)?;
        let eligible=if mode==OpenMode::Interactive {squad_store::leases::eligible_at(tx,now)?}else{Vec::new()};
        let cases=eligible.iter().map(|r|Ok(squad_store::work::template(tx,r.work_id)?.and_then(|(w,_)|w.case_id))).collect::<Result<Vec<_>>>()?.into_iter().flatten().collect::<BTreeSet<_>>().into_iter().collect();
        recovered_report=Some(RecoveryReport {epoch:epoch as u64,boundaries,interrupted,eligible,cases});
        Ok(group.accepted(recovery_id))
        })?;
        let mut report=recovered_report.ok_or(StoreError::Unavailable)?;
        report.boundaries=squad_store::events::boundaries(db)?;
        Ok(report)
    })?;
    tracing::info!(
        epoch = report.epoch,
        interrupted = report.interrupted.len(),
        eligible = report.eligible.len(),
        "Room recovery committed"
    );
    Ok(report)
}

/// Case-bound lifecycle seam. Implementations bind scoped readers and submission
/// capabilities; tests can record spawn/retire calls without a provider runtime.
pub trait CaseExecutors {
    fn spawn(&mut self, case: CaseId) -> Result<()>;
    fn retire(&mut self, case: CaseId);
}

/// Adapts the shared runtime hook without depending on M2's implementation.
pub struct ScopedCaseExecutors<H, F> {
    pub hook: H,
    pub context: F,
}
impl<H, F> CaseExecutors for ScopedCaseExecutors<H, F>
where
    H: crate::runtime::contexts::CaseExecutorHook,
    F: FnMut(CaseId) -> AgentContext,
{
    fn spawn(&mut self, case: CaseId) -> Result<()> {
        self.hook
            .spawn(case, (self.context)(case))
            .map_err(|_| StoreError::Unavailable)
    }
    fn retire(&mut self, case: CaseId) {
        self.hook.retire(case);
    }
}

pub struct RuntimeHarness<H: CaseExecutors> {
    router: Router,
    mode: OpenMode,
    invocation_work: BTreeSet<WorkId>,
    cases: BTreeSet<CaseId>,
    hooks: H,
}
impl<H: CaseExecutors> RuntimeHarness<H> {
    /// Acquire the room lock before SQLite or startup recovery can mutate state.
    pub fn open(
        data_dir: &std::path::Path,
        mode: OpenMode,
        hooks: H,
        configure: impl FnOnce(squad_store::Store) -> Result<Router>,
    ) -> std::result::Result<Self, squad_store::writer::RoomOpenError> {
        let store = squad_store::Store::open_room(data_dir)?;
        let router = configure(store)?;
        Ok(Self::new(router, mode, hooks)?)
    }
    /// The caller opens a locked Store before constructing the router. Recovery
    /// mutates ownership only; receipts, frozen inputs and repair data stay intact.
    pub fn new(router: Router, mode: OpenMode, hooks: H) -> Result<Self> {
        recover_on_open_mode(&router.store, mode.clone(), chrono::Utc::now())?;
        let mut harness = Self {
            router,
            mode,
            invocation_work: BTreeSet::new(),
            cases: BTreeSet::new(),
            hooks,
        };
        harness.scan()?;
        Ok(harness)
    }
    /// Returns durable work to wake. Calling periodically repairs dropped wakes
    /// and expired ownership; no notification is needed to rediscover the queue.
    pub fn scan(&mut self) -> Result<Vec<WorkRecord>> {
        let mode = self.mode.clone();
        let allowed = self.invocation_work.clone();
        let work = self.router.store.call(move |db| {
            let id = EventId::new();
            let mut pending = Vec::new();
            squad_store::commit::commit(
                db,
                id,
                "lease-recovery",
                "lease-recovery",
                |tx, group| {
                    // Startup already fenced all previous owners. Any running lease here
                    // belongs to this invocation, including in OneShot mode.
                    squad_store::leases::recover(tx, false, chrono::Utc::now())?;
                    for work_id in pending_unknown(tx)? {
                        settle_unknown(tx, group, id, work_id)?;
                    }
                    pending = squad_store::leases::eligible(tx)?;
                    Ok(group.accepted(id))
                },
            )?;
            Ok(pending
                .into_iter()
                .filter(|w| mode == OpenMode::Interactive || allowed.contains(&w.work_id))
                .collect::<Vec<_>>())
        })?;
        let cases = work
            .iter()
            .filter_map(|record| record.executable.as_ref().and_then(|w| w.case_id))
            .collect::<BTreeSet<_>>();
        // Queued first attempts have no executable boundary yet, but still need a
        // case executor to claim them. Obtain their immutable case binding.
        let ids = work.iter().map(|w| w.work_id).collect::<Vec<_>>();
        let mut cases = cases;
        cases.extend(
            self.router
                .store
                .call(move |db| {
                    ids.into_iter()
                        .map(|id| {
                            Ok(squad_store::work::template(db, id)?.and_then(|(w, _)| w.case_id))
                        })
                        .collect::<Result<Vec<_>>>()
                })?
                .into_iter()
                .flatten(),
        );
        let retired = self.cases.difference(&cases).copied().collect::<Vec<_>>();
        for case in retired {
            self.hooks.retire(case);
            self.cases.remove(&case);
        }
        let spawned = cases.difference(&self.cases).copied().collect::<Vec<_>>();
        for case in spawned {
            self.hooks.spawn(case)?;
            self.cases.insert(case);
        }
        Ok(work)
    }
    pub fn process(
        &mut self,
        request: Request,
        owner: Option<ExecutorKey>,
    ) -> Result<CommitOutcome> {
        if self.mode == OpenMode::OneShot && owner.is_some() {
            let allowed = match &request {
                Request::Internal(InternalRequest::Executor(executor)) => match executor {
                    ExecutorRequest::Claim { work_id }
                    | ExecutorRequest::StartAttempt { work_id, .. }
                    | ExecutorRequest::RenewLease { work_id, .. }
                    | ExecutorRequest::CreditRateLimitWait { work_id, .. }
                    | ExecutorRequest::ProviderStatus { work_id, .. }
                    | ExecutorRequest::Result { work_id, .. }
                    | ExecutorRequest::Failed { work_id, .. } => {
                        self.invocation_work.contains(work_id)
                    }
                    ExecutorRequest::Account { record, .. } => {
                        self.invocation_work.contains(&record.work_id)
                    }
                    ExecutorRequest::Delta { delta, .. } => {
                        self.invocation_work.contains(&delta.generation.work_id)
                    }
                    ExecutorRequest::Presence(_) => false,
                },
                _ => false,
            };
            if !allowed {
                return Err(StoreError::Domain(
                    ErrorCode::PRODUCER_FORBIDDEN,
                    "Work is dormant in this invocation",
                ));
            }
        }
        if self.mode == OpenMode::OneShot
            && let (
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim { work_id })),
                Some(key),
            ) = (&request, &owner)
        {
            let id = *work_id;
            let key = key.clone();
            let scope = self.invocation_work.iter().copied().collect::<Vec<_>>();
            let result = self.router.store.call(move |db| {
                let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let grant = crate::router::quota_limits::claim(
                    &tx,
                    id,
                    &key,
                    chrono::Utc::now(),
                    Some(&scope),
                )?;
                tx.commit()?;
                Ok(RequestResult::Internal(
                    grant.map_or(InternalResult::NoWork, InternalResult::Claimed),
                ))
            })?;
            return Ok(CommitOutcome {
                result,
                events: Vec::new(),
                duplicate: false,
            });
        }
        let before = self.router.store.call(|db| {
            Ok(
                db.query_row("SELECT COALESCE(MAX(rowid),0) FROM work", [], |r| {
                    r.get::<_, i64>(0)
                })?,
            )
        })?;
        let outcome = self.router.process(request, owner)?;
        let new = self.router.store.call(move |db| {
            let mut query = db.prepare("SELECT work_id FROM work WHERE rowid>?")?;
            let ids = query
                .query_map([before], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            ids.into_iter()
                .map(|id| id.parse().map_err(|_| StoreError::Unavailable))
                .collect::<Result<Vec<WorkId>>>()
        })?;
        self.invocation_work.extend(new);
        if self.scan().is_err() {
            tracing::warn!(
                "Durable request committed; executor recovery will retry on the next scan"
            );
        }
        Ok(outcome)
    }
    /// Commit-only CLI mode deliberately creates no executable invocation set.
    /// Its accepted work remains dormant until the next interactive recovery.
    pub fn commit_only(&mut self, request: Request) -> Result<CommitOutcome> {
        if self.mode != OpenMode::OneShot {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_COMMAND,
                "Commit-only submission requires OneShot mode",
            ));
        }
        self.router.process(request, None)
    }
    pub fn hooks(&self) -> &H {
        &self.hooks
    }
}
impl<H: CaseExecutors> Drop for RuntimeHarness<H> {
    fn drop(&mut self) {
        for case in &self.cases {
            self.hooks.retire(*case);
        }
    }
}

/// Publish a lost started result without converting uncertainty into a retry.
/// The lease layer already fenced this work and retained the original attempt.
pub(crate) fn settle_unknown(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    id: EventId,
    work_id: WorkId,
) -> Result<()> {
    let unknown: bool=tx.query_row("SELECT COALESCE(json_extract(scheduling_meta,'$.resultUnknown'),0)=1 AND completed_event_seq IS NULL FROM work WHERE work_id=?",[work_id.to_string()],|r|r.get(0))?;
    if !unknown {
        return Ok(());
    }
    // The original started attempt remains unknown and payable. Its unused
    // future retry capacity cannot be spent automatically and is released by
    // the same accounting primitive used for every other terminal work row.
    squad_store::accounting::release_unstarted_work(tx, work_id)?;
    let record = squad_store::work::record(tx, work_id)?.ok_or(StoreError::Unavailable)?;
    let mut work = squad_store::work::template(tx, work_id)?
        .ok_or(StoreError::Unavailable)?
        .0;
    work.attempt = record.attempt;
    let raw: String = tx.query_row(
        "SELECT error_json FROM work WHERE work_id=?",
        [work_id.to_string()],
        |r| r.get(0),
    )?;
    let failure: ErrorPayload = serde_json::from_str(&raw)?;
    let seq = group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id,
                trigger_event_id: work.trigger_event_id,
                target: work.target.clone(),
                context_id: work.context_id.clone(),
                attempt: work.attempt,
                status: WorkStatus::Failed,
                error: Some(failure.clone()),
                debate_id: work.debate_id,
                case_id: work.case_id,
                contest_id: work.contest_id,
            }),
        ),
    )?;
    group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::Error(failure.clone()),
        ),
    )?;
    tx.execute(
        "UPDATE work SET completed_event_seq=? WHERE work_id=?",
        rusqlite::params![seq.get(), work_id.to_string()],
    )?;
    super::tournaments::publish_forfeit(tx, group, id, &work)?;
    if let Some(contest) = work.contest_id {
        let tournament: bool = tx.query_row(
            "SELECT kind='tournament' FROM contests WHERE contest_id=?",
            [contest.to_string()],
            |r| r.get(0),
        )?;
        if !tournament {
            tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'resultUnknown',?) ON CONFLICT(contest_id,scope_key) DO NOTHING",rusqlite::params![contest.to_string(),serde_json::json!({"workId":work_id,"error":failure,"newProviderStartsPaused":true}).to_string()])?;
            release_paused_plan_pool(tx, contest)?;
        }
    }
    // An unknown judge result must not activate the ordinary invalid-ballot
    // replay, which would automatically buy an equivalent provider request.
    if work.kind == WorkKind::JudgeTournament
        && let Some(contest) = work.contest_id
    {
        let mut state = squad_store::tournaments::state(tx, contest)?;
        if !state.state.is_terminal() {
            let version = state.state_version;
            state.state_version += 1;
            state.state = TournamentStatus::Failed;
            state.terminal_reason=Some("RESULT_UNKNOWN: judging started but no local result was committed; no automatic replay".into());
            super::tournaments::save(tx, group, id, &state, Some(version))?;
        }
    }
    Ok(())
}

fn release_paused_plan_pool(tx: &rusqlite::Transaction<'_>, contest: ContestId) -> Result<()> {
    // A run paused on an unknown result cannot make another provider start. Its plan ID
    // remains available to reconciliation, but only a new review funds new work.
    let mut query = tx.prepare(
        "SELECT r.reservation_id,r.day,r.amount_micros FROM reservations r
          JOIN contests c ON c.contest_id=r.contest_id AND c.plan_id=r.plan_id
          WHERE c.contest_id=? AND r.work_id IS NULL
            AND r.unresolved=0 AND r.amount_micros>0",
    )?;
    let rows = query
        .query_map([contest.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (reservation, day, amount) in rows {
        squad_store::accounting::release_daily(tx, &day, amount)?;
        tx.execute(
            "UPDATE reservations SET amount_micros=0,amount_usd=0 WHERE reservation_id=?",
            [reservation],
        )?;
    }
    Ok(())
}

/// A lost result pauses new calls in this contest. Already-started peers retain
/// their own authenticated result/accounting path and existing admission.
pub(crate) fn unknown_result_refusal(
    db: &rusqlite::Connection,
    work_id: WorkId,
    attempt: Option<u32>,
) -> Result<Option<ErrorPayload>> {
    use rusqlite::OptionalExtension;
    if let Some(attempt) = attempt {
        let started: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
            rusqlite::params![work_id.to_string(), attempt],
            |r| r.get(0),
        )?;
        if started {
            return Ok(None);
        }
    }
    let raw:Option<String>=db.query_row("SELECT json_extract(m.map_json,'$.error') FROM work w JOIN contest_private_maps m ON m.contest_id=w.contest_id AND m.scope_key='resultUnknown' WHERE w.work_id=?",[work_id.to_string()],|r|r.get(0)).optional()?;
    let Some(raw) = raw else {
        return Ok(None);
    };
    let cause: ErrorPayload = serde_json::from_str(&raw)?;
    let work = squad_store::work::template(db, work_id)?
        .ok_or(StoreError::Unavailable)?
        .0;
    let mut refusal = super::error(
        ErrorCode::INVALID_STATE_TRANSITION,
        "This saved run is paused because an earlier request has no committed local result. This request has not been sent. Keep the saved results, or Stop before reviewing a fresh request and its price.",
    );
    refusal.work_id = Some(work_id);
    refusal.contest_id = work.contest_id;
    refusal.debate_id = work.debate_id;
    refusal.case_id = work.case_id;
    refusal.related_event_id = cause.related_event_id;
    refusal.recovery = cause.recovery.clone();
    if let Some(recovery) = &mut refusal.recovery {
        recovery.details["previousRequestCause"] = serde_json::to_value(cause)?;
    }
    Ok(Some(refusal))
}

pub(crate) fn pending_unknown(db: &rusqlite::Connection) -> Result<Vec<WorkId>> {
    let mut q=db.prepare("SELECT work_id FROM work WHERE json_extract(scheduling_meta,'$.resultUnknown')=1 AND completed_event_seq IS NULL ORDER BY rowid")?;
    q.query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .into_iter()
        .map(|raw| raw.parse().map_err(|_| StoreError::Unavailable))
        .collect()
}
