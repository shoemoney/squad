//! One logical generation owns a known-unsent hold; physical sends borrow it.
use super::native_prepaid::{self, NativePrepaidScope};
use super::*;
use serde_json::{Value, json};
type PhysicalSettlement = (
    String,
    Option<i64>,
    bool,
    Option<u16>,
    String,
    i64,
    Option<String>,
    bool,
);

fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).unwrap_or(&Value::Null)
}
fn field_mut<'a>(value: &'a mut Value, key: &str) -> Result<&'a mut Value> {
    value
        .get_mut(key)
        .ok_or_else(|| invalid("Missing native generation metadata field"))
}
fn put(value: &mut Value, key: &str, new: Value) -> Result<()> {
    value
        .as_object_mut()
        .ok_or_else(|| invalid("Invalid native generation metadata object"))?
        .insert(key.into(), new);
    Ok(())
}
fn prepaid(value: &Value) -> Result<Option<NativePrepaidScope>> {
    value
        .get("prepaid")
        .map(|value| serde_json::from_value(value.clone()).map_err(Into::into))
        .transpose()
}
fn validate_marker(value: &Value) -> Result<()> {
    let required = [
        "version",
        "fence",
        "epoch",
        "owner",
        "model",
        "day",
        "boundMicros",
        "choice",
        "terminal",
        "activeStart",
        "pending",
        "returned",
    ];
    if !value.is_object()
        || required.iter().any(|key| value.get(key).is_none())
        || field(value, "version").as_u64() != Some(1)
        || field(value, "fence").as_u64().is_none()
        || field(value, "epoch").as_u64().is_none()
        || field(value, "model").as_str().is_none()
        || field(value, "day").as_str().is_none()
        || field(value, "boundMicros").as_i64().is_none_or(|n| n < 0)
        || field(value, "choice").as_str().is_none()
        || field(value, "terminal").as_bool().is_none()
        || !(field(value, "activeStart").is_null() || field(value, "activeStart").is_string())
        || !(field(value, "pending").is_null() || field(value, "pending").is_object())
        || field(value, "returned")
            .as_array()
            .is_none_or(|values| values.iter().any(|v| !v.is_string()))
        || value.get("everUncertain").is_some_and(|v| !v.is_boolean())
        || value.get("runId").is_some_and(|v| !v.is_string())
    {
        return Err(invalid("Invalid native generation metadata shape"));
    }
    if let Some(scope) = prepaid(value)?
        && (scope.amount_micros() < 0 || field(value, "runId").as_str() != Some(scope.run_id()))
    {
        return Err(invalid("Invalid prepaid native generation marker"));
    }
    serde_json::from_value::<ExecutorKey>(field(value, "owner").clone())?;
    Ok(())
}

fn path(attempt: u32) -> String {
    format!("$.nativeGenerations.\"{attempt}\"")
}
fn reservation(work: WorkId, attempt: u32) -> String {
    format!("attempt:{work}:{attempt}")
}
fn marker(db: &Connection, work: WorkId, attempt: u32) -> Result<Option<Value>> {
    let raw: Option<String> = db
        .query_row(
            "SELECT json_extract(scheduling_meta,?) FROM work WHERE work_id=?",
            params![path(attempt), work.to_string()],
            |r| r.get(0),
        )
        .optional()?
        .flatten();
    raw.map(|s| {
        let value = serde_json::from_str(&s)?;
        validate_marker(&value)?;
        Ok(value)
    })
    .transpose()
}
fn save_marker(db: &Connection, work: WorkId, attempt: u32, value: &Value) -> Result<()> {
    validate_marker(value)?;
    if db.execute(
        "UPDATE work SET scheduling_meta=json_set(scheduling_meta,?,json(?)) WHERE work_id=?",
        params![
            path(attempt),
            serde_json::to_string(value)?,
            work.to_string()
        ],
    )? != 1
    {
        return Err(invalid("Missing native generation"));
    }
    Ok(())
}
fn atomic<T>(db: &Connection, f: impl FnOnce() -> Result<T>) -> Result<T> {
    db.execute_batch("SAVEPOINT native_generation")?;
    let result = f();
    if result.is_err() {
        db.execute_batch("ROLLBACK TO native_generation")?;
    }
    db.execute_batch("RELEASE native_generation")?;
    result
}

/// A recovered lease may reuse the same logical generation only when every
/// physical send is durably proved unsent or an unbilled HTTP rejection.
pub fn generation_is_known_unsent(db: &Connection, work: WorkId, attempt: u32) -> Result<bool> {
    generation_can_recover(db, work, attempt, false)
}

/// Whether the current logical attempt has exhausted its physical budget with
/// only sealed zero-charge refusals. The audit survives closing the work.
pub fn generation_zero_exhausted(db: &Connection, work: WorkId) -> Result<bool> {
    generation_has_only_sealed_zeros(db, work, constants::MAX_RATE_LIMIT_SENDS)
}

/// Prove that the current generation has at least the given number of sealed
/// zero-charge rejections and no other non-abandoned sends.
pub fn generation_has_only_sealed_zeros(
    db: &Connection,
    work: WorkId,
    minimum: u32,
) -> Result<bool> {
    Ok(db.query_row(
        "SELECT COUNT(*)>=?2 AND COALESCE(SUM(CASE WHEN s.state='settled'
             AND s.estimated=0 AND s.settled_cost_micros=0 AND s.outcome_status=429
             AND s.outcome_reason='RateLimited' AND s.provider_request_id IS NULL
             AND s.generation_no_charge=1 THEN 1 ELSE 0 END), 0)=COUNT(*)
         FROM admission_starts s JOIN work w ON w.work_id=s.generation_work_id
           AND w.attempt=s.generation_attempt
         WHERE w.work_id=?1 AND s.state<>'abandoned'",
        params![work.to_string(), minimum],
        |row| row.get(0),
    )?)
}

/// Lease recovery can retain the ordinal while a proven-unsent physical
/// grant awaits abandonment. The grant must still be abandoned before rebind.
pub(crate) fn generation_can_recover(
    db: &Connection,
    work: WorkId,
    attempt: u32,
    allow_prepared: bool,
) -> Result<bool> {
    let Some(m) = marker(db, work, attempt)? else {
        return Ok(false);
    };
    if (*field(&m, "terminal")) == true
        || (*field(&m, "everUncertain")) == true
        || (!allow_prepared && !field(&m, "activeStart").is_null())
        || !field(&m, "pending").is_null()
    {
        return Ok(false);
    }
    let held: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM reservations WHERE reservation_id=? AND unresolved=0)",
        [reservation(work, attempt)],
        |r| r.get(0),
    )?;
    let unsafe_send:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned' AND NOT(?3 AND state='prepared') AND NOT(state='settled' AND estimated=0 AND settled_cost_micros=0 AND generation_no_charge=1))",params![work.to_string(),attempt,allow_prepared],|r|r.get(0))?;
    Ok(held && !unsafe_send)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeFailureOutcome {
    Definite,
    Unconfirmed,
}

fn failure_outcome(marker: &Value) -> Result<Option<NativeFailureOutcome>> {
    marker
        .get("failureOutcome")
        .map(|value| serde_json::from_value(value.clone()).map_err(Into::into))
        .transpose()
}

/// A live transport observed this send terminate. Record that fact separately
/// from its billing state, which may still be unknown.
pub fn record_native_failure(
    db: &Connection,
    start: &str,
    outcome: NativeFailureOutcome,
) -> Result<()> {
    let Some((work, attempt)) = linked(db, start)? else {
        return Err(invalid("Missing native failure source"));
    };
    let Some(mut current) = marker(db, work, attempt)? else {
        return Ok(()); // Deleted work has no retry authority.
    };
    if field(&current, "activeStart").as_str() != Some(start) {
        return Err(invalid("Stale native failure source"));
    }
    if (*field(&current, "everUncertain")) != true
        && failure_outcome(&current)? != Some(NativeFailureOutcome::Unconfirmed)
    {
        put(&mut current, "failureOutcome", json!(outcome))?;
        if outcome == NativeFailureOutcome::Unconfirmed {
            put(&mut current, "everUncertain", json!(true))?;
        }
        save_marker(db, work, attempt, &current)?;
    }
    Ok(())
}

/// Read the terminal classification saved for this physical send. Billing
/// status and the presence of a provider ID never substitute for that proof.
pub fn native_failure_outcome(
    db: &Connection,
    start: &str,
) -> Result<Option<NativeFailureOutcome>> {
    let Some((work, attempt)) = linked(db, start)? else {
        return Ok(None);
    };
    let Some(current) = marker(db, work, attempt)? else {
        return Ok(None);
    };
    if (*field(&current, "terminal")) != true
        || field(&current, "activeStart").as_str() != Some(start)
    {
        return Ok(None);
    }
    failure_outcome(&current)
}

pub fn native_failure_unconfirmed(db: &Connection, start: &str) -> Result<bool> {
    Ok(native_failure_outcome(db, start)? == Some(NativeFailureOutcome::Unconfirmed))
}

/// A saved terminal transport failure is safe to retry under a new logical
/// attempt, even while its physical charge is still held for reconciliation.
pub(crate) fn generation_has_definite_end(
    db: &Connection,
    work: WorkId,
    attempt: u32,
) -> Result<bool> {
    let Some(saved) = marker(db, work, attempt)? else {
        return Ok(false);
    };
    if *field(&saved, "terminal") != true
        || *field(&saved, "everUncertain") == true
        || failure_outcome(&saved)? != Some(NativeFailureOutcome::Definite)
    {
        return Ok(false);
    }
    let Some(start) = field(&saved, "activeStart").as_str() else {
        return Ok(false);
    };
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM admission_starts s JOIN attempts a
          ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt
          WHERE s.start_id=?1 AND a.work_id=?2 AND a.attempt=?3
            AND s.state IN ('settled','unknown') AND a.outcome='failed' AND a.ended_at IS NOT NULL)",
        params![start, work.to_string(), attempt],
        |r| r.get(0),
    )?)
}

fn check_previous_generations(db: &Connection, work: WorkId, attempt: u32) -> Result<()> {
    let raw: String = db.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [work.to_string()],
        |r| r.get(0),
    )?;
    let meta: Value = serde_json::from_str(&raw)?;
    if let Some(generations) = meta.get("nativeGenerations").and_then(Value::as_object) {
        for (ordinal, m) in generations {
            validate_marker(m)?;
            let old: u32 = ordinal
                .parse()
                .map_err(|_| invalid("Invalid managed generation ordinal"))?;
            if old >= attempt {
                continue;
            }
            let possibly_sent: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM admission_starts
                    WHERE generation_work_id=?1 AND generation_attempt=?2
                      AND (sent_at IS NOT NULL OR provider_request_id IS NOT NULL
                           OR state IN ('sending','unknown','settled')))
                    OR EXISTS(SELECT 1 FROM attempts WHERE work_id=?1 AND attempt=?2
                              AND provider_request_id IS NOT NULL)",
                params![work.to_string(), old],
                |row| row.get(0),
            )?;
            if !possibly_sent
                && (*field(m, "everUncertain")) != true
                && failure_outcome(m)? != Some(NativeFailureOutcome::Unconfirmed)
            {
                continue;
            }
            let unresolved:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND (state IN ('sending','unknown') OR estimated=1))",params![work.to_string(),old],|r|r.get(0))?;
            let real_generation:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state='settled' AND estimated=0 AND settled_cost_micros IS NOT NULL AND generation_no_charge=0)",params![work.to_string(),old],|r|r.get(0))?;
            let definite = failure_outcome(m)? == Some(NativeFailureOutcome::Definite)
                && (*field(m, "terminal")) == true;
            if (*field(m, "everUncertain")) == true
                || failure_outcome(m)? == Some(NativeFailureOutcome::Unconfirmed)
                || (!definite && (unresolved || !real_generation))
            {
                return Err(invalid(
                    "Previous native generation cannot authorize an automatic resend",
                ));
            }
        }
    }
    Ok(())
}

