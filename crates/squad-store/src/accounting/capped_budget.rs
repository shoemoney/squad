//! Immutable remaining-balance caps. All mutations share the provider-start transaction.
use super::*;
#[derive(Clone)]
pub(super) struct PlanCap {
    pub plan: PlanId,
    pub contest: ContestId,
    pub amount: i64,
}
pub(super) fn plan_cap(db: &Connection, grant: &ExecutionGrant) -> Result<Option<PlanCap>> {
    plan_cap_for_work(db, &grant.work, grant.binding.model.as_str())
}

pub(super) fn plan_cap_for_work(
    db: &Connection,
    work: &Work,
    model: &str,
) -> Result<Option<PlanCap>> {
    let Some(contest) = work.contest_id else {
        return Ok(None);
    };
    let approval = crate::free_quota::work_paid_approval(db, work, model)?;
    let meta: String = db.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |row| row.get(0),
    )?;
    let meta: serde_json::Value = serde_json::from_str(&meta)?;
    if approval.is_none() && meta.get("planId").is_none() {
        return Ok(None);
    }
    let (raw, current_plan): (Option<String>, Option<String>) = db.query_row(
        "SELECT plan_json,plan_id FROM contests WHERE contest_id=?",
        [contest.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let saved = raw.as_deref().map(saved_cap).transpose()?.flatten();
    let amount = match (saved, &approval) {
        (Some(cap), Some(approval)) => cap.min(approval.cap_micros),
        (None, Some(approval)) => approval.cap_micros,
        (Some(cap), None) if meta.get("planId").is_some() => cap,
        _ => return Ok(None),
    };
    let plan_text = meta.get("planId").and_then(serde_json::Value::as_str);
    if approval.is_some() && plan_text != current_plan.as_deref() {
        return Err(invalid("Paid contest receipt does not cover this plan"));
    }
    let plan = plan_text
        .and_then(|plan| plan.parse().ok())
        .ok_or_else(|| invalid("Invalid capped reservation plan"))?;
    Ok(Some(PlanCap {
        plan,
        contest,
        amount,
    }))
}
fn saved_cap(raw: &str) -> Result<Option<i64>> {
    let saved: serde_json::Value = serde_json::from_str(raw)?;
    let settings = saved
        .get("base")
        .and_then(|base| base.get("settings"))
        .or_else(|| saved.get("settings"));
    let Some(value) = settings.and_then(|settings| settings.get("remainingBudgetCapMicros")) else {
        return Ok(None);
    };
    value
        .as_i64()
        .filter(|amount| *amount >= 0)
        .map(Some)
        .ok_or_else(|| invalid("Invalid remaining-budget cap"))
}

/// Restore the ceiling from a matching legacy human confirmation before a send
/// or receipt consumes the approval. The event's epoch must match the saved work.
pub(super) fn restore_legacy_approved_cap(
    db: &Connection,
    contest: &str,
    plan: &str,
    epoch: i64,
) -> Result<Option<i64>> {
    let saved: Option<(String, f64)> = db.query_row(
        "SELECT c.kind,json_extract(c.plan_json,'$.estimate.reservedUsd')
         FROM contests c WHERE c.contest_id=?1 AND c.plan_id=?2 AND c.epoch=?3
           AND c.kind IN ('debate','forecast')
           AND json_extract(c.plan_json,'$.confirmationRequired')=1
           AND EXISTS(SELECT 1 FROM events e WHERE e.epoch=?3
              AND e.kind=CASE c.kind WHEN 'debate' THEN 'debate.preflight.result'
                  ELSE 'contest.preflight.result' END
              AND COALESCE(json_extract(e.payload,'$.debateId'),json_extract(e.payload,'$.contestId'))=c.contest_id
              AND json_extract(e.payload,'$.planId')=c.plan_id
              AND json_extract(e.payload,'$.status')='confirmed'
              AND json_extract(e.payload,'$.confirmation')='explicit')",
        params![contest, plan, epoch], |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional()?;
    let Some((kind, maximum)) = saved else {
        return Ok(None);
    };
    let amount = if kind == "debate" {
        reservation_micros(maximum)
    } else {
        reported_micros(maximum)
    }
    .map_err(|_| invalid("Invalid saved contest approval amount"))?;
    db.execute(
        "UPDATE contests SET plan_json=json_set(plan_json,'$.settings.remainingBudgetCapMicros',?)
         WHERE contest_id=? AND plan_id=? AND json_type(plan_json,'$.settings.remainingBudgetCapMicros') IS NULL",
        params![amount, contest, plan],
    )?;
    Ok(Some(amount))
}

/// Refresh the saved contest plan's pool and return its available microdollars.
/// Call within the transaction that admits work against the returned balance.
/// An absent or mismatched plan, missing cap, or missing pool is an error.
pub fn refresh_capped_plan_pool(
    tx: &rusqlite::Transaction<'_>,
    contest: ContestId,
    plan: PlanId,
    day: &str,
    max: i64,
) -> Result<i64> {
    let raw: Option<String> = tx.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=? AND plan_id=?",
        params![contest.to_string(), plan.to_string()],
        |row| row.get(0),
    )?;
    let amount = raw
        .as_deref()
        .map(saved_cap)
        .transpose()?
        .flatten()
        .ok_or_else(|| invalid("Missing saved remaining-budget cap"))?;
    refresh_pool(
        tx,
        &PlanCap {
            plan,
            contest,
            amount,
        },
        day,
        max,
    )
}
/// Reuse only this stage's unspent shares, never increase its original cap.
/// Global headroom can restrict this pool further; it can never enlarge the cap.
pub(super) fn refresh_pool(db: &Connection, cap: &PlanCap, day: &str, max: i64) -> Result<i64> {
    let key = format!("plan:{}", cap.plan);
    let (old_day,mut remaining):(String,i64)=db.query_row("SELECT day,amount_micros FROM reservations WHERE reservation_id=? AND plan_id=? AND contest_id=? AND attempt IS NULL AND unresolved=0",params![key,cap.plan.to_string(),cap.contest.to_string()],|row|Ok((row.get(0)?,row.get(1)?)))?;
    if remaining < 0 {
        return Err(invalid("Invalid capped plan balance"));
    }
    let used = cap_exposure(db, cap.contest)?;
    let permitted = if approval_exhausted(db, cap.contest)? {
        0
    } else {
        cap.amount.saturating_sub(used).max(0)
    };
    if old_day != day {
        // The old day's unused hold is not a claim on today's headroom.
        let effective = effective_daily_max(db, day, max)?;
        let global = daily(db, day)?;
        let available = effective
            .saturating_sub(global.spent_micros)
            .saturating_sub(global.reserved_micros)
            .max(0);
        let transferred = permitted.min(available);
        admit(db, day, transferred, effective)?;
        release_daily(db, &old_day, remaining)?;
        ensure_day(db, day)?;
        update_daily(db, day, 0, transferred, 0)?;
        remaining = transferred;
        db.execute(
            "UPDATE reservations SET day=? WHERE reservation_id=?",
            params![day, key],
        )?;
    }
    if remaining > permitted {
        trim_pool(db, &key, day, remaining, permitted)?;
        return Ok(permitted);
    } else if remaining < permitted {
        let max = effective_daily_max(db, day, max)?;
        let global = daily(db, day)?;
        let available = max
            .saturating_sub(global.spent_micros)
            .saturating_sub(global.reserved_micros)
            .max(0);
        let extra = (permitted - remaining).min(available);
        if extra > 0 {
            admit(db, day, extra, max)?;
            update_daily(db, day, 0, extra, 0)?;
            remaining += extra;
        }
    }
    db.execute(
        "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
        params![remaining, remaining as f64 / 1e6, key],
    )?;
    Ok(remaining)
}
fn trim_pool(db: &Connection, key: &str, day: &str, before: i64, permitted: i64) -> Result<()> {
    if before > permitted {
        release_daily(db, day, before - permitted)?;
        db.execute(
            "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
            params![permitted, permitted as f64 / 1e6, key],
        )?;
    }
    Ok(())
}

/// Adjust the currently approved pool after a receipt changes actual exposure.
/// This only shrinks unused cash, on the day the pool owns it.
pub fn trim_native_contest_pool_after_receipt(
    db: &rusqlite::Transaction<'_>,
    start: &str,
    increase: i64,
) -> Result<Option<ContestId>> {
    let facts = db
        .query_row(
            "SELECT c.contest_id,c.plan_id,c.plan_json,a.epoch,
                CASE WHEN json_extract(w.scheduling_meta,'$.planId')=c.plan_id
                     THEN json_extract(w.scheduling_meta,'$.quotaPaidApproval.capMicros') END
         FROM admission_starts s
         JOIN attempts a ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt
         JOIN contests c ON c.contest_id=a.contest_id
         LEFT JOIN work w ON w.work_id=a.work_id
         WHERE s.start_id=? AND s.state='settled' AND s.estimated=0
           AND c.plan_id IS NOT NULL",
            [start],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((contest, plan, plan_json, epoch, mapping_cap)) = facts else {
        return Ok(None);
    };
    let saved = match plan_json.as_deref().map(saved_cap).transpose()?.flatten() {
        Some(amount) => Some(amount),
        None => restore_legacy_approved_cap(db, &contest, &plan, epoch)?,
    };
    let Some(amount) = saved.into_iter().chain(mapping_cap).min() else {
        return Ok(None);
    };
    let contest_id = contest
        .parse()
        .map_err(|_| invalid("Invalid capped contest identity"))?;
    let used = cap_exposure(db, contest_id)?;
    let permitted = amount.saturating_sub(used).max(0);
    let key = format!("plan:{plan}");
    let pool = db.query_row(
        "SELECT day,amount_micros FROM reservations
         WHERE reservation_id=? AND plan_id=? AND contest_id=? AND attempt IS NULL AND unresolved=0",
        params![key, plan, contest],
        |row| Ok((row.get::<_, String>(0)?,row.get::<_, i64>(1)?)),
    ).optional()?;
    let exhausted = if let Some((day, before)) = pool {
        let remaining = before.saturating_sub(increase).max(0);
        trim_pool(db, &key, &day, before, permitted.min(remaining))?;
        increase > before
    } else {
        false
    };
    if exhausted || used > amount {
        db.execute(
            "INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES(?,?,json_object(
                'code','COST_EXCEEDED_APPROVAL','startId',?,'approvedMicros',?,'exposureMicros',?))
             ON CONFLICT(contest_id,scope_key) DO NOTHING",
            params![contest, APPROVAL_EXHAUSTED, start, amount, used],
        )?;
        return Ok(Some(contest_id));
    }
    Ok(None)
}
const APPROVAL_EXHAUSTED: &str = "billing.approval.exceeded";

