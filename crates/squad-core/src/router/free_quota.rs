//! Paid continuation requires a one-use review bound to the saved contest.
use super::*;
use squad_store::commit::CommitGroup;

const QUOTE_PREFIX: &str = "quota.paid.quote:";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaidQuote {
    quote_id: EventId,
    contest_id: ContestId,
    epoch: i64,
    material_digest: String,
    mapping: BTreeMap<String, String>,
    amount_micros: i64,
    unit_micros: i64,
    used: bool,
}

fn stale() -> StoreError {
    StoreError::Domain(
        ErrorCode::CONTEST_PLAN_STALE,
        "This paid quote is no longer valid for the saved contest. Request a fresh quote and review it before continuing; your work is kept.",
    )
}
fn unavailable() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_COMMAND,
        "Paid continuation is unavailable for this roster. Wait for the reset and resume this saved session, or quit.",
    )
}

/// Freeze canonical owned rows, authorized histories and the price/roster facts.
/// Quote records and their presentation events are deliberately outside the input.
fn material_digest(
    tx: &rusqlite::Transaction<'_>,
    contest: &str,
    mapping: &BTreeMap<String, String>,
) -> Result<String> {
    let mut snapshot = BTreeMap::new();
    let mut query = tx.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?;
    let tables = query
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for table in tables {
        let identifier = format!("\"{}\"", table.replace('"', "\"\""));
        let mut info = tx.prepare(&format!("PRAGMA table_info({identifier})"))?;
        let columns = info
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let sql = if table == "contest_events" {
            "SELECT c.* FROM contest_events c JOIN events e ON e.seq=c.event_seq WHERE c.contest_id=? AND COALESCE(json_extract(e.payload,'$.code'),'') NOT GLOB 'FREE_QUOTA_PAID_*'".into()
        } else if table == "events" {
            continue;
        } else if columns.iter().any(|c| c == "contest_id") {
            let extra = if table == "contest_private_maps" {
                " AND scope_key NOT LIKE 'quota.paid.quote:%'"
            } else {
                ""
            };
            format!("SELECT * FROM {identifier} WHERE contest_id=?{extra}")
        } else if columns.iter().any(|c| c == "work_id") {
            format!(
                "SELECT * FROM {identifier} WHERE work_id IN (SELECT work_id FROM work WHERE contest_id=?)"
            )
        } else if table == "history" {
            "SELECT * FROM history WHERE context_id IN (SELECT context_id FROM work WHERE contest_id=?)".into()
        } else {
            continue;
        };
        snapshot.insert(table, canonical_rows(tx, &sql, contest)?);
    }
    snapshot.insert("accepted-events".into(), canonical_rows(tx, "SELECT e.* FROM events e JOIN contest_events c ON c.event_seq=e.seq WHERE c.contest_id=? AND COALESCE(json_extract(e.payload,'$.code'),'') NOT GLOB 'FREE_QUOTA_PAID_*'", contest)?);
    snapshot.insert(
        "reviewed-roster".into(),
        canonical_rows(tx, "SELECT * FROM models WHERE ? IS NOT NULL", contest)?,
    );
    let mut prices = BTreeMap::new();
    for model in mapping.keys().chain(mapping.values()) {
        prices.insert(
            model,
            canonical_rows(tx, "SELECT * FROM catalog WHERE slug=?", model)?,
        );
    }
    squad_store::commit::digest(&(snapshot, prices, mapping))
}

fn canonical_rows(
    tx: &rusqlite::Transaction<'_>,
    sql: &str,
    parameter: &str,
) -> Result<Vec<String>> {
    use rusqlite::types::ValueRef;
    let mut query = tx.prepare(sql)?;
    let count = query.column_count();
    let mut rows = query.query([parameter])?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let mut values = Vec::new();
        for index in 0..count {
            let value = match row.get_ref(index)? {
                ValueRef::Null => serde_json::Value::Null,
                ValueRef::Integer(n) => serde_json::json!(n),
                ValueRef::Real(n) => {
                    if !n.is_finite() {
                        return Err(stale());
                    }
                    serde_json::json!(n)
                }
                ValueRef::Text(text) => {
                    serde_json::json!(std::str::from_utf8(text).map_err(|_| stale())?)
                }
                ValueRef::Blob(bytes) => serde_json::json!({"blob":bytes}),
            };
            values.push(value);
        }
        result.push(serde_json::to_string(&values)?);
    }
    result.sort();
    Ok(result)
}

