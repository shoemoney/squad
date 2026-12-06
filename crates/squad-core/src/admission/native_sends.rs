//! Physical provider sends inside one already-prepared logical generation.
use super::*;
use squad_agents::openrouter::{ChatRequest, EventStream, OpenRouterClient};
use squad_protocol::{DateTime, ExecutionGrant};
use squad_store::accounting::{GenerationHold, NativePacingState};
use tokio_util::sync::CancellationToken;

// A live owner spans the interval between physical scopes, when the durable
// generation deliberately has no activeStart. A new lease or process never
// inherits local ownership.
type NativeOwnerKey = (squad_protocol::WorkId, u32, u64, u64);
fn owner_key(grant: &ExecutionGrant) -> NativeOwnerKey {
    (
        grant.work.work_id,
        grant.work.attempt,
        grant.epoch,
        grant.fence,
    )
}
fn native_owners() -> &'static std::sync::Mutex<std::collections::HashSet<NativeOwnerKey>> {
    static OWNERS: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashSet<NativeOwnerKey>>,
    > = std::sync::OnceLock::new();
    OWNERS.get_or_init(Default::default)
}
struct LiveNativeOwner(NativeOwnerKey);
impl LiveNativeOwner {
    fn acquire(key: NativeOwnerKey) -> Option<Self> {
        native_owners()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key)
            .then(|| Self(key))
    }
}
impl Drop for LiveNativeOwner {
    fn drop(&mut self) {
        native_owners()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.0);
    }
}

/// The historical native path admitted an initial POST and three 429 retries
/// (pre-3abd79123 openrouter.rs rate_retries < 3). Each now needs its own grant.
pub const NATIVE_SEND_LIMIT: u32 = squad_protocol::constants::MAX_RATE_LIMIT_SENDS;
#[derive(Debug)]
#[must_use]
pub struct NativeSendGrant {
    permit: RunPermit,
    ordinal: u32,
    grant: Box<ExecutionGrant>,
    request: Box<ChatRequest>,
    run_id: String,
    strict_deadline: Option<tokio::time::Instant>,
    pacing: NativePacingState,
}
impl NativeSendGrant {
    pub fn start_id(&self) -> &str {
        &self.permit.id
    }
    pub fn send_ordinal(&self) -> u32 {
        self.ordinal
    }
    pub fn quote(&self) -> &Quote {
        &self.permit.quote
    }
    pub fn start_provider(
        self,
        owner: &AdmissionOwner,
        client: &OpenRouterClient,
        cancel: CancellationToken,
    ) -> EventStream {
        owner.stream_native(self, client, cancel)
    }
}
#[derive(Debug)]
#[must_use]
pub enum NativeSendDecision {
    Run(NativeSendGrant),
    NeedsApproval {
        review: ReviewQuote,
        reason: ApprovalReason,
    },
    Refuse(Refusal),
}
/// Prepare exactly one known-unsent logical generation inside its owning commit.
pub fn prepare_native_generation_in(
    tx: &Transaction<'_>,
    grant: &mut ExecutionGrant,
    now: DateTime,
    day: &str,
    input: Option<u64>,
    max: i64,
) -> squad_store::Result<GenerationHold> {
    squad_store::accounting::prepare_generation(tx, grant, now, day, input, max)
}
/// Join the caller's transaction. Policy is shared with every other admission.
pub fn decide_native_send_in(
    tx: &Transaction<'_>,
    run: &mut RunBudget,
    grant: &ExecutionGrant,
    request: ChatRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
) -> NativeSendDecision {
    decide_owned_native_send_in(
        tx,
        run,
        grant,
        request,
        policy,
        approval,
        NativeSendContext::default(),
    )
}
#[derive(Default)]
struct NativeSendContext {
    continuation: Option<NativeOwnerKey>,
    contest_threshold_usd: Option<f64>,
}

fn decide_owned_native_send_in(
    tx: &Transaction<'_>,
    run: &mut RunBudget,
    grant: &ExecutionGrant,
    request: ChatRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
    context: NativeSendContext,
) -> NativeSendDecision {
    let key = owner_key(grant);
    if context.continuation != Some(key)
        && native_owners()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&key)
    {
        return NativeSendDecision::Refuse(Refusal::StaleWork);
    }
    if tx.execute_batch("SAVEPOINT squad_native_send").is_err() {
        return NativeSendDecision::Refuse(Refusal::InvalidDailyState);
    }
    let result = decide(
        tx,
        run,
        grant,
        request,
        policy,
        approval,
        context.contest_threshold_usd,
    );
    if result.is_err() && tx.execute_batch("ROLLBACK TO squad_native_send").is_err() {
        return NativeSendDecision::Refuse(Refusal::InvalidDailyState);
    }
    if tx.execute_batch("RELEASE squad_native_send").is_err() {
        return NativeSendDecision::Refuse(Refusal::InvalidDailyState);
    }
    result.unwrap_or_else(NativeSendDecision::Refuse)
}
/// The review exemption is constructible only in this module, from durable
/// generation ownership and a matching consent or prepared quote.
#[derive(Debug)]
#[cfg_attr(test, derive(Clone, Copy))]
pub(in crate::admission) struct ValidatedLogicalGrant(());

