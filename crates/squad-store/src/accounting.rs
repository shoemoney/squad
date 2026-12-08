#![cfg_attr(not(test), deny(clippy::expect_used, clippy::indexing_slicing))]
//! Deterministic USD-to-millionth conversions, independent of provider token budgets.
mod admission;
pub use admission::{
    admission_receipt_fingerprint, adopt_admission_start, finalize_admission_estimate,
    settle_admission_receipt,
};
mod capped_budget;
pub use capped_budget::{
    accept_contest_paid_receipt_in, refresh_capped_plan_pool, reserve_capped_plan, start_budgeted,
    trim_native_contest_pool_after_receipt,
};
mod native_pacing;
pub use native_pacing::*;
mod native_prepaid;
pub use native_prepaid::NativePrepaidScope;
mod native_sends;
pub use native_sends::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidAmount;
fn convert(usd: f64, reservation: bool) -> std::result::Result<i64, InvalidAmount> {
    if !usd.is_finite() || usd < 0.0 {
        return Err(InvalidAmount);
    }
    let scaled = usd * 1_000_000.0;
    let value = if reservation {
        scaled.ceil()
    } else {
        scaled.round()
    };
    // i64::MAX rounds up when represented as f64: reject that boundary as well.
    if value >= i64::MAX as f64 {
        return Err(InvalidAmount);
    }
    Ok(value as i64)
}
pub fn reported_micros(usd: f64) -> std::result::Result<i64, InvalidAmount> {
    convert(usd, false)
}
pub fn reservation_micros(usd: f64) -> std::result::Result<i64, InvalidAmount> {
    convert(usd, true)
}