pub fn paid(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    confirm: Option<EventId>,
    max: i64,
) -> Result<()> {
    let account_paused = squad_store::free_quota::active(tx, group.accepted_at)?.is_some();
    let epoch: i64 = tx.query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))?;
    let reviewed: Option<PaidQuote> = if let Some(quote_id) = confirm {
        let mut query =
            tx.prepare("SELECT contest_id,map_json FROM contest_private_maps WHERE scope_key=?")?;
        let rows = query
            .query_map([format!("{QUOTE_PREFIX}{quote_id}")], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.len() != 1 {
            return Err(stale());
        }
        let quote: PaidQuote = serde_json::from_str(&rows[0].1).map_err(|_| stale())?;
        if quote.used
            || quote.quote_id != quote_id
            || quote.epoch != epoch
            || quote.contest_id.to_string() != rows[0].0
        {
            return Err(stale());
        }
        Some(quote)
    } else {
        None
    };
    // Confirmation uses the reviewed contest only, never whichever queue is newest.
    let contest = if let Some(quote) = &reviewed {
        quote.contest_id.to_string()
    } else {
        tx.query_row("SELECT w.contest_id FROM work w JOIN contests c ON c.contest_id=w.contest_id WHERE w.status='queued' AND c.active=1 AND w.epoch=(SELECT epoch FROM room_meta) AND json_type(w.scheduling_meta,'$.replacedBy') IS NULL AND (? OR json_extract(w.scheduling_meta,'$.quotaAutomaticHold')=1) ORDER BY w.rowid DESC LIMIT 1", [account_paused], |r| r.get::<_, String>(0)).optional()?.ok_or_else(unavailable)?
    };
    let active: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND active=1 AND epoch=?)",
        params![contest, epoch],
        |r| r.get(0),
    )?;
    if !active {
        return Err(stale());
    }
    let held: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE contest_id=? AND status='queued' AND json_type(scheduling_meta,'$.replacedBy') IS NULL AND json_extract(scheduling_meta,'$.quotaAutomaticHold')=1)", [&contest], |r|r.get(0))?;
    if !account_paused && !held {
        return Err(unavailable());
    }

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
    let (kind, raw): (String, String) = tx.query_row(
        "SELECT kind,plan_json FROM contests WHERE contest_id=?",
        [&contest],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut plan: serde_json::Value = serde_json::from_str(&raw)?;
    let base = if plan.get("base").is_some() {
        &plan["base"]
    } else {
        &plan
    };
    // Match the native attempt bounds used by work::insert. Debate and Grill
    // derive these from their saved setup rather than storing a numeric field.
    let calls = match kind.as_str() {
        "debate" => {
            let preflight: DebatePreflight =
                serde_json::from_value(plan.clone()).map_err(|_| unavailable())?;
            preflight.validate().map_err(|_| unavailable())?;
            u64::from(preflight.reserved_calls())
        }
        "grill" => {
            let setup: GrillSetup = serde_json::from_value(base["settings"]["setup"].clone())
                .map_err(|_| unavailable())?;
            setup.validate().map_err(|_| unavailable())?;
            u64::from(setup.normal_calls().saturating_mul(2))
        }
        _ => base["settings"]["reservedAttempts"]
            .as_u64()
            .or_else(|| plan["reservedAttempts"].as_u64())
            .or_else(|| base["settings"]["reservedCalls"].as_u64())
            .ok_or_else(unavailable)?,
    };
    let quote = unit
        .checked_mul(i64::try_from(calls).map_err(|_| unavailable())?)
        .filter(|q| *q > 0)
        .ok_or_else(unavailable)?;

    let digest = material_digest(tx, &contest, &mapping)?;
    let quote_id = if let Some(mut accepted) = reviewed {
        if accepted.amount_micros != quote
            || accepted.unit_micros != unit
            || accepted.mapping != mapping
            || accepted.material_digest != digest
        {
            return Err(stale());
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
        tx.execute("UPDATE work SET runnable=CASE WHEN json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 THEN 1 ELSE runnable END,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold','$.quotaAutomaticReplacements','$.quotaFirstPauseMs','$.tournamentDispatchDeadline') WHERE contest_id=? AND status='queued'", [&contest])?;

        accepted.used = true;
        tx.execute(
            "UPDATE contest_private_maps SET map_json=? WHERE contest_id=? AND scope_key=?",
            params![
                serde_json::to_string(&accepted)?,
                contest,
                format!("{QUOTE_PREFIX}{}", accepted.quote_id)
            ],
        )?;
        accepted.quote_id
    } else {
        let quote_id = EventId::new();
        let record = PaidQuote {
            quote_id,
            contest_id: contest.parse().map_err(|_| stale())?,
            epoch,
            material_digest: digest,
            mapping: mapping.clone(),
            amount_micros: quote,
            unit_micros: unit,
            used: false,
        };
        tx.execute(
            "INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,?,?)",
            params![
                contest,
                format!("{QUOTE_PREFIX}{quote_id}"),
                serde_json::to_string(&record)?
            ],
        )?;
        quote_id
    };
    let approved = confirm.is_some();
    group.push(tx, envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice {
        code: Text::diagnostic(if approved { "FREE_QUOTA_PAID_APPROVED".into() } else { format!("FREE_QUOTA_PAID_QUOTE:{quote_id}") }),
        text: Text::diagnostic(format!("{}: up to ${:.6} for the retained contest's full call bound. Paid members: {}. {}", if approved {"Paid continuation approved"} else {"Paid continuation quote"}, quote as f64/1e6, mapping.values().cloned().collect::<Vec<_>>().join(", "), if approved {"Resuming saved work."} else {"Press c to accept this quote, or Enter to wait for the free reset."})),
        work_id: None, debate_id: None, case_id: None, contest_id: Some(contest.parse().map_err(|_| stale())?),
    })))?;
    Ok(())
}

#[cfg(test)]
#[path = "free_quota_tests.rs"]
mod tests;
