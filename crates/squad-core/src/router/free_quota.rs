//! Paid continuation requires a one-use review bound to the saved contest.
use super::*;
use squad_protocol::human_money::{self, Rounding};
use squad_store::commit::CommitGroup;

const QUOTE_PREFIX: &str = "quota.paid.quote:";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaidQuote {
    quote_id: EventId,
    contest_id: ContestId,
    #[serde(default)]
    work_id: Option<WorkId>,
    #[serde(default)]
    targeted: bool,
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
    targeted: bool,
    semantic: bool,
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
        snapshot.insert(table, canonical_rows(tx, &sql, contest, semantic)?);
    }
    snapshot.insert("accepted-events".into(), canonical_rows(tx, "SELECT e.* FROM events e JOIN contest_events c ON c.event_seq=e.seq WHERE c.contest_id=? AND COALESCE(json_extract(e.payload,'$.code'),'') NOT GLOB 'FREE_QUOTA_PAID_*'", contest, semantic)?);
    if !targeted {
        snapshot.insert(
            "reviewed-roster".into(),
            canonical_rows(
                tx,
                "SELECT nick,role,roster_order,requested_slug,resolved_slug,context_length,pricing_json
                 FROM models WHERE ? IS NOT NULL",
                contest,
                semantic,
            )?,
        );
    }
    let mut prices = BTreeMap::new();
    for model in mapping.keys().chain(mapping.values()) {
        prices.insert(
            model,
            canonical_rows(
                tx,
                "SELECT slug,context_length,max_output,pricing_json,supported_params_json
                 FROM catalog WHERE slug=?",
                model,
                semantic,
            )?,
        );
    }
    squad_store::commit::digest(&(snapshot, prices, mapping))
}