pub(super) fn confirmation_for_prepared_send(
    tx: &Transaction<'_>,
    start: &str,
) -> Result<ConfirmationCheck, Refusal> {
    squad_store::accounting::validate_generation_send(tx, start, chrono::Utc::now()).map_err(
        |error| match error.domain_code() {
            Some(squad_protocol::ErrorCode::DAILY_MAX_REACHED) => Refusal::DailyLimitReached,
            Some(squad_protocol::ErrorCode::COST_EXCEEDED_APPROVAL) => {
                Refusal::ContestApprovalExceeded
            }
            Some(squad_protocol::ErrorCode::STALE_WORK_ATTEMPT) => Refusal::StaleWork,
            Some(squad_protocol::ErrorCode::CONTEST_PLAN_STALE) => Refusal::PaidReceiptChanged,
            Some(squad_protocol::ErrorCode::CONTEST_BUSY) => Refusal::ContestPaused,
            Some(squad_protocol::ErrorCode::PRODUCER_FORBIDDEN) => Refusal::ProducerForbidden,
            Some(squad_protocol::ErrorCode::INVALID_STATE_TRANSITION) => Refusal::ApprovalRequired,
            Some(
                squad_protocol::ErrorCode::INVALID_REFERENCE
                | squad_protocol::ErrorCode::INVALID_COMMAND,
            ) => Refusal::InvalidQuote,
            _ => Refusal::InvalidDailyState,
        },
    )?;
    let saved: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM admission_starts s JOIN admission_jobs j
            ON j.run_id=s.run_id AND j.job_id=s.job_id
          WHERE s.start_id=? AND j.fingerprint=s.fingerprint
            AND j.amount_micros=s.amount_micros AND j.held_micros=0
            AND j.job_id='native:'||s.generation_work_id||':attempt:'||s.generation_attempt)",
            [start],
            |row| row.get(0),
        )
        .map_err(storage)?;
    if !saved {
        return Err(Refusal::InvalidQuote);
    }
    Ok(ConfirmationCheck::AlreadyAdmitted {
        _grant: ValidatedLogicalGrant(()),
    })
}

impl ValidatedLogicalGrant {
    fn from_hold(
        tx: &Transaction<'_>,
        hold: &GenerationHold,
        run: &RunBudget,
        contract: &DispatchContract,
        contest_threshold_usd: Option<f64>,
    ) -> Result<Option<Self>, Refusal> {
        if hold.prepaid().is_some()
            || hold.paid_approval().is_some()
            || hold
                .has_funded_plan_consent(tx, contest_threshold_usd)
                .map_err(|error| match error.domain_code() {
                    Some(squad_protocol::ErrorCode::INVALID_STATE_TRANSITION) => {
                        Refusal::ApprovalRequired
                    }
                    _ => Refusal::InvalidQuote,
                })?
        {
            return Ok(Some(Self(())));
        }
        // An unchanged later wire of the same logical generation inherits the
        // quote that admitted its earlier sealed rejection.
        let admitted: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM admission_starts s
              WHERE s.generation_work_id=? AND s.generation_attempt=? AND s.run_id=?
                AND s.job_id=? AND s.fingerprint=? AND s.state='settled'
                AND s.settled_cost_micros=0 AND s.outcome_status=429 AND s.generation_no_charge=1)",
                params![
                    hold.work_id().to_string(),
                    hold.attempt(),
                    run.id,
                    contract.job_id(),
                    contract.quote().fingerprint()
                ],
                |row| row.get(0),
            )
            .map_err(storage)?;
        Ok(admitted.then_some(Self(())))
    }
}