/// Authenticated current generation cash, loaded from the leased work and ledger.
/// Its private fields cannot turn a copied amount into financial authority.
#[derive(Debug, Clone)]
pub struct GenerationHold {
    grant: ExecutionGrant,
    day: String,
    amount: i64,
    choice: String,
    run: Option<String>,
    paid_approval: Option<crate::free_quota::PaidBindingApproval>,
    prepaid: Option<NativePrepaidScope>,
}
fn original_generation_run(db: &Connection, work: WorkId) -> Result<Option<String>> {
    let (first, last): (Option<String>, Option<String>) = db.query_row(
        "SELECT MIN(run_id),MAX(run_id) FROM admission_starts WHERE generation_work_id=?",
        [work.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if first != last {
        return Err(invalid(
            "Native generation history has conflicting spending runs",
        ));
    }
    Ok(first)
}

impl GenerationHold {
    pub fn load(db: &Connection, grant: &ExecutionGrant, now: DateTime) -> Result<Self> {
        let actual = crate::work::check_fence(
            db,
            grant.work.work_id,
            &grant.owner,
            grant.work.attempt,
            grant.fence,
            grant.epoch,
            now,
        )?;
        check_previous_generations(db, grant.work.work_id, grant.work.attempt)?;
        let (_, binding) = crate::work::template(db, grant.work.work_id)?
            .ok_or_else(|| invalid("Missing generation work"))?;
        if actual != grant.work || binding != grant.binding {
            return Err(invalid("Generation work contract changed"));
        }
        let m = marker(db, grant.work.work_id, grant.work.attempt)?
            .ok_or_else(|| invalid("Generation is not managed"))?;
        if (*field(&m, "version")) != 1
            || field(&m, "fence").as_u64() != Some(grant.fence)
            || field(&m, "epoch").as_u64() != Some(grant.epoch)
            || field(&m, "model").as_str() != Some(grant.binding.model.as_str())
            || (*field(&m, "owner")) != serde_json::to_value(&grant.owner)?
            || (*field(&m, "terminal")) == true
            || !field(&m, "activeStart").is_null()
        {
            return Err(invalid("Stale native generation hold"));
        }
        let (day,amount,unresolved):(String,i64,bool)=db.query_row("SELECT day,amount_micros,unresolved FROM reservations WHERE reservation_id=? AND work_id=? AND attempt=?",params![reservation(grant.work.work_id,grant.work.attempt),grant.work.work_id.to_string(),grant.work.attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        if unresolved || amount < 0 {
            return Err(invalid("Generation cash may already be in flight"));
        }
        let paid_approval =
            checked_paid_approval(db, &grant.work, grant.binding.model.as_str(), &m)?;
        let prepaid = prepaid(&m)?;
        if let Some(scope) = prepaid.as_ref() {
            native_prepaid::validate_scope(db, grant.work.work_id, grant.work.attempt, scope)?;
        }
        let marked_run = m.get("runId").and_then(Value::as_str);
        let original_run = original_generation_run(db, grant.work.work_id)?;
        if marked_run
            .zip(original_run.as_deref())
            .is_some_and(|(marked, original)| marked != original)
        {
            return Err(invalid("Native generation changed its spending run"));
        }
        Ok(Self {
            paid_approval,
            grant: grant.clone(),
            day,
            amount,
            choice: field(&m, "choice").as_str().unwrap_or("legacy").into(),
            run: marked_run.map(str::to_owned).or(original_run),
            prepaid,
        })
    }
    /// A fixed or capped plan can consent only through the canonical
    /// plan-backed generation reservation. An uncapped rolling allocation can
    /// grow at dispatch and is not proof of the quoted amount.
    pub fn has_funded_plan_consent(
        &self,
        db: &Connection,
        threshold_usd: Option<f64>,
    ) -> Result<bool> {
        let plan: Option<String> = db.query_row(
            "SELECT plan_id FROM reservations WHERE reservation_id=? AND work_id=? AND attempt=?
              AND epoch=? AND contest_id=? AND unresolved=0",
            params![reservation(self.work_id(), self.attempt()), self.work_id().to_string(),
                self.attempt(), i64::try_from(self.grant.epoch).map_err(|_| invalid("Invalid generation epoch"))?, self.grant.work.contest_id.map(|id| id.to_string())],
            |row| row.get(0),
        ).optional()?.flatten();
        let Some(plan) = plan else {
            return Ok(false);
        };
        let Some(contest) = self.grant.work.contest_id else {
            return Ok(false);
        };
        let saved: Option<(bool, bool, bool, Option<f64>, bool)> = db
            .query_row(
                "SELECT COALESCE(json_extract(plan_json,'$.base.settings.rollingReservation'),0),
                    COALESCE(json_type(plan_json,'$.base.settings.remainingBudgetCapMicros')='integer'
                      OR json_type(plan_json,'$.settings.remainingBudgetCapMicros')='integer',0),
                    COALESCE(json_extract(plan_json,'$.base.confirmationRequired'),
                      json_extract(plan_json,'$.confirmationRequired'),0),
                    COALESCE(json_extract(plan_json,'$.base.settings.worstCaseUsd'),
                      json_extract(plan_json,'$.settings.worstCaseUsd'),
                      json_extract(plan_json,'$.base.estimate.reservedUsd'),
                      json_extract(plan_json,'$.estimate.reservedUsd')),
                    EXISTS(SELECT 1 FROM events e
                      WHERE e.epoch=?3
                        AND e.kind IN ('contest.preflight.result','debate.preflight.result')
                        AND COALESCE(json_extract(e.payload,'$.contestId'),
                          json_extract(e.payload,'$.debateId'))=contests.contest_id
                        AND json_extract(e.payload,'$.planId')=contests.plan_id
                        AND json_extract(e.payload,'$.status')='confirmed'
                        AND json_extract(e.payload,'$.confirmation')='explicit'
                        AND (contests.kind<>'survey' OR EXISTS(
                          SELECT 1 FROM events q
                          WHERE q.epoch=e.epoch AND q.kind='contest.preflight'
                            AND json_extract(q.payload,'$.contestId')=contests.contest_id
                            AND json_extract(q.payload,'$.planId')=contests.plan_id
                            AND json_extract(q.payload,'$.confirmationRequired')=1
                            AND q.causation_id<>e.causation_id AND q.seq<e.seq)))
                 FROM contests WHERE contest_id=?1 AND plan_id=?2 AND plan_json IS NOT NULL",
                params![contest.to_string(), plan, i64::try_from(self.grant.epoch).map_err(|_| invalid("Invalid generation epoch"))?],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )
            .optional()?;
        let Some((rolling, capped, requires_review, ceiling, explicitly_confirmed)) = saved else {
            return Ok(false);
        };
        let above_threshold = ceiling
            .zip(threshold_usd)
            .is_some_and(|(ceiling, threshold)| ceiling > threshold);
        if (requires_review || above_threshold) && !explicitly_confirmed {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_STATE_TRANSITION,
                "The contest has no approval for its whole-plan quote",
            ));
        }
        if !capped && requires_review && explicitly_confirmed {
            capped_budget::restore_legacy_approved_cap(
                db,
                &contest.to_string(),
                &plan,
                i64::try_from(self.grant.epoch).map_err(|_| invalid("Invalid generation epoch"))?,
            )?;
        }
        Ok(!rolling || capped)
    }

    pub fn paid_approval(&self) -> Option<&crate::free_quota::PaidBindingApproval> {
        self.paid_approval.as_ref()
    }
    pub fn work_id(&self) -> WorkId {
        self.grant.work.work_id
    }
    pub fn attempt(&self) -> u32 {
        self.grant.work.attempt
    }
    pub fn model(&self) -> &str {
        self.grant.binding.model.as_str()
    }
    pub fn day(&self) -> &str {
        &self.day
    }
    pub fn amount_micros(&self) -> i64 {
        self.amount
    }
    pub fn selected_choice(&self) -> &str {
        &self.choice
    }
    pub fn run_id(&self) -> Option<&str> {
        self.run.as_deref()
    }
    pub fn prepaid(&self) -> Option<&NativePrepaidScope> {
        self.prepaid.as_ref()
    }
    pub fn grant(&self) -> &ExecutionGrant {
        &self.grant
    }
    pub fn fence(&self) -> u64 {
        self.grant.fence
    }
    pub fn lease_owner(&self) -> &ExecutorKey {
        &self.grant.owner
    }
    pub fn deadline(&self) -> Option<DateTime> {
        self.grant.deadline
    }
}

/// Price and reserve once under the caller's writer transaction. Creating the
/// logical row is not evidence that any request reached a provider.
pub fn prepare_generation(
    db: &Connection,
    grant: &mut ExecutionGrant,
    now: DateTime,
    day: &str,
    input: Option<u64>,
    max: i64,
) -> Result<GenerationHold> {
    atomic(db, || {
        crate::work::check_fence(
            db,
            grant.work.work_id,
            &grant.owner,
            grant.work.attempt,
            grant.fence,
            grant.epoch,
            now,
        )?;
        check_previous_generations(db, grant.work.work_id, grant.work.attempt)?;
        let exists: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
            params![grant.work.work_id.to_string(), grant.work.attempt],
            |r| r.get(0),
        )?;
        if exists {
            let Some(mut m) = marker(db, grant.work.work_id, grant.work.attempt)? else {
                return Err(invalid("Cannot relabel an unmanaged provider start"));
            };
            if field(&m, "fence").as_u64() != Some(grant.fence)
                || field(&m, "epoch").as_u64() != Some(grant.epoch)
                || (*field(&m, "owner")) != serde_json::to_value(&grant.owner)?
            {
                if !generation_is_known_unsent(db, grant.work.work_id, grant.work.attempt)? {
                    return Err(invalid(
                        "Recovered generation may have reached the provider",
                    ));
                }
                put(&mut m, "fence", json!(grant.fence))?;
                put(&mut m, "epoch", json!(grant.epoch))?;
                put(&mut m, "owner", serde_json::to_value(&grant.owner)?)?;
                save_marker(db, grant.work.work_id, grant.work.attempt, &m)?;
            }
            return GenerationHold::load(db, grant, now);
        }
        let prepaid = native_prepaid::reserve_generation(db, grant, now, day, max)?;
        if prepaid.is_none() {
            start_budgeted(db, grant, now, day, input, max)?;
            update_daily(db, day, 0, 0, -1)?;
            db.execute(
                "UPDATE attempts SET unresolved=0 WHERE work_id=? AND attempt=?",
                params![grant.work.work_id.to_string(), grant.work.attempt],
            )?;
            db.execute(
                "UPDATE reservations SET unresolved=0 WHERE work_id=? AND attempt=?",
                params![grant.work.work_id.to_string(), grant.work.attempt],
            )?;
        }
        let amount: i64 = db.query_row(
            "SELECT amount_micros FROM reservations WHERE reservation_id=?",
            [reservation(grant.work.work_id, grant.work.attempt)],
            |r| r.get(0),
        )?;
        let raw: String = db.query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [grant.work.work_id.to_string()],
            |r| r.get(0),
        )?;
        let meta: Value = serde_json::from_str(&raw)?;
        let choice = meta
            .get("selectedPriceClass")
            .and_then(Value::as_str)
            .unwrap_or("legacy");
        let mut m = json!({"version":1,"fence":grant.fence,"epoch":grant.epoch,"owner":grant.owner,"model":grant.binding.model.as_str(),"day":day,"boundMicros":amount,"choice":choice,"terminal":false,"activeStart":null,"pending":null,"returned":[]});
        if let Some(approval) =
            crate::free_quota::work_paid_approval(db, &grant.work, grant.binding.model.as_str())?
        {
            put(&mut m, "quotaPaidReceiptId", json!(approval.receipt_id))?;
        }
        if let Some(scope) = prepaid {
            put(&mut m, "runId", json!(scope.run_id()))?;
            put(&mut m, "prepaid", serde_json::to_value(scope)?)?;
        } else if let Some(run) = original_generation_run(db, grant.work.work_id)? {
            put(&mut m, "runId", json!(run))?;
        }
        save_marker(db, grant.work.work_id, grant.work.attempt, &m)?;
        db.execute(
            "UPDATE work SET provider_may_have_started=0 WHERE work_id=?",
            [grant.work.work_id.to_string()],
        )?;
        GenerationHold::load(db, grant, now)
    })
}

