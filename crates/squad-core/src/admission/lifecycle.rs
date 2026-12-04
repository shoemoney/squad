//! Durable settlement and recovery. Recovery never reconstructs a send permit.
use super::Refusal;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use squad_protocol::UsageRecord;

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod tests;

fn storage(_: rusqlite::Error) -> Refusal {
    Refusal::InvalidDailyState
}
fn transaction<T>(
    db: &mut Connection,
    operation: impl FnOnce(&Transaction<'_>) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(storage)?;
    let value = operation(&tx)?;
    checkpoint("lifecycle.before_commit");
    tx.commit().map_err(storage)?;
    checkpoint("lifecycle.after_commit");
    Ok(value)
}
fn checkpoint(stage: &str) {
    #[cfg(test)]
    if std::env::var("SQUAD_ADMISSION_KILL_AT").as_deref() == Ok(stage) {
        std::process::exit(73);
    }
    let _ = stage;
}
/// Authoritative provider evidence, independent of token-counter availability.
#[derive(Debug)]
pub struct ProviderReceipt {
    cost_micros: i64,
    cost_usd: f64,
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    fingerprint: String,
    provider_request_id: Option<String>,
}
impl ProviderReceipt {
    /// No cost evidence returns None; missing counters remain unknown, never zero.
    pub fn from_record(record: &UsageRecord) -> Result<Option<Self>, Refusal> {
        let Some(cost) = squad_protocol::billing::reported_cost_usd(record) else {
            return Ok(None);
        };
        Self::from_evidence(
            record.provider_request_id.as_deref(),
            cost,
            record.usage.as_ref().map(|u| u.input_tokens),
            record.usage.as_ref().map(|u| u.output_tokens),
        )
        .map(Some)
    }
    /// Normalize streaming or probe usage without inventing work identities or
    /// missing token counts. Missing or invalid cost is not a zero-cost receipt.
    pub fn from_usage(
        provider_request_id: Option<&str>,
        usage: &squad_agents::openrouter::Usage,
    ) -> Result<Option<Self>, Refusal> {
        let Some(cost) = usage.cost.filter(|cost| cost.is_finite() && *cost >= 0.0) else {
            return Ok(None);
        };
        Self::from_evidence(
            provider_request_id,
            cost,
            usage.prompt_tokens,
            usage.completion_tokens,
        )
        .map(Some)
    }
    fn from_evidence(
        provider_request_id: Option<&str>,
        cost: f64,
        input_tokens: Option<u64>,
        output_tokens: Option<u64>,
    ) -> Result<Self, Refusal> {
        let cost_micros =
            squad_store::accounting::reported_micros(cost).map_err(|_| Refusal::InvalidAmount)?;
        let fingerprint = squad_store::accounting::admission_receipt_fingerprint(
            provider_request_id,
            cost_micros,
            input_tokens,
            output_tokens,
        )
        .map_err(|_| Refusal::InvalidQuote)?;
        Ok(Self {
            cost_micros,
            cost_usd: cost,
            input_tokens,
            output_tokens,
            fingerprint,
            provider_request_id: provider_request_id.map(str::to_owned),
        })
    }
    pub fn cost_micros(&self) -> u64 {
        self.cost_micros as u64
    }
}
/// Result describes a financial change; repeated evidence has no second charge.
#[derive(Debug, PartialEq, Eq)]
pub struct Settlement {
    pub changed: bool,
    pub counted_micros: u64,
    pub estimated: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryChoice {
    Reconcile,
    CountReservedEstimate,
    Stop,
}
#[derive(Debug)]
pub struct RecoveryOption {
    pub choice: RecoveryChoice,
    pub label: &'static str,
}
/// Human-facing alternatives for possibly sent work. None authorizes another send.
#[derive(Debug)]
pub struct UnknownRecovery {
    pub start_id: String,
    pub provider_request_id: Option<String>,
    pub reserved_micros: u64,
    pub recommended: RecoveryChoice,
    pub choices: [RecoveryOption; 3],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstimateDecision {
    AfterGrace,
    CountReservedEstimate,
}
struct Start {
    run: String,
    job: String,
    day: String,
    amount: i64,
    state: String,
    settled: Option<i64>,
    estimated: bool,
    sent_at: Option<String>,
    prepared_at: String,
}
fn start(tx: &Transaction<'_>, id: &str) -> Result<Start, Refusal> {
    tx.query_row("SELECT run_id,job_id,day,amount_micros,state,settled_cost_micros,estimated,sent_at,prepared_at FROM admission_starts WHERE start_id=?",[id],|r|Ok(Start{run:r.get(0)?,job:r.get(1)?,day:r.get(2)?,amount:r.get(3)?,state:r.get(4)?,settled:r.get(5)?,estimated:r.get(6)?,sent_at:r.get(7)?,prepared_at:r.get(8)?})).map_err(storage)
}
// Checked SQL predicates prevent SQLite integer-to-REAL promotion and partial authority.
fn daily_delta(
    tx: &Transaction<'_>,
    day: &str,
    spent: i64,
    reserved: i64,
    unknown: i64,
) -> Result<(), Refusal> {
    let (old_spent, old_reserved, old_unknown): (i64, i64, i64) = tx
        .query_row(
            "SELECT spent_micros,reserved_micros,unknown_calls FROM spend_daily WHERE day=?",
            [day],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(storage)?;
    let add = |a: i64, b: i64| {
        a.checked_add(b)
            .filter(|v| *v >= 0)
            .ok_or(Refusal::InvalidDailyState)
    };
    tx.execute(
        "UPDATE spend_daily SET spent_micros=?,reserved_micros=?,unknown_calls=? WHERE day=?",
        params![
            add(old_spent, spent)?,
            add(old_reserved, reserved)?,
            add(old_unknown, unknown)?,
            day
        ],
    )
    .map_err(storage)?;
    checkpoint("lifecycle.daily");
    Ok(())
}
fn run_delta(tx: &Transaction<'_>, run: &str, delta: i64) -> Result<(), Refusal> {
    let used: i64 = tx
        .query_row(
            "SELECT debited_micros FROM admission_runs WHERE run_id=?",
            [run],
            |r| r.get(0),
        )
        .map_err(storage)?;
    let next = used
        .checked_add(delta)
        .filter(|v| *v >= 0)
        .ok_or(Refusal::InvalidDailyState)?;
    // Actual provider charges are counted even when they exceed the run ceiling.
    tx.execute(
        "UPDATE admission_runs SET debited_micros=? WHERE run_id=?",
        params![next, run],
    )
    .map_err(storage)?;
    checkpoint("lifecycle.run");
    Ok(())
}
/// Atomically settle a retained start, including after the session is deleted.
pub fn settle(
    db: &mut Connection,
    id: &str,
    receipt: &ProviderReceipt,
) -> Result<Settlement, Refusal> {
    transaction(db, |tx| settle_in(tx, id, receipt))
}
pub fn settle_in(
    tx: &Transaction<'_>,
    id: &str,
    receipt: &ProviderReceipt,
) -> Result<Settlement, Refusal> {
    if is_linked(tx, id)? {
        let before = start(tx, id)?;
        squad_store::accounting::settle_admission_receipt(
            tx,
            id,
            receipt.cost_usd,
            receipt.provider_request_id.as_deref(),
            receipt.input_tokens,
            receipt.output_tokens,
        )
        .map_err(|_| Refusal::InvalidDailyState)?;
        return linked_result(tx, id, before.settled, before.estimated);
    }
    settle_cost_in(tx, id, receipt.cost_micros, false, Some(receipt))
}
fn settle_cost_in(
    tx: &Transaction<'_>,
    id: &str,
    cost: i64,
    estimate: bool,
    receipt: Option<&ProviderReceipt>,
) -> Result<Settlement, Refusal> {
    let s = start(tx, id)?;
    if !matches!(s.state.as_str(), "sending" | "unknown" | "settled") {
        return Err(Refusal::InvalidQuote);
    }
    let old = s.settled;
    let counted = match old {
        Some(previous) if !s.estimated => previous.max(cost),
        _ => cost,
    };
    if let Some(previous) = old.filter(|_| estimate) {
        return Ok(Settlement {
            changed: false,
            counted_micros: previous as u64,
            estimated: s.estimated,
        });
    }
    if old == Some(counted) && s.estimated == estimate {
        return Ok(Settlement {
            changed: false,
            counted_micros: counted as u64,
            estimated: estimate,
        });
    }
    let previous = old.unwrap_or(s.amount);
    let delta = counted
        .checked_sub(previous)
        .ok_or(Refusal::AmountOverflow)?;
    daily_delta(
        tx,
        &s.day,
        if old.is_some() { delta } else { counted },
        if old.is_none() { -s.amount } else { 0 },
        if old.is_none() { -1 } else { 0 },
    )?;
    run_delta(tx, &s.run, delta)?;
    tx.execute("UPDATE admission_starts SET state='settled',settled_cost_micros=?,estimated=?,provider_request_id=COALESCE(?,provider_request_id),receipt_fingerprint=COALESCE(?,receipt_fingerprint) WHERE start_id=?",params![counted,estimate,receipt.and_then(|r|r.provider_request_id.as_deref()),receipt.map(|r|r.fingerprint.as_str()),id]).map_err(storage)?;
    checkpoint("lifecycle.start");
    Ok(Settlement {
        changed: true,
        counted_micros: counted as u64,
        estimated: estimate,
    })
}
/// Release only definitely unsent work. The old identity remains as a tombstone.
pub fn abandon_prepared(db: &mut Connection, id: &str) -> Result<bool, Refusal> {
    transaction(db, |tx| abandon_prepared_in(tx, id))
}
pub fn abandon_prepared_in(tx: &Transaction<'_>, id: &str) -> Result<bool, Refusal> {
    let s = start(tx, id)?;
    if s.state == "abandoned" {
        return Ok(false);
    }
    if s.state != "prepared" {
        return Err(Refusal::InvalidQuote);
    }
    daily_delta(tx, &s.day, 0, -s.amount, 0)?;
    run_delta(tx, &s.run, -s.amount)?;
    let remaining: i64 = tx
        .query_row(
            "SELECT remaining_micros FROM admission_jobs WHERE run_id=? AND job_id=?",
            params![s.run, s.job],
            |r| r.get(0),
        )
        .map_err(storage)?;
    let next = remaining
        .checked_add(s.amount)
        .ok_or(Refusal::AmountOverflow)?;
    tx.execute(
        "UPDATE admission_jobs SET remaining_micros=? WHERE run_id=? AND job_id=?",
        params![next, s.run, s.job],
    )
    .map_err(storage)?;
    checkpoint("lifecycle.job");
    tx.execute(
        "UPDATE admission_starts SET state='abandoned' WHERE start_id=?",
        [id],
    )
    .map_err(storage)?;
    checkpoint("lifecycle.start");
    Ok(true)
}
fn ids(
    tx: &Transaction<'_>,
    sql: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<String>, Refusal> {
    tx.prepare(sql)
        .map_err(storage)?
        .query_map(args, |r| r.get(0))
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)
}
pub fn abandon_job(db: &mut Connection, run: &str, job: &str) -> Result<(), Refusal> {
    transaction(db, |tx| abandon_job_in(tx, run, job))
}
pub fn abandon_job_in(tx: &Transaction<'_>, run: &str, job: &str) -> Result<(), Refusal> {
    for id in ids(
        tx,
        "SELECT start_id FROM admission_starts WHERE run_id=? AND job_id=? AND state='prepared'",
        params![run, job],
    )? {
        abandon_prepared_in(tx, &id)?;
    }
    let (day, held): (String, i64) = tx
        .query_row(
            "SELECT day,held_micros FROM admission_jobs WHERE run_id=? AND job_id=?",
            params![run, job],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(storage)?;
    if held > 0 {
        daily_delta(tx, &day, 0, -held, 0)?;
        run_delta(tx, run, -held)?;
        tx.execute(
            "UPDATE admission_jobs SET held_micros=0 WHERE run_id=? AND job_id=?",
            params![run, job],
        )
        .map_err(storage)?;
        checkpoint("lifecycle.job");
    }
    Ok(())
}
/// Recover after exclusive session ownership has been established. Sending is
/// conservatively unknown; unstarted money is released. No permit is returned.
pub fn restore_admission(db: &mut Connection) -> Result<Vec<UnknownRecovery>, Refusal> {
    transaction(db, restore_admission_in)
}
pub fn restore_admission_in(tx: &Transaction<'_>) -> Result<Vec<UnknownRecovery>, Refusal> {
    let jobs: Vec<(String, String)> = tx
        .prepare("SELECT run_id,job_id FROM admission_jobs")
        .map_err(storage)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(storage)?
        .collect::<Result<_, _>>()
        .map_err(storage)?;
    for (run, job) in jobs {
        abandon_job_in(tx, &run, &job)?;
    }
    tx.execute(
        "UPDATE admission_starts SET state='unknown' WHERE state='sending'",
        [],
    )
    .map_err(storage)?;
    checkpoint("lifecycle.start");
    unknown_recovery(tx)
}
pub fn unknown_recovery(db: &Connection) -> Result<Vec<UnknownRecovery>, Refusal> {
    db.prepare("SELECT start_id,provider_request_id,amount_micros FROM admission_starts WHERE state IN ('sending','unknown') ORDER BY prepared_at,start_id").map_err(storage)?.query_map([],|r|Ok(UnknownRecovery{start_id:r.get(0)?,provider_request_id:r.get(1)?,reserved_micros:r.get::<_,i64>(2)? as u64,recommended:RecoveryChoice::Reconcile,choices:[RecoveryOption{choice:RecoveryChoice::Reconcile,label:"Reconcile with provider (recommended)"},RecoveryOption{choice:RecoveryChoice::CountReservedEstimate,label:"Count the reserved maximum as an estimate"},RecoveryOption{choice:RecoveryChoice::Stop,label:"Stop; keep the unresolved hold"}]})).map_err(storage)?.collect::<Result<_,_>>().map_err(storage)
}
pub fn finalize_unknown(
    db: &mut Connection,
    id: &str,
    now_unix: i64,
    decision: EstimateDecision,
) -> Result<Settlement, Refusal> {
    transaction(db, |tx| finalize_unknown_in(tx, id, now_unix, decision))
}
pub fn finalize_unknown_in(
    tx: &Transaction<'_>,
    id: &str,
    now_unix: i64,
    decision: EstimateDecision,
) -> Result<Settlement, Refusal> {
    let s = start(tx, id)?;
    if s.state == "settled" {
        return Ok(Settlement {
            changed: false,
            counted_micros: s.settled.ok_or(Refusal::InvalidDailyState)? as u64,
            estimated: s.estimated,
        });
    }
    if s.state != "unknown" {
        return Err(Refusal::InvalidQuote);
    }
    let anchor = s.sent_at.as_deref().unwrap_or(&s.prepared_at);
    let age = chrono::DateTime::parse_from_rfc3339(anchor)
        .map_err(|_| Refusal::InvalidDailyState)?
        .timestamp();
    if decision == EstimateDecision::AfterGrace && now_unix.saturating_sub(age) < 300 {
        return Err(Refusal::InvalidQuote);
    }
    if is_linked(tx, id)? {
        squad_store::accounting::finalize_admission_estimate(tx, id)
            .map_err(|_| Refusal::InvalidDailyState)?;
        return linked_result(tx, id, s.settled, s.estimated);
    }
    settle_cost_in(tx, id, s.amount, true, None)
}

/// Persist a possibly sent outcome and any provider lookup identity. This never
/// clears the unknown count or creates authority to resend the scope.
pub fn mark_unknown(
    db: &mut Connection,
    id: &str,
    provider_request_id: Option<&str>,
) -> Result<(), Refusal> {
    transaction(db, |tx| mark_unknown_in(tx, id, provider_request_id))
}
pub fn mark_unknown_in(
    tx: &Transaction<'_>,
    id: &str,
    provider_request_id: Option<&str>,
) -> Result<(), Refusal> {
    let saved = start(tx, id)?;
    if !matches!(saved.state.as_str(), "sending" | "unknown") {
        return Err(Refusal::InvalidQuote);
    }
    if provider_request_id.is_some_and(str::is_empty) {
        return Err(Refusal::InvalidQuote);
    }
    let old: Option<String> = tx
        .query_row(
            "SELECT provider_request_id FROM admission_starts WHERE start_id=?",
            [id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if old
        .as_deref()
        .zip(provider_request_id)
        .is_some_and(|(a, b)| a != b)
    {
        return Err(Refusal::InvalidQuote);
    }
    if let Some(provider_id) = provider_request_id {
        record_provider_id_in(tx, id, provider_id)?;
    }
    tx.execute("UPDATE admission_starts SET state='unknown',provider_request_id=COALESCE(provider_request_id,?) WHERE start_id=?",params![provider_request_id,id]).map_err(storage)?;
    checkpoint("lifecycle.start");
    Ok(())
}

fn is_linked(tx: &Transaction<'_>, id: &str) -> Result<bool, Refusal> {
    tx.query_row(
        "SELECT work_id IS NOT NULL FROM admission_starts WHERE start_id=?",
        [id],
        |r| r.get(0),
    )
    .map_err(storage)
}
fn linked_result(
    tx: &Transaction<'_>,
    id: &str,
    before: Option<i64>,
    estimated: bool,
) -> Result<Settlement, Refusal> {
    let saved = start(tx, id)?;
    let counted = saved.settled.ok_or(Refusal::InvalidDailyState)?;
    Ok(Settlement {
        changed: before != Some(counted) || estimated != saved.estimated,
        counted_micros: counted as u64,
        estimated: saved.estimated,
    })
}
/// Save provider lookup identity immediately while keeping sending state intact.
pub fn record_provider_id(db: &mut Connection, id: &str, provider_id: &str) -> Result<(), Refusal> {
    transaction(db, |tx| record_provider_id_in(tx, id, provider_id))
}
pub fn record_provider_id_in(
    tx: &Transaction<'_>,
    id: &str,
    provider_id: &str,
) -> Result<(), Refusal> {
    if provider_id.is_empty() {
        return Err(Refusal::InvalidQuote);
    }
    let saved = start(tx, id)?;
    if !matches!(saved.state.as_str(), "sending" | "unknown") {
        return Err(Refusal::InvalidQuote);
    }
    let old: Option<String> = tx
        .query_row(
            "SELECT provider_request_id FROM admission_starts WHERE start_id=?",
            [id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if old.as_deref().is_some_and(|old| old != provider_id) {
        return Err(Refusal::InvalidQuote);
    }
    tx.execute(
        "UPDATE admission_starts SET provider_request_id=? WHERE start_id=?",
        params![provider_id, id],
    )
    .map_err(storage)?;
    tx.execute("UPDATE attempts SET provider_request_id=?1 WHERE (work_id,attempt)=(SELECT work_id,attempt FROM admission_starts WHERE start_id=?2)",params![provider_id,id]).map_err(storage)?;
    checkpoint("lifecycle.provider_id");
    Ok(())
}

/// Release a send-gate hold only when transport proves that no request left the
/// process. Timeout, reset, EOF and generic network errors are not such proof.
/// The transport owner alone supplies that proof; this operation independently
/// refuses any saved provider identity or settled receipt.
pub(super) fn abandon_proven_unsent(db: &mut Connection, id: &str) -> Result<bool, Refusal> {
    transaction(db, |tx| abandon_proven_unsent_in(tx, id))
}
pub(super) fn abandon_proven_unsent_in(tx: &Transaction<'_>, id: &str) -> Result<bool, Refusal> {
    let s = start(tx, id)?;
    if s.state == "abandoned" {
        return Ok(false);
    }
    let known_id: bool = tx
        .query_row(
            "SELECT provider_request_id IS NOT NULL FROM admission_starts WHERE start_id=?",
            [id],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if s.state != "sending" || known_id || s.settled.is_some() {
        return Err(Refusal::InvalidQuote);
    }
    if is_linked(tx, id)? {
        let (provider,settled,reported,unresolved):(Option<String>,Option<i64>,Option<i64>,bool)=tx.query_row("SELECT a.provider_request_id,a.settled_cost_micros,a.reported_cost_micros,a.unresolved FROM attempts a JOIN admission_starts s ON s.work_id=a.work_id AND s.attempt=a.attempt WHERE s.start_id=?",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(storage)?;
        if provider.is_some() || settled.is_some() || reported.is_some() || !unresolved {
            return Err(Refusal::InvalidQuote);
        }
        let reserved:i64=tx.query_row("SELECT COALESCE(SUM(r.amount_micros),0) FROM reservations r JOIN admission_starts s ON s.work_id=r.work_id AND s.attempt=r.attempt WHERE s.start_id=?",[id],|r|r.get(0)).map_err(storage)?;
        if reserved != s.amount {
            return Err(Refusal::InvalidDailyState);
        }
        tx.execute("DELETE FROM reservations WHERE (work_id,attempt)=(SELECT work_id,attempt FROM admission_starts WHERE start_id=?)",[id]).map_err(storage)?;
        tx.execute("DELETE FROM attempts WHERE (work_id,attempt)=(SELECT work_id,attempt FROM admission_starts WHERE start_id=?)",[id]).map_err(storage)?;
        tx.execute("UPDATE work SET provider_may_have_started=0 WHERE (work_id,attempt)=(SELECT work_id,attempt FROM admission_starts WHERE start_id=?)",[id]).map_err(storage)?;
        tx.execute(
            "UPDATE admission_starts SET work_id=NULL,attempt=NULL WHERE start_id=?",
            [id],
        )
        .map_err(storage)?;
    }
    daily_delta(tx, &s.day, 0, 0, -1)?;
    tx.execute(
        "UPDATE admission_starts SET state='prepared',sent_at=NULL WHERE start_id=?",
        [id],
    )
    .map_err(storage)?;
    abandon_prepared_in(tx, id)
}