pub(super) fn approval_exhausted(db: &Connection, contest: ContestId) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM contest_private_maps
          WHERE contest_id=? AND (scope_key=? OR scope_key GLOB 'billing.approval.exceeded:*'))",
        params![contest.to_string(), APPROVAL_EXHAUSTED],
        |row| row.get(0),
    )?)
}

/// Consume a new explicit paid continuation receipt and clear this contest's
/// spending latch atomically. The caller has already validated the rebuilt quote.
pub fn accept_contest_paid_receipt_in(
    tx: &rusqlite::Transaction<'_>,
    contest: ContestId,
    receipt: EventId,
) -> Result<()> {
    let changed = tx.execute(
        "UPDATE contest_private_maps AS receipt SET map_json=json_set(map_json,'$.used',json('true'))
         WHERE contest_id=?1 AND scope_key=?2 AND json_type(map_json,'$.used')='false'
           AND json_extract(map_json,'$.quoteId')=?3 AND json_extract(map_json,'$.contestId')=?1
           AND EXISTS(SELECT 1 FROM contests c WHERE c.contest_id=?1 AND c.active=1
             AND c.epoch=(SELECT epoch FROM room_meta)
             AND c.epoch=json_extract(receipt.map_json,'$.epoch'))
           AND json_type(map_json,'$.amountMicros')='integer'
           AND json_type(map_json,'$.unitMicros')='integer'
           AND json_extract(map_json,'$.unitMicros')>0
           AND json_extract(map_json,'$.amountMicros')>=json_extract(map_json,'$.unitMicros')
           AND EXISTS(SELECT 1 FROM contest_private_maps mapping
             WHERE mapping.contest_id=?1 AND mapping.scope_key='quota.paid'
               AND json(mapping.map_json)=json(json_extract(receipt.map_json,'$.mapping')))",
        params![contest.to_string(), format!("quota.paid.quote:{receipt}"), receipt.to_string()],
    )?;
    if changed != 1 {
        return Err(invalid("The contest requires a new accepted paid quote"));
    }
    tx.execute(
        "DELETE FROM contest_private_maps WHERE contest_id=?
          AND (scope_key=? OR scope_key GLOB 'billing.approval.exceeded:*')",
        params![contest.to_string(), APPROVAL_EXHAUSTED],
    )?;
    Ok(())
}

