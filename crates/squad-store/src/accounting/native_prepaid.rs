//! Scoped transfers from a complete job's prepaid account to native work.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePrepaidScope {
    run_id: String,
    job_id: String,
    #[serde(flatten)]
    quote: ScopeQuote,
}
impl NativePrepaidScope {
    pub fn run_id(&self) -> &str {
        &self.run_id
    }
    pub fn job_id(&self) -> &str {
        &self.job_id
    }
    pub fn scope(&self) -> &str {
        &self.quote.scope
    }
    pub fn fingerprint(&self) -> &str {
        &self.quote.fingerprint
    }
    pub fn amount_micros(&self) -> i64 {
        self.quote.amount_micros
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScopeQuote {
    scope: String,
    fingerprint: String,
    amount_micros: i64,
    #[serde(default)]
    consumed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NativeJob {
    run_id: String,
    job_id: String,
    scopes: BTreeMap<u32, ScopeQuote>,
}
impl NativeJob {
    fn scope(&self, quote: &ScopeQuote) -> NativePrepaidScope {
        NativePrepaidScope {
            run_id: self.run_id.clone(),
            job_id: self.job_id.clone(),
            quote: quote.clone(),
        }
    }
}

fn load_job(db: &Connection, work: WorkId) -> Result<Option<NativeJob>> {
    let raw: Option<String> = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [work.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    let Some(raw) = raw else {
        return Ok(None);
    };
    let meta: serde_json::Value = serde_json::from_str(&raw)?;
    meta.get("nativeJob")
        .map(|value| serde_json::from_value(value.clone()).map_err(Into::into))
        .transpose()
}

pub(super) fn refuse_raw_start(db: &Connection, work: WorkId) -> Result<()> {
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM work WHERE work_id=? AND json_type(scheduling_meta,'$.nativeJob') IS NOT NULL)",
        [work.to_string()],
        |row| row.get::<_,bool>(0),
    )? {
        return Err(invalid("Prepaid native work requires a scoped generation start"));
    }
    Ok(())
}

fn mark_consumed(db: &Connection, work: WorkId, attempt: u32) -> Result<()> {
    let changed = db.execute(
        "UPDATE work SET scheduling_meta=json_set(scheduling_meta,?1,json('true'))
         WHERE work_id=?2 AND COALESCE(json_extract(scheduling_meta,?1),0)=0",
        params![
            format!("$.nativeJob.scopes.\"{attempt}\".consumed"),
            work.to_string()
        ],
    )?;
    if changed != 1 {
        return Err(invalid("Prepaid native scope was already consumed"));
    }
    Ok(())
}

fn take_parent_cash(db: &Connection, work: WorkId, scope: &NativePrepaidScope) -> Result<String> {
    let amount = scope.amount_micros();
    let (day, contracts): (String, String) = db.query_row(
        "SELECT j.day,j.contracts_json FROM admission_jobs j JOIN admission_runs r USING(run_id)
         WHERE j.run_id=? AND j.job_id=? AND j.held_micros>=? AND j.remaining_micros>=?3
           AND r.debited_micros>=j.held_micros",
        params![scope.run_id(),scope.job_id(),amount],
        |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional()?.ok_or_else(|| invalid("Prepaid native scope has no funded job"))?;
    let members: BTreeMap<String, String> = serde_json::from_str(&contracts)?;
    if amount < 0
        || scope.quote.consumed
        || members.get(scope.scope()).map(String::as_str) != Some(scope.fingerprint())
    {
        return Err(invalid(
            "Prepaid native scope differs from its funded quote",
        ));
    }
    let duplicated: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM work w, json_each(w.scheduling_meta,'$.nativeJob.scopes') s
         WHERE w.work_id<>? AND json_extract(w.scheduling_meta,'$.nativeJob.runId')=?
           AND json_extract(w.scheduling_meta,'$.nativeJob.jobId')=?
           AND json_extract(s.value,'$.scope')=?)",
        params![
            work.to_string(),
            scope.run_id(),
            scope.job_id(),
            scope.scope()
        ],
        |row| row.get(0),
    )?;
    if duplicated {
        return Err(invalid("Prepaid native scope has multiple work owners"));
    }
    let used = db.execute(
        "UPDATE admission_jobs SET held_micros=held_micros-?1,remaining_micros=remaining_micros-?1
         WHERE run_id=?2 AND job_id=?3 AND held_micros>=?1 AND remaining_micros>=?1",
        params![amount, scope.run_id(), scope.job_id()],
    )?;
    if used != 1 {
        return Err(invalid("Prepaid native scope no longer has funded cash"));
    }
    Ok(day)
}

pub(super) fn reserve_generation(
    db: &Connection,
    grant: &ExecutionGrant,
    now: DateTime,
    day: &str,
    max: i64,
) -> Result<Option<NativePrepaidScope>> {
    let work = &grant.work;
    let Some(job) = load_job(db, work.work_id)? else {
        return Ok(None);
    };
    if work.kind != WorkKind::Reply || work.contest_id.is_some() {
        return Err(invalid(
            "Prepaid ordinary scope requires ordinary reply work",
        ));
    }
    let quote = job
        .scopes
        .get(&work.attempt)
        .ok_or_else(|| invalid("Prepaid job does not cover this generation"))?;
    let scope = job.scope(quote);
    let old_day = take_parent_cash(db, work.work_id, &scope)?;
    let amount = scope.amount_micros();
    if day != old_day {
        if amount > 0 {
            admit(db, day, amount, max)?;
        }
        release_daily(db, &old_day, amount)?;
        ensure_day(db, day)?;
        update_daily(db, day, 0, amount, 0)?;
    } else if amount > 0 {
        admit(db, day, 0, max)?;
    }
    let epoch = crate::error::sqlite_integer(grant.epoch)?;
    db.execute(
        "INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved)
         VALUES (?,?,?,?,?,?,?,?,'unknown',0)",
        params![work.work_id.to_string(),work.attempt,epoch,work.target.to_string(),work.context_id.0,grant.binding.model.as_str(),day,now.to_rfc3339()],
    )?;
    db.execute(
        "INSERT INTO reservations(reservation_id,epoch,work_id,attempt,unresolved,amount_usd,day,amount_micros)
         VALUES (?,?,?,?,0,?,?,?)",
        params![format!("attempt:{}:{}",work.work_id,work.attempt),epoch,work.work_id.to_string(),work.attempt,amount as f64/1e6,day,amount],
    )?;
    mark_consumed(db, work.work_id, work.attempt)?;
    Ok(Some(scope))
}

pub(super) fn run_delta(db: &Connection, run: &str, delta: i64) -> Result<()> {
    if delta == 0 {
        return Ok(());
    }
    let current: i64 = db.query_row(
        "SELECT debited_micros FROM admission_runs WHERE run_id=?",
        [run],
        |row| row.get(0),
    )?;
    let next = current
        .checked_add(delta)
        .filter(|n| *n >= 0)
        .ok_or_else(|| invalid("Invalid prepaid run debit"))?;
    db.execute(
        "UPDATE admission_runs SET debited_micros=? WHERE run_id=?",
        params![next, run],
    )?;
    Ok(())
}

pub(super) fn release_before_delete(tx: &rusqlite::Transaction<'_>, work: WorkId) -> Result<()> {
    if load_job(tx, work)?.is_none() {
        return Ok(());
    }
    let mut query = tx.prepare(
        "SELECT start_id,run_id,job_id,amount_micros,day FROM admission_starts
         WHERE generation_work_id=? AND state='prepared'
           AND sent_at IS NULL AND provider_request_id IS NULL",
    )?;
    let starts = query
        .query_map([work.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (start, run, job, amount, day) in starts {
        release_daily(tx, &day, amount)?;
        run_delta(tx, &run, -amount)?;
        let restored = tx.execute(
            "UPDATE admission_jobs SET remaining_micros=remaining_micros+?
             WHERE run_id=? AND job_id=? AND remaining_micros<=amount_micros-?",
            params![amount, run, job, amount],
        )?;
        if restored != 1 {
            return Err(invalid("Missing prepared native quote for deletion"));
        }
        tx.execute(
            "UPDATE admission_starts SET state='abandoned' WHERE start_id=?",
            [&start],
        )?;
        native_sends::abandon_generation_send(tx, &start)?;
    }
    native_sends::release_known_generation(tx, work)?;
    native_sends::release_terminal_generation_remainders(tx, work)?;
    release_work(tx, work)
}

pub(super) fn release_work(db: &Connection, work: WorkId) -> Result<()> {
    let Some(job) = load_job(db, work)? else {
        return Ok(());
    };
    for (attempt, quote) in &job.scopes {
        if quote.consumed {
            continue;
        }
        let scope = job.scope(quote);
        let day = take_parent_cash(db, work, &scope)?;
        let amount = scope.amount_micros();
        run_delta(db, scope.run_id(), -amount)?;
        release_daily(db, &day, amount)?;
        mark_consumed(db, work, *attempt)?;
    }
    Ok(())
}

pub(super) fn validate_scope(
    db: &Connection,
    work: WorkId,
    attempt: u32,
    scope: &NativePrepaidScope,
) -> Result<()> {
    let owned = load_job(db, work)?
        .and_then(|job| job.scopes.get(&attempt).map(|quote| job.scope(quote)))
        .ok_or_else(|| invalid("Missing native prepaid scope ownership"))?;
    if owned.run_id() != scope.run_id()
        || owned.job_id() != scope.job_id()
        || owned.scope() != scope.scope()
        || owned.fingerprint() != scope.fingerprint()
        || owned.amount_micros() != scope.amount_micros()
        || !owned.quote.consumed
    {
        return Err(invalid("Native prepaid scope ownership changed"));
    }
    let raw: String = db.query_row(
        "SELECT contracts_json FROM admission_jobs WHERE run_id=? AND job_id=?",
        params![scope.run_id(), scope.job_id()],
        |row| row.get(0),
    )?;
    let contracts: BTreeMap<String, String> = serde_json::from_str(&raw)?;
    if contracts.get(scope.scope()).map(String::as_str) != Some(scope.fingerprint()) {
        return Err(invalid("Native prepaid quote is no longer funded"));
    }
    Ok(())
}
