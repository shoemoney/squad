//! Durable pacing for a native logical generation.
use super::*;

fn retry_path(attempt: u32) -> String {
    format!("$.nativeRetryNotBeforeMs.\"{attempt}\"")
}

#[derive(Debug)]
pub struct NativePacingState {
    pub deadline: Option<DateTime>,
    pub credited_ms: u64,
    pub retry_not_before_ms: Option<i64>,
}

/// Read only the pacing facts of the current logical generation.
pub fn native_pacing_state(db: &Connection, grant: &ExecutionGrant) -> Result<NativePacingState> {
    let (deadline, credited_ms, retry_not_before_ms): (Option<String>, i64, Option<i64>) = db
        .query_row(
            "SELECT execution_deadline,
                    CASE WHEN json_extract(scheduling_meta,'$.tournamentWaitAttempt')=?1
                         THEN COALESCE(json_extract(scheduling_meta,'$.tournamentWaitMs'),0)
                         ELSE 0 END,
                    (SELECT MAX(pacing.value)
                     FROM json_each(work.scheduling_meta,'$.nativeRetryNotBeforeMs') AS pacing
                     WHERE CAST(pacing.key AS INTEGER)<=?1)
             FROM work WHERE work_id=?2 AND attempt=?1",
            params![grant.work.attempt, grant.work.work_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
    if !(0..=constants::TOURNAMENT_WAIT_CREDIT_MS as i64).contains(&credited_ms)
        || retry_not_before_ms.is_some_and(|until| until < 0)
    {
        return Err(invalid("Invalid saved generation pacing"));
    }
    Ok(NativePacingState {
        deadline: deadline
            .map(|value| {
                value
                    .parse()
                    .map_err(|_| invalid("Invalid native execution deadline"))
            })
            .transpose()?,
        credited_ms: credited_ms as u64,
        retry_not_before_ms,
    })
}

/// Store the selected cooldown in the terminal transaction for a sealed zero
/// or a definite HTTP rejection. A later logical attempt inherits the wait.
pub fn save_native_retry_not_before(
    tx: &rusqlite::Transaction<'_>,
    start_id: &str,
    not_before_ms: i64,
) -> Result<()> {
    if not_before_ms < 0 {
        return Err(invalid("Invalid native cooldown timestamp"));
    }
    let (work, attempt): (String, u32) = tx.query_row(
        "SELECT generation_work_id,generation_attempt FROM admission_starts
         WHERE start_id=? AND generation_work_id IS NOT NULL
           AND state IN ('settled','unknown') AND outcome_status BETWEEN 400 AND 599",
        [start_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    // Deleted generations retain their billing rows but cannot be resumed.
    tx.execute(
        "UPDATE work SET scheduling_meta=json_set(
             scheduling_meta,?1,MAX(COALESCE(json_extract(scheduling_meta,?1),0),?2))
         WHERE work_id=?3 AND attempt=?4",
        params![retry_path(attempt), not_before_ms, work, attempt],
    )?;
    Ok(())
}

/// Commit a cumulative wait observation before an owned stream can progress to
/// the next POST. The legacy executor report uses the same per-attempt fields
/// and is consequently idempotent when it sees the same observation.
pub fn save_native_wait_credit(
    tx: &rusqlite::Transaction<'_>,
    grant: &ExecutionGrant,
    start_id: &str,
    elapsed_ms: u64,
    now: DateTime,
) -> Result<()> {
    validate_generation_send(tx, start_id, now)?;
    let owns: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM admission_starts WHERE start_id=?
                        AND generation_work_id=? AND generation_attempt=?)",
        params![start_id, grant.work.work_id.to_string(), grant.work.attempt],
        |row| row.get(0),
    )?;
    if !owns {
        return Err(invalid("Wait credit does not own this generation"));
    }
    let saved = native_pacing_state(tx, grant)?;
    let credited = elapsed_ms
        .min(constants::TOURNAMENT_WAIT_CREDIT_MS)
        .max(saved.credited_ms);
    let deadline = saved
        .deadline
        .ok_or_else(|| invalid("Missing native execution deadline"))?
        .checked_add_signed(chrono::Duration::milliseconds(
            (credited - saved.credited_ms) as i64,
        ))
        .ok_or_else(|| invalid("Native execution deadline overflow"))?;
    if credited > saved.credited_ms {
        tx.execute(
            "UPDATE work SET execution_deadline=?,
             scheduling_meta=json_set(scheduling_meta,'$.tournamentWaitAttempt',?,'$.tournamentWaitMs',?)
             WHERE work_id=?",
            params![deadline.to_rfc3339(), grant.work.attempt, credited as i64, grant.work.work_id.to_string()],
        )?;
    }
    Ok(())
}