fn canonical_rows(
    tx: &rusqlite::Transaction<'_>,
    sql: &str,
    parameter: &str,
    semantic: bool,
) -> Result<Vec<String>> {
    use rusqlite::types::ValueRef;
    let mut query = tx.prepare(sql)?;
    let columns: Vec<_> = query
        .column_names()
        .into_iter()
        .map(|name| {
            (
                name.ends_with("_json") || matches!(name, "payload" | "scheduling_meta"),
                name == "supported_params_json",
            )
        })
        .collect();
    let mut rows = query.query([parameter])?;
    let mut result = Vec::new();
    while let Some(row) = rows.next()? {
        let mut values = Vec::new();
        for (index, (is_json, unordered)) in columns.iter().copied().enumerate() {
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
                    let text = std::str::from_utf8(text).map_err(|_| stale())?;
                    if semantic && is_json {
                        let mut value: serde_json::Value = serde_json::from_str(text)?;
                        if unordered && let Some(values) = value.as_array_mut() {
                            values.sort_by_key(serde_json::Value::to_string);
                        }
                        value
                    } else {
                        serde_json::json!(text)
                    }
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

// The targeted price set comes from this run's saved actors, not the room
// roster. Many native setups retain a copy of every configured binding; filter
// those maps by the run's selected participants before adding future stages.
fn selected_models(tx: &rusqlite::Transaction<'_>, contest: &str) -> Result<Vec<String>> {
    use std::collections::BTreeSet;
    fn roles(value: &serde_json::Value, selected: &mut BTreeSet<String>) {
        for key in ["participants", "entrants", "debaters", "grillers"] {
            if let Some(names) = value.get(key).and_then(|names| names.as_array()) {
                selected.extend(
                    names
                        .iter()
                        .filter_map(|name| name.as_str().map(str::to_owned)),
                );
            }
        }
        if let Some(leader) = value.get("leader").and_then(|name| name.as_str()) {
            selected.insert(leader.to_owned());
        }
    }
    fn bindings(
        value: &serde_json::Value,
        selected: &BTreeSet<String>,
        models: &mut BTreeSet<String>,
        covered: &mut BTreeSet<String>,
    ) {
        if let Some(bindings) = value.as_object() {
            for (actor, binding) in bindings {
                if let Some(model) = binding
                    .get("model")
                    .and_then(|model| model.as_str())
                    .filter(|_| selected.contains(actor))
                {
                    models.insert(model.to_owned());
                    covered.insert(actor.to_owned());
                }
            }
        }
    }
    fn frozen_model(value: &serde_json::Value, models: &mut BTreeSet<String>) -> bool {
        if let Some(model) = value
            .get("resolvedSlug")
            .or_else(|| value.get("resolved_slug"))
            .and_then(|model| model.as_str())
            .filter(|model| !model.is_empty())
        {
            models.insert(model.to_owned());
            true
        } else {
            false
        }
    }
    let (kind, raw): (String, String) = tx.query_row(
        "SELECT kind,plan_json FROM contests WHERE contest_id=?",
        [contest],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let mut sources = vec![serde_json::from_str::<serde_json::Value>(&raw)?];
    let mut query=tx.prepare("SELECT scope_key,map_json FROM contest_private_maps WHERE contest_id=? AND (scope_key LIKE '%.setup' OR scope_key IN ('engine.plan','tournament.bindings','survey.bindings','grill.provenance','grill.settings'))")?;
    let values = query
        .query_map([contest], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (scope, raw) in values {
        let value: serde_json::Value = serde_json::from_str(&raw)?;
        sources.push(
            if matches!(scope.as_str(), "tournament.bindings" | "survey.bindings") {
                serde_json::json!({"bindings":value})
            } else {
                value
            },
        );
    }
    // These native modes freeze their setup in typed tables rather than a
    // *.setup private-map key. Read only their admitted setup, never the room
    // roster, so later stages (including Survey's judge) stay in this quote.
    for table in [
        "survey_sources",
        "census_runs",
        "forecast_runs",
        "readback_runs",
        "debugging_runs",
        "trace_runs",
        "rank_runs",
        "negative_nancy_runs",
        "blow_it_up_runs",
    ] {
        let raw: Option<String> = tx
            .query_row(
                &format!("SELECT setup_json FROM {table} WHERE contest_id=?"),
                [contest],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(raw) = raw {
            sources.push(serde_json::from_str(&raw)?);
        }
    }
    let decide: Option<String> = tx
        .query_row(
            "SELECT body FROM decide_records WHERE contest_id=? AND record_key='setup'",
            [contest],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(raw) = decide {
        sources.push(serde_json::from_str(&raw)?);
    }
    let prd: Option<String> = tx
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE contest_id=? AND record_key='setup'",
            [contest],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(raw) = prd {
        sources.push(serde_json::from_str(&raw)?);
    }
    let judge_required = kind != "grill"
        && (kind != "debate" || sources[0]["judgeRequested"].as_bool().unwrap_or(false));
    let mut selected = BTreeSet::new();
    if judge_required {
        selected.insert("judge".to_owned());
    }
    for source in &sources {
        roles(source, &mut selected);
        roles(&source["value"], &mut selected);
        roles(&source["setup"], &mut selected);
        roles(&source["base"], &mut selected);
        roles(&source["settings"]["setup"], &mut selected);
        roles(&source["base"]["settings"]["setup"], &mut selected);
    }
    let mut models = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for source in &sources {
        // These are the native saved setup/plan shapes; do not inspect prompts,
        // arbitrary metadata or unselected bindings for model-looking strings.
        for location in [source, &source["settings"], &source["base"]["settings"]] {
            bindings(&location["models"], &selected, &mut models, &mut covered);
            bindings(&location["bindings"], &selected, &mut models, &mut covered);
        }
        for location in [source, &source["resolvedModels"]] {
            if let Some(members) = location["members"].as_array() {
                for member in members {
                    if let Some(nick) = member["nick"]
                        .as_str()
                        .filter(|_| frozen_model(member, &mut models))
                    {
                        covered.insert(nick.to_owned());
                    }
                }
            }
            if frozen_model(&location["judge"], &mut models) {
                covered.insert("judge".to_owned());
            }
        }
        if let Some(model) = source["judgeModel"]
            .as_str()
            .filter(|model| !model.is_empty())
        {
            models.insert(model.to_owned());
            covered.insert("judge".to_owned());
        }
    }
    // Current replacement bindings are the durable authorization for ordinary
    // failover; retired rows do not add a model to the selected job's quote.
    let mut query = tx.prepare("SELECT target,json_extract(scheduling_meta,'$.binding.model') FROM work WHERE contest_id=? AND json_type(scheduling_meta,'$.replacedBy') IS NULL")?;
    for row in query.query_map([contest], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })? {
        let (actor, model) = row?;
        covered.insert(actor);
        models.insert(model);
    }
    if !selected.is_subset(&covered) {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_COMMAND,
            "This saved job lacks frozen model bindings for a remaining paid stage, so its full price cannot be quoted safely. Keep waiting for the free reset (recommended), or cancel this selected job; no paid work was approved.",
        ));
    }
    if models.is_empty() {
        return Err(unavailable());
    }
    Ok(models.into_iter().collect())
}

// All paid entry points share the same durable held-work definition. An
// unrelated account pause is not authority to price or convert another job.
fn current_held_contest(
    tx: &rusqlite::Transaction<'_>,
    epoch: i64,
    contest: Option<ContestId>,
    work: Option<WorkId>,
) -> Result<Option<String>> {
    Ok(tx.query_row(
        "SELECT w.contest_id FROM work w JOIN contests c ON c.contest_id=w.contest_id WHERE w.epoch=?1 AND c.epoch=?1 AND c.active=1 AND w.status='queued' AND w.runnable=0 AND CASE WHEN json_valid(w.scheduling_meta) THEN json_type(w.scheduling_meta,'$.replacedBy') IS NULL AND json_type(w.scheduling_meta,'$.quotaAutomaticHold')='true' ELSE 0 END AND (?2 IS NULL OR w.contest_id=?2) AND (?3 IS NULL OR w.work_id=?3) AND EXISTS(SELECT 1 FROM events e WHERE e.epoch=w.epoch AND e.kind='system.notice' AND e.sender='system' AND json_extract(e.payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(e.payload,'$.workId')=w.work_id) ORDER BY w.rowid DESC LIMIT 1",
        params![epoch,contest.map(|id|id.to_string()),work.map(|id|id.to_string())],
        |row|row.get(0),
    ).optional()?)
}

pub fn paid(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    confirm: Option<EventId>,
    max: i64,
) -> Result<()> {
    paid_targeted(tx, group, id, confirm, None, None, max)
}

/// Price only the selected saved job. A standalone held job has no frozen
/// contest plan or contest-scoped paid binding, so it cannot borrow another
/// job's quote or consent.
pub fn paid_targeted(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    confirm: Option<EventId>,
    contest_id: Option<ContestId>,
    work_id: Option<WorkId>,
    max: i64,
) -> Result<()> {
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
    if let Some(quote) = &reviewed
        && (contest_id.is_some_and(|selected| selected != quote.contest_id)
            || work_id.is_some_and(|selected| Some(selected) != quote.work_id))
    {
        return Err(stale());
    }
    let targeted = contest_id.is_some()
        || work_id.is_some()
        || reviewed.as_ref().is_some_and(|quote| quote.targeted);
    let selected_work = reviewed
        .as_ref()
        .and_then(|quote| quote.work_id)
        .or(work_id);
    let selected_contest = reviewed
        .as_ref()
        .map(|quote| quote.contest_id)
        .or(contest_id);
    let work_contest = if let Some(work) = selected_work {
        let owner: Option<Option<String>> = tx.query_row(
            "SELECT contest_id FROM work WHERE work_id=? AND epoch=? AND status='queued' AND json_type(scheduling_meta,'$.replacedBy') IS NULL",
            params![work.to_string(), epoch], |row| row.get(0),
        ).optional()?;
        let owner = owner.ok_or_else(stale)?;
        let owner = owner.ok_or(StoreError::Domain(ErrorCode::INVALID_COMMAND,
            "This saved job has no reviewed paid continuation plan. Keep waiting for its free allowance reset, or cancel this selected job; another job's paid quote cannot approve it."))?;
        let owner: ContestId = owner.parse().map_err(|_| stale())?;
        if selected_contest.is_some_and(|selected| selected != owner) {
            return Err(stale());
        }
        if current_held_contest(tx, epoch, Some(owner), Some(work))?.is_none() {
            return Err(stale());
        }
        Some(owner)
    } else {
        None
    };
    // Explicit selection is authoritative. An unselected legacy caller may
    // choose only the newest contest with its own valid current held work.
    let contest = if let Some(selected) = selected_contest.or(work_contest) {
        selected.to_string()
    } else {
        current_held_contest(tx, epoch, None, None)?.ok_or_else(unavailable)?
    };
    if current_held_contest(tx, epoch, Some(contest.parse().map_err(|_| stale())?), None)?.is_none()
    {
        return Err(stale());
    }
    let models = if targeted {
        selected_models(tx, &contest)?
    } else {
        let mut query = tx.prepare("SELECT DISTINCT resolved_slug FROM models UNION SELECT DISTINCT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE contest_id=?")?;
        query
            .query_map([&contest], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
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

    let digest = material_digest(tx, &contest, &mapping, targeted, true)?;
    let quote_id = if let Some(accepted) = reviewed {
        if accepted.amount_micros != quote
            || accepted.unit_micros != unit
            || accepted.mapping != mapping
            || (accepted.material_digest != digest
                && accepted.material_digest
                    != material_digest(tx, &contest, &mapping, targeted, false)?)
        {
            return Err(stale());
        }
        let day = group
            .accepted_at
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        let pool: Option<(String, i64, String, String)> = tx.query_row("SELECT reservation_id,amount_micros,day,plan_id FROM reservations WHERE contest_id=? AND plan_id IS NOT NULL AND work_id IS NULL AND attempt IS NULL", [&contest], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional()?;
        let (pool, remaining, old_day, plan_id) = pool.ok_or_else(unavailable)?;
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
        if base.get("settings").is_none() {
            base["settings"] = serde_json::json!({});
        }
        let settings = base["settings"].as_object_mut().ok_or_else(unavailable)?;
        settings.remove("attemptShares");
        settings.remove("rollingReservation");
        // Consent covers this exact integer ceiling for the whole contest.
        // The existing cap ledger counts prior settled cost and live wire
        // exposure before making any of the remaining pool available.
        settings.insert("remainingBudgetCapMicros".into(), quote.into());
        tx.execute(
            "UPDATE contests SET plan_json=? WHERE contest_id=?",
            params![plan.to_string(), contest],
        )?;
        tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'quota.paid',?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json", params![contest,serde_json::to_string(&mapping)?])?;
        squad_store::accounting::accept_contest_paid_receipt_in(
            tx,
            contest.parse().map_err(|_| stale())?,
            accepted.quote_id,
        )?;
        squad_store::accounting::refresh_capped_plan_pool(
            tx,
            contest.parse().map_err(|_| stale())?,
            plan_id.parse().map_err(|_| stale())?,
            &day,
            max,
        )?;
        tx.execute("UPDATE work SET scheduling_meta=json_remove(json_set(scheduling_meta,'$.attemptReservationMicros',?),'$.fallbackBudgetMicros') WHERE contest_id=? AND status='queued'", params![unit,contest])?;
        // Paid approval is one logical-contest conversion. Retire each current
        // held marker with matching facts before its metadata is removed; all
        // writes remain in this same validated approval transaction.
        let mut held_query=tx.prepare("SELECT work_id,scheduling_meta FROM work WHERE contest_id=? AND epoch=? AND status='queued' AND runnable=0 AND CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.replacedBy') IS NULL AND json_type(scheduling_meta,'$.quotaAutomaticHold')='true' ELSE 0 END ORDER BY rowid")?;
        let held_rows = held_query
            .query_map(params![contest, epoch], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (work_id, raw_meta) in held_rows {
            let work_id = work_id.parse().map_err(|_| stale())?;
            let (work, _) = squad_store::work::template(tx, work_id)?.ok_or_else(stale)?;
            let meta = serde_json::from_str(&raw_meta)?;
            super::quota_limits::publish_release(
                tx,
                group,
                id,
                &work,
                &meta,
                squad_protocol::free_quota::FreeQuotaReleaseReason::PaidApproval,
            )?;
        }
        tx.execute("UPDATE work SET runnable=CASE WHEN json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 THEN 1 ELSE runnable END,scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold','$.quotaAutomaticReplacements','$.quotaFirstPauseMs','$.tournamentDispatchDeadline') WHERE contest_id=? AND status='queued'", [&contest])?;

        accepted.quote_id
    } else {
        let quote_id = EventId::new();
        let record = PaidQuote {
            quote_id,
            contest_id: contest.parse().map_err(|_| stale())?,
            work_id: selected_work,
            targeted,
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
    group.push(
        tx,
        envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::diagnostic(if approved {
                    "FREE_QUOTA_PAID_APPROVED".into()
                } else {
                    format!("FREE_QUOTA_PAID_QUOTE:{quote_id}")
                }),
                text: Text::diagnostic(format!(
                    "{}: up to {} for the whole contest's full call bound, including all held seats. Paid members: {}. {}",
                    if approved {
                        "Paid continuation approved"
                    } else {
                        "Paid continuation quote"
                    },
                    human_money::micros(quote, Rounding::Up),
                    mapping.values().cloned().collect::<Vec<_>>().join(", "),
                    if approved {
                        "Resuming all held seats in this whole contest; the selected work identifies the contest, not a per-seat purchase."
                    } else {
                        "Press c to accept this quote, or Enter to wait for the free reset."
                    }
                )),
                work_id: selected_work,
                debate_id: None,
                case_id: None,
                contest_id: Some(contest.parse().map_err(|_| stale())?),
            }),
        ),
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "free_quota_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "held_quote_tests.rs"]
mod held_quote_tests;

#[cfg(test)]
#[test]
fn paid_quote_digest_uses_semantic_json_without_reordering_prompt_material() {
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    let tx = db.transaction().unwrap();
    let select = "SELECT ? AS pricing_json,'[\"reasoning\",\"response_format\"]' AS supported_params_json, '[\"one\",\"two\"]' AS scheduling_meta";
    let reordered = "SELECT ? AS pricing_json,'[\"response_format\",\"reasoning\"]' AS supported_params_json, '[\"one\",\"two\"]' AS scheduling_meta";
    let reordered_prompt = "SELECT ? AS pricing_json,'[\"response_format\",\"reasoning\"]' AS supported_params_json, '[\"two\",\"one\"]' AS scheduling_meta";
    let original = canonical_rows(&tx, select, r#"{"prompt":"1","completion":"2"}"#, true).unwrap();
    let same_price = r#"{ "completion" : "2", "prompt": "1" }"#;
    assert_eq!(
        original,
        canonical_rows(&tx, reordered, same_price, true).unwrap()
    );
    assert_ne!(
        original,
        canonical_rows(&tx, reordered_prompt, same_price, true).unwrap()
    );
    assert_ne!(
        original,
        canonical_rows(&tx, reordered, r#"{"prompt":"2","completion":"2"}"#, true).unwrap()
    );
}
