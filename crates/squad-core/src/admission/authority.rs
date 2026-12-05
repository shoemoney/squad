//! Durable authority for funding jobs and transferring their holds into starts.
use super::*;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::collections::BTreeMap;
#[path = "dispatch_owner.rs"]
mod dispatch_owner;
#[cfg(test)]
#[path = "authority_tests.rs"]
mod tests;
pub use dispatch_owner::AdmissionOwner;
#[path = "authority_nonstream.rs"]
mod nonstream;
#[path = "owned_job_stream.rs"]
mod owned_job_stream;
pub use nonstream::ProviderStartError;
#[path = "native_sends.rs"]
pub(super) mod native_sends;
pub use native_sends::*;

/// A whole-run ceiling. Reopening an identity never replenishes its allowance.
#[derive(Debug)]
pub struct RunBudget {
    id: String,
}
impl RunBudget {
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn resume_in(tx: &Transaction<'_>, id: &str) -> Result<Self, Refusal> {
        active(tx)?;
        let ceiling: Option<i64> = tx
            .query_row(
                "SELECT ceiling_micros FROM admission_runs WHERE run_id=?",
                [id],
                |row| row.get(0),
            )
            .map_err(storage)?;
        Self::open_in(tx, id, ceiling.map(|value| value as u64))
    }

    /// Create/resume the run within the caller's existing commit.
    pub fn open_in(
        tx: &Transaction<'_>,
        id: &str,
        ceiling: Option<MicroUsd>,
    ) -> Result<Self, Refusal> {
        active(tx)?;
        if id.is_empty() || ceiling.is_some_and(|v| v > MAX_AMOUNT) {
            return Err(Refusal::InvalidAmount);
        }
        tx.execute("INSERT OR IGNORE INTO admission_runs(run_id,ceiling_micros,debited_micros) VALUES(?,?,0)",params![id,ceiling.map(|v|v as i64)]).map_err(storage)?;
        let saved: Option<i64> = tx
            .query_row(
                "SELECT ceiling_micros FROM admission_runs WHERE run_id=?",
                [id],
                |r| r.get(0),
            )
            .map_err(storage)?;
        if saved != ceiling.map(|v| v as i64) {
            return Err(Refusal::CallerCeilingExceeded);
        }
        Ok(Self { id: id.into() })
    }
    /// Create or resume one durable run; a different ceiling needs a new user action.
    pub fn open(db: &mut Connection, id: &str, ceiling: Option<MicroUsd>) -> Result<Self, Refusal> {
        active(db)?;
        if id.is_empty() || ceiling.is_some_and(|v| v > MAX_AMOUNT) {
            return Err(Refusal::InvalidAmount);
        }
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        tx.execute("INSERT OR IGNORE INTO admission_runs(run_id,ceiling_micros,debited_micros) VALUES (?,?,0)", params![id,ceiling.map(|v|v as i64)]).map_err(storage)?;
        let saved: Option<i64> = tx
            .query_row(
                "SELECT ceiling_micros FROM admission_runs WHERE run_id=?",
                [id],
                |r| r.get(0),
            )
            .map_err(storage)?;
        if saved != ceiling.map(|v| v as i64) {
            return Err(Refusal::CallerCeilingExceeded);
        }
        checkpoint("admission.run_open");
        tx.commit().map_err(storage)?;
        Ok(Self { id: id.into() })
    }
    /// Read the remaining whole-run authority, including previously funded stages.
    pub fn remaining(&self, db: &Connection) -> Result<Option<MicroUsd>, Refusal> {
        self.remaining_with_credit(db, 0)
    }