pub(super) fn exceeded_approval() -> StoreError {
    StoreError::Domain(
        ErrorCode::COST_EXCEEDED_APPROVAL,
        "The provider charged more than this contest approved. [r] Review a new quote (recommended); [k] keep results and stop; [Esc] cancel.",
    )
}
pub(super) fn cap_exposure(db: &Connection, contest: ContestId) -> Result<i64> {
    let (reported, estimated) = settled_cost_totals(db, Some(contest), None)?;
    let spent = reported.saturating_add(estimated);
    // A native wire borrows its cash from the legacy generation reservation.
    // Its prepared/in-flight exposure still consumes this immutable stage cap.
    // Settled wires are already projected into attempts; abandoned shares return
    // to reservations. Sum individual integers in Rust to avoid SQLite overflow.
    let mut query=db.prepare("SELECT amount_micros FROM reservations WHERE contest_id=?1 AND attempt IS NOT NULL UNION ALL SELECT s.amount_micros FROM admission_starts s JOIN attempts a ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt WHERE a.contest_id=?1 AND s.state IN ('prepared','sending','unknown')")?;
    let mut started = 0i64;
    for row in query.query_map([contest.to_string()], |row| row.get::<_, i64>(0))? {
        let amount = row?;
        if amount < 0 {
            return Err(invalid("Invalid capped physical exposure"));
        }
        started = started.saturating_add(amount);
    }
    if spent < 0 || started < 0 {
        return Err(invalid("Invalid capped plan balance"));
    }
    Ok(spent.saturating_add(started))
}
pub(super) fn insufficient_plan_cash(needed: i64, approval_headroom: i64) -> StoreError {
    if needed > approval_headroom {
        return StoreError::Domain(
            ErrorCode::COST_EXCEEDED_APPROVAL,
            "This call exceeds the contest's remaining approval. No provider call was started. [r] Review a new quote (recommended); [k] keep results and stop; [Esc] cancel.",
        );
    }
    StoreError::Domain(
        ErrorCode::DAILY_MAX_REACHED,
        "Today's remaining budget cannot fund this call. No provider call was started; the saved material is kept.",
    )
}
fn fit_output(
    db: &Connection,
    grant: &mut ExecutionGrant,
    day: &str,
    input: Option<u64>,
    max: i64,
) -> Result<()> {
    if let Some(contest) = grant.work.contest_id
        && approval_exhausted(db, contest)?
        && dispatch_unit(db, grant, input)? > 0
    {
        return Err(exceeded_approval());
    }
    // Debate's frozen per-attempt share governs the unchanged request geometry.
    // Pool refresh enforces the independent plan ceiling when funding that share.
    if crate::work::debate_attempt_quote(db, &grant.work)?.is_some() {
        return Ok(());
    }
    let Some(cap) = plan_cap(db, grant)? else {
        return Ok(());
    };
    let started: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
        params![grant.work.work_id.to_string(), grant.work.attempt],
        |row| row.get(0),
    )?;
    if started {
        return Ok(());
    }
    let available = refresh_pool(db, &cap, day, max)?;
    let exposure = cap_exposure(db, cap.contest)?;
    if exposure > cap.amount && dispatch_unit(db, grant, input)? > 0 {
        return Err(exceeded_approval());
    }
    let approved_unit =
        crate::free_quota::work_paid_approval(db, &grant.work, grant.binding.model.as_str())?
            .map_or(i64::MAX, |approval| approval.unit_micros);
    let approval_headroom = cap
        .amount
        .saturating_sub(exposure)
        .max(0)
        .min(approved_unit);
    let available = available.min(approved_unit);
    let (context,published,raw,supported):(i64,Option<u32>,String,String)=db.query_row("SELECT context_length,max_output,pricing_json,supported_params_json FROM catalog WHERE slug=?",[grant.binding.model.as_str()],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)))?;
    let context = u64::try_from(context)
        .ok()
        .filter(|context| *context > 0)
        .ok_or_else(|| invalid("Invalid model context for capped work"))?;
    let supported: Vec<String> = serde_json::from_str(&supported)?;
    let prices = CatalogPrices::for_model(
        grant.binding.model.as_str(),
        &serde_json::from_str(&raw)?,
        &supported,
    )?;
    let reasoning = if supported.iter().any(|value| value == "reasoning") {
        constants::reasoning_budget(constants::effective_effort(
            &grant.work.kind,
            grant.binding.effort,
        ))
    } else {
        0
    };
    let published = published
        .unwrap_or(u32::try_from(context).map_err(|_| invalid("Invalid model output ceiling"))?);
    let allowed = published
        .checked_sub(reasoning)
        .filter(|allowed| *allowed > 0)
        .ok_or_else(|| {
            StoreError::Domain(
                ErrorCode::MODEL_PARAMETER_UNSUPPORTED,
                "The model output ceiling cannot fund its reasoning allowance",
            )
        })?;
    let visible = grant
        .work
        .max_output_tokens
        .unwrap_or(match grant.work.kind {
            WorkKind::Reply => constants::REPLY_VISIBLE_TOKENS,
            WorkKind::DebateTurn | WorkKind::GrillQuestion | WorkKind::GrillAnswer => {
                constants::DEBATE_TURN_VISIBLE_TOKENS
            }
            WorkKind::JudgeRound => constants::ROUND_JUDGE_VISIBLE_TOKENS,
            _ => constants::FINAL_JUDGE_VISIBLE_TOKENS,
        })
        .min(allowed);
    if visible == 0 || visible > constants::PRD_VISIBLE_TOKENS {
        return Err(invalid("Invalid capped visible output ceiling"));
    }
    // Validate the full dispatch price before any budget-driven resizing.
    // Missing/invalid prices cannot become a zero-cost binary-search result.
    let full_cost = dispatch_unit(db, grant, input)?;
    let fits_context = |visible: u32| {
        input.is_none_or(|input| {
            input
                .saturating_add(u64::from(visible) + u64::from(reasoning))
                .saturating_add(1024.max(context.div_ceil(20)))
                <= context
        })
    };
    if fits_context(visible) && full_cost <= available {
        return Ok(());
    }
    // Shrinking an output allowance can expose more history in conversational
    // executors. Only immutable native/case projections may change it here.
    let immutable = (grant.work.kind.new_mode_kind().is_some()
        && grant.work.kind != WorkKind::TuneExecute)
        || matches!(grant.work.kind, WorkKind::Judge);
    let Some(input) = input.filter(|_| immutable) else {
        if !fits_context(visible) {
            return Err(StoreError::Domain(
                ErrorCode::CONTEXT_TOO_LARGE,
                "The saved request exceeds the model context. No provider call was started.",
            ));
        }
        return Err(insufficient_plan_cash(full_cost, approval_headroom));
    };
    let mut low = 1;
    let mut high = visible;
    let mut fitted = None;
    while low <= high {
        let mid = low + (high - low) / 2;
        let cost = reservation_micros(prices.cost(input, u64::from(mid) + u64::from(reasoning)))
            .map_err(|_| {
                StoreError::Domain(
                    ErrorCode::CONFIG_INVALID,
                    "Capped call price does not fit the accounting range",
                )
            })?;
        if fits_context(mid) && cost <= available {
            fitted = Some(mid);
            low = mid.saturating_add(1);
        } else {
            high = mid.saturating_sub(1);
        }
    }
    let visible = match fitted {
        Some(visible) => visible,
        None if !fits_context(1) => {
            return Err(StoreError::Domain(
                ErrorCode::CONTEXT_TOO_LARGE,
                "The saved request exceeds the model context. No provider call was started.",
            ));
        }
        None => {
            let minimum = reservation_micros(prices.cost(input, u64::from(reasoning) + 1))
                .map_err(|_| {
                    StoreError::Domain(
                        ErrorCode::CONFIG_INVALID,
                        "Capped call price does not fit the accounting range",
                    )
                })?;
            return Err(insufficient_plan_cash(minimum, approval_headroom));
        }
    };
    db.execute("UPDATE work SET max_output_tokens=?,scheduling_meta=json_set(scheduling_meta,'$.capVisibleTokens',?,'$.capInputTokens',?) WHERE work_id=?",params![visible,visible,i64::try_from(input).map_err(|_|invalid("Capped input overflow"))?,grant.work.work_id.to_string()])?;
    grant.work.max_output_tokens = Some(visible);
    Ok(())
}
/// Return the actual funded grant before constructing a provider request.
pub fn start_budgeted(
    db: &Connection,
    grant: &mut ExecutionGrant,
    now: DateTime,
    day: &str,
    input: Option<u64>,
    max: i64,
) -> Result<()> {
    if plan_cap(db, grant)?.is_none() {
        return start_priced(db, grant, now, day, input, max);
    }
    // Native workers can prepare before rendering. Use the same frozen input
    // bound for fitting the approved cap and for reserving the priced start.
    let input = match input {
        Some(tokens) => Some(tokens),
        None => frozen_input_bound(db, &grant.work)?,
    };
    db.execute_batch("SAVEPOINT capped_start")?;
    let result = fit_output(db, grant, day, input, max)
        .and_then(|()| start_priced(db, grant, now, day, input, max));
    if result.is_err() {
        db.execute_batch("ROLLBACK TO capped_start")?;
    }
    db.execute_batch("RELEASE capped_start")?;
    result
}