use crate::{
    Result, StoreError,
    error::{encode, invalid},
};
use rusqlite::{Connection, OptionalExtension, params};
use squad_protocol::human_money::{self, Rounding};
use squad_protocol::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailySpend {
    pub day: String,
    pub spent_micros: i64,
    pub reserved_micros: i64,
    pub unknown_calls: u32,
}
pub fn daily(db: &Connection, day: &str) -> Result<DailySpend> {
    let row = db
        .query_row(
            "SELECT spent_micros,reserved_micros,unknown_calls FROM spend_daily WHERE day=?",
            [day],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .unwrap_or((0, 0, 0));
    if row.0 < 0 || row.1 < 0 {
        return Err(invalid("Invalid stored daily balance"));
    }
    Ok(DailySpend {
        day: day.into(),
        spent_micros: row.0,
        reserved_micros: row.1,
        unknown_calls: row.2,
    })
}
// Do arithmetic in Rust: SQLite silently promotes overflowing INTEGERs to REAL.
// Callers serialize ledger changes in the store transaction.
fn update_daily(db: &Connection, day: &str, spent: i64, reserved: i64, unknown: i64) -> Result<()> {
    let current = daily(db, day)?;
    let checked = |value: i64, delta: i64| {
        value
            .checked_add(delta)
            .filter(|v| *v >= 0)
            .ok_or_else(|| invalid("Stored daily balance overflow or underflow"))
    };
    let spent = checked(current.spent_micros, spent)?;
    let reserved = checked(current.reserved_micros, reserved)?;
    let unknown = u32::try_from(checked(i64::from(current.unknown_calls), unknown)?)
        .map_err(|_| invalid("Unresolved call count overflow"))?;
    db.execute(
        "UPDATE spend_daily SET spent_micros=?,reserved_micros=?,unknown_calls=? WHERE day=?",
        params![spent, reserved, unknown, day],
    )?;
    Ok(())
}
fn nonnegative_difference(left: i64, right: i64) -> Result<i64> {
    if left < 0 || right < 0 {
        return Err(invalid("Invalid stored reservation amount"));
    }
    left.checked_sub(right)
        .filter(|v| *v >= 0)
        .ok_or_else(|| invalid("Reservation amount underflow"))
}
/// Release a nonnegative hold using checked ledger arithmetic.
pub fn release_daily(db: &Connection, day: &str, amount: i64) -> Result<()> {
    let delta = amount
        .checked_neg()
        .filter(|_| amount >= 0)
        .ok_or_else(|| invalid("Invalid stored reservation amount"))?;
    update_daily(db, day, 0, delta, 0)
}
/// Settle a lost probe conservatively at its reserved price.
pub fn settle_reserved_probe(db: &Connection, day: &str, amount: i64) -> Result<()> {
    let release = amount
        .checked_neg()
        .filter(|_| amount >= 0)
        .ok_or_else(|| invalid("Invalid stored probe reservation"))?;
    update_daily(db, day, amount, release, -1)
}
/// Clear only unstarted holds, preserving in-flight and unresolved costs.
pub fn release_unstarted(db: &Connection) -> Result<()> {
    // Managed generations have an attempt ordinal before any physical send.
    // Their known-unsent cash still belongs to this cleanup operation.
    let mut managed_query = db.prepare(
        "SELECT work_id FROM work WHERE json_type(scheduling_meta,'$.nativeGenerations')='object' OR json_type(scheduling_meta,'$.nativeJob') IS NOT NULL",
    )?;
    let managed_work = managed_query
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for work in managed_work {
        let work = work
            .parse()
            .map_err(|_| invalid("Invalid native generation work"))?;
        native_sends::release_known_generation(db, work)?;
        native_sends::release_terminal_generation_remainders(db, work)?;
        native_prepaid::release_work(db, work)?;
    }
    let mut query = db.prepare(
        "SELECT day,amount_micros FROM reservations WHERE attempt IS NULL AND unresolved=0",
    )?;
    let rows = query
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (day, amount) in rows {
        release_daily(db, &day, amount)?;
    }
    db.execute(
        "DELETE FROM reservations WHERE attempt IS NULL AND unresolved=0",
        [],
    )?;
    Ok(())
}
fn ensure_day(db: &Connection, day: &str) -> Result<()> {
    if chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .ok()
        .is_none_or(|date| date.to_string() != day)
    {
        return Err(invalid("Invalid local day"));
    }
    db.execute("INSERT OR IGNORE INTO spend_daily VALUES (?,0,0,0)", [day])?;
    Ok(())
}
pub fn admit(db: &Connection, day: &str, additional: i64, max: i64) -> Result<()> {
    if additional < 0 || max < 0 {
        return Err(invalid("Invalid daily amount"));
    }
    let max = effective_daily_max(db, day, max)?;
    let spend = daily(db, day)?;
    if additional == 0 {
        let mut query = db.prepare("SELECT pricing_json FROM models")?;
        let prices = query
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if !prices.is_empty()
            && prices.iter().all(|raw| {
                serde_json::from_str::<serde_json::Value>(raw).is_ok_and(|p| {
                    squad_protocol::pricing_is_free(&p)
                        && ["request", "web_search"].iter().all(|key| {
                            p.get(key).is_none_or(|v| {
                                v.as_f64().or_else(|| v.as_str()?.parse().ok()) == Some(0.0)
                            })
                        })
                })
            })
        {
            return Ok(());
        }
    }
    if spend.spent_micros >= max
        || spend
            .spent_micros
            .checked_add(spend.reserved_micros)
            .and_then(|v| v.checked_add(additional))
            .is_none_or(|v| v > max)
    {
        let available = max
            .saturating_sub(spend.spent_micros)
            .saturating_sub(spend.reserved_micros)
            .max(0);
        let [required, available, maximum] = refusal_amounts(additional, available, max);
        return Err(StoreError::DomainOwned(
            ErrorCode::DAILY_MAX_REACHED,
            format!(
                "This step may cost up to {required}; {available} is left of this session limit of {maximum}. {SESSION_LIMIT_SCOPE} Choose fewer or cheaper members, raise the session limit, or go back."
            ),
        ));
    }
    Ok(())
}
/// Human-visible scope; configuration and ledger identifiers stay compatible.
pub const SESSION_LIMIT_SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";

fn refusal_amounts(required: i64, available: i64, maximum: i64) -> [String; 3] {
    let [maximum_display, maximum_left] = human_money::compare_micros(
        (i128::from(maximum), Rounding::Up),
        (i128::from(available), Rounding::Down),
    );
    let [required_display, available_display] = human_money::compare_micros(
        (i128::from(required), Rounding::Up),
        (i128::from(available), Rounding::Down),
    );
    [
        required_display,
        if maximum == available {
            maximum_left
        } else {
            available_display
        },
        maximum_display,
    ]
}
/// The shared refusal, with known required and remaining microdollars.
/// Callers without holds keep the original zero-held display contract.
pub fn daily_max_text(max_micros: i64, spent_and_required: Option<(i64, i64)>) -> String {
    daily_max_text_with_held(max_micros, spent_and_required, 0)
}
/// Describe available session funds after both settled spend and existing holds.
/// These are display calculations only; admission remains the ledger's job.
pub fn daily_max_text_with_held(
    max_micros: i64,
    spent_and_required: Option<(i64, i64)>,
    held_micros: i64,
) -> String {
    let message = match spent_and_required {
        Some((spent, required)) => {
            let available = max_micros
                .saturating_sub(spent)
                .saturating_sub(held_micros)
                .max(0);
            let [required, available, maximum] = refusal_amounts(required, available, max_micros);
            format!(
                "This step may cost up to {required}; {available} is left of this session limit of {}. {SESSION_LIMIT_SCOPE} Raise SQUAD_DAILY_MAX_USD, choose cheaper models, or go back.",
                maximum
            )
        }
        None => format!(
            "This session limit of {} cannot cover this step. {SESSION_LIMIT_SCOPE} Raise SQUAD_DAILY_MAX_USD, choose cheaper models, or go back.",
            human_money::micros(max_micros, Rounding::Up)
        ),
    };
    if held_micros > 0 {
        format!(
            "{message} Already held for other work {}.",
            human_money::micros(held_micros, Rounding::Up)
        )
    } else {
        message
    }
}
/// Preserve the complete preflight numbers through a rolled-back admission.
pub fn preview_refusal(estimated: f64, reserved_micros: i64, max: i64, spent: i64) -> String {
    let common = daily_max_text(max, Some((spent, reserved_micros)));
    let [reservation, _remaining] = human_money::compare_micros(
        (i128::from(reserved_micros), Rounding::Up),
        (i128::from(max.saturating_sub(spent).max(0)), Rounding::Down),
    );
    format!(
        "{common} Expected cost {}; reservation {}; session limit {}. The reservation exceeds the remaining session limit. Choose fewer or cheaper members, shorten the prompt/history, wait until the next local day, or raise SQUAD_DAILY_MAX_USD.",
        human_money::usd(estimated, Rounding::Nearest),
        reservation,
        refusal_amounts(reserved_micros, max.saturating_sub(spent).max(0), max)[2]
    )
}

fn held_budget_text(max: i64, spent: i64, held: i64) -> String {
    let available = max.saturating_sub(spent).saturating_sub(held).max(0);
    let (parts, _) = human_money::sum_micros(
        &[
            (i128::from(held), Rounding::Up),
            (i128::from(available), Rounding::Down),
        ],
        (i128::from(max.saturating_sub(spent).max(0)), Rounding::Down),
    );
    format!(
        " Already held for other work {}; available now {}.",
        parts.first().map_or("unavailable", String::as_str),
        parts.get(1).map_or("unavailable", String::as_str)
    )
}
/// Preview diagnostics include outstanding holds as well as actual spend.
pub fn preview_refusal_with_held(
    estimated: f64,
    reserved: i64,
    max: i64,
    spent: i64,
    held: i64,
) -> String {
    format!(
        "{}{}",
        preview_refusal(estimated, reserved, max, spent.saturating_add(held)),
        held_budget_text(max, spent, held)
    )
}

pub fn reserve(
    db: &Connection,
    id: &str,
    work: Option<WorkId>,
    day: &str,
    amount: i64,
    max: i64,
) -> Result<()> {
    if let Some((old_day, old_amount, old_work)) = db
        .query_row(
            "SELECT day,amount_micros,work_id FROM reservations WHERE reservation_id=?",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?
    {
        if old_day == day && old_amount == amount && old_work == work.map(|id| id.to_string()) {
            return Ok(());
        }
        return Err(invalid("Conflicting reservation"));
    }
    if amount > 0 {
        admit(db, day, amount, max)?;
    }
    ensure_day(db, day)?;
    let epoch: i64 = db.query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))?;
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,amount_usd,day,amount_micros) VALUES (?1,?2,?3,?4,?5,?6)",params![id,epoch,work.map(|id|id.to_string()),amount as f64/1e6,day,amount])?;
    update_daily(db, day, 0, amount, 0)?;
    freeze_plan_price_classes(db, id)?;
    Ok(())
}
/// Keep the class chosen at plan admission for steps allocated after a resume.
/// This uses existing private JSON metadata; it needs no schema migration.
fn freeze_plan_price_classes(db: &Connection, reservation: &str) -> Result<()> {
    let Some(plan) = reservation.strip_prefix("plan:") else {
        return Ok(());
    };
    let mut query = db.prepare("SELECT contest_id,plan_json FROM contests WHERE plan_id=?1 OR json_extract(plan_json,'$.planId')=?1 OR json_extract(plan_json,'$.base.planId')=?1")?;
    let contests = query
        .query_map([plan], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if contests.is_empty() {
        return Ok(());
    }
    let mut query = db.prepare("SELECT slug FROM catalog")?;
    let models = query
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (contest, plan_json) in contests {
        let saved = plan_json.and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
        let fallback = serde_json::to_value(
            models
                .iter()
                .map(|model| {
                    let class = saved
                        .as_ref()
                        .and_then(|plan| crate::work::quoted_price_class(plan, model))
                        .unwrap_or_else(|| "legacy".into());
                    (model, class)
                })
                .collect::<std::collections::BTreeMap<_, _>>(),
        )?;
        let quoted = saved
            .as_ref()
            .and_then(|plan| {
                plan.pointer("/settings/selectedPriceClasses")
                    .or_else(|| plan.pointer("/base/settings/selectedPriceClasses"))
            })
            .filter(|value| value.is_object())
            .unwrap_or(&fallback);
        db.execute("INSERT OR IGNORE INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,?,?)",
            params![contest,format!("admission.price-classes:{plan}"),serde_json::to_string(quoted)?])?;
    }
    Ok(())
}
/// Move only reservations that have no started provider attempt. In-flight costs keep their day.
pub fn transfer_unstarted(db: &Connection, work: WorkId, day: &str) -> Result<()> {
    ensure_day(db, day)?;
    let mut query=db.prepare("SELECT reservation_id,day,amount_micros FROM reservations WHERE work_id=? AND attempt IS NULL AND unresolved=0")?;
    let rows = query
        .query_map([work.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (id, old, amount) in rows {
        if old != day {
            release_daily(db, &old, amount)?;
            update_daily(db, day, 0, amount, 0)?;
            db.execute(
                "UPDATE reservations SET day=? WHERE reservation_id=?",
                params![day, id],
            )?;
        }
    }
    Ok(())
}
/// Assign a frozen per-call share of a canonical plan reservation. The started
/// share survives release of the plan's unstarted remainder, including unknown costs.
fn split_plan_reservation(
    db: &Connection,
    grant: &ExecutionGrant,
    day: &str,
    max: i64,
    input_tokens: Option<u64>,
) -> Result<()> {
    let meta: Option<String> = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [grant.work.work_id.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    let Some(meta) = meta else {
        return Ok(());
    };
    let meta: serde_json::Value = serde_json::from_str(&meta)?;
    let (plan, mut amount) = match (meta.get("planId"), meta.get("attemptReservationMicros")) {
        (None, None) => return Ok(()),
        (Some(plan), Some(amount)) => (
            plan.as_str()
                .and_then(|s| s.parse::<PlanId>().ok())
                .ok_or_else(|| invalid("Invalid frozen reservation plan"))?,
            amount
                .as_i64()
                .filter(|n| *n >= 0)
                .ok_or_else(|| invalid("Invalid frozen attempt reservation"))?,
        ),
        _ => return Err(invalid("Incomplete frozen attempt reservation")),
    };
    let debate_quote = crate::work::debate_attempt_quote(db, &grant.work)?;
    if let Some(quote) = &debate_quote {
        if quote.plan_id != plan {
            return Err(invalid(
                "Frozen Debate quote does not match the approved plan",
            ));
        }
        amount = quote.amount_micros;
    }
    let contest = grant
        .work
        .contest_id
        .ok_or_else(|| invalid("Plan reservation requires contest work"))?;
    let reservation = format!("plan:{plan}");
    let row: Option<(String,i64)> = db.query_row("SELECT day,amount_micros FROM reservations WHERE reservation_id=? AND plan_id=? AND contest_id=? AND attempt IS NULL AND unresolved=0", params![reservation,plan.to_string(),contest.to_string()], |r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let (mut old_day, mut remaining) =
        row.ok_or_else(|| invalid("Missing canonical plan reservation"))?;
    let rolling: bool = db.query_row(
        "SELECT COALESCE(json_extract(plan_json,'$.base.settings.rollingReservation'),0) FROM contests WHERE contest_id=?",
        [contest.to_string()], |r| r.get(0),
    )?;
    let cap = capped_budget::plan_cap(db, grant)?;
    if debate_quote.is_some() || (cap.is_none() && !rolling) {
        // An approved plan ceiling and a frozen per-attempt share are independent limits.
        let current = dispatch_unit(db, grant, input_tokens)?;
        // A fail-over replacement already passed the step maximum (fallback_remaining)
        // and may draw on the stage pool; the `amount > remaining` check below
        // keeps it inside the approved stage ceiling.
        if current > amount && has_fallback_budget(db, grant)? {
            amount = current;
        } else if current > amount {
            return Err(StoreError::DomainOwned(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                format!(
                    "This saved step now needs ${:.6}, above its approved ${:.6} share. Review a fresh quote (recommended), choose cheaper models, or cancel; no provider call was started.",
                    current as f64 / 1e6,
                    amount as f64 / 1e6
                ),
            ));
        }
    }
    if let Some(cap) = cap {
        remaining = capped_budget::refresh_pool(db, &cap, day, max)?;
        old_day = day.to_owned();
        if debate_quote.is_none() {
            amount = dispatch_unit(db, grant, input_tokens)?;
        }
        if amount > remaining {
            let headroom = cap
                .amount
                .saturating_sub(capped_budget::cap_exposure(db, cap.contest)?)
                .max(0);
            return Err(capped_budget::insufficient_plan_cash(amount, headroom));
        }
    } else if rolling {
        // The exact assembled prompt plus complete output/reasoning allowance
        // protects the limit. Calibration never changes this hard reservation.
        if input_tokens.is_some() {
            amount = dispatch_unit(db, grant, input_tokens)?;
        }
        ensure_day(db, day)?;
        if old_day != day {
            admit(db, day, remaining, max)?;
            release_daily(db, &old_day, remaining)?;
            update_daily(db, day, 0, remaining, 0)?;
            db.execute(
                "UPDATE reservations SET day=? WHERE reservation_id=?",
                params![day, reservation],
            )?;
            old_day = day.into();
        }
        if amount > remaining {
            let extra = nonnegative_difference(amount, remaining)?;
            admit(db, day, extra, max)?;
            update_daily(db, day, 0, extra, 0)?;
            remaining = amount;
        }
    } else if amount > remaining {
        return Err(invalid("Attempt exceeds remaining plan reservation"));
    }
    ensure_day(db, day)?;
    db.execute(
        "UPDATE reservations SET amount_micros=?1,amount_usd=?2 WHERE reservation_id=?3",
        params![
            nonnegative_difference(remaining, amount)?,
            (nonnegative_difference(remaining, amount)?) as f64 / 1e6,
            reservation
        ],
    )?;
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,plan_id,contest_id,amount_usd,day,amount_micros) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",params![format!("attempt:{}:{}",grant.work.work_id,grant.work.attempt),i64::try_from(grant.epoch).map_err(|_| invalid("Execution epoch overflow"))?,grant.work.work_id.to_string(),plan.to_string(),contest.to_string(),amount as f64/1e6,day,amount])?;
    if old_day != day {
        release_daily(db, &old_day, amount)?;
        update_daily(db, day, 0, amount, 0)?;
    }
    Ok(())
}

/// Ordinary work has no contest preflight. Reserve its remaining permitted calls
/// atomically with provider start, using the resolved catalog prices, the prompt
/// token estimate of this request and its complete output reservation. Without
/// an estimate the full context ceiling is reserved. Unknown prices fail closed.
pub fn start_priced(
    db: &Connection,
    grant: &ExecutionGrant,
    now: DateTime,
    day: &str,
    input_tokens: Option<u64>,
    max: i64,
) -> Result<()> {
    db.execute_batch("SAVEPOINT priced_start")?;
    let result = (|| {
        let started: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
            params![grant.work.work_id.to_string(), grant.work.attempt],
            |r| r.get(0),
        )?;
        let meta: String = db.query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [grant.work.work_id.to_string()],
            |r| r.get(0),
        )?;
        let meta: serde_json::Value = serde_json::from_str(&meta)?;
        if meta.get("nativeJob").is_some() {
            return Err(invalid(
                "Prepaid native work requires a scoped generation start",
            ));
        }
        if !started {
            enforce_selected_price_class(db, grant, &meta)?;
        }
        let fallback_remaining = fallback_remaining(db, grant)?;
        let bounded_input = match input_tokens {
            Some(tokens) => Some(tokens),
            // Native adapters render only after the initial start. Their saved
            // structure bound describes that prompt; the full context does not.
            None => frozen_input_bound(db, &grant.work)?,
        };
        if !started
            && meta.get("planId").is_none()
            && meta.get("attemptReservationMicros").is_none()
        {
            reserve_dispatch(db, grant, day, bounded_input, max)?;
        }
        if let Some(remaining) = fallback_remaining
            && dispatch_unit(db, grant, bounded_input)? > remaining
        {
            return Err(StoreError::Domain(
                ErrorCode::COST_EXCEEDED_APPROVAL,
                "This fallback would exceed the step's previewed maximum. Review a fresh quote (recommended), choose cheaper models, or go back.",
            ));
        }
        start_inner(db, grant, now, day, max, bounded_input)
    })();
    if result.is_err() {
        db.execute_batch("ROLLBACK TO priced_start")?;
    }
    db.execute_batch("RELEASE priced_start")?;
    result
}

fn enforce_selected_price_class(
    db: &Connection,
    grant: &ExecutionGrant,
    meta: &serde_json::Value,
) -> Result<()> {
    let refuse = |message: &str| {
        StoreError::DomainOwned(
            ErrorCode::INVALID_STATE_TRANSITION,
            format!(
                "{message} Review a fresh quote (recommended), choose a free model, or cancel; no provider call was started."
            ),
        )
    };
    // The map is published only after an exact quota-paid quote is confirmed.
    // It is also positive choice evidence for legacy work lacking class metadata.
    if let Some(contest) = grant.work.contest_id {
        let approved: Option<String> = db.query_row(
            "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'",
            [contest.to_string()], |row|row.get(0)).optional()?;
        if approved
            .as_deref()
            .map(serde_json::from_str::<serde_json::Value>)
            .transpose()?
            .as_ref()
            .and_then(serde_json::Value::as_object)
            .is_some_and(|map| {
                map.values()
                    .any(|model| model.as_str() == Some(grant.binding.model.as_str()))
            })
        {
            return Ok(());
        }
    }
    let historical = if meta
        .get("selectedPriceClass")
        .and_then(serde_json::Value::as_str)
        .is_none_or(|class| matches!(class, "legacy" | "unknown"))
    {
        grant
            .work
            .contest_id
            .map(|contest| {
                crate::work::historical_plan_price_class(db, contest, grant.binding.model.as_str())
            })
            .transpose()?
            .flatten()
    } else {
        None
    };
    let choice = meta
        .get("selectedPriceClass")
        .and_then(serde_json::Value::as_str)
        .filter(|class| !matches!(*class, "legacy" | "unknown"))
        .or(historical.as_deref());
    match choice {
        Some("paid") => Ok(()),
        _ => {
            let catalog: Option<(String, String)> = db
                .query_row(
                    "SELECT pricing_json,supported_params_json FROM catalog WHERE slug=?",
                    [grant.binding.model.as_str()],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            let (pricing, supported) = catalog.ok_or(StoreError::Domain(
                ErrorCode::COST_UNKNOWN,
                "Resolved model pricing is unavailable",
            ))?;
            let pricing: serde_json::Value = serde_json::from_str(&pricing)?;
            let supported: Vec<String> = serde_json::from_str(&supported)?;
            CatalogPrices::for_model(grant.binding.model.as_str(), &pricing, &supported)?;
            if pricing_is_free(&pricing) {
                return Ok(());
            }
            Err(refuse(if choice == Some("free") {
                "This work was selected as free, but its model is no longer free."
            } else {
                "This model is paid and the saved work has no verified paid choice. A missing or legacy class permits only a model that is free now."
            }))
        }
    }
}

/// Price one provider attempt of ordinary work: the prompt this request actually
/// assembled (or, when unknown, the largest prompt the context window admits)
/// plus the complete output reservation (visible ceiling and reasoning budget).
fn dispatch_unit(
    db: &Connection,
    grant: &ExecutionGrant,
    input_tokens: Option<u64>,
) -> Result<i64> {
    let unknown = || {
        StoreError::Domain(
            ErrorCode::COST_UNKNOWN,
            "Resolved model pricing is unavailable",
        )
    };
    let row: Option<(i64, Option<u32>, String, String)> = db.query_row(
        "SELECT context_length,max_output,pricing_json,supported_params_json FROM catalog WHERE slug=?",
        [grant.binding.model.as_str()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    ).optional()?;
    let (context, published, pricing, supported) = row.ok_or_else(unknown)?;
    let pricing: serde_json::Value = serde_json::from_str(&pricing)?;
    let supported: Vec<String> = serde_json::from_str(&supported)?;
    let prices = CatalogPrices::for_model(grant.binding.model.as_str(), &pricing, &supported)?;
    let reasoning = if supported.iter().any(|p| p == "reasoning") {
        constants::reasoning_budget(constants::funded_effort(
            &grant.work.kind,
            grant.binding.effort,
            published,
        ))
    } else {
        0
    };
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
        });
    // Match the adapter's published output clamping and reasoning reservation.
    let output = u64::from(
        visible
            .min(
                published
                    .unwrap_or(u32::try_from(context).map_err(|_| unknown())?)
                    .saturating_sub(reasoning),
            )
            .saturating_add(reasoning),
    );
    let context = context as u64;
    // The adapter refuses any prompt above this budget, so it also bounds the estimate.
    let ceiling = context.saturating_sub(output.saturating_add(1024.max(context.div_ceil(20))));
    if input_tokens.is_some_and(|tokens| tokens > ceiling) {
        return Err(StoreError::Domain(
            ErrorCode::CONTEXT_TOO_LARGE,
            "The completed prompt exceeds this model's context allowance. Shorten the input, choose a larger-context model, or cancel; no provider call was started.",
        ));
    }
    let input = input_tokens.unwrap_or(ceiling);
    reservation_micros(prices.cost(input, output)).map_err(|_| unknown())
}

/// Remaining permitted attempts for ordinary work, counting the one about to run.
fn remaining_attempts(grant: &ExecutionGrant) -> u32 {
    u32::from(constants::attempt_limit(&grant.work.kind))
        .saturating_sub(grant.work.attempt.saturating_sub(1))
        .max(1)
}

fn required_micros(
    db: &Connection,
    grant: &ExecutionGrant,
    input_tokens: Option<u64>,
) -> Result<i64> {
    dispatch_unit(db, grant, input_tokens)?
        .checked_mul(i64::from(remaining_attempts(grant)))
        .ok_or(StoreError::Domain(
            ErrorCode::COST_UNKNOWN,
            "Resolved model pricing is unavailable",
        ))
}

fn reserve_dispatch(
    db: &Connection,
    grant: &ExecutionGrant,
    day: &str,
    input_tokens: Option<u64>,
    max: i64,
) -> Result<()> {
    let unit = dispatch_unit(db, grant, input_tokens)?;
    let pool = format!("dispatch:{}", grant.work.work_id);
    transfer_unstarted(db, grant.work.work_id, day)?;
    let prior: Option<i64> = db
        .query_row(
            "SELECT amount_micros FROM reservations WHERE reservation_id=?",
            [&pool],
            |r| r.get(0),
        )
        .optional()?;
    let needed = required_micros(db, grant, input_tokens)?;
    let needed = fallback_remaining(db, grant)?.map_or(needed, |remaining| needed.min(remaining));
    if needed < unit {
        return Err(StoreError::Domain(
            ErrorCode::COST_EXCEEDED_APPROVAL,
            "This fallback exceeds the step's previewed maximum. Choose cheaper models or go back.",
        ));
    }
    if let Some(prior) = prior {
        // Reprice remaining calls after restart or catalog refresh. Started shares
        // retain their original amounts and billing day.
        release_daily(db, day, prior)?;
        db.execute("DELETE FROM reservations WHERE reservation_id=?", [&pool])?;
    }
    reserve(db, &pool, Some(grant.work.work_id), day, needed, max)?;
    db.execute(
        "UPDATE reservations SET amount_micros=?,amount_usd=? WHERE reservation_id=?",
        params![
            nonnegative_difference(needed, unit)?,
            (nonnegative_difference(needed, unit)?) as f64 / 1e6,
            pool
        ],
    )?;
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,attempt,unresolved,amount_usd,day,amount_micros) VALUES (?,?,?,?,1,?,?,?)",
        params![format!("attempt:{}:{}",grant.work.work_id,grant.work.attempt),i64::try_from(grant.epoch).map_err(|_| invalid("Execution epoch overflow"))?,
            grant.work.work_id.to_string(),grant.work.attempt,unit as f64/1e6,day,unit])?;
    Ok(())
}

