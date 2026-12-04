//! Every runnable assignment must have a live lease or an admitted next attempt.
use crate::router::{Router, error};
use rusqlite::params;
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitOutcome};

/// Allow result validation/reconciliation after the provider finishes, but never
/// leave a settled call holding a stage barrier indefinitely.
pub const SETTLEMENT_GRACE_SECONDS: i64 = 30;

fn quota_deadline_ids(db: &rusqlite::Connection, now: DateTime) -> Result<Vec<WorkId>> {
    if squad_store::free_quota::active(db, now)?.is_none() {
        return Ok(vec![]);
    }
    let mut q = db.prepare("SELECT work_id FROM work WHERE status='queued' AND runnable=1 AND (execution_deadline IS NOT NULL OR json_type(scheduling_meta,'$.tournamentDispatchDeadline') IS NOT NULL) AND epoch=(SELECT epoch FROM room_meta)")?;
    let rows = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut paused = vec![];
    for raw in rows {
        let id = raw.parse().map_err(|_| StoreError::Unavailable)?;
        let (work, binding) =
            squad_store::work::template(db, id)?.ok_or(StoreError::Unavailable)?;
        let model =
            squad_store::free_quota::paid_binding(db, work.contest_id, binding.model.as_str())?
                .unwrap_or_else(|| binding.model.to_string());
        if squad_store::free_quota::blocked(db, &model, now)? {
            paused.push(id);
        }
    }
    Ok(paused)
}

/// Called inside the quota failure transaction: closing immediately after the
/// pause must not leave queued siblings with expired allocation-time clocks.
pub(crate) fn suspend_quota_deadlines_in(db: &rusqlite::Connection, now: DateTime) -> Result<()> {
    for id in quota_deadline_ids(db, now)? {
        db.execute(
            "UPDATE work SET execution_deadline=NULL,scheduling_meta=json_remove(scheduling_meta,'$.tournamentDispatchDeadline') WHERE work_id=? AND status='queued'",
            [id.to_string()],
        )?;
    }
    Ok(())
}

/// Cover saved work from older sessions before any mode can settle its barrier.
pub(crate) fn suspend_quota_deadlines(
    router: &mut Router,
    now: DateTime,
) -> Result<Vec<CommitOutcome>> {
    let scope = router.engine_scope.clone();
    let ids = router.store.call(move |db| {
        let mut ids = quota_deadline_ids(db, now)?;
        if let Some(scope) = &scope {
            let mut scoped = vec![];
            for id in ids {
                let (work, _) =
                    squad_store::work::template(db, id)?.ok_or(StoreError::Unavailable)?;
                if work.contest_id.is_some_and(|id| scope.contains(&id)) {
                    scoped.push(id);
                }
            }
            ids = scoped;
        }
        Ok(ids)
    })?;
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let id = EventId::new();
    Ok(vec![router.store.commit(
        id,
        "quota-deadlines".into(),
        squad_store::commit::digest(&(id, &ids))?,
        move |tx, group| {
            for work_id in ids {
                tx.execute(
                    "UPDATE work SET execution_deadline=NULL,scheduling_meta=json_remove(scheduling_meta,'$.tournamentDispatchDeadline') WHERE work_id=? AND status='queued'",
                    [work_id.to_string()],
                )?;
            }
            Ok(group.accepted(id))
        },
    )?])
}

pub fn sweep(router: &mut Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    let mut outcomes = crate::router::quota_limits::maintain(router, now)?;
    outcomes.extend(suspend_quota_deadlines(router, now)?);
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
        return Ok(outcomes);
    }
    let id = EventId::new();
    outcomes.push(router.store.commit(id, "contest-watchdog".into(), squad_store::commit::digest(&(id, &ids))?, move |tx, group| {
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
    })?);
    Ok(outcomes)
}

#[cfg(test)]
mod quota_tests {
    use super::*;

    #[test]
    fn quota_transaction_suspends_deadline_before_reopen_after_reset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("room.db");
        let store = squad_store::Store::open(&path).unwrap();
        let id = EventId::new();
        let work_id = WorkId::new();
        let now = chrono::Utc::now();
        let reset = now + chrono::Duration::hours(12);
        let grant = store.call(move |db| {
            let mut claimed = None;
            squad_store::commit::commit(db,id,"fixture","quota-reopen",|tx,group| {
                let event = crate::router::envelope(id,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FIXTURE").unwrap(),text:Text::new("Committed input").unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:None}));
                let trigger = event.base.id;
                let seq = group.push(tx,event)?;
                let source = squad_store::events::at(tx,seq.get())?;
                let mut work = Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:Some(MessageId::new()),kind:WorkKind::Reply,target:Target::Member("alice".parse().unwrap()),context_id:ContextId("alice".into()),trigger_event_id:trigger,history_through:HistoryPosition::new(1).unwrap(),attempt:1,debate_id:None,round:None,replay:None,case_id:None,prompt_ref:None,max_output_tokens:None,contest_id:None,step_id:None};
                let binding = ExecutorBinding {model:Text::new("fixture/free").unwrap(),effort:ReasoningEffort::Low};
                for nick in ["alice","bob"] {
                    squad_store::history::project(tx,&squad_store::history::attributed(&source,ContextId(nick.into()),"fixture",HistoryRole::User,None,"retained question".into())?)?;
                }
                tx.execute("INSERT INTO catalog VALUES ('fixture/free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[now.to_rfc3339()])?;
                squad_store::work::insert(tx,&work,&binding,None)?;
                claimed = Some(squad_store::leases::claim(tx,work.work_id,&ExecutorKey::Member("alice".parse().unwrap()),now,None)?.unwrap());
                work.work_id = work_id;
                work.message_id = MessageId::new();
                work.target = Target::Member("bob".parse().unwrap());
                work.context_id = ContextId("bob".into());
                squad_store::work::insert(tx,&work,&binding,None)?;
                tx.execute("UPDATE work SET execution_deadline=? WHERE work_id=?",params![(now+chrono::Duration::seconds(180)).to_rfc3339(),work_id.to_string()])?;
                Ok(group.accepted(id))
            })?;
            Ok(claimed.unwrap())
        }).unwrap();
        let mut failure = crate::router::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.work_id = Some(grant.work.work_id);
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        crate::router::executor::failed(
            &store,
            grant.owner,
            grant.work.work_id,
            grant.work.attempt,
            grant.fence,
            grant.epoch,
            failure,
            None,
        )
        .unwrap();
        drop(store);
        let reopened = squad_store::Store::open(&path).unwrap();
        reopened
            .call(move |db| {
                let now = reset + chrono::Duration::seconds(1);
                assert!(squad_store::free_quota::active(db, now)?.is_none());
                let record = squad_store::work::record(db, work_id)?.unwrap();
                assert_eq!(record.status, WorkStatus::Queued);
                assert!(record.deadline.is_none());
                assert!(
                    squad_store::leases::eligible_at(db, now)?
                        .iter()
                        .any(|w| w.work_id == work_id)
                );
                assert!(
                    squad_store::leases::claim(
                        db,
                        work_id,
                        &ExecutorKey::Member("bob".parse().unwrap()),
                        now,
                        None
                    )?
                    .is_some()
                );
                Ok(())
            })
            .unwrap();
    }
}
