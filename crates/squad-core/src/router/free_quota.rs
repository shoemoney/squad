//! Explicit paid continuation of a retained contest, with a fresh conservative quote.
use super::*;
use squad_store::commit::CommitGroup;

pub fn paid(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    confirm: Option<i64>,
    max: i64,
) -> Result<()> {
    let unavailable = || {
        StoreError::Domain(
            ErrorCode::INVALID_COMMAND,
            "Paid continuation is unavailable for this roster. Wait for the reset and resume this saved session, or quit.",
        )
    };
    if squad_store::free_quota::active(tx, group.accepted_at)?.is_none() {
        return Err(unavailable());
    }
    let contest: Option<String> = tx.query_row("SELECT contest_id FROM work WHERE status='queued' AND contest_id IS NOT NULL AND epoch=(SELECT epoch FROM room_meta) ORDER BY rowid DESC LIMIT 1", [], |r| r.get(0)).optional()?;
    let contest = contest.ok_or_else(unavailable)?;
    let mut query = tx.prepare("SELECT DISTINCT resolved_slug FROM models UNION SELECT DISTINCT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE contest_id=?")?;
    let models = query
        .query_map([&contest], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut mapping = BTreeMap::new();
    let mut unit = 0i64;
    for model in models {
        let paid = model.strip_suffix(":free").unwrap_or(&model);
        let row: Option<(i64, String, String)> = tx.query_row("SELECT context_length,pricing_json,supported_params_json FROM catalog WHERE slug=?", [paid], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
        let (context, pricing, supported) = row.ok_or_else(unavailable)?;
        let pricing: serde_json::Value = serde_json::from_str(&pricing)?;
        if pricing_is_free(&pricing) {
            return Err(unavailable());
        }
        let supported: Vec<String> = serde_json::from_str(&supported)?;
        let prices = squad_store::accounting::CatalogPrices::for_model(paid, &pricing, &supported)?;
        // Full input plus full output context is deliberately conservative and
        // bounds every allowed prompt, reasoning budget and output for this role.
        unit = unit.max(
            squad_store::accounting::reservation_micros(prices.cost(
                u64::try_from(context).map_err(|_| unavailable())?,
                u64::try_from(context).map_err(|_| unavailable())?,
            ))
            .map_err(|_| unavailable())?,
        );
        if paid != model {
            mapping.insert(model.to_owned(), paid.to_owned());
        }
    }
    if mapping.is_empty() {
        return Err(unavailable());
    }
    let raw: String = tx.query_row(
        "SELECT plan_json FROM contests WHERE contest_id=?",
        [&contest],
        |r| r.get(0),
    )?;
    let mut plan: serde_json::Value = serde_json::from_str(&raw)?;
    let base = if plan.get("base").is_some() {
        &plan["base"]
    } else {
        &plan
    };
    let calls = base["settings"]["reservedAttempts"]
        .as_u64()
        .or_else(|| plan["reservedAttempts"].as_u64())
        .or_else(|| base["settings"]["reservedCalls"].as_u64())
        .ok_or_else(unavailable)?;
    let quote = unit
        .checked_mul(i64::try_from(calls).map_err(|_| unavailable())?)
        .filter(|q| *q > 0)
        .ok_or_else(unavailable)?;
    if let Some(accepted) = confirm {
        let shown: Option<(String, String)> = tx.query_row("SELECT json_extract(payload,'$.code'),json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code') LIKE 'FREE_QUOTA_PAID_QUOTE:%' ORDER BY seq DESC LIMIT 1", [], |r| Ok((r.get(0)?,r.get(1)?))).optional()?;
        let roster = mapping.values().cloned().collect::<Vec<_>>().join(", ");
        if accepted != quote
            || !shown.is_some_and(|(code, text)| {
                code == format!("FREE_QUOTA_PAID_QUOTE:{quote}")
                    && text.contains(&format!("Paid members: {roster}."))
            })
        {
            return Err(StoreError::Domain(
                ErrorCode::CONTEST_PLAN_STALE,
                "The paid quote changed. Review the new quote before continuing.",
            ));
        }
        let day = group
            .accepted_at
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        let pool: Option<(String, i64, String)> = tx.query_row("SELECT reservation_id,amount_micros,day FROM reservations WHERE contest_id=? AND plan_id IS NOT NULL AND work_id IS NULL AND attempt IS NULL", [&contest], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional()?;
        let (pool, remaining, old_day) = pool.ok_or_else(unavailable)?;
        let temporary = format!("quota-paid:{id}");
        let total = quote.max(remaining);
        let additional = if old_day == day {
            total - remaining
        } else {
            total
        };
        squad_store::accounting::reserve(tx, &temporary, None, &day, additional, max)?;
        if old_day != day {
            squad_store::accounting::release_daily(tx, &old_day, remaining)?;
        }
        tx.execute("UPDATE reservations SET amount_micros=?,amount_usd=?/1000000.0,day=? WHERE reservation_id=?", params![total,total,day,pool])?;
        tx.execute(
            "DELETE FROM reservations WHERE reservation_id=?",
            [&temporary],
        )?;
        // The ordinary splitter still owns every provider-start reservation.
        let base = if plan.get("base").is_some() {
            &mut plan["base"]
        } else {
            &mut plan
        };
        base["estimate"]["reservedUsd"] = serde_json::json!(quote as f64 / 1e6);
        if let Some(settings) = base["settings"].as_object_mut() {
            settings.remove("attemptShares");
        }
        tx.execute(
            "UPDATE contests SET plan_json=? WHERE contest_id=?",
            params![plan.to_string(), contest],
        )?;
        tx.execute("UPDATE work SET scheduling_meta=json_remove(json_set(scheduling_meta,'$.attemptReservationMicros',?),'$.fallbackBudgetMicros') WHERE contest_id=? AND status='queued'", params![unit,contest])?;
        tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'quota.paid',?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json", params![contest,serde_json::to_string(&mapping)?])?;
    }
    let approved = confirm.is_some();
    group.push(tx, envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(if approved { "FREE_QUOTA_PAID_APPROVED".into() } else { format!("FREE_QUOTA_PAID_QUOTE:{quote}") }),
        text: Text::diagnostic(format!("{}: up to ${:.6} for the retained contest's full call bound. Paid members: {}. {}", if approved {"Paid continuation approved"} else {"Paid continuation quote"}, quote as f64/1e6, mapping.values().cloned().collect::<Vec<_>>().join(", "), if approved {"Resuming saved work."} else {"Press c to accept this quote, or Enter to wait for the free reset."})),
        work_id: None, debate_id: None, case_id: None, contest_id: Some(contest.parse().map_err(|_| unavailable())?),
    })))?;
    Ok(())
}