/// Move an exact actual-wire share into an existing empty admission job. Daily
/// exposure does not change. Caller atomically admits that job and attaches its
/// physical start, or rolls the whole writer transaction back.
pub fn transfer_generation_cash(
    db: &Connection,
    hold: &GenerationHold,
    run: &str,
    job: &str,
) -> Result<i64> {
    let fresh = GenerationHold::load(db, hold.grant(), chrono::Utc::now())?;
    if fresh.run_id().is_some_and(|original| original != run) {
        return Err(invalid("Native retry must use its original spending run"));
    }
    let (amount,held,remaining,day):(i64,i64,i64,String)=db.query_row("SELECT amount_micros,held_micros,remaining_micros,day FROM admission_jobs WHERE run_id=? AND job_id=?",params![run,job],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
    if amount < 0
        || held != 0
        || remaining < amount
        || amount > fresh.amount
        || fresh
            .prepaid()
            .is_some_and(|scope| amount != scope.amount_micros())
    {
        return Err(invalid(
            "Generation cash does not cover the actual wire bound",
        ));
    }
    let mut m = marker(db, hold.work_id(), hold.attempt())?
        .ok_or_else(|| invalid("Missing generation proof"))?;
    if !field(&m, "activeStart").is_null() || !field(&m, "pending").is_null() {
        return Err(invalid("Generation already owns a physical send"));
    }
    if fresh.run_id().is_some_and(|owner| owner != run) {
        return Err(invalid("Generation cash belongs to another run"));
    }
    if day != fresh.day {
        // Central admission already checked current-day headroom. Transfer only
        // this wire's share; the unspent conservative remainder keeps its day.
        ensure_day(db, &day)?;
        release_daily(db, &fresh.day, amount)?;
        update_daily(db, &day, 0, amount, 0)?;
    }
    let left = nonnegative_difference(fresh.amount, amount)?;
    db.execute(
        "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
        params![
            left,
            left as f64 / 1e6,
            reservation(hold.work_id(), hold.attempt())
        ],
    )?;
    db.execute(
        "UPDATE admission_jobs SET held_micros=held_micros+? WHERE run_id=? AND job_id=?",
        params![amount, run, job],
    )?;
    put(
        &mut m,
        "pending",
        json!({"run":run,"job":job,"amount":amount,"day":day}),
    )?;
    put(&mut m, "runId", json!(run))?;
    save_marker(db, hold.work_id(), hold.attempt(), &m)?;
    Ok(amount)
}

/// Attach financial authority to one real generation without adopting another
/// logical attempt row. Every ordinal is a distinct durable physical send.
pub fn attach_generation_send(
    db: &Connection,
    hold: &GenerationHold,
    start_id: &str,
) -> Result<()> {
    GenerationHold::load(db, hold.grant(), chrono::Utc::now())?;
    let (run,job,state,amount,day,linked):(String,String,String,i64,String,Option<String>)=db.query_row("SELECT run_id,job_id,state,amount_micros,day,work_id FROM admission_starts WHERE start_id=?",[start_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?;
    let mut m = marker(db, hold.work_id(), hold.attempt())?
        .ok_or_else(|| invalid("Missing generation proof"))?;
    if state != "prepared"
        || linked.is_some()
        || !field(&m, "activeStart").is_null()
        || (*field(&m, "pending")) != json!({"run":run,"job":job,"amount":amount,"day":day})
    {
        return Err(invalid("Physical send does not own generation cash"));
    }
    let (count,max):(u32,u32)=db.query_row("SELECT COUNT(*),COALESCE(MAX(attempt_no),0) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned'",params![hold.work_id().to_string(),hold.attempt()],|r|Ok((r.get(0)?,r.get(1)?)))?;
    if count >= constants::MAX_RATE_LIMIT_SENDS {
        return Err(invalid("Generation physical send limit exhausted"));
    }
    let unsafe_prior:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned' AND NOT(state='settled' AND estimated=0 AND settled_cost_micros=0 AND outcome_status=429 AND outcome_reason='RateLimited' AND provider_request_id IS NULL AND generation_no_charge=1))",params![hold.work_id().to_string(),hold.attempt()],|r|r.get(0))?;
    if unsafe_prior {
        return Err(invalid(
            "An earlier physical send remains charged or unresolved",
        ));
    }
    let ordinal = max
        .checked_add(1)
        .ok_or_else(|| invalid("Physical ordinal overflow"))?;
    db.execute("UPDATE admission_starts SET generation_work_id=?,generation_attempt=?,attempt_no=? WHERE start_id=? AND generation_work_id IS NULL",params![hold.work_id().to_string(),hold.attempt(),ordinal,start_id])?;
    put(&mut m, "activeStart", json!(start_id))?;
    put(&mut m, "pending", Value::Null)?;
    save_marker(db, hold.work_id(), hold.attempt(), &m)
}

fn linked(db: &Connection, start: &str) -> Result<Option<(WorkId, u32)>> {
    let row:Option<(String,u32)>=db.query_row("SELECT generation_work_id,generation_attempt FROM admission_starts WHERE start_id=? AND generation_work_id IS NOT NULL",[start],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    row.map(|(w, a)| {
        Ok((
            w.parse()
                .map_err(|_| invalid("Invalid generation identity"))?,
            a,
        ))
    })
    .transpose()
}
fn checked_paid_approval(
    db: &Connection,
    work: &Work,
    model: &str,
    marker: &Value,
) -> Result<Option<crate::free_quota::PaidBindingApproval>> {
    let approval = crate::free_quota::work_paid_approval(db, work, model)?;
    let expected = approval
        .as_ref()
        .map(|receipt| receipt.receipt_id.to_string());
    if marker.get("quotaPaidReceiptId").and_then(Value::as_str) != expected.as_deref() {
        return Err(StoreError::Domain(
            ErrorCode::CONTEST_PLAN_STALE,
            "Paid contest receipt changed before generation",
        ));
    }
    Ok(approval)
}

/// The final send gate must call this in the same transaction as marking the
/// physical row sending. It does not itself increment unknown counts.
pub fn validate_generation_send(db: &Connection, start: &str, now: DateTime) -> Result<()> {
    let Some((work, attempt)) = linked(db, start)? else {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Physical send is not generation bound",
        ));
    };
    let m = marker(db, work, attempt)?.ok_or(StoreError::Domain(
        ErrorCode::STALE_WORK_ATTEMPT,
        "Missing generation work",
    ))?;
    let owner: ExecutorKey = serde_json::from_value(field(&m, "owner").clone())?;
    let fence = (*field(&m, "fence"))
        .as_u64()
        .ok_or_else(|| invalid("Invalid generation fence"))?;
    let epoch = (*field(&m, "epoch"))
        .as_u64()
        .ok_or_else(|| invalid("Invalid generation epoch"))?;
    let actual = crate::work::check_fence(db, work, &owner, attempt, fence, epoch, now)?;
    let (_, binding) = crate::work::template(db, work)?.ok_or(StoreError::Domain(
        ErrorCode::STALE_WORK_ATTEMPT,
        "Missing generation binding",
    ))?;
    if (*field(&m, "terminal")) == true
        || field(&m, "activeStart").as_str() != Some(start)
        || binding.model.as_str() != field(&m, "model").as_str().unwrap_or("")
        || actual.attempt != attempt
    {
        return Err(StoreError::Domain(
            ErrorCode::STALE_WORK_ATTEMPT,
            "Stale generation physical send",
        ));
    }
    let approval = checked_paid_approval(db, &actual, binding.model.as_str(), &m)?;
    let bound: i64 = db.query_row(
        "SELECT amount_micros FROM admission_starts WHERE start_id=?",
        [start],
        |r| r.get(0),
    )?;
    if bound > 0
        && let Some(contest) = actual.contest_id
    {
        let paused: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=?
               AND scope_key='resultUnknown' AND json_extract(map_json,'$.newProviderStartsPaused')=1)",
            [contest.to_string()],
            |row| row.get(0),
        )?;
        if paused {
            return Err(StoreError::Domain(
                ErrorCode::CONTEST_BUSY,
                "Contest paused for an earlier unknown result",
            ));
        }
    }
    if bound > 0
        && let Some(contest) = actual.contest_id
        && capped_budget::approval_exhausted(db, contest)?
    {
        return Err(capped_budget::exceeded_approval());
    }
    if let Some(cap) = capped_budget::plan_cap_for_work(db, &actual, binding.model.as_str())? {
        if bound > 0 && capped_budget::cap_exposure(db, cap.contest)? > cap.amount {
            return Err(capped_budget::exceeded_approval());
        }
        if approval.is_some_and(|approval| bound > approval.unit_micros) {
            return Err(capped_budget::exceeded_approval());
        }
    }
    let (state, run, amount): (String, String, i64) = db.query_row(
        "SELECT state,run_id,amount_micros FROM admission_starts WHERE start_id=?",
        [start],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if let Some(scope) = prepaid(&m)? {
        native_prepaid::validate_scope(db, work, attempt, &scope)?;
        if scope.run_id() != run || scope.amount_micros() != amount {
            return Err(StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "Native send differs from its prepaid scope",
            ));
        }
    }
    if state != "prepared" {
        return Err(StoreError::Domain(
            ErrorCode::STALE_WORK_ATTEMPT,
            "Physical send was already consumed",
        ));
    }
    // A late receipt can revise an earlier zero after preparation. Recheck the
    // durable predecessor evidence at the actual send boundary too.
    let unsafe_prior:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND start_id<>? AND state<>'abandoned' AND NOT(state='settled' AND estimated=0 AND settled_cost_micros=0 AND outcome_status=429 AND outcome_reason='RateLimited' AND provider_request_id IS NULL AND generation_no_charge=1))",params![work.to_string(),attempt,start],|r|r.get(0))?;
    if unsafe_prior {
        return Err(StoreError::Domain(
            ErrorCode::STALE_WORK_ATTEMPT,
            "An earlier physical send no longer proves a free rejection",
        ));
    }
    Ok(())
}

/// Mirror the actual send transition into the logical row without charging the
/// daily ledger again. Caller has just marked the physical start sending.
pub fn mark_generation_send_started(db: &Connection, start: &str, _now: DateTime) -> Result<()> {
    let Some((work, attempt)) = linked(db, start)? else {
        return Err(invalid("Missing generation send"));
    };
    let state: String = db.query_row(
        "SELECT state FROM admission_starts WHERE start_id=?",
        [start],
        |r| r.get(0),
    )?;
    let m = marker(db, work, attempt)?.ok_or_else(|| invalid("Missing generation marker"))?;
    if state != "sending"
        || field(&m, "activeStart").as_str() != Some(start)
        || (*field(&m, "terminal")) == true
    {
        return Err(invalid("Stale generation send transition"));
    }
    db.execute(
        "UPDATE attempts SET unresolved=1 WHERE work_id=? AND attempt=?",
        params![work.to_string(), attempt],
    )?;
    db.execute(
        "UPDATE work SET provider_may_have_started=1 WHERE work_id=?",
        [work.to_string()],
    )?;
    Ok(())
}

fn release_remainder(db: &Connection, work: WorkId, attempt: u32) -> Result<()> {
    let row: Option<(String, i64)> = db
        .query_row(
            "SELECT day,amount_micros FROM reservations WHERE reservation_id=? AND unresolved=0",
            [reservation(work, attempt)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((day, amount)) = row {
        if amount > 0
            && let Some(mark) = marker(db, work, attempt)?
            && let Some(scope) = prepaid(&mark)?
        {
            native_prepaid::run_delta(db, scope.run_id(), -amount)?;
        }
        release_daily(db, &day, amount)?;
        db.execute(
            "UPDATE reservations SET amount_micros=0,amount_usd=0 WHERE reservation_id=?",
            [reservation(work, attempt)],
        )?;
    }
    Ok(())
}

/// Aggregate financial evidence without attributing an older receipt's
/// provider identity or outcome to the newest physical send.
fn project_generation_costs(db: &Connection, work: WorkId, attempt: u32) -> Result<()> {
    let mut query = db.prepare(
        "SELECT settled_cost_micros, estimated FROM admission_starts
         WHERE generation_work_id=? AND generation_attempt=? AND state='settled'
               AND generation_no_charge=0 AND settled_cost_micros IS NOT NULL",
    )?;
    let mut actual: Option<i64> = None;
    let mut estimate: Option<i64> = None;
    for row in query.query_map(params![work.to_string(), attempt], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, bool>(1)?))
    })? {
        let (amount, estimated) = row?;
        if amount < 0 {
            return Err(invalid("Negative physical settlement"));
        }
        let bucket = if estimated {
            &mut estimate
        } else {
            &mut actual
        };
        *bucket = Some(bucket.unwrap_or(0).saturating_add(amount));
    }
    let total = actual
        .or(estimate)
        .map(|_| actual.unwrap_or(0).saturating_add(estimate.unwrap_or(0)));
    db.execute(
        "UPDATE attempts SET reported_cost_micros=?,settled_cost_micros=?,estimated_cost_usd=?
         WHERE work_id=? AND attempt=?",
        params![
            actual,
            total,
            estimate.map(|n| n as f64 / 1e6),
            work.to_string(),
            attempt
        ],
    )?;
    Ok(())
}