    /// Exclude only the part of the debit this operation will replace.
    /// Preserve receipt overage until after removing that covered amount.
    fn remaining_with_credit(
        &self,
        db: &Connection,
        credit: MicroUsd,
    ) -> Result<Option<MicroUsd>, Refusal> {
        let (cap, used): (Option<i64>, i64) = db
            .query_row(
                "SELECT ceiling_micros,debited_micros FROM admission_runs WHERE run_id=?",
                [&self.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(storage)?;
        let uncovered = u64::try_from(used)
            .ok()
            .and_then(|debit| debit.checked_sub(credit))
            .ok_or(Refusal::InvalidDailyState)?;
        cap.map(|limit| {
            u64::try_from(limit)
                .map(|limit| limit.saturating_sub(uncovered))
                .map_err(|_| Refusal::InvalidDailyState)
        })
        .transpose()
    }
}

/// A complete job, including every invocation the displayed amount funds.
#[derive(Debug, Clone)]
pub struct JobContract {
    calls: Vec<DispatchContract>,
    quote: Quote,
}
impl JobContract {
    /// Sum complete current dispatch contracts; duplicate attempt scopes are invalid.
    pub fn build(calls: Vec<DispatchContract>) -> Result<Self, Refusal> {
        let first = calls.first().ok_or(Refusal::InvalidQuote)?;
        let mut material = BTreeMap::new();
        let mut amount = 0u64;
        for call in &calls {
            if call.job_id() != first.job_id()
                || material
                    .insert(call.scope(), call.quote().fingerprint())
                    .is_some()
            {
                return Err(Refusal::InvalidQuote);
            }
            amount = amount
                .checked_add(call.quote().upper_bound_micros())
                .filter(|v| *v <= MAX_AMOUNT)
                .ok_or(Refusal::AmountOverflow)?;
        }
        let quote = Quote::new(
            &material,
            amount,
            if amount == 0 {
                PriceClass::Free
            } else {
                PriceClass::Paid
            },
        )?;
        Ok(Self { calls, quote })
    }
    /// Restore already-funded exact contracts without granting another approval
    /// or debiting the whole-run ceiling again. Each invocation still requires
    /// its own admission and final-send check.
    pub fn funded(self, db: &Connection, run_id: &str) -> Result<FundedJob, Refusal> {
        active(db)?;
        let first = self.calls.first().ok_or(Refusal::InvalidQuote)?;
        let (fingerprint, amount, members): (String, i64, String) = db.query_row(
            "SELECT fingerprint,amount_micros,contracts_json FROM admission_jobs WHERE run_id=? AND job_id=?",
            params![run_id, first.job_id()], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
        ).map_err(storage)?;
        let expected: BTreeMap<_, _> = self
            .calls
            .iter()
            .map(|c| (c.scope(), c.quote().fingerprint()))
            .collect();
        if fingerprint != self.quote.fingerprint
            || amount != self.quote.upper_bound_micros as i64
            || serde_json::from_str::<serde_json::Value>(&members)
                .map_err(|_| Refusal::InvalidQuote)?
                != serde_json::to_value(expected).map_err(|_| Refusal::InvalidQuote)?
        {
            return Err(Refusal::InvalidQuote);
        }
        let job_id = first.job_id().to_owned();
        Ok(FundedJob {
            run_id: run_id.into(),
            job_id,
            calls: self.calls,
            fingerprint,
        })
    }
    /// Exact whole-job quote for display; callers cannot deserialize or construct it.
    pub fn quote(&self) -> &Quote {
        &self.quote
    }
    fn rebuild(self, db: &Connection) -> Result<Self, Refusal> {
        Self::build(
            self.calls
                .into_iter()
                .map(|c| c.rebuild(db))
                .collect::<Result<Vec<_>, _>>()?,
        )
    }
}

/// Move-only authenticated funding for a bounded sequence of physical starts.
/// Restoring it cannot replay a consumed scope or authorize a changed quote.
#[derive(Debug)]
pub struct FundedJob {
    run_id: String,
    job_id: String,
    calls: Vec<DispatchContract>,
    fingerprint: String,
}

/// Initial funding and invocation transfer are deliberately different operations.
#[derive(Debug)]
pub enum AdmissionRequest {
    Job(JobContract),
    Invocation(DispatchContract),
}
/// Configuration limits. Ledger balances and covered holds are never caller inputs.
#[derive(Debug, Clone)]
pub struct AdmissionPolicy {
    pub daily_limit_micros: MicroUsd,
    pub confirmation_threshold_micros: MicroUsd,
    pub force_review: bool,
}
/// Opaque receipt of a stored explicit acceptance. It is consumed once.
/// ```compile_fail
/// use squad_core::admission::ApprovalToken;
/// let forged = ApprovalToken { id: "not a stored acceptance".into() };
/// ```
#[derive(Debug)]
pub struct ApprovalToken {
    id: String,
}
impl ApprovalToken {
    /// Persist this receipt identity, rather than a reusable approval boolean.
    pub fn receipt_id(&self) -> &str {
        &self.id
    }
}
/// An exact review action returned by admission, never a caller-created quote.
#[derive(Debug)]
pub struct ReviewQuote {
    id: String,
    quote: Quote,
}
impl ReviewQuote {
    pub fn receipt_id(&self) -> &str {
        &self.id
    }
    pub fn quote(&self) -> &Quote {
        &self.quote
    }
    /// Record the person's acceptance of precisely this review. `--yes` calls
    /// this once for the current review, rather than retaining a reusable flag.
    pub fn accept(self, db: &Connection) -> Result<ApprovalToken, Refusal> {
        active(db)?;
        let changed=db.execute("UPDATE admission_approvals SET accepted=1 WHERE approval_id=? AND consumed=0 AND accepted=0",[&self.id]).map_err(storage)?;
        if changed != 1 {
            return Err(Refusal::InvalidQuote);
        }
        lookup_approval(db, &self.id)
    }
}
/// Recoverable platform error. Details contain only the opaque receipt identity,
/// never caller-supplied quote material or a price-class assertion.
pub fn review_recovery(receipt_id: &str) -> squad_protocol::RecoveryDecision {
    use squad_protocol::{RecoveryAction, RecoveryOption};
    squad_protocol::RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "r".into(),
                label: "Review exact quote (recommended)".into(),
                selected: true,
                action: RecoveryAction::Edit,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "m".into(),
                label: "Choose cheaper or free models".into(),
                selected: false,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "Esc".into(),
                label: "Cancel and keep saved work".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
        ],
        details: serde_json::json!({"receiptId":receipt_id}),
    }
}
/// Restore authority only by looking up an actual stored acceptance.
pub fn lookup_approval(db: &Connection, id: &str) -> Result<ApprovalToken, Refusal> {
    active(db)?;
    let valid:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_approvals WHERE approval_id=? AND accepted=1 AND consumed=0)",[id],|r|r.get(0)).map_err(storage)?;
    if !valid {
        return Err(Refusal::InvalidQuote);
    }
    Ok(ApprovalToken { id: id.into() })
}
/// Restore a pending review for display after reopening. This is not approval;
/// only the platform's explicit approval action may call its consuming accept.
pub fn lookup_review(db: &Connection, id: &str) -> Result<ReviewQuote, Refusal> {
    active(db)?;
    let (fingerprint,amount,class):(String,i64,String)=db.query_row("SELECT fingerprint,quote_micros,price_class FROM admission_approvals WHERE approval_id=? AND accepted=0 AND consumed=0",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(storage)?;
    let amount = u64::try_from(amount).map_err(|_| Refusal::InvalidQuote)?;
    let price_class = match class.as_str() {
        "free" if amount == 0 => PriceClass::Free,
        "paid" if amount > 0 => PriceClass::Paid,
        _ => return Err(Refusal::InvalidQuote),
    };
    if fingerprint.len() != 64 || !fingerprint.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(Refusal::InvalidQuote);
    }
    Ok(ReviewQuote {
        id: id.into(),
        quote: Quote {
            fingerprint,
            upper_bound_micros: amount,
            price_class,
        },
    })
}
/// An opaque owned reference to the job's real, same-quote hold.
#[derive(Debug)]
pub struct HoldRef {
    run: String,
    job: String,
    fingerprint: String,
}
impl HoldRef {
    pub fn lookup(db: &Connection, run: &RunBudget, job: &str) -> Result<Self, Refusal> {
        let fingerprint = db
            .query_row(
                "SELECT fingerprint FROM admission_jobs WHERE run_id=? AND job_id=?",
                params![run.id, job],
                |r| r.get(0),
            )
            .map_err(storage)?;
        Ok(Self {
            run: run.id.clone(),
            job: job.into(),
            fingerprint,
        })
    }
}
/// A committed one-use capability. It cannot be constructed, cloned or restored
/// from JSON. Only an invocation permit can start provider I/O.
///
/// A raw permit does not own a Store, so dropping it cannot release durable
/// funding. Before discarding an unstarted invocation, copy `start_id()`, drop
/// the permit, then call `abandon_prepared(&mut db, &id)` (or run that operation
/// through `Store::call`). The operation is idempotent and refuses a sent call.
/// Use `abandon_job` to release the job's other unused funding when ending it.
/// Once handed to `AdmissionOwner::stream`, the stream owns drop cleanup;
/// call `flush_cleanup()` outside any Store writer operation to await it.
/// ```compile_fail
/// use squad_core::admission::RunPermit;
/// fn duplicate(permit: RunPermit) { let copy = permit.clone(); }
/// ```
/// ```compile_fail
/// use squad_core::admission::RunPermit;
/// let forged = RunPermit { id: "forged".into(), contract: None, quote: todo!() };
/// ```
#[must_use]
#[derive(Debug)]
pub struct RunPermit {
    id: String,
    contract: Option<Box<DispatchContract>>,
    quote: Quote,
    binding: Option<Box<squad_protocol::ExecutionGrant>>,
    native: Option<Box<squad_protocol::ExecutionGrant>>,
}
impl RunPermit {
    pub fn quote(&self) -> &Quote {
        &self.quote
    }
    /// A prepared identity may be used for recovery, never as approval by itself.
    pub fn start_id(&self) -> Option<&str> {
        self.contract.as_ref().map(|_| self.id.as_str())
    }
    /// Bind the actual leased work. Its fence is checked again in the send transaction.
    pub fn bind_work(mut self, grant: squad_protocol::ExecutionGrant) -> Result<Self, Refusal> {
        let contract = self.contract.as_ref().ok_or(Refusal::InvalidQuote)?;
        if !contract.authorizes_work(&grant, contract.inherited_run_id()) {
            return Err(Refusal::InvalidQuote);
        }
        self.binding = Some(Box::new(grant));
        Ok(self)
    }
    /// Checks run at the actual POST through the owned store, after any cooldown.
    pub fn start_provider(
        self,
        owner: &AdmissionOwner,
        client: &squad_agents::openrouter::OpenRouterClient,
        cancel: tokio_util::sync::CancellationToken,
    ) -> Result<squad_agents::openrouter::EventStream, Refusal> {
        if self
            .contract
            .as_ref()
            .is_none_or(|contract| !contract.is_streaming())
        {
            return Err(Refusal::InvalidQuote);
        }
        Ok(owner.stream(self, client, cancel))
    }
}
/// The only three financial outcomes. Review never authorizes a provider call.
#[must_use]
#[derive(Debug)]
pub enum AdmissionDecision {
    Run(RunPermit),
    NeedsApproval {
        review: ReviewQuote,
        reason: ApprovalReason,
    },
    Refuse(Refusal),
}
fn storage(_: rusqlite::Error) -> Refusal {
    Refusal::InvalidDailyState
}
fn checkpoint(stage: &str) {
    #[cfg(test)]
    if std::env::var("SQUAD_ADMISSION_KILL_AT").as_deref() == Ok(stage) {
        std::process::exit(73);
    }
    let _ = stage;
}
/// Pricing-only read. This creates neither approval receipts nor authority and
/// makes no promise about affordability; it is safe on a read-only connection.
pub fn quote_only(db: &Connection, request: &AdmissionRequest) -> Result<Quote, Refusal> {
    match request {
        AdmissionRequest::Invocation(c) => Ok(c.rebuild(db)?.quote().clone()),
        AdmissionRequest::Job(j) => Ok(JobContract::build(
            j.calls
                .iter()
                .map(|c| c.rebuild(db))
                .collect::<Result<Vec<_>, _>>()?,
        )?
        .quote),
    }
}
#[derive(Debug)]
enum GateDecision {
    Allowed,
    Refused {
        reason: Refusal,
        receipt_id: Option<String>,
    },
}
fn send_gate(
    db: &mut Connection,
    id: &str,
    expected: &DispatchContract,
    policy: &AdmissionPolicy,
    binding: Option<&squad_protocol::ExecutionGrant>,
) -> Result<GateDecision, Refusal> {
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    send_gate_on_day(db, id, expected, policy, binding, &day)
}
fn send_gate_on_day(
    db: &mut Connection,
    id: &str,
    expected: &DispatchContract,
    policy: &AdmissionPolicy,
    binding: Option<&squad_protocol::ExecutionGrant>,
    billing_day: &str,
) -> Result<GateDecision, Refusal> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(storage)?;
    let outcome = gate_start_in(&tx, id, expected, policy, binding, billing_day)?;
    checkpoint("send.before_commit");
    tx.commit().map_err(storage)?;
    checkpoint("send.after_commit");
    Ok(outcome)
}
fn abandon_refused_permit(tx: &Transaction<'_>, id: &str, reason: Refusal) -> Result<(), Refusal> {
    tx.execute_batch("SAVEPOINT refused_permit_cleanup")
        .map_err(storage)?;
    if let Err(cleanup) = super::abandon_prepared_in(tx, id) {
        tracing::error!(
            start_id = id,
            ?reason,
            ?cleanup,
            "Refused permit cleanup failed"
        );
        tx.execute_batch("ROLLBACK TO refused_permit_cleanup")
            .map_err(storage)?;
    }
    tx.execute_batch("RELEASE refused_permit_cleanup")
        .map_err(storage)
}