/// This must commit before calling the provider. A crash after this point is an unknown call.
pub fn start(
    db: &Connection,
    grant: &ExecutionGrant,
    now: DateTime,
    day: &str,
    max: i64,
) -> Result<()> {
    // The router may commit a refusal event after a daily gate failure. Keep
    // reservation splitting/day transfer atomic even in that transaction.
    db.execute_batch("SAVEPOINT provider_start")?;
    let result = native_prepaid::refuse_raw_start(db, grant.work.work_id)
        .and_then(|()| start_inner(db, grant, now, day, max, None));
    if result.is_err() {
        db.execute_batch("ROLLBACK TO provider_start")?;
    }
    db.execute_batch("RELEASE provider_start")?;
    result
}
fn start_inner(
    db: &Connection,
    grant: &ExecutionGrant,
    now: DateTime,
    day: &str,
    max: i64,
    input_tokens: Option<u64>,
) -> Result<()> {
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
        params![grant.work.work_id.to_string(), grant.work.attempt],
        |r| r.get::<_, bool>(0),
    )? {
        return Ok(());
    }
    // Preserve the actual first prompt bound for ordinary Patch replacements.
    // Repair calls still supply their assembled size and never overwrite it.
    if grant.work.attempt == 1
        && let Some(bound) = input_tokens
    {
        let bound = i64::try_from(bound).map_err(|_| {
            StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Patch input bound overflow")
        })?;
        db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.frozenInputBound',?) WHERE work_id=? AND json_extract(scheduling_meta,'$.patchValidation') IS NOT NULL AND json_extract(scheduling_meta,'$.frozenInputBound') IS NULL",
            params![bound, grant.work.work_id.to_string()])?;
    }
    split_plan_reservation(db, grant, day, max, input_tokens)?;
    transfer_unstarted(db, grant.work.work_id, day)?;
    if dispatch_unit(db, grant, Some(0)).ok() != Some(0) {
        admit(db, day, 0, max)?;
    }
    ensure_day(db, day)?;
    db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved,debate_id,case_id,contest_id) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'unknown',1,?9,?10,?11)",params![grant.work.work_id.to_string(),grant.work.attempt,i64::try_from(grant.epoch).map_err(|_| invalid("Execution epoch overflow"))?,grant.work.target.to_string(),grant.work.context_id.0,grant.binding.model.as_str(),day,now.to_rfc3339(),grant.work.debate_id.map(|id|id.to_string()),grant.work.case_id.map(|id|id.to_string()),grant.work.contest_id.map(|id|id.to_string())])?;
    db.execute(
        "UPDATE reservations SET attempt=?1,unresolved=1 WHERE work_id=?2 AND attempt IS NULL AND reservation_id NOT LIKE 'dispatch:%'",
        params![grant.work.attempt, grant.work.work_id.to_string()],
    )?;
    update_daily(db, day, 0, 0, 1)?;
    db.execute(
        "UPDATE work SET provider_may_have_started=1 WHERE work_id=?",
        [grant.work.work_id.to_string()],
    )?;
    Ok(())
}
/// Work without an authoritative receipt settles conservatively after five
/// minutes. Only a matching, current, genuinely live lease delays settlement.
const FINALIZABLE_RECEIPT: &str = "a.unresolved=1 AND a.settled_cost_micros IS NULL
    AND NOT EXISTS (SELECT 1 FROM admission_starts s WHERE s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt)
    AND a.context_id <> ('probe:' || a.target)
    AND julianday(COALESCE(a.ended_at,a.started_at)) <= julianday(?1)
    AND NOT EXISTS (SELECT 1 FROM work w WHERE w.work_id=a.work_id
        AND w.attempt=a.attempt AND w.epoch=a.epoch
        AND w.epoch=(SELECT epoch FROM room_meta) AND w.status='running'
        AND julianday(w.lease_until)>julianday(?2)
        AND (w.execution_deadline IS NULL OR julianday(w.execution_deadline)>julianday(?2)))";