/// Called only after the core has durably recorded and settled sealed HTTP
/// rejection evidence. Status alone cannot manufacture zero-cost authority.
pub fn finish_generation_send(
    db: &Connection,
    start: &str,
    known_zero_rejection: bool,
) -> Result<()> {
    atomic(db, || finish_inner(db, start, known_zero_rejection))
}
fn finish_inner(db: &Connection, start: &str, zero: bool) -> Result<()> {
    let Some((work, attempt)) = linked(db, start)? else {
        return Err(invalid("Missing physical generation source"));
    };
    let (state,cost,estimated,status,day,amount,id,no_charge):PhysicalSettlement=db.query_row("SELECT state,settled_cost_micros,estimated,outcome_status,day,amount_micros,provider_request_id,generation_no_charge FROM admission_starts WHERE start_id=?",[start],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?;
    let saved_marker = marker(db, work, attempt)?;
    let mut m = saved_marker
        .clone()
        .unwrap_or_else(|| json!({"activeStart":start}));
    if zero {
        if state != "settled" || cost != Some(0) || estimated || status != Some(429) || !no_charge {
            return Err(invalid("No settled zero-cost HTTP429 evidence"));
        }
        // Deleted work cannot receive another send or a new hold. The settled
        // physical receipt remains durable financial evidence on its own.
        if saved_marker.is_none() {
            release_remainder(db, work, attempt)?;
            db.execute("UPDATE attempts SET unresolved=0,settled_cost_micros=0,reported_cost_micros=0,outcome='failed',ended_at=COALESCE(ended_at,?) WHERE work_id=? AND attempt=?",params![chrono::Utc::now().to_rfc3339(),work.to_string(),attempt])?;
            return Ok(());
        }
        let returned = field_mut(&mut m, "returned")?
            .as_array_mut()
            .ok_or_else(|| invalid("Invalid generation return evidence"))?;
        if returned.iter().any(|s| s.as_str() == Some(start)) {
            return Ok(());
        }
        if field(&m, "activeStart").as_str() != Some(start) || (*field(&m, "terminal")) == true {
            return Err(invalid("Stale generation rejection"));
        }
        let (old_day, old): (String, i64) = db.query_row(
            "SELECT day,amount_micros FROM reservations WHERE reservation_id=? AND unresolved=0",
            [reservation(work, attempt)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let next = old
            .checked_add(amount)
            .ok_or_else(|| invalid("Generation return overflow"))?;
        if let Some(scope) = prepaid(&m)? {
            native_prepaid::run_delta(db, scope.run_id(), amount)?;
        }
        update_daily(db, &old_day, 0, amount, 0)?;
        db.execute(
            "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
            params![next, next as f64 / 1e6, reservation(work, attempt)],
        )?;
        field_mut(&mut m, "returned")?
            .as_array_mut()
            .ok_or_else(|| invalid("Invalid return list"))?
            .push(json!(start));
        put(&mut m, "activeStart", Value::Null)?;
        if let Some(fields) = m.as_object_mut() {
            fields.remove("failureOutcome");
        }
        db.execute("UPDATE attempts SET unresolved=0,outcome='unknown',ended_at=NULL,reported_cost_micros=NULL,settled_cost_micros=NULL,estimated_cost_usd=NULL,provider_request_id=NULL WHERE work_id=? AND attempt=?",params![work.to_string(),attempt])?;
        project_generation_costs(db, work, attempt)?;
        db.execute(
            "UPDATE work SET provider_may_have_started=0 WHERE work_id=? AND attempt=?",
            params![work.to_string(), attempt],
        )?;
    } else {
        if !matches!(state.as_str(), "sending" | "unknown" | "settled") {
            return Err(invalid("Physical send has no terminal accounting state"));
        }
        let latest:String=db.query_row("SELECT start_id FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned' ORDER BY attempt_no DESC LIMIT 1",params![work.to_string(),attempt],|r|r.get(0))?;
        if latest != start {
            if state != "settled" {
                return Err(invalid("Stale physical accounting source"));
            }
            return project_generation_costs(db, work, attempt);
        }
        let returned_latest = field(&m, "activeStart").is_null()
            && m.get("returned")
                .and_then(Value::as_array)
                .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(start)));
        if field(&m, "activeStart").as_str() != Some(start) && !returned_latest {
            return Err(invalid("Stale physical accounting source"));
        }
        release_remainder(db, work, attempt)?;
        db.execute(
            "UPDATE attempts SET day=?,unresolved=?,provider_request_id=COALESCE(?,provider_request_id)
             WHERE work_id=? AND attempt=?",
            params![day,state != "settled",id,work.to_string(),attempt],
        )?;
        project_generation_costs(db, work, attempt)?;
        db.execute(
            "UPDATE work SET provider_may_have_started=1 WHERE work_id=? AND attempt=?",
            params![work.to_string(), attempt],
        )?;
        put(&mut m, "terminal", json!(true))?;
        if state == "unknown" || estimated {
            if failure_outcome(&m)? == Some(NativeFailureOutcome::Definite) {
                db.execute(
                    "UPDATE attempts SET outcome='failed',ended_at=COALESCE(ended_at,?) WHERE work_id=? AND attempt=?",
                    params![chrono::Utc::now().to_rfc3339(),work.to_string(),attempt],
                )?;
            } else {
                put(&mut m, "everUncertain", json!(true))?;
                put(
                    &mut m,
                    "failureOutcome",
                    json!(NativeFailureOutcome::Unconfirmed),
                )?;
            }
        }
        put(&mut m, "activeStart", json!(start))?;
        // Retain the one physical source so a late genuine receipt can correct
        // the logical row, while a prior 429 can never replace it.
    }
    if saved_marker.is_some() {
        save_marker(db, work, attempt, &m)
    } else {
        Ok(())
    }
}

/// Return a definitely unsent prepared share once; expired/cancelled work keeps
/// no fresh hold. Sending or unknown requests are never eligible here.
pub fn abandon_generation_send(db: &Connection, start: &str) -> Result<()> {
    atomic(db, || {
        let Some((work, attempt)) = linked(db, start)? else {
            return Err(invalid("Missing abandoned generation"));
        };
        let (state, amount, _day): (String, i64, String) = db.query_row(
            "SELECT state,amount_micros,day FROM admission_starts WHERE start_id=?",
            [start],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        if state != "abandoned" {
            return Err(invalid("Physical send is not proven unsent"));
        }
        let Some(mut m) = marker(db, work, attempt)? else {
            return Ok(());
        };
        if (*field(&m, "returned"))
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(start)))
        {
            return Ok(());
        }
        if field(&m, "activeStart").as_str() != Some(start) {
            return Err(invalid("Stale abandoned send"));
        }
        // Abandonment proves the physical grant never sent. Retain its cash
        // if the same room still owns unfinished work, even after lease expiry.
        // Only a new authenticated fence may make a replacement grant.
        let recoverable: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM work WHERE work_id=? AND status IN ('queued','running') AND epoch=(SELECT epoch FROM room_meta))",
            [work.to_string()],
            |row| row.get(0),
        )?;
        if recoverable {
            let (old_day,old):(String,i64)=db.query_row("SELECT day,amount_micros FROM reservations WHERE reservation_id=? AND unresolved=0",[reservation(work,attempt)],|r|Ok((r.get(0)?,r.get(1)?)))?;
            let next = old
                .checked_add(amount)
                .ok_or_else(|| invalid("Generation return overflow"))?;
            if let Some(scope) = prepaid(&m)? {
                native_prepaid::run_delta(db, scope.run_id(), amount)?;
            }
            update_daily(db, &old_day, 0, amount, 0)?;
            db.execute(
                "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
                params![next, next as f64 / 1e6, reservation(work, attempt)],
            )?;
        } else {
            release_remainder(db, work, attempt)?;
            put(&mut m, "terminal", json!(true))?;
        }
        field_mut(&mut m, "returned")?
            .as_array_mut()
            .ok_or_else(|| invalid("Invalid return evidence"))?
            .push(json!(start));
        put(&mut m, "activeStart", Value::Null)?;
        save_marker(db, work, attempt, &m)?;
        // The terminal transition could not give this ordinal back while the
        // prepared wire remained open. It is now safe if every other wire was
        // a sealed zero (or there were no other wires at all).
        if !recoverable && generation_has_only_sealed_zeros(db, work, 0)? {
            db.execute(
                "UPDATE work SET attempt=attempt-1 WHERE work_id=? AND attempt=? AND attempt>0
                 AND status IN ('failed','cancelled')",
                params![work.to_string(), attempt],
            )?;
        }
        Ok(())
    })
}

/// Cancel only locally held, known-unsent generation cash. A live physical
/// request retains its own exposure until a receipt or explicit estimate.
pub fn abandon_generation(db: &Connection, grant: &ExecutionGrant, _now: DateTime) -> Result<()> {
    atomic(db, || {
        let Some(mut m) = marker(db, grant.work.work_id, grant.work.attempt)? else {
            return Err(invalid("Missing managed generation"));
        };
        if field(&m, "fence").as_u64() != Some(grant.fence)
            || field(&m, "epoch").as_u64() != Some(grant.epoch)
            || (*field(&m, "owner")) != serde_json::to_value(&grant.owner)?
        {
            return Err(invalid("Stale generation cleanup"));
        }
        if !field(&m, "activeStart").is_null() || !field(&m, "pending").is_null() {
            return Ok(());
        }
        release_remainder(db, grant.work.work_id, grant.work.attempt)?;
        put(&mut m, "terminal", json!(true))?;
        db.execute("UPDATE attempts SET outcome='cancelled',ended_at=COALESCE(ended_at,?),unresolved=0 WHERE work_id=? AND attempt=? AND settled_cost_micros IS NULL",params![chrono::Utc::now().to_rfc3339(),grant.work.work_id.to_string(),grant.work.attempt])?;
        save_marker(db, grant.work.work_id, grant.work.attempt, &m)
    })
}

/// Reproject durable physical evidence after admission recovery. This never
/// reconstructs a send permit; unknown physical rows remain charged and closed.
pub fn restore_managed_generations(db: &Connection) -> Result<()> {
    let mut q=db.prepare("SELECT s.start_id,s.state,s.generation_no_charge FROM admission_starts s WHERE s.generation_work_id IS NOT NULL AND s.state IN ('unknown','settled') AND NOT EXISTS(SELECT 1 FROM admission_starts later WHERE later.generation_work_id=s.generation_work_id AND later.generation_attempt=s.generation_attempt AND later.state<>'abandoned' AND later.attempt_no>s.attempt_no)")?;
    let rows = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, state, no_charge) in rows {
        finish_generation_send(db, &id, state == "settled" && no_charge)?;
    }
    let mut active = db.prepare(
        "SELECT DISTINCT generation_work_id,generation_attempt FROM admission_starts
         WHERE generation_work_id IS NOT NULL AND state IN ('prepared','sending')",
    )?;
    let unresolved = active
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (work, attempt) in unresolved {
        let work = work
            .parse()
            .map_err(|_| invalid("Invalid retained generation identity"))?;
        project_generation_costs(db, work, attempt)?;
    }
    let mut q=db.prepare("SELECT start_id,generation_work_id,generation_attempt FROM admission_starts WHERE generation_work_id IS NOT NULL AND state='abandoned'")?;
    let abandoned = q
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u32>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (id, work, attempt) in abandoned {
        let work = work
            .parse()
            .map_err(|_| invalid("Invalid retained generation identity"))?;
        if marker(db, work, attempt)?
            .is_some_and(|m| field(&m, "activeStart").as_str() == Some(id.as_str()))
        {
            abandon_generation_send(db, &id)?;
        }
    }
    Ok(())
}

