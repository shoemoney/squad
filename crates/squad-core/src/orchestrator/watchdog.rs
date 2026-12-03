//! Every runnable assignment must have a live lease or an admitted next attempt.
use crate::router::{Router, error};
use rusqlite::params;
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitOutcome};

/// Allow result validation/reconciliation after the provider finishes, but never
/// leave a settled call holding a stage barrier indefinitely.
pub const SETTLEMENT_GRACE_SECONDS: i64 = 30;

pub fn sweep(router: &mut Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    let cutoff = now
        .checked_sub_signed(chrono::Duration::seconds(SETTLEMENT_GRACE_SECONDS))
        .ok_or(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Watchdog timestamp is outside the supported time range",
        ))?
        .to_rfc3339();
    let scope = router.engine_scope.clone();
    let ids = router.store.call(move |db| {
        let mut q = db.prepare("SELECT work_id FROM work WHERE status IN ('queued','running') AND runnable=1 AND held_by_contest_id IS NULL AND epoch=(SELECT epoch FROM room_meta) AND json_type(scheduling_meta,'$.openModeDormant') IS NULL")?;
        let ids = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut stale = vec![];
        for raw in ids {
            let id = raw.parse().map_err(|_| StoreError::Unavailable)?;
            let record = squad_store::work::record(db, id)?.ok_or(StoreError::Unavailable)?;
            let work = squad_store::work::template(db, id)?.ok_or(StoreError::Unavailable)?.0;
            if scope.as_ref().is_some_and(|scope| !work.contest_id.is_some_and(|id| scope.contains(&id))) {
                continue;
            }
            let expired = record.deadline.is_some_and(|d| now >= d);
            let abandoned = record.status == WorkStatus::Running && (
                record.lease_until.is_none_or(|d| now >= d)
                || db.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND ended_at IS NOT NULL AND julianday(ended_at)<=julianday(?))", params![raw, record.attempt, cutoff], |r| r.get::<_, bool>(0))?
            );
            let exhausted = record.status == WorkStatus::Queued && record.attempt >= u32::from(super::rounds::attempt_limit(&work.kind));
            if expired || abandoned || exhausted { stale.push(id); }
        }
        Ok(stale)
    })?;
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let id = EventId::new();
    Ok(vec![router.store.commit(id, "contest-watchdog".into(), squad_store::commit::digest(&(id, &ids))?, move |tx, group| {
        for work_id in ids {
            let record = squad_store::work::record(tx, work_id)?.ok_or(StoreError::Unavailable)?;
            if !matches!(record.status, WorkStatus::Queued | WorkStatus::Running) { continue; }
            let mut work = squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?.0;
            work.attempt = record.attempt;
            // An expired, durably started call can use an admitted retry. A
            // missing call or exhausted budget must settle instead of waiting.
            let budget = if work.kind == WorkKind::BlowItUpRule {
                let ordinal: u32 = tx.query_row("SELECT ordinal FROM contest_steps WHERE step_id=?",[work.step_id.ok_or(StoreError::Unavailable)?.to_string()],|r|r.get(0))?;
                if ordinal == 4 {1}else{2}
            } else if matches!(work.kind, WorkKind::Judge | WorkKind::JudgeRound | WorkKind::SurveyExtract | WorkKind::SurveyReport) {
                work.attempt
            } else {u32::from(super::rounds::attempt_limit(&work.kind))};
            let started:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",params![work_id.to_string(),work.attempt],|r|r.get(0))?;
            if started && record.status == WorkStatus::Running && work.attempt < budget {
                tx.execute("UPDATE work SET status='queued',lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL,execution_deadline=NULL WHERE work_id=?",[work_id.to_string()])?;
                crate::router::contests::queued(tx,group,&work)?;
                continue;
            }
            // terminal() also fences old owners and releases only unstarted holds.
            let mut failure = error(ErrorCode::PROVIDER_TIMEOUT, "This work stopped without a usable result or a scheduled retry; its slot was forfeited. Review the partial result, rerun with different models, or leave.");
            failure.work_id = Some(work_id);
            failure.contest_id = work.contest_id;
            failure.debate_id = work.debate_id;
            failure.case_id = work.case_id;
            if crate::router::failover::try_next(tx, group, id, &work, &failure)? { continue; }
            crate::router::executor::terminal(tx, group, id, &work, failure)?;
            crate::router::tournaments::publish_forfeit(tx, group, id, &work)?;
        }
        crate::router::picks::refresh(tx, group, id)?;
        Ok(group.accepted(id))
    })?])
}
