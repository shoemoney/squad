//! Transfer admission-owned cash into the standard attempt ledger exactly once.
use super::*;
use sha2::{Digest, Sha256};
type AdoptionRow = (String, String, String, i64, String, Option<String>);
type LinkedSettlementRow = (
    String,
    String,
    i64,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<String>,
);

pub fn admission_receipt_fingerprint(
    id: Option<&str>,
    cost_micros: i64,
    input: Option<u64>,
    output: Option<u64>,
) -> Result<String> {
    Ok(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(id, cost_micros, input, output))?)
    ))
}
/// Caller must own the provider-start transaction. This transfers ownership of
/// an existing hold; daily cash and unknown counts belong to the sending gate.
pub fn adopt_admission_start(
    db: &Connection,
    start_id: &str,
    grant: &ExecutionGrant,
    now: DateTime,
    input_tokens: u64,
    ceiling: &serde_json::Value,
) -> Result<()> {
    native_prepaid::refuse_raw_start(db, grant.work.work_id)?;
    let work = crate::work::check_fence(
        db,
        grant.work.work_id,
        &grant.owner,
        grant.work.attempt,
        grant.fence,
        grant.epoch,
        now,
    )?;
    let (_, binding) = crate::work::template(db, work.work_id)?
        .ok_or_else(|| invalid("Missing admission work"))?;
    if work != grant.work || binding != grant.binding {
        return Err(invalid("Admission work contract changed"));
    }
    let (job,scope,state,amount,day,linked):AdoptionRow=db.query_row("SELECT job_id,scope,state,amount_micros,day,work_id FROM admission_starts WHERE start_id=?",[start_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?;
    if state != "prepared"
        || linked.is_some()
        || (job != work.work_id.to_string() && !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM work w JOIN admission_starts s ON s.start_id=?1 JOIN admission_jobs j ON j.run_id=s.run_id AND j.job_id=s.job_id WHERE w.work_id=?2 AND json_extract(w.scheduling_meta,'$.admissionOrigin.runId')=s.run_id AND json_extract(w.scheduling_meta,'$.admissionOrigin.jobId')=s.job_id AND json_extract(w.scheduling_meta,'$.admissionOrigin.fingerprint')=j.original_fingerprint AND json_extract(w.scheduling_meta,'$.admissionOrigin.amountMicros')=j.original_amount_micros AND lower(json_extract(w.scheduling_meta,'$.admissionOrigin.priceClass'))=j.original_choice)",
            params![start_id,work.work_id.to_string()], |r|r.get::<_,bool>(0))?)
        || scope != format!("work:{}:attempt:{}", work.work_id, work.attempt)
    {
        return Err(invalid("Admission start does not own this attempt"));
    }
    if db.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=?1 AND attempt=?2) OR EXISTS(SELECT 1 FROM reservations WHERE work_id=?1)",params![work.work_id.to_string(),work.attempt],|r|r.get::<_,bool>(0))? {return Err(invalid("Attempt already owns another hold"))}
    if !["prompt", "completion"].iter().all(|key| {
        ceiling[*key]
            .as_f64()
            .is_some_and(|n| n.is_finite() && n >= 0.0)
    }) || ceiling["request"].as_f64() != Some(0.0)
    {
        return Err(invalid("Invalid admission price ceiling"));
    }
    let epoch = i64::try_from(grant.epoch).map_err(|_| invalid("Execution epoch overflow"))?;
    db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved,debate_id,case_id,contest_id) VALUES(?,?,?,?,?,?,?,?,'unknown',1,?,?,?)",params![work.work_id.to_string(),work.attempt,epoch,work.target.to_string(),work.context_id.0,binding.model.as_str(),day,now.to_rfc3339(),work.debate_id.map(|id|id.to_string()),work.case_id.map(|id|id.to_string()),work.contest_id.map(|id|id.to_string())])?;
    db.execute("INSERT INTO reservations(reservation_id,epoch,work_id,attempt,unresolved,amount_usd,day,amount_micros) VALUES(?,?,?,?,1,?,?,?)",params![format!("attempt:{}:{}",work.work_id,work.attempt),epoch,work.work_id.to_string(),work.attempt,amount as f64/1e6,day,amount])?;
    let path = format!("$.attemptPriceCeilings.\"{}\"", work.attempt);
    let frozen = serde_json::json!({"model":binding.model.as_str(),"input":Some(input_tokens),"output":work.max_output_tokens,"ceiling":ceiling});
    db.execute("UPDATE work SET provider_may_have_started=1,scheduling_meta=json_set(scheduling_meta,?,json(?)) WHERE work_id=?",params![path,serde_json::to_string(&frozen)?,work.work_id.to_string()])?;
    db.execute(
        "UPDATE admission_starts SET work_id=?,attempt=? WHERE start_id=?",
        params![work.work_id.to_string(), work.attempt, start_id],
    )?;
    Ok(())
}
/// Only admission-backed actual receipts use the conservative unordered rule.
pub(super) fn conservative_record(db: &Connection, record: &UsageRecord) -> Result<UsageRecord> {
    let mut result = record.clone();
    let previous:Option<i64>=db.query_row("SELECT a.reported_cost_micros FROM attempts a JOIN admission_starts s ON s.work_id=a.work_id AND s.attempt=a.attempt WHERE a.work_id=? AND a.attempt=?",params![record.work_id.to_string(),record.attempt],|r|r.get(0)).optional()?.flatten();
    if let (Some(old), Some(new)) = (previous, billing::reported_cost_usd(record))
        && reported_micros(new).map_err(|_| invalid("Invalid admission receipt"))? < old
    {
        // Keep the prior original provider float rather than reconstructing
        // it from a potentially non-round-tripping large integer amount.
        let saved: Option<String> = db.query_row(
            "SELECT usage_json FROM attempts WHERE work_id=? AND attempt=?",
            params![record.work_id.to_string(), record.attempt],
            |r| r.get(0),
        )?;
        let prior: Option<Usage> = saved.as_deref().map(serde_json::from_str).transpose()?;
        let retained = prior
            .and_then(|u| u.cost_usd)
            .filter(|value| reported_micros(*value).ok() == Some(old))
            .or_else(|| {
                let value = old as f64 / 1e6;
                (reported_micros(value).ok() == Some(old)).then_some(value)
            })
            .ok_or_else(|| {
                invalid("No exact provider cost representation for retained admission receipt")
            })?;
        if let Some(usage) = &mut result.usage {
            usage.cost_usd = Some(retained)
        }
        result.provider_metadata.insert(
            billing::AUTHORITATIVE_COST_KEY.into(),
            serde_json::json!(retained),
        );
    }
    Ok(result)
}
/// Mirror standard settled integer authority; never mutate daily cash twice.
pub(super) fn sync_attempt(db: &Connection, work: WorkId, attempt: u32) -> Result<()> {
    let row:Option<LinkedSettlementRow>=db.query_row("SELECT s.start_id,s.run_id,s.amount_micros,s.settled_cost_micros,a.settled_cost_micros,a.reported_cost_micros,a.provider_request_id FROM admission_starts s JOIN attempts a ON a.work_id=s.work_id AND a.attempt=s.attempt WHERE s.work_id=? AND s.attempt=?",params![work.to_string(),attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).optional()?;
    let Some((id, run, reserved, old, Some(actual), reported, provider_id)) = row else {
        return Ok(());
    };
    let delta = actual
        .checked_sub(old.unwrap_or(reserved))
        .ok_or_else(|| invalid("Admission receipt overflow"))?;
    let debit: i64 = db.query_row(
        "SELECT debited_micros FROM admission_runs WHERE run_id=?",
        [&run],
        |r| r.get(0),
    )?;
    let next = debit
        .checked_add(delta)
        .filter(|v| *v >= 0)
        .ok_or_else(|| invalid("Admission debit overflow"))?;
    db.execute(
        "UPDATE admission_runs SET debited_micros=? WHERE run_id=?",
        params![next, run],
    )?;
    db.execute("UPDATE admission_starts SET state='settled',settled_cost_micros=?,estimated=?,provider_request_id=COALESCE(?,provider_request_id) WHERE start_id=?",params![actual,reported.is_none(),provider_id,id])?;
    Ok(())
}
/// Retained attempt facts support billing even after work/session deletion.
pub fn settle_admission_receipt(
    db: &Connection,
    start_id: &str,
    cost_usd: f64,
    provider_id: Option<&str>,
    input: Option<u64>,
    output: Option<u64>,
) -> Result<()> {
    let raw:String=db.query_row("SELECT json_object('workId',a.work_id,'attempt',a.attempt,'target',a.target,'contextId',a.context_id,'providerRequestId',a.provider_request_id,'model',a.model,'responseModel',a.response_model,'day',a.day,'startedAt',a.started_at,'endedAt',a.ended_at,'outcome',a.outcome,'usage',json(a.usage_json),'estimatedCostUsd',a.estimated_cost_usd,'debateId',a.debate_id,'caseId',a.case_id,'contestId',a.contest_id) FROM attempts a JOIN admission_starts s ON s.work_id=a.work_id AND s.attempt=a.attempt WHERE s.start_id=?",[start_id],|r|r.get(0))?;
    let (state, known_id): (String, Option<String>) = db.query_row(
        "SELECT state,provider_request_id FROM admission_starts WHERE start_id=?",
        [start_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if !matches!(state.as_str(), "sending" | "unknown" | "settled")
        || known_id
            .as_deref()
            .zip(provider_id)
            .is_some_and(|(a, b)| a != b)
    {
        return Err(invalid("Admission receipt identity mismatch"));
    }
    let mut record: UsageRecord = serde_json::from_str(&raw)?;
    record.provider_request_id = provider_id
        .map(str::to_owned)
        .or(record.provider_request_id);
    record.provider_metadata.insert(
        billing::AUTHORITATIVE_COST_KEY.into(),
        serde_json::json!(cost_usd),
    );
    // Counter-less receipts must remain counter-less; old observed counters are
    // merged by reconcile, while authoritative metadata supplies the new cost.
    record.usage = match (input, output) {
        (Some(input_tokens), Some(output_tokens)) => Some(Usage {
            input_tokens,
            output_tokens,
            cost_usd: Some(cost_usd),
        }),
        _ => None,
    };
    record.ended_at = Some(chrono::Utc::now());
    record.outcome = UsageOutcome::Completed;
    reconcile(db, &record)
}
pub fn finalize_admission_estimate(db: &Connection, start_id: &str) -> Result<()> {
    let (work,attempt,day,unknown,settled):(String,u32,String,bool,Option<i64>)=db.query_row("SELECT a.work_id,a.attempt,a.day,a.unresolved,a.settled_cost_micros FROM attempts a JOIN admission_starts s ON s.work_id=a.work_id AND s.attempt=a.attempt WHERE s.start_id=?",[start_id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    if settled.is_some() {
        return Ok(());
    }
    let amount: i64 = db.query_row(
        "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND attempt=?",
        params![work, attempt],
        |r| r.get(0),
    )?;
    update_daily(db, &day, amount, 0, -i64::from(unknown))?;
    release_daily(db, &day, amount)?;
    db.execute(
        "DELETE FROM reservations WHERE work_id=? AND attempt=?",
        params![work, attempt],
    )?;
    db.execute("UPDATE attempts SET unresolved=0,estimated_cost_usd=?,settled_cost_micros=? WHERE work_id=? AND attempt=?",params![amount as f64/1e6,amount,work,attempt])?;
    sync_attempt(
        db,
        work.parse()
            .map_err(|_| invalid("Invalid admission work"))?,
        attempt,
    )
}

pub(super) fn sync_record(db: &Connection, record: &UsageRecord) -> Result<()> {
    sync_attempt(db, record.work_id, record.attempt)?;
    if let Some(cost) = billing::reported_cost_usd(record) {
        let cost = reported_micros(cost).map_err(|_| invalid("Invalid admission receipt cost"))?;
        let fingerprint = admission_receipt_fingerprint(
            record.provider_request_id.as_deref(),
            cost,
            record.usage.as_ref().map(|u| u.input_tokens),
            record.usage.as_ref().map(|u| u.output_tokens),
        )?;
        db.execute(
            "UPDATE admission_starts SET receipt_fingerprint=? WHERE work_id=? AND attempt=?",
            params![fingerprint, record.work_id.to_string(), record.attempt],
        )?;
    }
    Ok(())
}