fn decide(
    tx: &Transaction<'_>,
    run: &mut RunBudget,
    grant: &ExecutionGrant,
    request: ChatRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
    contest_threshold_usd: Option<f64>,
) -> Result<NativeSendDecision, Refusal> {
    active(tx)?;
    let now = chrono::Utc::now();
    let hold = GenerationHold::load(tx, grant, now).map_err(|_| Refusal::StaleWork)?;
    if hold.run_id().is_some_and(|owner| owner != run.id) {
        return Err(Refusal::InvalidQuote);
    }
    let job = format!(
        "native:{}:attempt:{}",
        grant.work.work_id, grant.work.attempt
    );
    let contract = DispatchContract::build(
        tx,
        DispatchSpec {
            job_id: job.clone(),
            scope: "native-generation".into(),
            request: request.clone(),
        },
    )?;
    if contract.model() != grant.binding.model.as_str() {
        return Err(Refusal::InvalidQuote);
    }
    let quote = contract.quote().clone();
    let bound = quote.upper_bound_micros();
    let cash = u64::try_from(hold.amount_micros()).map_err(|_| Refusal::InvalidDailyState)?;
    let prepaid = hold.prepaid();
    let parent_approved = if let Some(parent) = prepaid {
        if parent.run_id() != run.id || u64::try_from(parent.amount_micros()).ok() != Some(bound) {
            return Err(Refusal::InvalidQuote);
        }
        let current = DispatchContract::build(
            tx,
            DispatchSpec {
                job_id: parent.job_id().to_owned(),
                scope: parent.scope().to_owned(),
                request: request.clone(),
            },
        )?;
        if current.quote().fingerprint() != parent.fingerprint() {
            return Err(Refusal::InvalidQuote);
        }
        let (contract, approved): (String, bool) = tx
            .query_row(
                "SELECT contracts_json, approved FROM admission_jobs WHERE run_id=? AND job_id=?",
                params![parent.run_id(), parent.job_id()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(storage)?;
        let members: BTreeMap<String, String> =
            serde_json::from_str(&contract).map_err(|_| Refusal::InvalidQuote)?;
        if members.get(parent.scope()).map(String::as_str) != Some(parent.fingerprint()) {
            return Err(Refusal::InvalidQuote);
        }
        approved
    } else {
        false
    };
    if bound > cash {
        return Err(Refusal::InvalidQuote);
    }
    type PreviousPhysicalOutcome = (
        String,
        Option<i64>,
        Option<i64>,
        bool,
        Option<String>,
        Option<String>,
        bool,
    );
    let (last, ordinal): (Option<PreviousPhysicalOutcome>, u32) = {
        let last=tx.query_row("SELECT state,outcome_status,settled_cost_micros,estimated,provider_request_id,outcome_reason,generation_no_charge FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned' ORDER BY attempt_no DESC LIMIT 1",params![grant.work.work_id.to_string(),grant.work.attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).optional().map_err(storage)?;
        let ordinal=tx.query_row("SELECT COALESCE(MAX(attempt_no),0)+1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned'",params![grant.work.work_id.to_string(),grant.work.attempt],|r|r.get(0)).map_err(storage)?;
        (last, ordinal)
    };
    if let Some((state, status, cost, estimated, id, reason, no_charge)) = last
        && (state != "settled"
            || status != Some(429)
            || cost != Some(0)
            || estimated
            || id.is_some()
            || reason.as_deref() != Some("RateLimited")
            || !no_charge)
    {
        return Err(Refusal::AcceptedQuoteExhausted);
    }
    if ordinal > NATIVE_SEND_LIMIT {
        return Err(Refusal::AcceptedQuoteExhausted);
    }
    let existing: Option<(String, String, bool)> = tx
        .query_row(
            "SELECT fingerprint,choice,approved FROM admission_jobs WHERE run_id=? AND job_id=?",
            params![run.id, job],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(storage)?;
    let contest_approved = if let Some(approval) = hold.paid_approval() {
        if bound > approval.unit_micros as u64 {
            return Err(Refusal::AcceptedQuoteExhausted);
        }
        true
    } else {
        false
    };
    let accepted = (contest_approved
        || parent_approved
        || existing
            .as_ref()
            .is_some_and(|row| row.0 == quote.fingerprint() && row.2))
    .then(|| quote.clone());
    let choice = match hold.selected_choice() {
        "free" => PriceClassChoice::Free,
        "paid" => PriceClassChoice::Paid,
        _ => PriceClassChoice::Unknown,
    };
    let token_quote: Option<String> = if let Some(token) = approval.as_ref() {
        tx.query_row("SELECT fingerprint FROM admission_approvals WHERE approval_id=? AND run_id=? AND job_id=? AND accepted=1 AND consumed=0",params![token.id,run.id,job],|r|r.get(0)).optional().map_err(storage)?
    } else {
        None
    };
    if approval.is_some() && token_quote.is_none() {
        return Err(Refusal::InvalidQuote);
    }
    let explicit = token_quote.as_deref() == Some(quote.fingerprint());
    let day = hold.day();
    let daily = squad_store::accounting::daily(tx, day).map_err(|_| Refusal::InvalidDailyState)?;
    let limit = squad_store::accounting::effective_daily_max(
        tx,
        day,
        i64::try_from(policy.daily_limit_micros).map_err(|_| Refusal::AmountOverflow)?,
    )
    .map_err(|_| Refusal::InvalidDailyState)?;
    let confirmation = if let Some(grant) =
        ValidatedLogicalGrant::from_hold(tx, &hold, run, &contract, contest_threshold_usd)?
    {
        ConfirmationCheck::AlreadyAdmitted { _grant: grant }
    } else {
        ConfirmationCheck::AtQuote
    };
    let decision = evaluate_policy(AdmissionInput {
        confirmation,
        upper_bound_micros: bound,
        confirmation_threshold_micros: policy.confirmation_threshold_micros,
        force_review: policy.force_review,
        daily: DailyLimitState {
            spent_micros: u64::try_from(daily.spent_micros)
                .map_err(|_| Refusal::InvalidDailyState)?,
            reserved_micros: u64::try_from(daily.reserved_micros)
                .map_err(|_| Refusal::InvalidDailyState)?,
            limit_micros: u64::try_from(limit).map_err(|_| Refusal::InvalidDailyState)?,
            covered_reservation_micros: cash.min(bound),
        },
        recorded_price_class: choice,
        quote: &quote,
        approval: if explicit {
            Approval::CurrentQuote
        } else if let Some(q) = accepted.as_ref() {
            Approval::Accepted {
                quote: q,
                unused_micros: bound,
            }
        } else {
            Approval::None
        },
        caller_ceiling_micros: run
            .remaining_with_credit(tx, if prepaid.is_some() { bound } else { 0 })?,
    });
    let permitted = match decision {
        PolicyDecision::Refuse(reason) => return Err(reason),
        PolicyDecision::NeedsApproval { quote, reason } => {
            return match review(tx, run, &job, quote, reason)? {
                AdmissionDecision::NeedsApproval { review, reason } => {
                    Ok(NativeSendDecision::NeedsApproval { review, reason })
                }
                _ => Err(Refusal::InvalidQuote),
            };
        }
        PolicyDecision::Run(permit) => permit,
    };
    if existing
        .as_ref()
        .is_some_and(|row| row.0 != quote.fingerprint())
        && !explicit
    {
        return match review(tx, run, &job, quote, ApprovalReason::ChangedQuote)? {
            AdmissionDecision::NeedsApproval { review, reason } => {
                Ok(NativeSendDecision::NeedsApproval { review, reason })
            }
            _ => Err(Refusal::InvalidQuote),
        };
    }
    if let Some(token) = approval
        && (!explicit
            || tx
                .execute(
                    "UPDATE admission_approvals SET consumed=1 WHERE approval_id=? AND consumed=0",
                    [token.id],
                )
                .map_err(storage)?
                != 1)
    {
        return Err(Refusal::InvalidQuote);
    }
    checkpoint("native_send.approval");
    let class = if quote.price_class() == PriceClass::Free {
        "free"
    } else {
        "paid"
    };
    let members = serde_json::to_string(&BTreeMap::from([(
        "native-generation",
        quote.fingerprint(),
    )]))
    .map_err(|_| Refusal::InvalidQuote)?;
    tx.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,amount_micros,remaining_micros,held_micros,choice,day,contracts_json,approved,original_fingerprint,original_amount_micros,original_choice) VALUES (?,?,?,?,?,0,?,?,?,?,?,?,?) ON CONFLICT(run_id,job_id) DO UPDATE SET fingerprint=excluded.fingerprint,amount_micros=excluded.amount_micros,remaining_micros=excluded.remaining_micros,held_micros=0,choice=excluded.choice,day=excluded.day,contracts_json=excluded.contracts_json,approved=excluded.approved",params![run.id,job,quote.fingerprint(),bound as i64,bound as i64,class,day,members,permitted.explicitly_approved||accepted.is_some(),quote.fingerprint(),bound as i64,choice_string(choice)]).map_err(storage)?;
    checkpoint("native_send.job");
    let moved = squad_store::accounting::transfer_generation_cash(tx, &hold, &run.id, &job)
        .map_err(|_| Refusal::InvalidDailyState)?;
    if u64::try_from(moved).ok() != Some(bound) {
        return Err(Refusal::InvalidDailyState);
    }
    checkpoint("native_send.cash");
    if prepaid.is_none() {
        tx.execute(
            "UPDATE admission_runs SET debited_micros=debited_micros+? WHERE run_id=?",
            params![bound as i64, run.id],
        )
        .map_err(storage)?;
    }
    checkpoint("native_send.debit");
    tx.execute(
        "UPDATE admission_jobs SET remaining_micros=0,held_micros=0 WHERE run_id=? AND job_id=?",
        params![run.id, job],
    )
    .map_err(storage)?;
    let id = uuid::Uuid::new_v4().to_string();
    tx.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at,approved) VALUES (?,?,?,?,?,?,?,'prepared',?,?)",params![id,run.id,job,format!("physical:{ordinal}"),quote.fingerprint(),bound as i64,day,now.to_rfc3339(),permitted.explicitly_approved||accepted.is_some()]).map_err(storage)?;
    checkpoint("native_send.start");
    squad_store::accounting::attach_generation_send(tx, &hold, &id)
        .map_err(|_| Refusal::InvalidDailyState)?;
    checkpoint("native_send.attach");
    let mut live_grant = grant.clone();
    let mut pacing =
        squad_store::accounting::native_pacing_state(tx, grant).map_err(|_| Refusal::StaleWork)?;
    if pacing.deadline.is_none() {
        // Direct native users may not have a router-assigned deadline. Commit
        // the first generation's deadline so a crash cannot restart its clock.
        let deadline = grant.deadline.unwrap_or(
            now.checked_add_signed(
                chrono::Duration::from_std(deadline_class(&request).duration())
                    .map_err(|_| Refusal::StaleWork)?,
            )
            .ok_or(Refusal::StaleWork)?,
        );
        tx.execute(
            "UPDATE work SET execution_deadline=? WHERE work_id=?",
            params![deadline.to_rfc3339(), grant.work.work_id.to_string()],
        )
        .map_err(storage)?;
        pacing.deadline = Some(deadline);
    }
    // The stored deadline includes any earned wait credit. The caller's
    // independent strict deadline is applied by the transport.
    let strict_deadline = grant
        .deadline
        .zip(pacing.deadline)
        .filter(|(requested, saved)| requested < saved)
        .map(|(requested, _)| {
            tokio::time::Instant::now()
                + requested
                    .signed_duration_since(now)
                    .to_std()
                    .unwrap_or_default()
        });
    live_grant.deadline = pacing.deadline;
    Ok(NativeSendDecision::Run(NativeSendGrant {
        permit: RunPermit {
            id,
            contract: Some(Box::new(contract)),
            quote,
            binding: None,
            native: Some(Box::new(live_grant.clone())),
        },
        ordinal,
        grant: Box::new(live_grant),
        request: Box::new(request),
        run_id: run.id.clone(),
        strict_deadline,
        pacing,
    }))
}
fn choice_string(choice: PriceClassChoice) -> &'static str {
    match choice {
        PriceClassChoice::Free => "free",
        PriceClassChoice::Paid => "paid",
        PriceClassChoice::Unknown => "unknown",
    }
}

fn deadline_class(request: &ChatRequest) -> squad_agents::openrouter::DeadlineClass {
    use squad_agents::openrouter::{DeadlineClass, ExecutionPolicy};
    match request.policy {
        ExecutionPolicy::OrdinaryReply => DeadlineClass::Ordinary,
        ExecutionPolicy::SingleAttempt(class) => class,
    }
}

/// One generation's clock and actual cooldown credit, shared by its scopes.
struct NativePacing {
    deadline: tokio::time::Instant,
    strict_deadline: Option<tokio::time::Instant>,
    credit_limit_ms: u64,
    credited_ms: u64,
    scope_credited_ms: u64,
}
impl NativePacing {
    fn new(
        class: squad_agents::openrouter::DeadlineClass,
        deadline: tokio::time::Instant,
        strict_deadline: Option<tokio::time::Instant>,
    ) -> Self {
        let credit_limit_ms = if matches!(
            class,
            squad_agents::openrouter::DeadlineClass::TournamentEntry { .. }
        ) && strict_deadline.is_none()
        {
            squad_protocol::constants::TOURNAMENT_WAIT_CREDIT_MS
        } else {
            0
        };
        Self {
            deadline,
            strict_deadline,
            credit_limit_ms,
            credited_ms: 0,
            scope_credited_ms: 0,
        }
    }
    fn resume_credit(&mut self, credited_ms: u64) {
        // The persisted deadline already includes this credit. A strict cutoff
        // preserves the history but earns none of the remaining allowance.
        self.credit_limit_ms = self.credit_limit_ms.max(credited_ms);
        self.credited_ms = credited_ms;
    }
    fn begin_scope(&mut self, ordinal: u32) -> super::dispatch_owner::NativeStreamPacing {
        self.scope_credited_ms = 0;
        super::dispatch_owner::NativeStreamPacing {
            deadline: self.deadline,
            strict_deadline: self.strict_deadline,
            wait_credit_ms: self.credit_limit_ms - self.credited_ms,
            send_ordinal: ordinal,
        }
    }
    fn observe_wait(&mut self, scope_elapsed_ms: u64) -> u64 {
        let delta = scope_elapsed_ms
            .saturating_sub(self.scope_credited_ms)
            .min(self.credit_limit_ms - self.credited_ms);
        self.scope_credited_ms = self.scope_credited_ms.max(scope_elapsed_ms);
        self.credited_ms += delta;
        self.deadline += std::time::Duration::from_millis(delta);
        self.credited_ms
    }
}

struct NativeCleanup {
    owner: AdmissionOwner,
    grant: ExecutionGrant,
    failed: bool,
    awaiting_review: bool,
}
impl Drop for NativeCleanup {
    fn drop(&mut self) {
        if !self.awaiting_review {
            self.owner
                .release_native_outcome_later(self.grant.clone(), self.failed);
        }
    }
}
struct NativeLoopState {
    // Drop the physical scope first, then enqueue generation cleanup behind it.
    inner: Option<EventStream>,
    _cleanup: NativeCleanup,
    ownership: LiveNativeOwner,
}
impl NativeLoopState {
    fn retain_for_review(&mut self) {
        self._cleanup.awaiting_review = true;
    }

    fn record_failure(&mut self, failed: bool) {
        self._cleanup.failed = failed;
    }
}
impl Drop for NativeLoopState {
    fn drop(&mut self) {
        // Queue definitely-unsent physical cleanup before generation cleanup.
        // Owning the full state also prevents async field capture from copying
        // the failure flag away from the guard that reads it during Drop.
        drop(self.inner.take());
    }
}
impl AdmissionOwner {
    pub(super) fn stream_native(
        &self,
        initial: NativeSendGrant,
        client: &OpenRouterClient,
        cancel: CancellationToken,
    ) -> EventStream {
        use futures::StreamExt;
        use squad_agents::openrouter::{StreamEvent, TransportError};
        let NativeSendGrant {
            permit,
            mut ordinal,
            grant,
            request,
            run_id,
            strict_deadline,
            pacing: saved_pacing,
        } = initial;
        let Some(ownership) = LiveNativeOwner::acquire(owner_key(&grant)) else {
            let id = permit.id.clone();
            let _ = self
                .store
                .call(move |db| Ok(super::abandon_prepared(db, &id)));
            return Box::pin(futures::stream::once(async {
                StreamEvent::AttemptFailed {
                    attempt: 1,
                    error: TransportError::AdmissionRefused {
                        code: Refusal::StaleWork.public_code(),
                        message: Refusal::StaleWork.message().into(),
                        receipt_id: None,
                    },
                }
            }));
        };
        let now = chrono::Utc::now();
        let class = deadline_class(&request);
        if let Some(until) = saved_pacing.retry_not_before_ms {
            let remaining_ms = until.saturating_sub(now.timestamp_millis()).max(0);
            client.restore_model_cooldown(
                &request.model,
                std::time::Duration::from_millis(remaining_ms as u64),
            );
        }
        let clock_now = tokio::time::Instant::now();
        let deadline = grant
            .deadline
            .map_or(clock_now + class.duration(), |until| {
                clock_now
                    + until
                        .signed_duration_since(now)
                        .to_std()
                        .unwrap_or_default()
            });
        let mut pacing = NativePacing::new(class, deadline, strict_deadline);
        pacing.resume_credit(saved_pacing.credited_ms);
        let mut start_id = permit.id.clone();
        let mut state = NativeLoopState {
            inner: Some(self.stream_with_native_pacing(
                permit,
                client,
                cancel.clone(),
                pacing.begin_scope(ordinal),
            )),
            _cleanup: NativeCleanup {
                owner: self.clone(),
                grant: grant.as_ref().clone(),
                failed: false,
                awaiting_review: false,
            },
            ownership,
        };
        let owner = self.clone();
        let client = client.clone();
        Box::pin(async_stream::stream! {
            let mut logical_started=false;
            loop {
                yield StreamEvent::ResponseMetadata {fields:BTreeMap::from([
                    (squad_protocol::billing::NATIVE_SEND_START_ID_KEY.into(),serde_json::json!(start_id)),
                    (squad_protocol::billing::NATIVE_SEND_ORDINAL_KEY.into(),serde_json::json!(ordinal)),
                ])};
                let mut failure=None;
                let Some(inner)=state.inner.as_mut() else {return};
                while let Some(event)=inner.next().await {
                    match event {
                        StreamEvent::AttemptStarted {..} if logical_started=>(),
                        event @ StreamEvent::AttemptStarted {..}=>{logical_started=true;yield event;},
                        StreamEvent::AttemptFailed {error,..}=>{failure=Some(error);break;},
                        StreamEvent::RateLimitWait {elapsed_ms}=>{
                            let prior=pacing.credited_ms;
                            let credited=pacing.observe_wait(elapsed_ms);
                            if credited>prior {
                                let current=grant.clone();
                                let id=start_id.clone();
                                let saved=owner.store.call(move|db| {
                                    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                                    squad_store::accounting::save_native_wait_credit(&tx,&current,&id,credited,chrono::Utc::now())?;
                                    tx.commit()?;
                                    Ok(())
                                });
                                if saved.is_err() {
                                    failure=Some(TransportError::AccountingFailed {
                                        message:"Cooldown credit could not be committed. Reopen for recovery, reconcile billing, or stop.".into(),
                                    });
                                    break;
                                }
                            }
                            yield StreamEvent::RateLimitWait {elapsed_ms:credited};
                        },
                        event=>yield event,
                    }
                }
                // ObservedStream commits the physical outcome before yielding its
                // failure. Dropping it now cannot race the next writable admission.
                state.inner.take();
                let Some(mut error)=failure else {return};
                if matches!(&error, TransportError::AdmissionRefused { receipt_id: Some(_), .. }) && !cancel.is_cancelled() {
                    // The final gate abandoned this unsent physical grant.
                    // Keep its returned generation cash for the exact review.
                    state.retain_for_review();
                    yield StreamEvent::AttemptFailed {attempt:1,error};
                    return;
                }
                let previous=start_id.clone();
                let (sealed_zero_rejection, ordinary_rate_limit, http_rejection, routing_zero)=owner.store.call(move|db|Ok(db.query_row(
                    "SELECT state='settled' AND outcome_status IS 429 AND settled_cost_micros IS 0 AND estimated=0 AND provider_request_id IS NULL AND generation_no_charge=1,
                            outcome_reason IS 'RateLimited', outcome_status IS NOT NULL,
                            state='settled' AND outcome_status IS 404 AND settled_cost_micros IS 0 AND estimated=0 AND provider_request_id IS NULL
                            AND outcome_reason IN ('NoProviderWithinPrice','UnsupportedParameters','ParameterCombinationRejected')
                     FROM admission_starts WHERE start_id=?",
                    [previous],|r|Ok((r.get::<_,bool>(0)?,r.get::<_,bool>(1)?,r.get::<_,bool>(2)?,r.get::<_,bool>(3)?))
                ).optional()?.unwrap_or((false,false,false,false)))).unwrap_or((false,false,false,false));
                let retry_safe=sealed_zero_rejection && ordinary_rate_limit;
                if !retry_safe || ordinal>=NATIVE_SEND_LIMIT || cancel.is_cancelled() {
                    if retry_safe && ordinal>=NATIVE_SEND_LIMIT && let TransportError::Failure {message,..}=&mut error {
                        message.push_str(" Four provider sends were rejected without a charge. [w] Wait and retry (recommended); [m] Choose another model; [Esc] Cancel.");
                    }
                    let cancelled = cancel.is_cancelled() || matches!(error, TransportError::Cancelled);
                    if cancelled {
                        error = TransportError::Cancelled;
                    }
                    let disposition = match owner.store.call({
                        let start = start_id.clone();
                        move |db| squad_store::accounting::native_failure_outcome(db, &start)
                    }) {
                        // A typed pre-wire refusal is authoritative even if the
                        // accounting row cannot be read to classify a wire.
                        _ if matches!(error,
                            TransportError::AdmissionRefused { .. }
                            | TransportError::ContestApprovalExceeded { .. }
                            | TransportError::RequestNotSent) => None,
                        // A sealed zero 404 routing refusal is a definite, free failure.
                        Ok(_) if routing_zero && !cancelled && matches!(error, TransportError::Failure { .. }) =>
                            Some(squad_agents::openrouter::NativeFailureDisposition::DefiniteFailure),
                        Ok(Some(squad_store::accounting::NativeFailureOutcome::Unconfirmed)) | Err(_) =>
                            Some(squad_agents::openrouter::NativeFailureDisposition::OutcomeUnknown),
                        // Ordinary HTTP rejections already carry their complete status.
                        // A stream interruption needs the writer's positive closure proof.
                        Ok(Some(squad_store::accounting::NativeFailureOutcome::Definite))
                            if !cancelled && ((!http_rejection && matches!(error, TransportError::Failure { .. }))
                                || matches!(error, TransportError::Disconnected
                                | TransportError::Network | TransportError::MalformedEvent
                                | TransportError::EmptyResponse(_)
                                | TransportError::Deadline | TransportError::IdleTimeout
                                | TransportError::FirstTokenTimeout { .. })) =>
                            Some(squad_agents::openrouter::NativeFailureDisposition::DefiniteFailure),
                        Ok(None) if !sealed_zero_rejection =>
                            Some(squad_agents::openrouter::NativeFailureDisposition::OutcomeUnknown),
                        _ => None,
                    };
                    if let Some(disposition) = disposition {
                        error = TransportError::NativeFailure { disposition, cause: Box::new(error) };
                    }
                    state.record_failure(!cancelled);
                    yield StreamEvent::AttemptFailed {attempt:1,error};
                    return;
                }
                let grant_next=grant.clone();let request_next=request.as_ref().clone();let run_next=run_id.clone();
                let policy=owner.policy_snapshot();
                let context=NativeSendContext { continuation: Some(state.ownership.0), contest_threshold_usd: owner.contest_threshold_usd };
                let next=owner.store.call(move|db| {
                    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    let mut run=RunBudget {id:run_next};
                    let decision=decide_owned_native_send_in(&tx,&mut run,&grant_next,request_next,&policy,None,context);
                    checkpoint("native_send.before_commit");
                    tx.commit()?;
                    checkpoint("native_send.after_commit");
                    Ok(decision)
                });
                match next {
                    Ok(NativeSendDecision::Run(next))=>{
                        ordinal=next.ordinal;start_id=next.permit.id.clone();
                        state.inner=Some(owner.stream_with_native_pacing(next.permit,&client,cancel.clone(),pacing.begin_scope(ordinal)));
                    },
                    Ok(NativeSendDecision::NeedsApproval {review,..})=>{
                        state.retain_for_review();
                        yield StreamEvent::AttemptFailed {attempt:1,error:TransportError::AdmissionRefused {code:Refusal::ApprovalRequired.public_code(),message:Refusal::ApprovalRequired.message().into(),receipt_id:Some(review.id)}};
                        return;
                    },
                    Ok(NativeSendDecision::Refuse(reason))=>{
                        state.record_failure(true);
                        yield StreamEvent::AttemptFailed {attempt:1,error:super::dispatch_owner::refused(reason,None)};
                        return;
                    },
                    Err(_)=>{
                        yield StreamEvent::AttemptFailed {attempt:1,error:TransportError::AccountingFailed {message:"The prior send could not be durably acknowledged. [r] Reconcile billing (recommended); [m] Choose another model after recovery; [Esc] Cancel.".into()}};
                        return;
                    },
                }
            }
        })
    }
}

/// Install one owned, durable run budget for every native logical generation.
/// The sender consumes this handle; later stages cannot open a fresh allowance.
impl AdmissionOwner {
    pub(crate) fn with_native_contest_threshold(mut self, threshold_usd: f64) -> Self {
        self.contest_threshold_usd = Some(threshold_usd);
        self
    }

    pub fn native_generation_sender(
        &self,
        run: RunBudget,
    ) -> std::sync::Arc<dyn squad_agents::accounting::NativeGenerationSender> {
        std::sync::Arc::new(CoreNativeGenerationSender {
            owner: self.clone(),
            run: std::sync::Arc::new(std::sync::Mutex::new(run)),
        })
    }
}
struct CoreNativeGenerationSender {
    owner: AdmissionOwner,
    run: std::sync::Arc<std::sync::Mutex<RunBudget>>,
}
impl squad_agents::accounting::NativeGenerationSender for CoreNativeGenerationSender {
    fn supports(&self, _grant: &ExecutionGrant) -> bool {
        true
    }
    fn stream(
        &self,
        client: OpenRouterClient,
        request: ChatRequest,
        grant: ExecutionGrant,
        cancel: CancellationToken,
        deadline: Option<tokio::time::Instant>,
    ) -> EventStream {
        use futures::StreamExt;
        use squad_agents::openrouter::{StreamEvent, TransportError};
        let owner = self.owner.clone();
        let run = self.run.clone();
        Box::pin(async_stream::stream! {
            if cancel.is_cancelled() {
                yield StreamEvent::AttemptFailed {attempt:1,error:TransportError::Cancelled};return;
            }
            let policy=owner.policy_snapshot();let current=grant.clone();
            let context=NativeSendContext { contest_threshold_usd: owner.contest_threshold_usd, ..Default::default() };
            let decision=owner.store.call(move|db| {
                let tx=db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                // Lock only inside this serialized writer operation; never hold
                // the budget lock while waiting for another Store callback.
                let mut run=run.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let original=GenerationHold::load(&tx,&current,chrono::Utc::now()).ok()
                    .and_then(|hold|hold.prepaid().map(|scope|scope.run_id().to_owned()));
                let mut prepaid=original.map(|id|RunBudget{id});
                let decision=decide_owned_native_send_in(&tx,prepaid.as_mut().unwrap_or(&mut run),&current,request,&policy,None,context);
                checkpoint("native_send.before_commit");tx.commit()?;checkpoint("native_send.after_commit");
                Ok(decision)
            });
            match decision {
                Ok(NativeSendDecision::Run(mut send))=>{
                    // A caller cutoff is distinct from a generation deadline,
                    // which retains legitimate tournament cooldown credit.
                    send.strict_deadline=match (send.strict_deadline,deadline) {
                        (Some(a),Some(b))=>Some(a.min(b)),
                        (a,b)=>a.or(b),
                    };
                    let mut stream=send.start_provider(&owner,&client,cancel);
                    while let Some(event)=stream.next().await {yield event;}
                },
                Ok(NativeSendDecision::NeedsApproval {review,..})=>{
                    // Keep the proven-unsent generation available for the
                    // exact review token. Normal cancellation releases it.
                    yield StreamEvent::AttemptFailed {attempt:1,error:TransportError::AdmissionRefused {code:Refusal::ApprovalRequired.public_code(),message:Refusal::ApprovalRequired.message().into(),receipt_id:Some(review.id)}};
                },
                Ok(NativeSendDecision::Refuse(reason))=>{
                        yield StreamEvent::AttemptFailed {attempt:1,error:super::dispatch_owner::refused(reason,None)};
                },
                Err(_)=>{
                        yield StreamEvent::AttemptFailed {attempt:1,error:TransportError::AccountingFailed {message:"The native send was not admitted. [r] Reopen for recovery (recommended); [b] Reconcile billing; [Esc] Cancel.".into()}};
                },
            }
        })
    }
}

#[cfg(test)]
#[path = "native_pacing_clock_tests.rs"]
mod pacing_clock_tests;