pub(super) fn managed(db: &Connection, work: WorkId, attempt: u32) -> Result<bool> {
    if marker(db, work, attempt)?.is_some() {
        return Ok(true);
    }
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=?)",params![work.to_string(),attempt],|r|r.get(0))?)
}
pub(super) fn reconcile_managed(db: &Connection, record: &UsageRecord) -> Result<()> {
    let explicit = record
        .provider_metadata
        .get(billing::NATIVE_SEND_START_ID_KEY)
        .and_then(Value::as_str)
        .map(str::to_owned);
    let recovered = if explicit.is_none() {
        if let Some(id) = record.provider_request_id.as_deref() {
            let mut q=db.prepare("SELECT start_id FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND provider_request_id=? AND state<>'abandoned'")?;
            let rows = q
                .query_map(
                    params![record.work_id.to_string(), record.attempt, id],
                    |r| r.get::<_, String>(0),
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if rows.len() == 1 {
                rows.into_iter().next()
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };
    let selected = explicit.or(recovered);
    let Some(start) = selected.as_deref() else {
        let physical_started:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state IN ('sending','unknown','settled'))",params![record.work_id.to_string(),record.attempt],|r|r.get(0))?;
        // The legacy renderer synthesizes a zero terminal record when its
        // sender refuses before transport. That is no provider receipt.
        if !physical_started
            && record.provider_request_id.is_none()
            && billing::reported_cost_usd(record).is_some_and(|cost| cost == 0.0)
        {
            return Ok(());
        }
        if record.provider_request_id.is_none()
            && billing::reported_cost_usd(record).is_none()
            && record.outcome == UsageOutcome::Unknown
        {
            return Ok(());
        }
        return Err(invalid(
            "Managed accounting requires its physical send receipt",
        ));
    };
    if linked(db, start)? != Some((record.work_id, record.attempt)) {
        return Err(invalid("Accounting physical source mismatch"));
    }
    if record.validate().is_err() {
        return Err(invalid("Invalid native accounting record"));
    }
    let (target, context, model): (String, String, String) = db.query_row(
        "SELECT target,context_id,model FROM attempts WHERE work_id=? AND attempt=?",
        params![record.work_id.to_string(), record.attempt],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if target != record.target.to_string()
        || context != record.context_id.0
        || model != record.model.as_str()
    {
        return Err(invalid("Native accounting identity mismatch"));
    }
    let (state,cost,id,status,day):(String,Option<i64>,Option<String>,Option<u16>,String)=db.query_row("SELECT state,settled_cost_micros,provider_request_id,outcome_status,day FROM admission_starts WHERE start_id=?",[start],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    if day != record.day
        || record
            .provider_request_id
            .as_deref()
            .is_some_and(|requested| id.as_deref() != Some(requested))
    {
        return Err(invalid("Native receipt identity mismatch"));
    }
    if let Some(actual) = billing::reported_cost_usd(record)
        .map(reported_micros)
        .transpose()
        .map_err(|_| invalid("Invalid native receipt cost"))?
        && (state != "settled" || cost != Some(actual))
    {
        return Err(invalid(
            "Physical receipt must settle before logical accounting",
        ));
    }
    let m = marker(db, record.work_id, record.attempt)?;
    let latest:String=db.query_row("SELECT start_id FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned' ORDER BY attempt_no DESC LIMIT 1",params![record.work_id.to_string(),record.attempt],|r|r.get(0))?;
    if latest != start {
        if state != "settled" {
            return Err(invalid("Stale physical accounting source"));
        }
        return project_generation_costs(db, record.work_id, record.attempt);
    }
    if state == "settled"
        && cost == Some(0)
        && status == Some(429)
        && m.as_ref()
            .is_some_and(|m| field(m, "activeStart").as_str() != Some(start))
    {
        return Ok(());
    }
    if record.ended_at.is_none() && state != "settled" {
        if state == "prepared" {
            return Ok(());
        }
        // Metadata does not terminate a physical request or grant a retry.
        db.execute("UPDATE attempts SET provider_request_id=COALESCE(?,provider_request_id),usage_json=COALESCE(?,usage_json) WHERE work_id=? AND attempt=?",params![record.provider_request_id,record.usage.as_ref().map(encode).transpose()?,record.work_id.to_string(),record.attempt])?;
        return Ok(());
    }
    finish_generation_send(db, start, false)?;
    let outcome = serde_json::to_value(&record.outcome)?;
    db.execute("UPDATE attempts SET outcome=?,ended_at=?,usage_json=COALESCE(?,usage_json),provider_request_id=COALESCE(?,provider_request_id),response_model=COALESCE(?,response_model) WHERE work_id=? AND attempt=?",params![outcome.as_str(),record.ended_at.map(|v|v.to_rfc3339()),record.usage.as_ref().map(encode).transpose()?,record.provider_request_id,record.response_model.as_ref().map(Text::as_str),record.work_id.to_string(),record.attempt])?;
    Ok(())
}

/// On terminal cleanup, release cash still owned by the logical generation.
/// The attached physical send keeps its own cash, identity and outcome.
pub(super) fn release_terminal_generation_remainders(db: &Connection, work: WorkId) -> Result<()> {
    let mut statement = db.prepare(
        "SELECT start_id,generation_attempt FROM admission_starts
         WHERE generation_work_id=? AND state IN ('sending','unknown')",
    )?;
    let sends = statement
        .query_map([work.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (start, attempt) in sends {
        if marker(db, work, attempt)?.is_some_and(|m| {
            field(&m, "activeStart").as_str() == Some(start.as_str())
                && field(&m, "pending").is_null()
        }) {
            release_remainder(db, work, attempt)?;
        }
    }
    Ok(())
}

pub(super) fn release_known_generation(db: &Connection, work: WorkId) -> Result<()> {
    // A late bill can coexist with cash returned by a newer unsent grant.
    // The native marker below determines whether that cash can be released.
    let mut q = db.prepare("SELECT attempt FROM attempts WHERE work_id=? AND unresolved=0")?;
    let attempts = q
        .query_map([work.to_string()], |r| r.get::<_, u32>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for attempt in attempts {
        if let Some(mut m) = marker(db, work, attempt)?
            && field(&m, "activeStart").is_null()
            && field(&m, "pending").is_null()
        {
            release_remainder(db, work, attempt)?;
            put(&mut m, "terminal", json!(true))?;
            save_marker(db, work, attempt, &m)?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    fn prepare_wire(db: &Connection, hold: &GenerationHold, id: &str, amount: i64) -> Result<()> {
        prepare_wire_on_day(db, hold, id, amount, hold.day())
    }
    fn prepare_wire_on_day(
        db: &Connection,
        hold: &GenerationHold,
        id: &str,
        amount: i64,
        day: &str,
    ) -> Result<()> {
        let job = format!("wire:{id}");
        db.execute("INSERT OR IGNORE INTO admission_runs(run_id,ceiling_micros) VALUES ('native-run',1000000)",[])?;
        if hold.prepaid().is_none() {
            db.execute(
                "UPDATE admission_runs SET debited_micros=debited_micros+? WHERE run_id='native-run'",
                [amount],
            )?;
        }
        db.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day) VALUES ('native-run',?,'actual-fingerprint','{}',?,?,0,'paid',1,?)",params![job,amount,amount,day])?;
        transfer_generation_cash(db, hold, "native-run", &job)?;
        db.execute("UPDATE admission_jobs SET remaining_micros=remaining_micros-?,held_micros=held_micros-? WHERE run_id='native-run' AND job_id=?",params![amount,amount,job])?;
        db.execute("INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,prepared_at) VALUES (?,'native-run',?,?,'actual-fingerprint',?,?,?)",params![id,job,format!("wire:{id}"),amount,day,chrono::Utc::now().to_rfc3339()])?;
        attach_generation_send(db, hold, id)
    }
    fn send_wire(db: &Connection, id: &str) -> Result<()> {
        validate_generation_send(db, id, chrono::Utc::now())?;
        let day: String = db.query_row(
            "SELECT day FROM admission_starts WHERE start_id=?",
            [id],
            |r| r.get(0),
        )?;
        update_daily(db, &day, 0, 0, 1)?;
        db.execute(
            "UPDATE admission_starts SET state='sending' WHERE start_id=?",
            [id],
        )?;
        Ok(())
    }
    fn settle_wire(db: &Connection, id: &str, cost: i64, status: Option<u16>) -> Result<()> {
        let (day, amount): (String, i64) = db.query_row(
            "SELECT day,amount_micros FROM admission_starts WHERE start_id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        update_daily(db, &day, cost, -amount, -1)?;
        db.execute(
            "UPDATE admission_runs SET debited_micros=debited_micros-?+? WHERE run_id='native-run'",
            params![amount, cost],
        )?;
        db.execute("UPDATE admission_starts SET state='settled',settled_cost_micros=?,outcome_status=?,outcome_reason=CASE WHEN ?=429 THEN 'RateLimited' ELSE NULL END,generation_no_charge=CASE WHEN ?=429 THEN 1 ELSE 0 END,estimated=0 WHERE start_id=?",params![cost,status,status,status,id])?;
        Ok(())
    }

    fn prepay_two_scopes(db: &Connection, work: WorkId, day: &str) -> Result<()> {
        db.execute("INSERT INTO admission_runs(run_id,ceiling_micros,debited_micros) VALUES ('native-run',440,440)", [])?;
        db.execute(
            "INSERT INTO admission_jobs
             (run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day)
             VALUES ('native-run','parent','whole-job',?,440,440,440,'paid',1,?)",
            params![json!({"reply1":"fingerprint-1","reply2":"fingerprint-2"}).to_string(),day],
        )?;
        ensure_day(db, day)?;
        update_daily(db, day, 0, 440, 0)?;
        db.execute(
            "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.nativeJob',json(?)) WHERE work_id=?",
            params![json!({"runId":"native-run","jobId":"parent","scopes":{
                "1":{"scope":"reply1","fingerprint":"fingerprint-1","amountMicros":220},
                "2":{"scope":"reply2","fingerprint":"fingerprint-2","amountMicros":220},
            }}).to_string(),work.to_string()],
        )?;
        Ok(())
    }

    fn prepaid_run_debit(db: &Connection) -> Result<i64> {
        Ok(db.query_row(
            "SELECT debited_micros FROM admission_runs WHERE run_id='native-run'",
            [],
            |r| r.get(0),
        )?)
    }

    #[test]
    fn releasing_prepaid_work_in_delete_transaction_keeps_possibly_sent_money() {
        for state in ["queued", "generation", "prepared", "sending", "unknown"] {
            let store = crate::Store::open(":memory:").unwrap();
            store.call(move |db| {
                let mut grant = fixture(db);
                let day = "2026-12-04";
                prepay_two_scopes(db, grant.work.work_id, day)?;
                let now = chrono::Utc::now();
                if state != "queued" {
                    let hold = prepare_generation(db, &mut grant, now, day, Some(20), 1_000_000)?;
                    if state != "generation" {
                        prepare_wire(db, &hold, "before-delete", 220)?;
                    }
                    if matches!(state, "sending" | "unknown") {
                        send_wire(db, "before-delete")?;
                    }
                    if state == "unknown" {
                        db.execute("UPDATE admission_starts SET state='unknown' WHERE start_id='before-delete'", [])?;
                    }
                }
                assert_eq!(daily(db, day)?.reserved_micros, 440);
                let tx = db.transaction()?;
                release_prepaid_work_in(&tx, grant.work.work_id)?;
                tx.rollback()?;
                assert_eq!(daily(db, day)?.reserved_micros, 440);
                assert_eq!(prepaid_run_debit(db)?, 440);

                let tx = db.transaction()?;
                release_prepaid_work_in(&tx, grant.work.work_id)?;
                release_prepaid_work_in(&tx, grant.work.work_id)?;
                tx.execute("DELETE FROM work WHERE work_id=?", [grant.work.work_id.to_string()])?;
                release_prepaid_work_in(&tx, grant.work.work_id)?;
                tx.commit()?;

                let retained = matches!(state, "sending" | "unknown");
                assert_eq!(prepaid_run_debit(db)?, if retained { 220 } else { 0 });
                let spend = daily(db, day)?;
                assert_eq!(spend.reserved_micros, if retained { 220 } else { 0 });
                assert_eq!(spend.unknown_calls, u32::from(retained));
                let physical: Option<String> = db.query_row(
                    "SELECT state FROM admission_starts WHERE start_id='before-delete'", [],
                    |row| row.get(0),
                ).optional()?;
                assert_eq!(physical.as_deref(), match state {
                    "prepared" => Some("abandoned"),
                    "sending" | "unknown" => Some(state),
                    _ => None,
                });
                Ok(())
            }).unwrap();
        }
    }

    #[test]
    fn prepaid_scope_rollover_zero_and_abandon_conserve_the_funded_run() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let now = chrono::Utc::now();
                let day = "2026-12-04";
                let old_day = "2026-12-03";
                prepay_two_scopes(&tx, grant.work.work_id, old_day)?;
                assert!(start(&tx, &grant, now, day, 1_000_000).is_err());
                assert!(start_priced(&tx, &grant, now, day, Some(20), 1_000_000).is_err());
                let hold = prepare_generation(&tx, &mut grant, now, day, Some(20), 1_000_000)?;
                let scope = hold.prepaid().unwrap();
                assert_eq!(scope.run_id(), "native-run");
                assert_eq!(scope.job_id(), "parent");
                assert_eq!(scope.scope(), "reply1");
                assert_eq!(scope.fingerprint(), "fingerprint-1");
                assert_eq!(scope.amount_micros(), 220);
                assert_eq!(prepaid_run_debit(&tx)?, 440);
                assert_eq!(daily(&tx, day)?.reserved_micros, 220);
                assert_eq!(daily(&tx, old_day)?.reserved_micros, 220);
                prepare_wire(&tx, &hold, "prepaid-first", 220)?;
                send_wire(&tx, "prepaid-first")?;
                settle_wire(&tx, "prepaid-first", 0, Some(429))?;
                finish_generation_send(&tx, "prepaid-first", true)?;
                finish_generation_send(&tx, "prepaid-first", true)?;
                assert_eq!(prepaid_run_debit(&tx)?, 440);
                let hold = GenerationHold::load(&tx, &grant, now)?;
                prepare_wire(&tx, &hold, "prepaid-second", 220)?;
                let child: String = tx.query_row(
                    "SELECT job_id FROM admission_starts WHERE start_id='prepaid-second'",
                    [],
                    |row| row.get(0),
                )?;
                tx.execute(
                    "UPDATE admission_jobs SET contracts_json='{}' WHERE job_id='parent'",
                    [],
                )?;
                assert!(validate_generation_send(&tx, "prepaid-second", now).is_err());
                tx.execute(
                    "UPDATE admission_jobs SET contracts_json=? WHERE job_id='parent'",
                    [json!({"reply1":"fingerprint-1","reply2":"fingerprint-2"}).to_string()],
                )?;

                release_daily(&tx, day, 220)?;
                native_prepaid::run_delta(&tx, "native-run", -220)?;
                tx.execute(
                    "UPDATE admission_jobs SET remaining_micros=220 WHERE job_id=?",
                    [child],
                )?;
                tx.execute(
                    "UPDATE admission_starts SET state='abandoned' WHERE start_id='prepaid-second'",
                    [],
                )?;
                abandon_generation_send(&tx, "prepaid-second")?;
                abandon_generation_send(&tx, "prepaid-second")?;
                assert_eq!(prepaid_run_debit(&tx)?, 440);
                assert_eq!(daily(&tx, day)?.reserved_micros, 220);
                assert_eq!(daily(&tx, old_day)?.reserved_micros, 220);
                release_unstarted_work(&tx, grant.work.work_id)?;
                release_unstarted_work(&tx, grant.work.work_id)?;
                assert_eq!(prepaid_run_debit(&tx)?, 0);
                assert_eq!(daily(&tx, day)?.reserved_micros, 0);
                assert_eq!(daily(&tx, old_day)?.reserved_micros, 0);
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn terminal_prepaid_work_releases_unused_scopes_but_retains_actual_bill() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let now = chrono::Utc::now();
                let day = "2026-12-04";
                prepay_two_scopes(&tx, grant.work.work_id, day)?;
                let hold = prepare_generation(&tx, &mut grant, now, day, Some(20), 1_000_000)?;
                prepare_wire(&tx, &hold, "prepaid-result", 220)?;
                send_wire(&tx, "prepaid-result")?;
                settle_wire(&tx, "prepaid-result", 11, None)?;
                finish_generation_send(&tx, "prepaid-result", false)?;
                assert_eq!(prepaid_run_debit(&tx)?, 231);
                assert_eq!(daily(&tx, day)?.reserved_micros, 220);
                release_unstarted(&tx)?;
                release_unstarted(&tx)?;
                assert_eq!(prepaid_run_debit(&tx)?, 11);
                assert_eq!(daily(&tx, day)?.reserved_micros, 0);
                assert_eq!(daily(&tx, day)?.spent_micros, 11);
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn funded_pool_cannot_replace_required_confirmation() {
        let store = crate::Store::open(":memory:").unwrap();
        store.call(|db| {
            let contest = ContestId::new();
            let plan = PlanId::new();
            let mut grant = fixture_for_contest(db, Some(contest));
            let now = chrono::Utc::now();
            let tx = db.transaction()?;
            let saved = json!({"estimate":{"reservedUsd":0.001},"settings":{},"confirmationRequired":false});
            tx.execute(
                "UPDATE contests SET plan_id=?,plan_json=? WHERE contest_id=?",
                params![plan.to_string(), saved.to_string(), contest.to_string()],
            )?;
            tx.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',220) WHERE work_id=?",
                params![plan.to_string(), grant.work.work_id.to_string()],
            )?;
            reserve(&tx, &format!("plan:{plan}"), None, "2026-12-04", 1000, 1_000_000)?;
            tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",
                params![plan.to_string(),contest.to_string(),format!("plan:{plan}")])?;
            let hold = prepare_generation(&tx, &mut grant, now, "2026-12-04", Some(20), 1_000_000)?;
            assert!(hold.has_funded_plan_consent(&tx, Some(0.001))?);
            assert_eq!(
                hold.has_funded_plan_consent(&tx, Some(0.0005)).unwrap_err().domain_code(),
                Some(ErrorCode::INVALID_STATE_TRANSITION),
            );
            tx.execute("UPDATE contests SET plan_json=json_set(plan_json,'$.confirmationRequired',json('true')) WHERE contest_id=?",
                [contest.to_string()])?;
            assert_eq!(
                hold.has_funded_plan_consent(&tx, None).unwrap_err().domain_code(),
                Some(ErrorCode::INVALID_STATE_TRANSITION),
            );
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM admission_starts", [], |row| row.get::<_, u32>(0))?,0);
            tx.commit()?;
            for (event_contest, event_plan, accepted) in [
                (ContestId::new(), plan, false),
                (contest, PlanId::new(), false),
                (contest, plan, true),
            ] {
                let id = EventId::new();
                crate::commit::commit(db, id, "fixture", &id.to_string(), |tx, group| {
                    group.push(tx, ProducerEnvelope {
                        base: EnvelopeBase {
                            version: 1,
                            id,
                            room_id: MainRoom::Main,
                            correlation_id: id,
                            causation_id: None,
                            sender: Actor::System,
                            recipients: vec![Recipient::Me],
                            created_at: group.accepted_at,
                        },
                        content: EnvelopePayload::ContestPreflightResult(ContestPreflightResult {
                            contest_id: event_contest,
                            plan_id: event_plan,
                            status: PreflightStatus::Confirmed,
                            confirmation: Some(Confirmation::Explicit),
                            error: None,
                        }),
                    })?;
                    // Historical Survey wrote the result without a contest_events link.
                    Ok(group.accepted(id))
                })?;
                let hold = GenerationHold::load(db, &grant, now)?;
                if accepted {
                    assert!(hold.has_funded_plan_consent(db, Some(0.0005))?);
                } else {
                    assert_eq!(
                        hold.has_funded_plan_consent(db, Some(0.0005)).unwrap_err().domain_code(),
                        Some(ErrorCode::INVALID_STATE_TRANSITION),
                    );
                }
            }
            Ok(())
        }).unwrap();
    }

    fn fixture(db: &mut Connection) -> ExecutionGrant {
        fixture_for_contest(db, None)
    }
    fn fixture_for_contest(db: &mut Connection, contest: Option<ContestId>) -> ExecutionGrant {
        fixture_for_kind(db, contest, WorkKind::Reply)
    }

    fn fixture_for_kind(
        db: &mut Connection,
        contest: Option<ContestId>,
        kind: WorkKind,
    ) -> ExecutionGrant {
        let id = EventId::new();
        let result = crate::commit::commit(db, id, "fixture", "native-generation", |tx, group| {
            group.push(
                tx,
                ProducerEnvelope {
                    base: EnvelopeBase {
                        version: 1,
                        id,
                        room_id: MainRoom::Main,
                        correlation_id: id,
                        causation_id: None,
                        sender: Actor::Me,
                        recipients: vec![Recipient::Member("alice".parse().unwrap())],
                        created_at: group.accepted_at,
                    },
                    content: EnvelopePayload::UserMessage(UserMessage {
                        input: UserMessageInput {
                            message_id: id.to_string().parse().unwrap(),
                            text: Text::new("@alice Real retained input").unwrap(),
                            quote: None,
                            reply_to: None,
                            tournament_entry_tokens: None,
                        },
                        body: "Real retained input".into(),
                        resolved_quotes: vec![],
                        debate_id: None,
                        case_id: None,
                        contest_id: None,
                    }),
                },
            )?;
            Ok(group.accepted(id))
        })
        .unwrap();
        let nick: MemberNick = "alice".parse().unwrap();
        let step = kind.new_mode_kind().map(|_| StepId::new());
        let context = match (contest, step) {
            (Some(contest), Some(step)) => ContextId(format!("contest:{contest}:{step}:{nick}")),
            _ => ContextId(nick.to_string()),
        };
        let pos = crate::history::project(
            db,
            &crate::history::attributed(
                &result.events[0],
                context.clone(),
                "native.source",
                HistoryRole::User,
                None,
                "Real retained input".into(),
            )
            .unwrap(),
        )
        .unwrap()
        .unwrap();
        db.execute(
            "INSERT INTO catalog VALUES ('test/native',4096,512,?,'[]',?)",
            params![
                serde_json::json!({"prompt":"0.000001","completion":"0.000002"}).to_string(),
                chrono::Utc::now().to_rfc3339()
            ],
        )
        .unwrap();
        if let Some(contest) = contest {
            let contest_kind = kind.new_mode_kind().unwrap_or(ContestKind::Probe);
            db.execute(
                "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,?,1,1,'{}',0)",
                params![contest.to_string(), serde_json::to_value(contest_kind).unwrap().as_str()],
            ).unwrap();
        }
        let work = Work {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            in_reply_to_message_id: step.is_none().then(|| id.to_string().parse().unwrap()),
            kind: kind.clone(),
            target: Target::Member(nick.clone()),
            context_id: context,
            trigger_event_id: id,
            history_through: pos,
            attempt: 1,
            debate_id: None,
            round: None,
            replay: None,
            case_id: None,
            prompt_ref: kind.new_mode_composition().map(|template| PromptRef {
                template_id: Text::diagnostic(template),
                pack_version: Text::diagnostic("fixture"),
                template_hash: Text::diagnostic("fixture"),
            }),
            max_output_tokens: Some(100),
            contest_id: contest,
            step_id: step,
        };
        if let (Some(contest), Some(step)) = (contest, step) {
            crate::contest_steps::insert(
                db,
                &ContestStep {
                    contest_id: contest,
                    step_id: step,
                    ordinal: 1,
                    script_version: Text::diagnostic("fixture"),
                    move_name: ContestMove::Fanout,
                    inputs: vec![id],
                    assignments: vec![ContestAssignment {
                        target: work.target.clone(),
                        context_id: work.context_id.clone(),
                        payload_refs: vec![id],
                        work_id: Some(work.work_id),
                    }],
                },
                result.events[0].commit.seq,
            )
            .unwrap();
        }
        crate::work::insert(
            db,
            &work,
            &ExecutorBinding {
                model: Text::new("test/native").unwrap(),
                effort: ReasoningEffort::Low,
            },
            None,
        )
        .unwrap();
        crate::leases::claim(
            db,
            work.work_id,
            &ExecutorKey::Member(nick),
            chrono::Utc::now(),
            None,
        )
        .unwrap()
        .unwrap()
    }

    #[test]
    fn preparing_a_native_generation_is_known_unsent_and_idempotent() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                assert_eq!(hold.amount_micros(), 220);
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 440);
                assert_eq!(daily(&tx, "2026-12-04")?.unknown_calls, 0);
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                assert!(
                    !tx.query_row("SELECT provider_may_have_started FROM work", [], |r| r
                        .get::<_, bool>(0))?
                );
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 440);
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn superseded_unsent_preparation_does_not_block_recovery() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let work = grant.work.work_id;
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                release_known_generation(&tx, work)?;
                check_previous_generations(&tx, work, grant.work.attempt + 1)?;
                tx.execute(
                    "UPDATE attempts SET provider_request_id='possible-wire' WHERE work_id=?",
                    [work.to_string()],
                )?;
                assert!(check_previous_generations(&tx, work, grant.work.attempt + 1).is_err());
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn existing_unmanaged_unknown_generation_cannot_be_relabelled_unsent() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                start_budgeted(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                let before = daily(&tx, "2026-12-04")?;
                assert!(
                    prepare_generation(
                        &tx,
                        &mut grant,
                        chrono::Utc::now(),
                        "2026-12-04",
                        Some(20),
                        1_000_000
                    )
                    .is_err()
                );
                assert_eq!(daily(&tx, "2026-12-04")?, before);
                assert_eq!(before.unknown_calls, 1);
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn settled_zero429_returns_cash_before_four_unique_sends_of_one_generation() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                for ordinal in 1..=constants::MAX_RATE_LIMIT_SENDS {
                    let hold = GenerationHold::load(&tx, &grant, chrono::Utc::now())?;
                    let id = format!("physical-{ordinal}");
                    prepare_wire(&tx, &hold, &id, 220)?;
                    assert_eq!(daily(&tx, hold.day())?.reserved_micros, 440);
                    send_wire(&tx, &id)?;
                    assert_eq!(daily(&tx, hold.day())?.unknown_calls, 1);
                    assert!(
                        finish_generation_send(&tx, &id, true).is_err(),
                        "status alone cannot restore sending cash"
                    );
                    settle_wire(&tx, &id, 0, Some(429))?;
                    finish_generation_send(&tx, &id, true)?;
                    finish_generation_send(&tx, &id, true)?;
                    assert_eq!(daily(&tx, hold.day())?.reserved_micros, 440);
                    assert_eq!(daily(&tx, hold.day())?.unknown_calls, 0);
                    assert_eq!(
                        tx.query_row(
                            "SELECT attempt_no FROM admission_starts WHERE start_id=?",
                            [id],
                            |r| r.get::<_, u32>(0)
                        )?,
                        ordinal
                    );
                }
                let hold = GenerationHold::load(&tx, &grant, chrono::Utc::now())?;
                assert!(atomic(&tx, || prepare_wire(&tx, &hold, "fifth", 220)).is_err());
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
                        .get::<_, i64>(0))?,
                    4
                );
                abandon_generation(&tx, &grant, chrono::Utc::now())?;
                assert_eq!(
                    daily(&tx, "2026-12-04")?.reserved_micros,
                    220,
                    "future logical attempt pool remains held"
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn actual_wire_can_be_smaller_than_source_and_success_releases_only_remainder() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(100),
                    1_000_000,
                )?;
                assert_eq!(hold.amount_micros(), 300);
                prepare_wire(&tx, &hold, "smaller", 220)?;
                assert_eq!(
                    tx.query_row(
                        "SELECT amount_micros FROM reservations WHERE reservation_id=?",
                        [reservation(grant.work.work_id, grant.work.attempt)],
                        |r| r.get::<_, i64>(0)
                    )?,
                    80
                );
                send_wire(&tx, "smaller")?;
                settle_wire(&tx, "smaller", 7, None)?;
                finish_generation_send(&tx, "smaller", false)?;
                finish_generation_send(&tx, "smaller", false)?;
                assert_eq!(daily(&tx, "2026-12-04")?.spent_micros, 7);
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 300);
                assert_eq!(daily(&tx, "2026-12-04")?.unknown_calls, 0);
                assert_eq!(
                    tx.query_row("SELECT settled_cost_micros FROM attempts", [], |r| r
                        .get::<_, i64>(0))?,
                    7
                );
                assert!(GenerationHold::load(&tx, &grant, chrono::Utc::now()).is_err());
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn unknown_physical_send_retains_its_bound_and_cannot_authorize_another_send() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(100),
                    1_000_000,
                )?;
                prepare_wire(&tx, &hold, "unknown", 220)?;
                send_wire(&tx, "unknown")?;
                tx.execute(
                    "UPDATE admission_starts SET state='unknown' WHERE start_id='unknown'",
                    [],
                )?;
                finish_generation_send(&tx, "unknown", false)?;
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 520);
                assert_eq!(daily(&tx, "2026-12-04")?.unknown_calls, 1);
                assert!(GenerationHold::load(&tx, &grant, chrono::Utc::now()).is_err());
                assert!(finish_generation_send(&tx, "unknown", true).is_err());
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                assert!(
                    !has_due_lost_ids(&tx, chrono::Utc::now() + chrono::Duration::hours(1))?,
                    "legacy estimate must not settle the same physical exposure twice"
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn actual_zero_receipt_without_id_does_not_prove_no_generation_or_authorize_retry() {
        let store = crate::Store::open(":memory:").unwrap();
        store.call(|db| {
            let mut grant=fixture(db);let tx=db.transaction()?;
            let hold=prepare_generation(&tx,&mut grant,chrono::Utc::now(),"2026-12-04",Some(20),1_000_000)?;
            prepare_wire(&tx,&hold,"zero-receipt",220)?;send_wire(&tx,"zero-receipt")?;
            settle_wire(&tx,"zero-receipt",0,Some(429))?;
            // A genuine usage.cost=0 receipt is financial evidence, but the
            // sealed HTTP no-generation proof did not accompany it.
            tx.execute("UPDATE admission_starts SET generation_no_charge=0 WHERE start_id='zero-receipt'",[])?;
            let before=daily(&tx,"2026-12-04")?;
            assert!(finish_generation_send(&tx,"zero-receipt",true).is_err());
            assert_eq!(daily(&tx,"2026-12-04")?,before);
            finish_generation_send(&tx,"zero-receipt",false)?;
            assert!(GenerationHold::load(&tx,&grant,chrono::Utc::now()).is_err());
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,1);
            assert_eq!(daily(&tx,"2026-12-04")?.reserved_micros,220);
            tx.commit()?;Ok(())
        }).unwrap();
    }

    #[test]
    fn rollover_zero_rejection_returns_to_source_day_then_next_wire_moves_exact_share() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-03",
                    Some(20),
                    1_000_000,
                )?;
                prepare_wire(&tx, &hold, "old-day", 220)?;
                // The actual send gate moved this physical share after midnight.
                ensure_day(&tx, "2026-12-04")?;
                release_daily(&tx, "2026-12-03", 220)?;
                update_daily(&tx, "2026-12-04", 0, 220, 0)?;
                tx.execute(
                    "UPDATE admission_starts SET day='2026-12-04' WHERE start_id='old-day'",
                    [],
                )?;
                send_wire(&tx, "old-day")?;
                settle_wire(&tx, "old-day", 0, Some(429))?;
                finish_generation_send(&tx, "old-day", true)?;
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 0);
                assert_eq!(daily(&tx, "2026-12-03")?.reserved_micros, 440);
                let hold = GenerationHold::load(&tx, &grant, chrono::Utc::now())?;
                assert_eq!(hold.run_id(), Some("native-run"));
                prepare_wire_on_day(&tx, &hold, "today", 220, "2026-12-04")?;
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 220);
                assert_eq!(daily(&tx, "2026-12-03")?.reserved_micros, 220);
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn no_send_synthetic_zero_is_ignored_and_common_terminal_cleanup_releases_cash() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                let record = UsageRecord {
                    provider_metadata: Default::default(),
                    work_id: grant.work.work_id,
                    attempt: grant.work.attempt,
                    target: grant.work.target.clone(),
                    context_id: grant.work.context_id.clone(),
                    provider_request_id: None,
                    model: grant.binding.model.clone(),
                    started_at: chrono::Utc::now(),
                    ended_at: Some(chrono::Utc::now()),
                    outcome: UsageOutcome::Failed,
                    usage: Some(Usage {
                        input_tokens: 0,
                        output_tokens: 0,
                        cost_usd: Some(0.0),
                    }),
                    estimated_cost_usd: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                    response_model: None,
                    day: "2026-12-04".into(),
                };
                reconcile(&tx, &record)?;
                assert_eq!(
                    tx.query_row("SELECT settled_cost_micros FROM attempts", [], |r| r
                        .get::<_, Option<i64>>(0))?,
                    None,
                    "renderer zero is no receipt"
                );
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 440);
                release_unstarted_work(&tx, grant.work.work_id)?;
                release_unstarted_work(&tx, grant.work.work_id)?;
                assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 0);
                assert_eq!(daily(&tx, "2026-12-04")?.unknown_calls, 0);
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn fresh_native_lease_reuses_only_the_same_proven_unsent_generation_and_cash() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant = fixture(db);
                let tx = db.transaction()?;
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                for _ in 0..3 {
                    let old_fence = grant.fence;
                    crate::leases::recover(&tx, true, chrono::Utc::now())?;
                    grant = crate::leases::claim(
                        &tx,
                        grant.work.work_id,
                        &grant.owner,
                        chrono::Utc::now(),
                        None,
                    )?
                    .unwrap();
                    assert_eq!(grant.work.attempt, 1);
                    assert!(grant.fence > old_fence);
                    let hold = prepare_generation(
                        &tx,
                        &mut grant,
                        chrono::Utc::now(),
                        "2026-12-04",
                        Some(20),
                        1_000_000,
                    )?;
                    assert_eq!(hold.fence(), grant.fence);
                    assert_eq!(hold.amount_micros(), 220);
                    assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 440);
                    assert_eq!(
                        tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                        1
                    );
                }
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn another_logical_attempt_cannot_reset_zero429_limit_or_resend_a_previously_unknown_call() {
        for unknown in [false, true] {
            let store = crate::Store::open(":memory:").unwrap();
            store
                .call(move |db| {
                    let mut grant = fixture(db);
                    let work = grant.work.work_id;
                    let tx = db.transaction()?;
                    let hold = prepare_generation(
                        &tx,
                        &mut grant,
                        chrono::Utc::now(),
                        "2026-12-04",
                        Some(20),
                        1_000_000,
                    )?;
                    prepare_wire(&tx, &hold, "prior", 220)?;
                    send_wire(&tx, "prior")?;
                    if unknown {
                        tx.execute(
                            "UPDATE admission_starts SET state='unknown' WHERE start_id='prior'",
                            [],
                        )?;
                        finish_generation_send(&tx, "prior", false)?;
                        // A later genuine receipt corrects money, not resend rights.
                        settle_wire(&tx, "prior", 7, None)?;
                        finish_generation_send(&tx, "prior", false)?;
                    } else {
                        settle_wire(&tx, "prior", 0, Some(429))?;
                        finish_generation_send(&tx, "prior", true)?;
                        for ordinal in 2..=constants::MAX_RATE_LIMIT_SENDS {
                            let hold = GenerationHold::load(&tx, &grant, chrono::Utc::now())?;
                            let start = format!("rejection-{ordinal}");
                            prepare_wire(&tx, &hold, &start, 220)?;
                            send_wire(&tx, &start)?;
                            settle_wire(&tx, &start, 0, Some(429))?;
                            finish_generation_send(&tx, &start, true)?;
                        }
                    }
                    let before = daily(&tx, "2026-12-04")?;
                    let error = check_previous_generations(&tx, work, 2)
                        .expect_err("a new ordinal cannot bypass the physical send history");
                    assert!(
                        error
                            .to_string()
                            .contains("cannot authorize an automatic resend")
                    );
                    // Model an internally valid next lease even though normal
                    // recovery (checked below) would never issue this grant.
                    tx.execute_batch("SAVEPOINT next_ordinal_fixture")?;
                    tx.execute(
                        "UPDATE work SET attempt=2 WHERE work_id=?",
                        [work.to_string()],
                    )?;
                    let mut next = grant.clone();
                    next.work.attempt = 2;
                    let error = match prepare_generation(
                        &tx, &mut next, chrono::Utc::now(), "2026-12-04", Some(20), 1_000_000,
                    ) {
                        Ok(_) => panic!("preparation must refuse the next ordinal"),
                        Err(error) => error,
                    };
                    assert_eq!(error.domain_code(), Some(ErrorCode::INVALID_COMMAND));
                    assert!(error.to_string().contains("cannot authorize an automatic resend"));
                    assert_eq!(daily(&tx, "2026-12-04")?, before);
                    assert!(!tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=2)",
                        [work.to_string()],
                        |row| row.get::<_, bool>(0),
                    )?);
                    tx.execute_batch("ROLLBACK TO next_ordinal_fixture; RELEASE next_ordinal_fixture")?;
                    crate::leases::recover(&tx, true, chrono::Utc::now())?;
                    let saved = crate::work::record(&tx, work)?.unwrap();
                    assert_eq!(saved.status, WorkStatus::Failed);
                    assert_eq!(saved.attempt, u32::from(unknown));
                    assert_eq!(
                        saved.error.unwrap().code,
                        if unknown {
                            ErrorCode::PROVIDER_ERROR
                        } else {
                            ErrorCode::RATE_LIMITED
                        }
                    );
                    assert!(
                        crate::leases::claim(&tx, work, &grant.owner, chrono::Utc::now(), None)?
                            .is_none()
                    );
                    let after = daily(&tx, "2026-12-04")?;
                    assert_eq!(after.spent_micros, if unknown { 7 } else { 0 });
                    assert_eq!(after.spent_micros, before.spent_micros);
                    assert_eq!(after.unknown_calls, 0);
                    assert_eq!(after.reserved_micros, 0);
                    assert_eq!(
                        tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                        1
                    );
                    tx.commit()?;
                    Ok(())
                })
                .unwrap();
        }
    }

    #[test]
    fn reopened_definite_failure_cannot_switch_to_another_run() -> Result<()> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("run.db");
        crate::Store::open(&path)?.close();
        let mut db = Connection::open(&path)?;
        let mut grant = fixture(&mut db);
        let day = "2026-12-04";
        let now = chrono::Utc::now();
        let tx = db.transaction()?;
        let hold = prepare_generation(&tx, &mut grant, now, day, Some(20), 1_000_000)?;
        prepare_wire(&tx, &hold, "first-run", 220)?;
        send_wire(&tx, "first-run")?;
        record_native_failure(&tx, "first-run", NativeFailureOutcome::Definite)?;
        tx.execute(
            "UPDATE admission_runs SET ceiling_micros=220 WHERE run_id='native-run'",
            [],
        )?;
        tx.execute("UPDATE admission_starts SET state='unknown',outcome_status=503 WHERE start_id='first-run'", [])?;
        finish_generation_send(&tx, "first-run", false)?;
        let deadline = now + chrono::Duration::seconds(120);
        tx.execute(
            "UPDATE work SET execution_deadline=? WHERE work_id=?",
            params![deadline.to_rfc3339(), grant.work.work_id.to_string()],
        )?;
        tx.commit()?;
        drop(db);

        let mut db = Connection::open(path)?;
        let tx = db.transaction()?;
        restore_managed_generations(&tx)?;
        assert!(generation_has_definite_end(
            &tx,
            grant.work.work_id,
            grant.work.attempt
        )?);
        crate::leases::recover(&tx, true, now)?;
        grant = crate::leases::claim(&tx, grant.work.work_id, &grant.owner, now, None)?.unwrap();
        assert_eq!(grant.work.attempt, 2);
        assert_eq!(grant.deadline, Some(deadline));
        let hold = prepare_generation(&tx, &mut grant, now, day, Some(20), 1_000_000)?;
        assert_eq!(hold.run_id(), Some("native-run"));
        tx.execute(
            "INSERT INTO admission_runs VALUES ('fresh-run',1000000,0)",
            [],
        )?;
        tx.execute("INSERT INTO admission_jobs(run_id,job_id,fingerprint,contracts_json,amount_micros,remaining_micros,held_micros,choice,approved,day) VALUES ('fresh-run','retry','quote','{}',220,220,0,'paid',1,?)", [day])?;
        assert!(transfer_generation_cash(&tx, &hold, "fresh-run", "retry").is_err());
        assert_eq!(prepaid_run_debit(&tx)?, 220);
        assert_eq!(
            tx.query_row(
                "SELECT debited_micros FROM admission_runs WHERE run_id='fresh-run'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(daily(&tx, day)?.unknown_calls, 1);
        tx.commit()?;
        Ok(())
    }

    #[test]
    fn terminal_work_returns_ordinal_after_a_single_sealed_zero() {
        for terminal in [WorkStatus::Cancelled, WorkStatus::Failed] {
            let store = crate::Store::open(":memory:").unwrap();
            store
                .call(move |db| {
                    let mut grant = fixture(db);
                    let day = "2026-12-04";
                    let tx = db.transaction()?;
                    let hold = prepare_generation(
                        &tx,
                        &mut grant,
                        chrono::Utc::now(),
                        day,
                        Some(20),
                        1_000_000,
                    )?;
                    prepare_wire(&tx, &hold, "only-rejection", 220)?;
                    send_wire(&tx, "only-rejection")?;
                    settle_wire(&tx, "only-rejection", 0, Some(429))?;
                    finish_generation_send(&tx, "only-rejection", true)?;
                    let seq: i64 =
                        tx.query_row("SELECT MAX(seq) FROM events", [], |row| row.get(0))?;
                    crate::work::finish(
                        &tx,
                        grant.work.work_id,
                        terminal,
                        Cursor::new(seq).unwrap(),
                    )?;
                    assert_eq!(
                        crate::work::record(&tx, grant.work.work_id)?
                            .unwrap()
                            .attempt,
                        0
                    );
                    assert_eq!(daily(&tx, day)?.reserved_micros, 0);
                    assert_eq!(daily(&tx, day)?.spent_micros, 0);
                    assert_eq!(
                        tx.query_row(
                            "SELECT COUNT(*) FROM admission_starts WHERE generation_no_charge=1",
                            [],
                            |row| row.get::<_, i64>(0)
                        )?,
                        1
                    );
                    tx.commit()?;
                    Ok(())
                })
                .unwrap();
        }
    }

    #[test]
    fn cancelled_generation_returns_ordinal_when_prepared_send_is_abandoned() -> Result<()> {
        for sealed_first in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("cancel.db");
            crate::Store::open(&path)?.close();
            let mut db = Connection::open(&path)?;
            let mut grant = fixture(&mut db);
            let work = grant.work.work_id;
            let day = "2026-12-04";
            let tx = db.transaction()?;
            let hold = prepare_generation(
                &tx,
                &mut grant,
                chrono::Utc::now(),
                day,
                Some(20),
                1_000_000,
            )?;
            if sealed_first {
                prepare_wire(&tx, &hold, "rejected", 220)?;
                send_wire(&tx, "rejected")?;
                settle_wire(&tx, "rejected", 0, Some(429))?;
                finish_generation_send(&tx, "rejected", true)?;
            }
            prepare_wire(&tx, &hold, "unsent", 220)?;
            let seq: i64 = tx.query_row("SELECT MAX(seq) FROM events", [], |r| r.get(0))?;
            crate::work::finish(&tx, work, WorkStatus::Cancelled, Cursor::new(seq).unwrap())?;
            assert_eq!(crate::work::record(&tx, work)?.unwrap().attempt, 1);
            tx.commit()?;

            let tx = db.transaction()?;
            release_daily(&tx, day, 220)?;
            native_prepaid::run_delta(&tx, "native-run", -220)?;
            tx.execute(
                "UPDATE admission_jobs SET remaining_micros=220 WHERE job_id='wire:unsent'",
                [],
            )?;
            tx.execute(
                "UPDATE admission_starts SET state='abandoned' WHERE start_id='unsent'",
                [],
            )?;
            abandon_generation_send(&tx, "unsent")?;
            tx.commit()?;
            drop(db);

            for _ in 0..2 {
                let mut reopened = Connection::open(&path)?;
                let tx = reopened.transaction()?;
                restore_managed_generations(&tx)?;
                abandon_generation_send(&tx, "unsent")?;
                assert_eq!(crate::work::record(&tx, work)?.unwrap().attempt, 0);
                assert_eq!(daily(&tx, day)?.reserved_micros, 0);
                assert_eq!(daily(&tx, day)?.spent_micros, 0);
                let audit = tx.query_row(
                    "SELECT SUM(state='abandoned'),SUM(generation_no_charge) FROM admission_starts",
                    [],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
                )?;
                assert_eq!(audit, (1, i64::from(sealed_first)));
                tx.commit()?;
            }
        }
        Ok(())
    }

    #[test]
    fn a_real_settled_generation_can_fund_its_second_format_repair_generation() {
        let store = crate::Store::open(":memory:").unwrap();
        store
            .call(|db| {
                let mut grant =
                    fixture_for_kind(db, Some(ContestId::new()), WorkKind::ForecastEstimate);
                let tx = db.transaction()?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                prepare_wire(&tx, &hold, "actual", 220)?;
                send_wire(&tx, "actual")?;
                settle_wire(&tx, "actual", 7, None)?;
                finish_generation_send(&tx, "actual", false)?;
                crate::judge_repairs::save_mode(
                    &tx,
                    &grant.work,
                    &JudgeRepairData {
                        attempt: 2,
                        rejected_output: "invalid estimate".into(),
                        validation_errors: vec!["Expected a structured forecast estimate".into()],
                    },
                )?;
                crate::leases::recover(&tx, true, chrono::Utc::now())?;
                grant = crate::leases::claim(
                    &tx,
                    grant.work.work_id,
                    &grant.owner,
                    chrono::Utc::now(),
                    None,
                )?
                .unwrap();
                assert_eq!(grant.work.attempt, 2);
                prepare_generation(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1_000_000,
                )?;
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    2
                );
                assert_eq!(daily(&tx, "2026-12-04")?.spent_micros, 7);
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn terminal_deadline_releases_only_the_untransferred_logical_remainder() -> Result<()> {
        const WIRE: i64 = 17_310;
        const REMAINDER: i64 = 23_925;
        const DAY: &str = "2026-12-04";

        for state in ["sending", "unknown", "prepared"] {
            let store = crate::Store::open(":memory:")?;
            store.call(move |db| {
                let mut grant = fixture(db);
                let work = grant.work.work_id;
                let now = chrono::Utc::now();
                let tx = db.transaction()?;
                tx.execute(
                    "UPDATE catalog SET context_length=131072,pricing_json=?",
                    [json!({"prompt":"0.000001","completion":"0"}).to_string()],
                )?;
                let hold = prepare_generation(
                    &tx,
                    &mut grant,
                    now,
                    DAY,
                    Some((WIRE + REMAINDER) as u64),
                    1_000_000,
                )?;
                assert_eq!(hold.amount_micros(), WIRE + REMAINDER);
                prepare_wire(&tx, &hold, "deadline", WIRE)?;
                if state != "prepared" {
                    send_wire(&tx, "deadline")?;
                }
                if state == "unknown" {
                    tx.execute(
                        "UPDATE admission_starts SET state='unknown' WHERE start_id='deadline'",
                        [],
                    )?;
                }

                // Lease cleanup alone may leave work recoverable. It must
                // not release the active generation remainder.
                release_unstarted_lease(&tx, work)?;
                assert_eq!(daily(&tx, DAY)?.reserved_micros, WIRE + REMAINDER);
                let before = marker(&tx, work, 1)?.unwrap();
                tx.execute(
                    "UPDATE work SET execution_deadline=? WHERE work_id=?",
                    params![
                        (now - chrono::Duration::seconds(1)).to_rfc3339(),
                        work.to_string()
                    ],
                )?;
                let seq: i64 = tx.query_row("SELECT MAX(seq) FROM events", [], |r| r.get(0))?;
                crate::work::finish(&tx, work, WorkStatus::Failed, Cursor::new(seq).unwrap())?;
                release_unstarted_work(&tx, work)?;
                assert_eq!(marker(&tx, work, 1)?.unwrap(), before);
                let wire: (String, i64) = tx.query_row(
                    "SELECT state,amount_micros FROM admission_starts WHERE start_id='deadline'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                assert_eq!(wire, (state.into(), WIRE));

                let spend = daily(&tx, DAY)?;
                if state == "prepared" {
                    // The physical permit has not yet proved abandonment.
                    assert_eq!(
                        (spend.reserved_micros, spend.unknown_calls),
                        (WIRE + REMAINDER, 0)
                    );
                    release_daily(&tx, DAY, WIRE)?;
                    native_prepaid::run_delta(&tx, "native-run", -WIRE)?;
                    tx.execute(
                        "UPDATE admission_starts SET state='abandoned' WHERE start_id='deadline'",
                        [],
                    )?;
                    abandon_generation_send(&tx, "deadline")?;
                    abandon_generation_send(&tx, "deadline")?;
                    assert_eq!(daily(&tx, DAY)?.reserved_micros, 0);
                } else {
                    assert_eq!(
                        (spend.reserved_micros, spend.unknown_calls),
                        (WIRE, 1),
                        "{state}"
                    );
                    settle_wire(&tx, "deadline", 7, None)?;
                    finish_generation_send(&tx, "deadline", false)?;
                    assert_eq!(daily(&tx, DAY)?.spent_micros, 7);
                    assert_eq!(daily(&tx, DAY)?.reserved_micros, 0);
                }
                tx.commit()?;
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn deleting_work_during_send_preserves_only_financial_evidence_and_never_recreates_cash() {
        for zero in [false, true] {
            let store = crate::Store::open(":memory:").unwrap();
            store
                .call(move |db| {
                    let mut grant = fixture(db);
                    let tx = db.transaction()?;
                    let hold = prepare_generation(
                        &tx,
                        &mut grant,
                        chrono::Utc::now(),
                        "2026-12-04",
                        Some(100),
                        1_000_000,
                    )?;
                    prepare_wire(&tx, &hold, "deleted", 220)?;
                    send_wire(&tx, "deleted")?;
                    // Normal clear releases the future dispatch pool, then removes
                    // Work while the current physical charge remains unresolved.
                    release_unstarted_work(&tx, grant.work.work_id)?;
                    assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 220);
                    tx.execute(
                        "DELETE FROM work WHERE work_id=?",
                        [grant.work.work_id.to_string()],
                    )?;
                    settle_wire(
                        &tx,
                        "deleted",
                        if zero { 0 } else { 7 },
                        if zero { Some(429) } else { None },
                    )?;
                    finish_generation_send(&tx, "deleted", zero)?;
                    finish_generation_send(&tx, "deleted", zero)?;
                    assert_eq!(daily(&tx, "2026-12-04")?.reserved_micros, 0);
                    assert_eq!(daily(&tx, "2026-12-04")?.unknown_calls, 0);
                    assert_eq!(
                        daily(&tx, "2026-12-04")?.spent_micros,
                        if zero { 0 } else { 7 }
                    );
                    assert!(!tx.query_row("SELECT unresolved FROM attempts", [], |r| {
                        r.get::<_, bool>(0)
                    })?);
                    assert_eq!(
                        tx.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                        0
                    );
                    tx.commit()?;
                    Ok(())
                })
                .unwrap();
        }
    }

    #[test]
    fn capped_pool_counts_transferred_native_cash_until_actual_settlement() {
        for zero in [false, true] {
            let store = crate::Store::open(":memory:").unwrap();
            store.call(move |db| {
                let contest=ContestId::new();let plan=PlanId::new();
                let mut grant=fixture_for_contest(db,Some(contest));let tx=db.transaction()?;
                tx.execute("UPDATE contests SET plan_id=?,plan_json=? WHERE contest_id=?",params![plan.to_string(),json!({"settings":{"remainingBudgetCapMicros":1000},"estimate":{"reservedUsd":0}}).to_string(),contest.to_string()])?;
                tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',220) WHERE work_id=?",params![plan.to_string(),grant.work.work_id.to_string()])?;
                reserve_capped_plan(&tx,contest,plan,"2026-12-04",1000,0.,1_000_000)?;
                tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),format!("plan:{plan}")])?;
                let cap=capped_budget::PlanCap {plan,contest,amount:1000};
                let hold=prepare_generation(&tx,&mut grant,chrono::Utc::now(),"2026-12-04",Some(20),1_000_000)?;
                assert_eq!(hold.amount_micros(),220);
                prepare_wire(&tx,&hold,"capped-wire",220)?;
                assert_eq!(capped_budget::refresh_pool(&tx,&cap,"2026-12-04",1_000_000)?,780,"prepared physical exposure is not unused stage cash");
                send_wire(&tx,"capped-wire")?;
                tx.execute("UPDATE admission_starts SET state='unknown' WHERE start_id='capped-wire'",[])?;
                assert_eq!(capped_budget::refresh_pool(&tx,&cap,"2026-12-04",1_000_000)?,780,"unknown physical exposure cannot reopen the cap");
                settle_wire(&tx,"capped-wire",if zero {0}else{7},if zero {Some(429)}else{None})?;
                finish_generation_send(&tx,"capped-wire",zero)?;
                assert_eq!(capped_budget::refresh_pool(&tx,&cap,"2026-12-04",1_000_000)?,if zero {780}else{993},"zero returns legacy cash once; actual7 refunds only213");
                assert_eq!(daily(&tx,"2026-12-04")?.spent_micros,if zero {0}else{7});
                assert_eq!(daily(&tx,"2026-12-04")?.reserved_micros,if zero {1000}else{993});
                tx.commit()?;Ok(())
            }).unwrap();
        }
    }

    #[test]
    fn late_older_receipt_counts_every_physical_charge_without_replacing_latest_identity_or_hold() {
        for latest_state in ["prepared", "unknown", "settled"] {
            let store = crate::Store::open(":memory:").unwrap();
            store.call(move |db| {
                let contest=ContestId::new();let plan=PlanId::new();
                let mut grant=fixture_for_contest(db,Some(contest));let tx=db.transaction()?;
                tx.execute("UPDATE contests SET plan_id=?,plan_json=? WHERE contest_id=?",params![plan.to_string(),json!({"settings":{"remainingBudgetCapMicros":1000},"estimate":{"reservedUsd":0}}).to_string(),contest.to_string()])?;
                tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',220) WHERE work_id=?",params![plan.to_string(),grant.work.work_id.to_string()])?;
                reserve_capped_plan(&tx,contest,plan,"2026-12-04",1000,0.,1_000_000)?;
                tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),format!("plan:{plan}")])?;
                let cap=capped_budget::PlanCap {plan,contest,amount:1000};
                let hold=prepare_generation(&tx,&mut grant,chrono::Utc::now(),"2026-12-04",Some(20),1_000_000)?;
                prepare_wire(&tx,&hold,"older",220)?;send_wire(&tx,"older")?;
                settle_wire(&tx,"older",0,Some(429))?;finish_generation_send(&tx,"older",true)?;
                let hold=GenerationHold::load(&tx,&grant,chrono::Utc::now())?;
                prepare_wire(&tx,&hold,"latest",220)?;
                if latest_state!="prepared" {
                    send_wire(&tx,"latest")?;
                    tx.execute("UPDATE admission_starts SET provider_request_id='latest-generation' WHERE start_id='latest'",[])?;
                    if latest_state=="settled" {settle_wire(&tx,"latest",1,None)?;} else {tx.execute("UPDATE admission_starts SET state='unknown' WHERE start_id='latest'",[])?;}
                    finish_generation_send(&tx,"latest",false)?;
                }
                let before:(String,Option<String>)=tx.query_row("SELECT outcome,provider_request_id FROM attempts",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
                // The public lifecycle already charged this late actual receipt.
                // Projection must include it without settling/releasing latest.
                update_daily(&tx,"2026-12-04",7,0,0)?;
                tx.execute("UPDATE admission_runs SET debited_micros=debited_micros+7 WHERE run_id='native-run'",[])?;
                tx.execute("UPDATE admission_starts SET settled_cost_micros=7,provider_request_id='older-late-generation',generation_no_charge=0 WHERE start_id='older'",[])?;
                restore_managed_generations(&tx)?;
                let logical_cost: Option<i64> = tx.query_row("SELECT reported_cost_micros FROM attempts",[],|r|r.get(0))?;
                assert_eq!(logical_cost, Some(if latest_state=="settled" {8} else {7}));
                finish_generation_send(&tx,"older",false)?;
                finish_generation_send(&tx,"older",false)?;
                let expected=if latest_state=="settled" {8}else{7};
                assert_eq!(settled_cost_totals(&tx,Some(contest),None)?,(expected,0));
                assert_eq!(tx.query_row("SELECT outcome,provider_request_id FROM attempts",[],|r|Ok((r.get::<_,String>(0)?,r.get::<_,Option<String>>(1)?)))?,before,"older accounting must retain latest identity/outcome");
                assert_eq!(tx.query_row("SELECT state FROM admission_starts WHERE start_id='latest'",[],|r|r.get::<_,String>(0))?,latest_state);
                assert_eq!(daily(&tx,"2026-12-04")?.unknown_calls,if latest_state=="unknown" {1}else{0});
                assert_eq!(capped_budget::refresh_pool(&tx,&cap,"2026-12-04",1_000_000)?,if latest_state=="settled" {992}else{773});
                if latest_state=="prepared" {assert!(validate_generation_send(&tx,"latest",chrono::Utc::now()).is_err());}
                if latest_state=="unknown" {
                    settle_wire(&tx,"latest",1,None)?;finish_generation_send(&tx,"latest",false)?;
                    assert_eq!(settled_cost_totals(&tx,Some(contest),None)?,(8,0));
                    assert_eq!(capped_budget::refresh_pool(&tx,&cap,"2026-12-04",1_000_000)?,992);
                }
                tx.commit()?;Ok(())
            }).unwrap();
        }
    }
}