/// Confirmation may reduce a quoted cap when another request used headroom.
/// It never increases it, and a changed balance still has to cover likely cost.
pub fn reserve_capped_plan(
    db: &Connection,
    contest: ContestId,
    plan: PlanId,
    day: &str,
    quoted_cap: i64,
    likely: f64,
    max: i64,
) -> Result<i64> {
    if quoted_cap < 0 {
        return Err(invalid("Invalid quoted budget cap"));
    }
    let max = effective_daily_max(db, day, max)?;
    let spend = daily(db, day)?;
    let available = max
        .saturating_sub(spend.spent_micros)
        .saturating_sub(spend.reserved_micros)
        .max(0);
    let cap = quoted_cap.min(available);
    let likely = reservation_micros(likely).map_err(|_| invalid("Invalid likely cost"))?;
    if likely > cap {
        return Err(insufficient_plan_cash(likely, quoted_cap));
    }
    reserve(db, &format!("plan:{plan}"), None, day, cap, max)?;
    let raw: String = db.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=? AND plan_id=?",
        params![contest.to_string(), plan.to_string()],
        |row| row.get(0),
    )?;
    let mut saved: serde_json::Value = serde_json::from_str(&raw)?;
    let body = if saved.get("base").is_some() {
        saved
            .get_mut("base")
            .ok_or_else(|| invalid("Invalid capped plan"))?
    } else {
        &mut saved
    };
    body.get_mut("settings")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| invalid("Invalid capped plan settings"))?
        .insert("remainingBudgetCapMicros".into(), cap.into());
    body.get_mut("estimate")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| invalid("Invalid capped plan estimate"))?
        .insert("reservedUsd".into(), (cap as f64 / 1e6).into());
    db.execute(
        "UPDATE contests SET plan_json=? WHERE contest_id=?",
        params![serde_json::to_string(&saved)?, contest.to_string()],
    )?;
    Ok(cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhausted_contest_does_not_reopen_when_the_plan_or_amount_changes() -> Result<()> {
        let store = crate::Store::open(":memory:")?;
        store.call(|db| {
            let contest = ContestId::new();
            let plan = PlanId::new();
            let tx = db.transaction()?;
            tx.execute(
                "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json)
                 VALUES (?,'tournament',1,1,'{}',1,?,?)",
                params![contest.to_string(),plan.to_string(),r#"{"base":{"settings":{"remainingBudgetCapMicros":240}}}"#],
            )?;
            tx.execute("INSERT INTO contest_private_maps VALUES(?,?,'{}')",
                params![contest.to_string(), format!("billing.approval.exceeded:{plan}:240")])?;
            assert!(approval_exhausted(&tx, contest)?);
            for (changed, amount) in [(plan, 350), (PlanId::new(), 240)] {
                tx.execute("UPDATE contests SET plan_id=?,plan_json=json_set(plan_json,'$.base.settings.remainingBudgetCapMicros',?) WHERE contest_id=?",
                    params![changed.to_string(),amount,contest.to_string()])?;
                assert!(approval_exhausted(&tx, contest)?);
            }
            let receipt = EventId::new();
            let mapping = serde_json::json!({"test/free":"test/paid"});
            tx.execute("INSERT INTO contest_private_maps VALUES(?,'quota.paid',?)",
                params![contest.to_string(),mapping.to_string()])?;
            assert!(accept_contest_paid_receipt_in(&tx, contest, receipt).is_err());
            assert!(approval_exhausted(&tx, contest)?);
            tx.execute("INSERT INTO contest_private_maps VALUES(?,?,?)",
                params![contest.to_string(),format!("quota.paid.quote:{receipt}"),
                  serde_json::json!({"quoteId":receipt,"contestId":contest,"epoch":1,"mapping":mapping,"amountMicros":240,"unitMicros":20,"used":false}).to_string()])?;
            accept_contest_paid_receipt_in(&tx, contest, receipt)?;
            assert!(!approval_exhausted(&tx, contest)?);
            tx.execute("INSERT INTO contest_private_maps VALUES(?,?,'{}')",
                params![contest.to_string(),APPROVAL_EXHAUSTED])?;
            assert!(accept_contest_paid_receipt_in(&tx, contest, receipt).is_err());
            assert!(approval_exhausted(&tx, contest)?);
            tx.commit()?;
            Ok(())
        })
    }

    #[test]
    fn public_refresh_uses_saved_contest_plan_cap_across_days() {
        let store = crate::Store::open(":memory:").unwrap();
        store.call(|db| {
            let tx = db.transaction()?;
            let contest = ContestId::new();
            let plan = PlanId::new();
            let day = "2026-12-04";
            let next_day = "2026-12-05";
            let max = 10_000;
            tx.execute(
                "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json)
                 VALUES (?,'tournament',1,1,'{}',1,?,?)",
                params![contest.to_string(), plan.to_string(), r#"{"base":{"settings":{"remainingBudgetCapMicros":500}}}"#],
            )?;
            reserve(&tx, &format!("plan:{plan}"), None, day, 500, max)?;
            tx.execute(
                "UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",
                params![plan.to_string(), contest.to_string(), format!("plan:{plan}")],
            )?;
            assert!(refresh_capped_plan_pool(&tx, contest, PlanId::new(), next_day, max).is_err());
            assert_eq!(daily(&tx, day)?.reserved_micros, 500);
            assert_eq!(refresh_capped_plan_pool(&tx, contest, plan, next_day, max)?, 500);
            assert_eq!(daily(&tx, day)?.reserved_micros, 0);
            assert_eq!(daily(&tx, next_day)?.reserved_micros, 500);
            tx.commit()?;
            Ok(())
        }).unwrap();
    }

    #[test]
    fn unsafe_legacy_estimate_exhausts_cap_saturating_across_days() {
        let store = crate::Store::open(":memory:").unwrap();
        store.call(move |db| {
            let cap=PlanCap{plan:PlanId::new(),contest:ContestId::new(),amount:1000000};
            reserve(db,&format!("plan:{}",cap.plan),None,"2026-12-04",500000,10000000)?;
            db.execute("UPDATE reservations SET plan_id=?,contest_id=?",params![cap.plan.to_string(),cap.contest.to_string()])?;
            for _ in 0..2 {
                db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved,estimated_cost_usd,contest_id) VALUES (?,1,1,'alice','alice','test/model','2026-12-04','2026-12-04T00:00:00Z','failed',0,1e20,?)",params![WorkId::new().to_string(),cap.contest.to_string()])?;
            }
            for day in ["2026-12-04","2026-12-05"] {
                assert_eq!(refresh_pool(db,&cap,day,10000000)?,0,"missing old authority is not unused cap");
            }
            Ok(())
        }).unwrap();
    }

    #[test]
    fn finalized_estimate_remains_inside_immutable_stage_cap() {
        let store = crate::Store::open(":memory:").unwrap();
        store.call(move |db| {
        let cap = PlanCap {
            plan: PlanId::new(),
            contest: ContestId::new(),
            amount: 1_000_000,
        };
        let work = WorkId::new();
        let day = "2026-12-04";
        let now = chrono::Utc::now();
        reserve(
            db,
            &format!("plan:{}", cap.plan),
            None,
            day,
            500_000,
            10_000_000,
        )
        .unwrap();
        db.execute(
            "UPDATE reservations SET plan_id=?,contest_id=?",
            params![cap.plan.to_string(), cap.contest.to_string()],
        )
        .unwrap();
        reserve(db, "lost", Some(work), day, 500_000, 10_000_000).unwrap();
        db.execute("UPDATE reservations SET attempt=1,unresolved=1,contest_id=? WHERE reservation_id='lost'", [cap.contest.to_string()]).unwrap();
        db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,unresolved,contest_id) VALUES (?,1,1,'alice','alice','test/model',?,?,?,'failed',1,?)",params![work.to_string(),day,now.to_rfc3339(),now.to_rfc3339(),cap.contest.to_string()]).unwrap();
        update_daily(db, day, 0, 0, 1).unwrap();
        assert_eq!(refresh_pool(db, &cap, day, 10_000_000).unwrap(), 500_000);
        finalize_lost_ids(db, now + chrono::Duration::minutes(6)).unwrap();
        assert_eq!(
            refresh_pool(db, &cap, day, 10_000_000).unwrap(),
            500_000,
            "finalization cannot replenish a capped stage"
        );
        assert_eq!(
            refresh_pool(db, &cap, "2026-12-05", 10_000_000).unwrap(),
            500_000,
            "a new daily allowance cannot replenish a capped stage"
        );
        assert_eq!(fallback_spent(db, work, 1_000_000).unwrap(), 500_000);
        let record = UsageRecord {
            provider_metadata: Default::default(),
            work_id: work,
            attempt: 1,
            target: Target::Member(serde_json::from_value(serde_json::json!("alice")).unwrap()),
            context_id: ContextId("alice".into()),
            provider_request_id: Some("late".into()),
            model: Text::new("test/model").unwrap(),
            started_at: now,
            ended_at: Some(now),
            outcome: UsageOutcome::Failed,
            usage: Some(Usage {
                input_tokens: 1,
                output_tokens: 1,
                cost_usd: Some(0.125),
            }),
            estimated_cost_usd: None,
            debate_id: None,
            case_id: None,
            contest_id: Some(cap.contest),
            response_model: None,
            day: day.into(),
        };
        reconcile(db, &record).unwrap();
        reconcile(db, &record).unwrap();
        assert_eq!(
            refresh_pool(db, &cap, "2026-12-05", 10_000_000).unwrap(),
            875_000,
            "a receipt refunds only its375k difference"
        );
        assert_eq!(
            refresh_pool(db, &cap, "2026-12-05", 10_000_000).unwrap(),
            875_000
        );
        assert_eq!(fallback_spent(db, work, 1_000_000).unwrap(), 125_000);
        Ok(())
        }).unwrap();
    }
}