pub fn has_due_lost_ids(db: &Connection, now: DateTime) -> Result<bool> {
    let cutoff = (now - chrono::Duration::minutes(5)).to_rfc3339();
    Ok(db.query_row(
        &format!("SELECT EXISTS(SELECT 1 FROM attempts a WHERE {FINALIZABLE_RECEIPT})"),
        params![cutoff, now.to_rfc3339()],
        |row| row.get(0),
    )?)
}

pub fn finalize_lost_ids(db: &Connection, now: DateTime) -> Result<Vec<(WorkId, i64)>> {
    let cutoff = (now - chrono::Duration::minutes(5)).to_rfc3339();
    let mut query = db.prepare(&format!(
        "SELECT a.work_id,a.attempt,a.day,COALESCE(SUM(r.amount_micros),0)
         FROM attempts a LEFT JOIN reservations r ON r.work_id=a.work_id AND r.attempt=a.attempt
         WHERE {FINALIZABLE_RECEIPT}
         GROUP BY a.work_id,a.attempt,a.day ORDER BY a.rowid"
    ))?;
    let rows = query
        .query_map(params![cutoff, now.to_rfc3339()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut finalized = Vec::new();
    for (work, attempt, day, reserved) in rows {
        let work_id = work
            .parse()
            .map_err(|_| invalid("Invalid accounting work identity"))?;
        // This is an explicit conservative estimate, never a provider receipt.
        // Keep usage/reported_cost null so a later genuine receipt stays distinct.
        update_daily(db, &day, reserved, 0, -1)?;
        release_daily(db, &day, reserved)?;
        db.execute(
            "DELETE FROM reservations WHERE work_id=? AND attempt=?",
            params![work, attempt],
        )?;
        db.execute("UPDATE attempts SET unresolved=0,estimated_cost_usd=?1,settled_cost_micros=?4 WHERE work_id=?2 AND attempt=?3",params![reserved as f64/1e6,work,attempt,reserved])?;
        admission::sync_attempt(db, work_id, attempt)?;
        finalized.push((work_id, reserved));
    }
    Ok(finalized)
}
/// A finalized legacy REAL estimate can lack its original integer baseline.
/// Never add a receipt to that already-charged amount as though it were zero.
pub fn correction_baseline(db: &Connection, work: WorkId, attempt: u32) -> Result<Option<i64>> {
    let (settled, reported, estimate, unresolved): (Option<i64>, Option<i64>, Option<f64>, bool) = db.query_row(
        "SELECT settled_cost_micros,reported_cost_micros,estimated_cost_usd,unresolved FROM attempts WHERE work_id=? AND attempt=?",
        params![work.to_string(), attempt], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let baseline = settled.or(reported);
    if baseline.is_none() && !unresolved && estimate.is_some() {
        return Err(StoreError::Domain(
            ErrorCode::COST_UNKNOWN,
            "The saved legacy charge has no recoverable integer correction baseline. Review the saved ledger (recommended), restore its private pre-upgrade recovery copy for reconciliation, or cancel this correction. The existing charge is retained; no automatic adjustment was made.",
        ));
    }
    Ok(baseline)
}

fn settled_amount(settled: Option<i64>, estimate: Option<f64>, unresolved: bool) -> i64 {
    settled.unwrap_or_else(|| {
        if !unresolved && estimate.is_some() {
            i64::MAX
        } else {
            0
        }
    })
}

/// Saturating receipt/estimate totals keep unsafe legacy charges inside caps.
/// NULL is no authority to reuse money that was already conservatively charged.
pub fn settled_cost_totals(
    db: &Connection,
    contest: Option<ContestId>,
    day: Option<&str>,
) -> Result<(i64, i64)> {
    // Native physical receipts belong to one logical row but can have different
    // billing days and a mixture of actual and estimated charges. Count each
    // physical settlement once instead of treating the latest logical receipt
    // as the entire generation's cost.
    let mut query = db.prepare("SELECT a.reported_cost_micros,a.settled_cost_micros,a.estimated_cost_usd,a.unresolved FROM attempts a WHERE (?1 IS NULL OR a.contest_id=?1) AND (?2 IS NULL OR a.day=?2) AND NOT EXISTS(SELECT 1 FROM admission_starts s WHERE s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt) UNION ALL SELECT CASE WHEN s.estimated=0 THEN s.settled_cost_micros ELSE NULL END,s.settled_cost_micros,NULL,0 FROM admission_starts s JOIN attempts a ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt WHERE (?1 IS NULL OR a.contest_id=?1) AND (?2 IS NULL OR s.day=?2) AND s.state='settled'")?;
    let rows = query.query_map(params![contest.map(|id| id.to_string()), day], |row| {
        Ok((
            row.get::<_, Option<i64>>(0)?,
            row.get::<_, Option<i64>>(1)?,
            row.get::<_, Option<f64>>(2)?,
            row.get::<_, bool>(3)?,
        ))
    })?;
    let (mut reported, mut estimated) = (0i64, 0i64);
    for row in rows {
        let (receipt, settled, estimate, unresolved) = row?;
        if let Some(amount) = receipt {
            reported = reported.saturating_add(amount);
        } else {
            estimated = estimated.saturating_add(settled_amount(settled, estimate, unresolved));
        }
    }
    Ok((reported, estimated))
}

/// Idempotent corrections apply only their difference. No work foreign key permits late billing after clear.
pub fn reconcile(db: &Connection, record: &UsageRecord) -> Result<()> {
    if native_sends::managed(db, record.work_id, record.attempt)? {
        return native_sends::reconcile_managed(db, record);
    }
    let normalized = admission::conservative_record(db, record)?;
    let record = &normalized;
    if record.validate().is_err() {
        return Err(invalid("Invalid accounting attempt"));
    }
    let row:Option<(String,Option<i64>,bool,String,String,String)>=db.query_row("SELECT day,settled_cost_micros,unresolved,target,context_id,model FROM attempts WHERE work_id=? AND attempt=?",params![record.work_id.to_string(),record.attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).optional()?;
    let Some((day, _old, unknown, target, context, model)) = row else {
        return Err(invalid("Accounting has no provider start record"));
    };
    if target != record.target.to_string()
        || context != record.context_id.0
        || model != record.model.as_str()
        || day != record.day
    {
        return Err(invalid("Accounting identity mismatch"));
    }
    let attribution: (Option<String>, Option<String>, Option<String>) = db.query_row(
        "SELECT debate_id,case_id,contest_id FROM attempts WHERE work_id=? AND attempt=?",
        params![record.work_id.to_string(), record.attempt],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if attribution
        != (
            record.debate_id.map(|id| id.to_string()),
            record.case_id.map(|id| id.to_string()),
            record.contest_id.map(|id| id.to_string()),
        )
    {
        return Err(invalid("Accounting attribution mismatch"));
    }
    let (old_usage, old_ended): (Option<String>, Option<String>) = db.query_row(
        "SELECT usage_json,ended_at FROM attempts WHERE work_id=? AND attempt=?",
        params![record.work_id.to_string(), record.attempt],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let prior_usage: Option<Usage> = old_usage.as_deref().map(serde_json::from_str).transpose()?;
    // Preserve previously observed counters, but a newer authoritative receipt
    // replaces their cost even if this receipt omitted its own counters.
    let mut merged_usage = record.usage.clone().or_else(|| prior_usage.clone());
    if let Some(usage) = &mut merged_usage {
        usage.cost_usd = billing::reported_cost_usd(record)
            .or(usage.cost_usd)
            .or_else(|| prior_usage.as_ref().and_then(|prior| prior.cost_usd));
    }
    let cost = billing::reported_cost_usd(record)
        .map(reported_micros)
        .transpose()
        .map_err(|_| invalid("Invalid reported cost"))?;
    // An accepted request can fail before a generation ID reaches the client.
    // Missing metadata is not a billing receipt: retain its unresolved hold.
    // Known-unsent calls submit an explicit zero cost from the caller.
    let outcome = serde_json::to_value(&record.outcome)?;
    let stale_pending = old_ended.is_some() && record.ended_at.is_none();
    if let Some(cost) = cost {
        let old = correction_baseline(db, record.work_id, record.attempt)?.unwrap_or(0);
        if old < 0 {
            return Err(invalid("Invalid stored reported cost"));
        }
        let difference = cost
            .checked_sub(old)
            .ok_or_else(|| invalid("Reported cost overflow"))?;
        update_daily(db, &day, difference, 0, -i64::from(unknown))?;
        let reserved: i64 = db.query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND attempt=?",
            params![record.work_id.to_string(), record.attempt],
            |r| r.get(0),
        )?;
        release_daily(db, &day, reserved)?;
        db.execute(
            "DELETE FROM reservations WHERE work_id=? AND attempt=?",
            params![record.work_id.to_string(), record.attempt],
        )?;
        db.execute("UPDATE attempts SET reported_cost_micros=?1,settled_cost_micros=?1,unresolved=0,usage_json=COALESCE(?4,usage_json) WHERE work_id=?2 AND attempt=?3",params![cost,record.work_id.to_string(),record.attempt,merged_usage.as_ref().map(encode).transpose()?])?;
    }
    admission::sync_record(db, record)?;
    // Estimated rows remain discoverable for receipt lookup without reopening
    // their settled unknown count or deleting the conservative charge.
    if stale_pending {
        db.execute("UPDATE attempts SET provider_request_id=COALESCE(?1,provider_request_id) WHERE work_id=?2 AND attempt=?3",
            params![record.provider_request_id,record.work_id.to_string(),record.attempt])?;
        return Ok(());
    }
    db.execute("UPDATE attempts SET outcome=?1,ended_at=?2,usage_json=COALESCE(?3,usage_json),provider_request_id=COALESCE(?4,provider_request_id),response_model=COALESCE(?5,response_model) WHERE work_id=?6 AND attempt=?7",params![outcome.as_str(),record.ended_at.map(|v|v.to_rfc3339()),merged_usage.as_ref().map(encode).transpose()?,record.provider_request_id,record.response_model.as_ref().map(|model|model.as_str()),record.work_id.to_string(),record.attempt])?;
    Ok(())
}
pub fn budget(db: &Connection, day: &str, max: i64) -> Result<BudgetStateEvent> {
    let max = effective_daily_max(db, day, max)?;
    let spend = daily(db, day)?;
    let estimated = settled_cost_totals(db, None, Some(day))?.1;
    Ok(BudgetStateEvent {
        spent_usd: spend.spent_micros as f64 / 1e6,
        reserved_usd: spend.reserved_micros as f64 / 1e6,
        limit_usd: max as f64 / 1e6,
        estimated_usd: estimated as f64 / 1e6,
        unresolved_attempts: spend.unknown_calls,
        day: day.into(),
        unknown_calls: spend.unknown_calls,
    })
}

/// Return prepaid funding that is proved unsent before permanently deleting
/// this work. Call while the work row still exists, in the caller's deletion
/// transaction. Repeating the call is safe. Sending and unknown holds remain
/// in the ledger for settlement.
pub fn release_prepaid_work_in(tx: &rusqlite::Transaction<'_>, work: WorkId) -> Result<()> {
    native_prepaid::release_before_delete(tx, work)
}

/// Terminal work releases only calls that never received a durable provider start.
/// Started unknown amounts and the owning plan's remaining pool are independent.
pub fn release_unstarted_work(db: &Connection, work: WorkId) -> Result<()> {
    release_unstarted_lease(db, work)?;
    native_sends::release_terminal_generation_remainders(db, work)?;
    native_prepaid::release_work(db, work)
}

/// Lease recovery requeues work. Its untouched job scopes still fund that work.
pub(crate) fn release_unstarted_lease(db: &Connection, work: WorkId) -> Result<()> {
    native_sends::release_known_generation(db, work)?;
    let mut query=db.prepare("SELECT day,SUM(amount_micros) FROM reservations WHERE work_id=? AND attempt IS NULL AND unresolved=0 GROUP BY day")?;
    let rows = query
        .query_map([work.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    for (day, amount) in rows {
        release_daily(db, &day, amount)?;
    }
    db.execute(
        "DELETE FROM reservations WHERE work_id=? AND attempt IS NULL AND unresolved=0",
        [work.to_string()],
    )?;
    Ok(())
}

pub fn release_contest(db: &Connection, id: ContestId) -> Result<()> {
    let mut q=db.prepare("SELECT day,SUM(amount_micros) FROM reservations WHERE contest_id=? AND attempt IS NULL AND unresolved=0 GROUP BY day")?;
    let rows = q
        .query_map([id.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (day, amount) in rows {
        release_daily(db, &day, amount)?;
    }
    db.execute(
        "DELETE FROM reservations WHERE contest_id=? AND attempt IS NULL AND unresolved=0",
        [id.to_string()],
    )?;
    Ok(())
}

/// Text-call prices. Optional search is disabled by the transport; native search
/// needs a documented bound. Output includes reasoning, so price every output
/// token at the dearer of completion and internal reasoning rates.
#[derive(Clone, Debug)]
pub struct CatalogPrices {
    pub prompt: f64,
    pub completion: f64,
    pub fixed: f64,
    request: f64,
    search: f64,
    tiers: Vec<(u64, f64, f64, f64, f64)>,
}
impl CatalogPrices {
    pub fn for_model(
        model: &str,
        pricing: &serde_json::Value,
        supported: &[String],
    ) -> Result<Self> {
        // Capability metadata (web_search_options) does not enable search.
        // Dedicated search models and :online variants do enable it implicitly.
        let native_search = model.split(':').any(|v| v == "online")
            || model.starts_with("perplexity/sonar")
            || model.contains("search");
        let bounded = model == "perplexity/sonar-pro-search";
        if native_search && !bounded {
            return Err(StoreError::DomainOwned(
                ErrorCode::COST_UNKNOWN,
                format!(
                    "{model} charges per web search and Squad cannot cap that. Remove it with /models or pick the non-search version."
                ),
            ));
        }
        Self::parse_text(pricing, supported, bounded)
    }

    /// Generic text-only estimate. Call for_model at admission so implicit native
    /// search cannot bypass its model-specific bound check.
    pub fn parse(pricing: &serde_json::Value, supported: &[String]) -> Result<Self> {
        Self::parse_text(pricing, supported, false)
    }

    fn parse_text(
        pricing: &serde_json::Value,
        _supported: &[String],
        search: bool,
    ) -> Result<Self> {
        let unknown = || {
            StoreError::Domain(
                ErrorCode::COST_UNKNOWN,
                "Resolved model pricing is unavailable",
            )
        };
        let price = |row: &serde_json::Value, key: &str| -> Result<f64> {
            row[key]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .or_else(|| row[key].as_f64())
                .filter(|p| p.is_finite() && *p >= 0.0)
                .ok_or_else(unknown)
        };
        let optional = |row: &serde_json::Value, key: &str, default: f64| -> Result<f64> {
            if row.get(key).is_some() {
                price(row, key)
            } else {
                Ok(default)
            }
        };
        let prompt = price(pricing, "prompt")?;
        let cache_fields = [
            "input_cache_read",
            "input_cache_write",
            "input_cache_write_1h",
        ];
        let cache_rates = cache_fields
            .map(|key| optional(pricing, key, 0.0))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        let effective_prompt = cache_rates.iter().copied().fold(prompt, f64::max);
        let completion = price(pricing, "completion")?;
        let reasoning = optional(pricing, "internal_reasoning", completion)?;
        let request = optional(pricing, "request", 0.0)?;
        // Sonar Pro Search's fee covers the whole request, including internal
        // searches: https://openrouter.ai/perplexity/sonar-pro-search
        let search_price = if search {
            price(pricing, "web_search")?
        } else {
            0.0
        };
        let fixed = request + search_price;
        if !fixed.is_finite() {
            return Err(unknown());
        }
        let mut tiers = Vec::new();
        if let Some(overrides) = pricing.get("overrides") {
            for row in overrides.as_array().ok_or_else(unknown)? {
                if !row.is_object() {
                    return Err(unknown());
                }
                let min = match row.get("min_prompt_tokens") {
                    Some(v) => v
                        .as_u64()
                        .and_then(|n| n.checked_add(1))
                        .ok_or_else(unknown)?,
                    None => 0,
                };
                // Take the component-wise maximum of every reachable tier. This
                // also bounds overlapping/time-dependent overrides and inherited
                // keys without relying on wall-clock time at provider dispatch.
                let mut p = optional(row, "prompt", prompt)?;
                for (key, rate) in cache_fields.into_iter().zip(cache_rates.iter().copied()) {
                    p = p.max(optional(row, key, rate)?);
                }
                let c = optional(row, "completion", completion)?;
                let r = optional(row, "internal_reasoning", reasoning)?;
                let request = optional(row, "request", request)?;
                let search = if search {
                    optional(row, "web_search", search_price)?
                } else {
                    0.0
                };
                if !(request + search).is_finite() {
                    return Err(unknown());
                }
                tiers.push((min, p, c.max(r), request, search));
            }
        }
        // Image/audio prices do not apply: the transport sends text messages and
        // requests no image/audio output. Budget every input token at the
        // highest reachable input rate, including automatic cache-write charges.
        Ok(Self {
            prompt: effective_prompt,
            completion: completion.max(reasoning),
            fixed,
            request,
            search: search_price,
            tiers,
        })
    }
    pub fn cost(&self, input: u64, output: u64) -> f64 {
        let (mut prompt, mut completion, mut request, mut search) =
            (self.prompt, self.completion, self.request, self.search);
        for &(min, p, c, r, s) in &self.tiers {
            if input >= min {
                prompt = prompt.max(p);
                completion = completion.max(c);
                request = request.max(r);
                search = search.max(s);
            }
        }
        input as f64 * prompt + output as f64 * completion + request + search
    }
}

#[cfg(test)]
mod review_refusal_tests {
    #[test]
    fn review_refusal_memory_is_owned_by_the_error() {
        fn owned<T>(_: &T) -> bool {
            std::mem::needs_drop::<T>()
        }
        assert!(owned(&super::preview_refusal(
            0.123456, 10000, 20000, 15000
        )));
    }
}

#[cfg(test)]
mod held_refusal_tests {
    #[test]
    fn refusal_distinguishes_spend_holds_and_available_money() {
        let text = super::preview_refusal_with_held(0.2, 400000, 5000000, 100000, 4800000);
        assert!(text.contains("This step may cost up to $0.40"));
        assert!(text.contains("other work $4.80;"));
        assert!(text.contains("available now $0.10."));
        assert!(text.contains("reservation $0.40;"));
    }
}

/// Compare replacement calls with the same conservative dispatch calculation.
/// Actual dispatch still checks the daily cap and frozen plan reservation.
pub fn replacement_budget(
    db: &Connection,
    work: &Work,
    original: &ExecutorBinding,
    replacement: &ExecutorBinding,
    frozen: Option<i64>,
    inherited: Option<i64>,
) -> Result<Option<i64>> {
    let owner = match &work.target {
        Target::Member(n) => ExecutorKey::Member(n.clone()),
        Target::Judge => ExecutorKey::Case(
            work.case_id
                .ok_or_else(|| invalid("Judge requires a case"))?,
        ),
    };
    let grant = |binding: &ExecutorBinding| ExecutionGrant {
        price_ceiling: None,
        work: work.clone(),
        binding: binding.clone(),
        owner: owner.clone(),
        fence: 0,
        epoch: 1,
        lease_until: chrono::Utc::now(),
        deadline: None,
    };
    let input_bound = frozen_input_bound(db, work)?;
    let original_unit = frozen
        .map(Ok)
        .unwrap_or_else(|| dispatch_unit(db, &grant(original), input_bound))?;
    let ceiling = inherited.unwrap_or_else(|| {
        let own = original_unit.saturating_mul(i64::from(constants::attempt_limit(&work.kind)));
        // A Patch quote prices every attempt at the dearest eligible author, so a
        // dearer replacement than the failed author is inside what was approved.
        own.max(patch_pool(db, work, &grant, input_bound).unwrap_or(0))
    });
    let remaining = ceiling
        .saturating_sub(fallback_spent(db, work.work_id, original_unit)?)
        .max(0);
    // Scoped modes admit a bounded prompt, often far smaller than a model's
    // context window. Reuse that frozen first-attempt bound for the replacement;
    // pricing a full context here incorrectly rejects otherwise affordable calls.
    // Older plans keep the conservative full-context calculation.
    Ok((dispatch_unit(db, &grant(replacement), input_bound)? <= remaining).then_some(remaining))
}

/// What an automatic Patch may spend across authors: the attempt allowance priced
/// at the dearest configured member, exactly how the Patch stage quote sizes it.
fn patch_pool(
    db: &Connection,
    work: &Work,
    grant: &dyn Fn(&ExecutorBinding) -> ExecutionGrant,
    input_bound: Option<u64>,
) -> Result<i64> {
    // A Nancy revision is the same whole-plan rewrite and its stage quote prices the
    // same dearest-author pool.
    let patch: bool = db.query_row(
        "SELECT json_extract(scheduling_meta,'$.patchValidation') IS NOT NULL OR kind='negative_nancy.revision' FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| r.get(0),
    )?;
    if !patch {
        return Ok(0);
    }
    let effort: String = db.query_row(
        "SELECT json_extract(scheduling_meta,'$.binding.effort') FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| r.get(0),
    )?;
    let effort = serde_json::from_value(serde_json::Value::String(effort))?;
    let mut query = db.prepare("SELECT resolved_slug FROM models WHERE role='member'")?;
    let slugs = query
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let dearest = slugs
        .into_iter()
        .filter_map(|slug| {
            let binding = ExecutorBinding {
                model: squad_protocol::Text::new(slug).ok()?,
                effort,
            };
            dispatch_unit(db, &grant(&binding), input_bound).ok()
        })
        .max()
        .unwrap_or(0);
    Ok(dearest.saturating_mul(i64::from(constants::attempt_limit(&work.kind))))
}

// Durable Debate quotes include first and repair inputs. Native mode settings
// contain first-attempt bounds only; repair callers must supply the actual
// assembled size, or retain the conservative full-context calculation.
fn frozen_input_bound(db: &Connection, work: &Work) -> Result<Option<u64>> {
    if let Some(quote) = crate::work::debate_attempt_quote(db, work)? {
        return Ok(Some(quote.input_bound));
    }
    let patch_bound: Option<i64> = db.query_row(
        "SELECT json_extract(scheduling_meta,'$.frozenInputBound') FROM work WHERE work_id=? AND json_extract(scheduling_meta,'$.patchValidation') IS NOT NULL",
        [work.work_id.to_string()], |r| r.get(0),
    ).optional()?.flatten();
    if let Some(bound) = patch_bound {
        return u64::try_from(bound).map(Some).map_err(|_| {
            StoreError::Domain(
                ErrorCode::INVALID_REFERENCE,
                "Invalid saved Patch input bound",
            )
        });
    }
    Ok(if let Some(contest) = work.contest_id {
        let raw: Option<String> = db
            .query_row(
                "SELECT plan_json FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        raw.map(|raw| -> Result<Option<u64>> {
            let plan: serde_json::Value = serde_json::from_str(&raw)?;
            let kind = serde_json::to_value(&work.kind)?;
            Ok(plan
                .get("settings")
                .or_else(|| plan.get("base").and_then(|base| base.get("settings")))
                .and_then(|settings| settings.get("stepInputBounds"))
                .and_then(|bounds| bounds.get(kind.as_str().unwrap_or_default()))
                .and_then(serde_json::Value::as_u64))
        })
        .transpose()?
        .flatten()
    } else {
        None
    })
}

fn fallback_spent(db: &Connection, work: WorkId, unknown: i64) -> Result<i64> {
    let mut query = db.prepare(
        "SELECT settled_cost_micros,estimated_cost_usd,unresolved FROM attempts WHERE work_id=?",
    )?;
    let rows = query.query_map([work.to_string()], |r| {
        Ok((
            r.get::<_, Option<i64>>(0)?,
            r.get::<_, Option<f64>>(1)?,
            r.get::<_, bool>(2)?,
        ))
    })?;
    let mut total = 0i64;
    for row in rows {
        let (settled, estimate, unresolved) = row?;
        let amount = if settled.is_none() && (unresolved || estimate.is_none()) {
            unknown
        } else {
            settled_amount(settled, estimate, unresolved)
        };
        total = total.saturating_add(amount);
    }
    Ok(total)
}

fn has_fallback_budget(db: &Connection, grant: &ExecutionGrant) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT json_extract(scheduling_meta,'$.fallbackBudgetMicros') IS NOT NULL FROM work WHERE work_id=?",
            [grant.work.work_id.to_string()],
            |r| r.get::<_, bool>(0),
        )
        .optional()?
        .unwrap_or(false))
}
fn fallback_remaining(db: &Connection, grant: &ExecutionGrant) -> Result<Option<i64>> {
    let ceiling: Option<i64> = db.query_row(
        "SELECT json_extract(scheduling_meta,'$.fallbackBudgetMicros') FROM work WHERE work_id=?",
        [grant.work.work_id.to_string()],
        |r| r.get(0),
    )?;
    ceiling
        .map(|ceiling| {
            Ok(ceiling
                .saturating_sub(fallback_spent(db, grant.work.work_id, ceiling)?)
                .max(0))
        })
        .transpose()
}

/// A raise is live approval for this connection and local day, not permission
/// to override a later configuration when the saved room is reopened.
pub fn approve_daily_limit(db: &Connection, day: &str, limit: i64) -> Result<()> {
    if limit < 0 {
        return Err(invalid("Invalid daily amount"));
    }
    // Connection-local TEMP state only; persistent tables belong to numbered migrations.
    db.execute_batch("CREATE TEMP TABLE IF NOT EXISTS approved_daily_limits(day TEXT PRIMARY KEY, limit_micros INTEGER NOT NULL CHECK(limit_micros>=0)) STRICT")?;
    db.execute(
        "INSERT INTO approved_daily_limits VALUES (?,?) ON CONFLICT(day) DO UPDATE SET limit_micros=excluded.limit_micros",
        params![day, limit],
    )?;
    Ok(())
}

/// Persisted overrides can lower the configured cap. Raising it requires an
/// explicit approval in the current open room, which expires on DB reopen.
pub fn effective_daily_max(db: &Connection, day: &str, configured: i64) -> Result<i64> {
    let approved: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_temp_master WHERE type='table' AND name='approved_daily_limits')",
        [],
        |row| row.get(0),
    )?;
    if approved {
        let limit: Option<i64> = db
            .query_row(
                "SELECT limit_micros FROM approved_daily_limits WHERE day=?",
                [day],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(limit) = limit {
            return Ok(limit);
        }
    }
    let prefix = format!("DAILY_LIMIT_OVERRIDE:{day}:");
    let code: Option<String> = db.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code') LIKE ? ORDER BY seq DESC LIMIT 1", [format!("{prefix}%")], |r|r.get(0)).optional()?;
    Ok(code
        .and_then(|code| code.strip_prefix(&prefix)?.parse::<i64>().ok())
        .filter(|n| *n >= 0)
        .unwrap_or(configured)
        .min(configured))
}

#[cfg(test)]
mod corrupt_balance_tests {
    use super::*;
    const DAY: &str = "2026-12-02";
    fn ledger() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE spend_daily(day TEXT PRIMARY KEY, spent_micros INTEGER, reserved_micros INTEGER, unknown_calls INTEGER);
            CREATE TABLE events(seq INTEGER, kind TEXT, payload TEXT);
            CREATE TABLE models(pricing_json TEXT);
            INSERT INTO spend_daily VALUES ('2026-12-02',0,0,0);").unwrap();
        db
    }
    #[test]
    fn admission_at_zero_and_each_micro_dollar_boundary() {
        for (spent, held, additional, max, allowed) in [
            (0, 0, 0, 0, false),
            (0, 0, 0, 1, true),
            (0, 0, 1, 1, true),
            (0, 0, 2, 1, false),
            (8, 1, 0, 10, true),
            (8, 1, 1, 10, true),
            (8, 1, 2, 10, false),
            (i64::MAX - 1, 0, 1, i64::MAX, true),
            (i64::MAX - 1, 1, 1, i64::MAX, false),
            (i64::MAX, i64::MAX, 1, i64::MAX, false),
        ] {
            let db = ledger();
            db.execute(
                "UPDATE spend_daily SET spent_micros=?,reserved_micros=?",
                params![spent, held],
            )
            .unwrap();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                admit(&db, DAY, additional, max)
            }))
            .expect("admission must not panic");
            assert_eq!(
                result.is_ok(),
                allowed,
                "{spent}/{held}/{additional}/{max}: {result:?}"
            );
            if let Err(error) = result {
                assert!(!error.to_string().is_empty());
            }
        }
    }
    #[test]
    fn ledger_overflow_and_underflow_leave_integer_balances_unchanged() {
        for (spent, held, calls, ds, dr, dc) in [
            (i64::MAX, 0, 0, 1, 0, 0),
            (0, i64::MAX, 0, 0, 1, 0),
            (0, 0, u32::MAX, 0, 0, 1),
            (0, 0, 0, -1, 0, 0),
            (0, 0, 0, 0, -1, 0),
            (0, 0, 0, 0, 0, -1),
        ] {
            let db = ledger();
            db.execute(
                "UPDATE spend_daily SET spent_micros=?,reserved_micros=?,unknown_calls=?",
                params![spent, held, calls],
            )
            .unwrap();
            assert!(
                update_daily(&db, DAY, ds, dr, dc)
                    .unwrap_err()
                    .to_string()
                    .contains("overflow")
            );
            let retained = daily(&db, DAY).unwrap();
            assert_eq!(
                (
                    retained.spent_micros,
                    retained.reserved_micros,
                    retained.unknown_calls
                ),
                (spent, held, calls)
            );
        }
    }
    #[test]
    fn corrupt_balances_and_reservations_return_useful_errors() {
        let db = ledger();
        for value in [i64::MIN, -1] {
            db.execute("UPDATE spend_daily SET spent_micros=?", [value])
                .unwrap();
            assert!(
                daily(&db, DAY)
                    .unwrap_err()
                    .to_string()
                    .contains("stored daily balance")
            );
            assert!(release_daily(&db, DAY, value).is_err());
        }
        assert!(nonnegative_difference(i64::MAX, -1).is_err());
        assert!(nonnegative_difference(0, 1).is_err());
    }
}