fn gate_start_in(
    tx: &Transaction<'_>,
    id: &str,
    expected: &DispatchContract,
    policy: &AdmissionPolicy,
    binding: Option<&squad_protocol::ExecutionGrant>,
    billing_day: &str,
) -> Result<GateDecision, Refusal> {
    let row:Option<(String,String,String,String,i64,String,bool)>=tx.query_row("SELECT run_id,job_id,fingerprint,day,amount_micros,state,approved FROM admission_starts WHERE start_id=?",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).optional().map_err(storage)?;
    let Some((run, job, fingerprint, old_day, amount, state, approved)) = row else {
        return Ok(GateDecision::Refused {
            reason: Refusal::InvalidQuote,
            receipt_id: None,
        });
    };
    if state != "prepared" {
        return Ok(GateDecision::Refused {
            reason: Refusal::PermitConsumed,
            receipt_id: None,
        });
    }
    let refusal = |reason: Refusal| -> Result<GateDecision, Refusal> {
        abandon_refused_permit(tx, id, reason)?;
        Ok(GateDecision::Refused {
            reason,
            receipt_id: None,
        })
    };
    if let Err(reason) = active(tx) {
        return refusal(reason);
    }
    if fingerprint != expected.quote().fingerprint() || job != expected.job_id() {
        return refusal(Refusal::InvalidQuote);
    }
    if expected
        .inherited_run_id()
        .is_some_and(|origin| origin != run)
        || expected.origin_work().is_some_and(|origin| origin != job)
    {
        return refusal(Refusal::InvalidQuote);
    }
    let native: bool = tx
        .query_row(
            "SELECT generation_work_id IS NOT NULL FROM admission_starts WHERE start_id=?",
            [id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    let confirmation = if native {
        match native_sends::confirmation_for_prepared_send(tx, id) {
            Ok(confirmation) => confirmation,
            Err(reason) => return refusal(reason),
        }
    } else {
        ConfirmationCheck::AtQuote
    };
    let current = match expected.rebuild(tx) {
        Ok(c) => c,
        Err(r) => return refusal(r),
    };
    let changed = current.quote() != expected.quote();
    let (job_day, held, choice): (String, i64, String) = tx
        .query_row(
            "SELECT day,held_micros,choice FROM admission_jobs WHERE run_id=? AND job_id=?",
            params![run, job],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(storage)?;
    let daily =
        squad_store::accounting::daily(tx, billing_day).map_err(|_| Refusal::InvalidDailyState)?;
    let limit = squad_store::accounting::effective_daily_max(
        tx,
        billing_day,
        i64::try_from(policy.daily_limit_micros).map_err(|_| Refusal::AmountOverflow)?,
    )
    .map_err(|_| Refusal::InvalidDailyState)?;
    let replacement_credit = if changed {
        u64::try_from(held).map_err(|_| Refusal::InvalidDailyState)?
    } else {
        0
    };
    let caller_credit = u64::try_from(amount)
        .ok()
        .and_then(|amount| amount.checked_add(replacement_credit))
        .ok_or(Refusal::InvalidDailyState)?;
    let remaining = RunBudget { id: run.clone() }.remaining_with_credit(tx, caller_credit)?;
    let replace_credit = if changed && job_day == billing_day {
        held
    } else {
        0
    };
    let reserved = daily
        .reserved_micros
        .checked_sub(replace_credit)
        .filter(|v| *v >= 0)
        .ok_or(Refusal::InvalidDailyState)?;
    let decision = evaluate_policy(AdmissionInput {
        confirmation,
        upper_bound_micros: current.quote().upper_bound_micros(),
        confirmation_threshold_micros: policy.confirmation_threshold_micros,
        force_review: policy.force_review,
        daily: DailyLimitState {
            spent_micros: daily.spent_micros as u64,
            reserved_micros: reserved as u64,
            limit_micros: limit as u64,
            covered_reservation_micros: if old_day == billing_day {
                amount as u64
            } else {
                0
            },
        },
        recorded_price_class: expected.recorded_choice().unwrap_or(match choice.as_str() {
            "paid" => PriceClassChoice::Paid,
            "free" => PriceClassChoice::Free,
            _ => PriceClassChoice::Unknown,
        }),
        quote: current.quote(),
        approval: if approved {
            Approval::Accepted {
                quote: expected.quote(),
                unused_micros: amount as u64,
            }
        } else {
            Approval::None
        },
        caller_ceiling_micros: remaining,
    });
    let needs = match decision {
        PolicyDecision::Refuse(reason) => return refusal(reason),
        PolicyDecision::NeedsApproval { reason, .. } => Some(reason),
        PolicyDecision::Run(_) => changed.then_some(ApprovalReason::ChangedQuote),
    };
    if let Some(reason) = needs {
        let budget = RunBudget { id: run };
        let outcome = review(tx, &budget, &job, current.quote().clone(), reason)?;
        let receipt_id = match outcome {
            AdmissionDecision::NeedsApproval { review, .. } => Some(review.id),
            _ => None,
        };
        abandon_refused_permit(tx, id, Refusal::ApprovalRequired)?;
        return Ok(GateDecision::Refused {
            reason: Refusal::ApprovalRequired,
            receipt_id,
        });
    }
    if let Some(grant) = binding {
        if !current.authorizes_work(grant, Some(&run)) {
            return refusal(Refusal::InvalidQuote);
        }
        let live = squad_store::work::check_fence(
            tx,
            grant.work.work_id,
            &grant.owner,
            grant.work.attempt,
            grant.fence,
            grant.epoch,
            chrono::Utc::now(),
        );
        let template = squad_store::work::template(tx, grant.work.work_id);
        if !matches!(live,Ok(ref work) if work==&grant.work)
            || !matches!(template,Ok(Some((_,ref binding))) if binding==&grant.binding)
        {
            return refusal(Refusal::StaleWork);
        }
    }
    if old_day != billing_day {
        squad_store::accounting::release_daily(tx, &old_day, amount)
            .map_err(|_| Refusal::InvalidDailyState)?;
        checkpoint("send.release_old_day");
        reserve(tx, billing_day, amount as u64)?;
        tx.execute(
            "UPDATE admission_starts SET day=? WHERE start_id=?",
            params![billing_day, id],
        )
        .map_err(storage)?;
        checkpoint("send.transfer_day");
    }
    if let Some(grant) = binding {
        // Persist only the authenticated lineage facts, never the request body.
        if let Some(origin) = current.origin_fact() {
            tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.admissionOrigin',json(?)) WHERE work_id=?",params![origin.to_string(),grant.work.work_id.to_string()]).map_err(storage)?;
        }
        // The legacy ledger adopts this already-funded hold; it never reserves it again.
        squad_store::accounting::adopt_admission_start(
            tx,
            id,
            grant,
            chrono::Utc::now(),
            current.input_tokens(),
            current.price_ceiling(),
        )
        .map_err(|_| Refusal::StaleWork)?;
        checkpoint("send.adopt_work");
    }
    tx.execute(
        "INSERT OR IGNORE INTO spend_daily VALUES (?,0,0,0)",
        [billing_day],
    )
    .map_err(storage)?;
    let unknown = squad_store::accounting::daily(tx, billing_day)
        .map_err(|_| Refusal::InvalidDailyState)?
        .unknown_calls
        .checked_add(1)
        .ok_or(Refusal::AmountOverflow)?;
    tx.execute(
        "UPDATE spend_daily SET unknown_calls=? WHERE day=?",
        params![unknown, billing_day],
    )
    .map_err(storage)?;
    checkpoint("send.unknown");
    if tx.execute("UPDATE admission_starts SET state='sending',sent_at=? WHERE start_id=? AND state='prepared'",params![chrono::Utc::now().to_rfc3339(),id]).map_err(storage)?!=1 {return Err(Refusal::InvalidQuote);}
    if native {
        squad_store::accounting::mark_generation_send_started(tx, id, chrono::Utc::now())
            .map_err(|_| Refusal::StaleWork)?;
    }
    checkpoint("send.mark_sending");
    Ok(GateDecision::Allowed)
}
fn active(db: &Connection) -> Result<(), Refusal> {
    let retired: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM session_lifecycle WHERE singleton=1 AND deleted=1)",
            [],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if retired {
        Err(Refusal::SessionRetired)
    } else {
        Ok(())
    }
}

/// Atomically rebuild the current contract, check every hard limit, consume
/// exact approval, and fund or transfer a real hold. No copied ledger snapshot,
/// reusable caller cap, arbitrary accepted quote or naked hold enters this API.
pub fn decide_admission(
    db: &mut Connection,
    run: &mut RunBudget,
    request: AdmissionRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
) -> AdmissionDecision {
    match decide_on_day(
        db,
        run,
        request,
        policy,
        approval,
        &chrono::Local::now().format("%Y-%m-%d").to_string(),
    ) {
        Ok(v) => v,
        Err(e) => AdmissionDecision::Refuse(e),
    }
}
fn decide_on_day(
    db: &mut Connection,
    run: &mut RunBudget,
    request: AdmissionRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
    day: &str,
) -> Result<AdmissionDecision, Refusal> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(storage)?;
    let outcome = decide_on_day_in(&tx, run, request, policy, approval, day)?;
    checkpoint("admission.before_commit");
    tx.commit().map_err(storage)?;
    checkpoint("admission.after_commit");
    Ok(outcome)
}
/// Join the caller's existing writable commit. A returned permit cannot send
/// until that commit is visible to its AdmissionOwner's actual-send gate.
pub fn decide_admission_in(
    tx: &Transaction<'_>,
    run: &mut RunBudget,
    request: AdmissionRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
) -> AdmissionDecision {
    if tx.execute_batch("SAVEPOINT squad_admission").is_err() {
        return AdmissionDecision::Refuse(Refusal::InvalidDailyState);
    }
    let result = decide_on_day_in(
        tx,
        run,
        request,
        policy,
        approval,
        &chrono::Local::now().format("%Y-%m-%d").to_string(),
    );
    if result.is_err() && tx.execute_batch("ROLLBACK TO squad_admission").is_err() {
        return AdmissionDecision::Refuse(Refusal::InvalidDailyState);
    }
    if tx.execute_batch("RELEASE squad_admission").is_err() {
        return AdmissionDecision::Refuse(Refusal::InvalidDailyState);
    }
    match result {
        Ok(d) => d,
        Err(r) => AdmissionDecision::Refuse(r),
    }
}
fn decide_on_day_in(
    tx: &Transaction<'_>,
    run: &mut RunBudget,
    request: AdmissionRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
    day: &str,
) -> Result<AdmissionDecision, Refusal> {
    active(tx)?;
    let request = match request {
        AdmissionRequest::Job(j) => AdmissionRequest::Job(j.rebuild(tx)?),
        AdmissionRequest::Invocation(c) => AdmissionRequest::Invocation(c.rebuild(tx)?),
    };
    let inherited_choice = match &request {
        AdmissionRequest::Job(j) => {
            for c in &j.calls {
                if c.inherited_run_id().is_some_and(|origin| origin != run.id) {
                    return Err(Refusal::InvalidQuote);
                }
            }
            if j.calls
                .iter()
                .any(|c| c.recorded_choice() == Some(PriceClassChoice::Free))
            {
                Some(PriceClassChoice::Free)
            } else {
                j.calls.iter().find_map(DispatchContract::recorded_choice)
            }
        }
        AdmissionRequest::Invocation(c) => {
            if c.inherited_run_id().is_some_and(|origin| origin != run.id) {
                return Err(Refusal::InvalidQuote);
            }
            c.recorded_choice()
        }
    };
    let paid_models = match &request {
        AdmissionRequest::Job(j) => j
            .calls
            .iter()
            .filter(|c| c.quote().price_class() == PriceClass::Paid)
            .map(|c| c.model().to_string())
            .collect::<Vec<_>>(),
        AdmissionRequest::Invocation(c) => vec![c.model().to_string()],
    };
    let (job, quote, bound, contracts, dispatch) = match request {
        AdmissionRequest::Job(j) => {
            let job = j
                .calls
                .first()
                .ok_or(Refusal::InvalidQuote)?
                .job_id()
                .to_string();
            let contracts = j
                .calls
                .iter()
                .map(|c| (c.scope().to_string(), c.quote().fingerprint().to_string()))
                .collect::<BTreeMap<_, _>>();
            (
                job,
                j.quote.clone(),
                j.quote.upper_bound_micros(),
                Some(contracts),
                None,
            )
        }
        AdmissionRequest::Invocation(c) => (
            c.job_id().to_string(),
            c.quote().clone(),
            c.quote().upper_bound_micros(),
            None,
            Some(c),
        ),
    };
    type SavedJob = (String, i64, i64, String, String, String, bool, i64);
    let existing:Option<SavedJob>=tx.query_row("SELECT fingerprint,amount_micros,remaining_micros,choice,day,contracts_json,approved,held_micros FROM admission_jobs WHERE run_id=? AND job_id=?",params![run.id,job],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?))).optional().map_err(storage)?;
    let original:Option<(String,i64,String)>=tx.query_row("SELECT original_fingerprint,original_amount_micros,original_choice FROM admission_jobs WHERE run_id=? AND job_id=?",params![run.id,job],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(storage)?;
    let mut covered = 0;
    let mut accepted = None;
    let mut unused = 0;
    let mut held = 0;
    let mut changed = false;
    if let Some(c) = dispatch.as_ref() {
        let saved = existing.as_ref().ok_or(Refusal::InvalidQuote)?;
        let hold = HoldRef::lookup(tx, run, &job)?;
        if hold.run != run.id || hold.job != job || hold.fingerprint != saved.0 {
            return Err(Refusal::InvalidQuote);
        }
        let members: BTreeMap<String, String> =
            serde_json::from_str(&saved.5).map_err(|_| Refusal::InvalidQuote)?;
        changed = members.get(c.scope()) != Some(&quote.fingerprint);
        if tx.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE run_id=? AND job_id=? AND scope=? AND state<>'abandoned')",params![run.id,job,c.scope()],|r|r.get::<_,bool>(0)).map_err(storage)? {return Err(Refusal::AcceptedQuoteExhausted);}
        if saved.4 == day {
            covered = saved.7 as u64;
        }
        unused = saved.2 as u64;
        held = saved.7 as u64;
        accepted = Some(Quote {
            fingerprint: if changed {
                saved.0.clone()
            } else {
                quote.fingerprint.clone()
            },
            upper_bound_micros: saved.1 as u64,
            price_class: if saved.1 == 0 {
                PriceClass::Free
            } else {
                PriceClass::Paid
            },
        });
        if !changed {
            accepted = saved.6.then(|| quote.clone());
        }
    } else if let Some(saved) = existing.as_ref() {
        if saved.0 == quote.fingerprint {
            return Err(Refusal::AcceptedQuoteExhausted);
        }
        changed = true;
        unused = saved.2 as u64;
        held = saved.7 as u64;
        if saved.4 == day {
            covered = held;
        }
        accepted = Some(Quote {
            fingerprint: saved.0.clone(),
            upper_bound_micros: saved.1 as u64,
            price_class: if saved.1 == 0 {
                PriceClass::Free
            } else {
                PriceClass::Paid
            },
        });
    }
    let caller_credit = if dispatch.is_some() && !changed {
        held.min(bound)
    } else {
        held
    };
    let remaining = run.remaining_with_credit(tx, caller_credit)?;
    let daily = squad_store::accounting::daily(tx, day).map_err(|_| Refusal::InvalidDailyState)?;
    let limit = squad_store::accounting::effective_daily_max(
        tx,
        day,
        i64::try_from(policy.daily_limit_micros).map_err(|_| Refusal::AmountOverflow)?,
    )
    .map_err(|_| Refusal::InvalidDailyState)? as u64;
    let choice = match inherited_choice {
        Some(choice) => choice,
        None => recorded_choice(
            tx,
            &job,
            existing.as_ref().map(|s| s.3.as_str()),
            &paid_models,
        )?,
    };
    let token_quote: Option<String> = if let Some(token) = approval.as_ref() {
        tx.query_row("SELECT fingerprint FROM admission_approvals WHERE approval_id=? AND run_id=? AND job_id=? AND accepted=1 AND consumed=0",params![token.id,run.id,job],|r|r.get(0)).optional().map_err(storage)?
    } else {
        None
    };
    let explicit = token_quote.as_deref() == Some(quote.fingerprint());
    let invalid_approval = approval.is_some() && token_quote.is_none();
    let mut approval_unused = unused;
    if let Some(old) = token_quote.filter(|old| old != quote.fingerprint()) {
        accepted = Some(Quote {
            fingerprint: old,
            upper_bound_micros: quote.upper_bound_micros,
            price_class: quote.price_class,
        });
        approval_unused = bound;
    }
    // A changed contract replaces its entire unused hold atomically. Ordinary
    // dispatch only transfers B and therefore still clamps its own-hold credit.
    let daily_reserved = if changed {
        (daily.reserved_micros as u64)
            .checked_sub(covered)
            .ok_or(Refusal::InvalidDailyState)?
    } else {
        daily.reserved_micros as u64
    };
    let decision = evaluate_policy(AdmissionInput {
        confirmation: ConfirmationCheck::AtQuote,
        upper_bound_micros: bound,
        confirmation_threshold_micros: policy.confirmation_threshold_micros,
        force_review: policy.force_review,
        daily: DailyLimitState {
            spent_micros: daily.spent_micros as u64,
            reserved_micros: daily_reserved,
            limit_micros: limit,
            covered_reservation_micros: if changed { 0 } else { covered },
        },
        recorded_price_class: choice,
        quote: &quote,
        approval: if explicit {
            Approval::CurrentQuote
        } else if let Some(q) = accepted.as_ref() {
            Approval::Accepted {
                quote: q,
                unused_micros: if dispatch.is_some() && !changed {
                    approval_unused.min(bound)
                } else {
                    approval_unused
                },
            }
        } else {
            Approval::None
        },
        caller_ceiling_micros: remaining,
    });
    match decision {
        PolicyDecision::Refuse(e) => Err(e),
        PolicyDecision::NeedsApproval { quote, reason } => {
            if invalid_approval {
                return Err(Refusal::InvalidQuote);
            }
            let outcome = review(tx, run, &job, quote, reason)?;
            Ok(outcome)
        }
        PolicyDecision::Run(policy_permit) => {
            if invalid_approval {
                return Err(Refusal::InvalidQuote);
            }
            if let Some(token) = approval
                && tx.execute("UPDATE admission_approvals SET consumed=1 WHERE approval_id=? AND consumed=0",[token.id]).map_err(storage)?!=1 {return Err(Refusal::InvalidQuote);}

            checkpoint("admission.approval");
            let id = uuid::Uuid::new_v4().to_string();
            if let Some(c) = dispatch.as_ref() {
                let saved = existing.as_ref().ok_or(Refusal::InvalidQuote)?;
                if changed {
                    refuse_prepared_replacement(tx, &run.id, &job)?;
                    // The old unused authority is replaced, never its consumed
                    // portion. Every other old scope needs a new contract now.
                    squad_store::accounting::release_daily(tx, &saved.4, saved.7)
                        .map_err(|_| Refusal::InvalidDailyState)?;
                    checkpoint("admission.invocation_release");
                    reserve(tx, day, bound)?;
                    checkpoint("admission.invocation_reserve");
                    let delta = bound as i64 - saved.7;
                    tx.execute(
                        "UPDATE admission_runs SET debited_micros=debited_micros+? WHERE run_id=?",
                        params![delta, run.id],
                    )
                    .map_err(storage)?;
                    checkpoint("admission.invocation_debit");
                    let members =
                        serde_json::to_string(&BTreeMap::from([(c.scope(), quote.fingerprint())]))
                            .map_err(|_| Refusal::InvalidQuote)?;
                    let amount = saved
                        .1
                        .checked_sub(saved.2)
                        .and_then(|n| n.checked_add(bound as i64))
                        .ok_or(Refusal::AmountOverflow)?;
                    tx.execute("UPDATE admission_jobs SET fingerprint=?,amount_micros=?,remaining_micros=?,held_micros=?,contracts_json=?,day=?,choice=?,approved=1 WHERE run_id=? AND job_id=?",params![quote.fingerprint,amount,bound as i64,bound as i64,members,day,if bound==0{"free"}else{"paid"},run.id,job]).map_err(storage)?;
                    checkpoint("admission.invocation_job");
                } else if bound > saved.2 as u64 {
                    return Err(Refusal::AcceptedQuoteExhausted);
                } else if saved.4 != day {
                    squad_store::accounting::release_daily(tx, &saved.4, (bound.min(held)) as i64)
                        .map_err(|_| Refusal::InvalidDailyState)?;
                    reserve(tx, day, bound.min(held))?;
                }
                let moved = if changed { bound } else { bound.min(held) };
                if !changed && moved < bound {
                    reserve(tx, day, bound - moved)?;
                    tx.execute(
                        "UPDATE admission_runs SET debited_micros=debited_micros+? WHERE run_id=?",
                        params![(bound - moved) as i64, run.id],
                    )
                    .map_err(storage)?;
                }
                tx.execute("UPDATE admission_jobs SET remaining_micros=remaining_micros-?,held_micros=held_micros-? WHERE run_id=? AND job_id=?",params![bound as i64,moved as i64,run.id,job]).map_err(storage)?;
                checkpoint("admission.job_remaining");
                tx.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,state,prepared_at,approved) VALUES (?,?,?,?,?,?,?,'prepared',?,?)",params![id,run.id,job,c.scope(),quote.fingerprint,bound as i64,day,chrono::Utc::now().to_rfc3339(),policy_permit.explicitly_approved]).map_err(storage)?;
                checkpoint("admission.start");
            } else {
                if let Some(saved) = existing.as_ref() {
                    refuse_prepared_replacement(tx, &run.id, &job)?;
                    squad_store::accounting::release_daily(tx, &saved.4, saved.7)
                        .map_err(|_| Refusal::InvalidDailyState)?;
                    checkpoint("admission.funding_release");
                    tx.execute(
                        "DELETE FROM admission_jobs WHERE run_id=? AND job_id=?",
                        params![run.id, job],
                    )
                    .map_err(storage)?;
                    checkpoint("admission.funding_delete");
                    tx.execute(
                        "UPDATE admission_runs SET debited_micros=debited_micros-? WHERE run_id=?",
                        params![saved.7, run.id],
                    )
                    .map_err(storage)?;
                }
                reserve(tx, day, bound)?;
                checkpoint("admission.funding_reserve");
                tx.execute(
                    "UPDATE admission_runs SET debited_micros=debited_micros+? WHERE run_id=?",
                    params![bound as i64, run.id],
                )
                .map_err(storage)?;
                checkpoint("admission.funding_debit");
                let choice = if quote.price_class == PriceClass::Free {
                    "free"
                } else {
                    "paid"
                };
                let (original_fp, original_amount, original_choice) = original
                    .unwrap_or_else(|| (quote.fingerprint.clone(), bound as i64, choice.into()));
                tx.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,amount_micros,remaining_micros,held_micros,choice,day,contracts_json,approved,original_fingerprint,original_amount_micros,original_choice) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)",params![run.id,job,quote.fingerprint,bound as i64,bound as i64,bound as i64,choice,day,serde_json::to_string(&contracts).map_err(|_|Refusal::InvalidQuote)?,policy_permit.explicitly_approved,original_fp,original_amount,original_choice]).map_err(storage)?;
                checkpoint("admission.funding_job");
            }
            Ok(AdmissionDecision::Run(RunPermit {
                id,
                contract: dispatch.map(Box::new),
                quote,
                binding: None,
                native: None,
            }))
        }
    }
}
// Prepared starts can still restore their original amount to job remaining.
// Replacing that row first would mix two contracts and can violate its CHECK.
// Require the caller to abandon each definitely-unsent start before replacing.
fn refuse_prepared_replacement(tx: &Transaction<'_>, run: &str, job: &str) -> Result<(), Refusal> {
    if super::lifecycle::funded_native_work_exists(tx, run, job)? {
        return Err(Refusal::InvalidQuote);
    }
    let prepared: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM admission_starts WHERE run_id=? AND job_id=? AND state='prepared')",
        params![run, job], |r| r.get(0),
    ).map_err(storage)?;
    if prepared {
        Err(Refusal::PreparedStartOutstanding)
    } else {
        Ok(())
    }
}
fn reserve(db: &Connection, day: &str, amount: u64) -> Result<(), Refusal> {
    db.execute("INSERT OR IGNORE INTO spend_daily VALUES (?,0,0,0)", [day])
        .map_err(storage)?;
    let current =
        squad_store::accounting::daily(db, day).map_err(|_| Refusal::InvalidDailyState)?;
    let next = current
        .reserved_micros
        .checked_add(amount as i64)
        .ok_or(Refusal::AmountOverflow)?;
    db.execute(
        "UPDATE spend_daily SET reserved_micros=? WHERE day=?",
        params![next, day],
    )
    .map_err(storage)?;
    Ok(())
}
fn review(
    db: &Connection,
    run: &RunBudget,
    job: &str,
    quote: Quote,
    reason: ApprovalReason,
) -> Result<AdmissionDecision, Refusal> {
    let id = uuid::Uuid::new_v4().to_string();
    db.execute("INSERT INTO admission_approvals(approval_id,run_id,job_id,fingerprint,quote_micros,price_class,consumed,accepted) VALUES (?,?,?,?,?,?,0,0)",params![id,run.id,job,quote.fingerprint,quote.upper_bound_micros as i64,if quote.price_class==PriceClass::Free {"free"}else{"paid"}]).map_err(storage)?;
    checkpoint("admission.review");
    Ok(AdmissionDecision::NeedsApproval {
        review: ReviewQuote { id, quote },
        reason,
    })
}
fn recorded_choice(
    db: &Connection,
    job: &str,
    fallback: Option<&str>,
    models: &[String],
) -> Result<PriceClassChoice, Refusal> {
    let metadata: Option<String> = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [job],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?
        .flatten();
    if let Some(raw) = metadata {
        let meta: serde_json::Value =
            serde_json::from_str(&raw).map_err(|_| Refusal::InvalidQuote)?;
        return Ok(
            match meta.get("selectedPriceClass").and_then(|v| v.as_str()) {
                Some("free") => PriceClassChoice::Free,
                Some("paid") => PriceClassChoice::Paid,
                _ => PriceClassChoice::Unknown,
            },
        );
    }
    if let Some(choice) = fallback {
        return Ok(match choice {
            "free" => PriceClassChoice::Free,
            "paid" => PriceClassChoice::Paid,
            _ => PriceClassChoice::Unknown,
        });
    }
    let has_snapshot:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='startup_resolution')",[],|r|r.get(0)).map_err(storage)?;
    if !has_snapshot {
        return Ok(PriceClassChoice::Unknown);
    }
    let raw: Option<String> = db
        .query_row(
            "SELECT snapshot_json FROM startup_resolution WHERE id=1",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    let Some(raw) = raw else {
        return Ok(PriceClassChoice::Unknown);
    };
    let saved: serde_json::Value = serde_json::from_str(&raw).map_err(|_| Refusal::InvalidQuote)?;
    let Some(choices) = saved.get("roomProbeChoices").and_then(|v| v.as_object()) else {
        return Ok(PriceClassChoice::Unknown);
    };
    let mut all_paid = true;
    for model in models {
        let facts = choices
            .values()
            .filter_map(|v| v.get(model).and_then(|v| v.as_bool()))
            .collect::<Vec<_>>();
        if facts.contains(&false) {
            return Ok(PriceClassChoice::Free);
        }
        if !facts.contains(&true) {
            all_paid = false;
        }
    }
    Ok(if all_paid && !models.is_empty() {
        PriceClassChoice::Paid
    } else {
        PriceClassChoice::Unknown
    })
}

#[cfg(test)]
#[path = "native_sends_tests.rs"]
mod native_sends_tests;
