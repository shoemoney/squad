//! Every runnable assignment must have a live lease or an admitted next attempt.
use crate::router::{Router, error};
use rusqlite::{OptionalExtension, params};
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

/// Maximum wait for an executor to claim runnable tournament or ordinary reply work.
pub const TOURNAMENT_DISPATCH_SECONDS: i64 = 120;

fn is_tournament_work(db: &rusqlite::Connection, work: &Work) -> Result<bool> {
    let Some(contest) = work.contest_id else {
        return Ok(false);
    };
    if !(work.kind == WorkKind::JudgeTournament
        || (work.kind == WorkKind::Reply && work.round.is_some()))
    {
        return Ok(false);
    }
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM contests WHERE contest_id=? AND kind='tournament')",
        [contest.to_string()],
        |r| r.get(0),
    )?)
}

fn ordinary_reply(work: &Work) -> bool {
    work.kind == WorkKind::Reply && work.contest_id.is_none() && work.debate_id.is_none()
}

fn scoped_ordinary_wait(
    db: &rusqlite::Connection,
    work: &Work,
    scope: &std::collections::BTreeSet<ContestId>,
) -> Result<bool> {
    if !ordinary_reply(work) {
        return Ok(false);
    }
    let Target::Member(nick) = &work.target else {
        return Ok(false);
    };
    for contest in scope {
        let kind: Option<String> = db
            .query_row(
                "SELECT kind FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        if kind.as_deref() != Some("tournament") {
            continue;
        }
        let state = squad_store::tournaments::state(db, *contest)?;
        if state.state == TournamentStatus::WaitingForEntrants && state.survivors.contains(nick) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn quota_blocks_work(
    db: &rusqlite::Connection,
    work: &Work,
    binding: &ExecutorBinding,
    now: DateTime,
) -> Result<bool> {
    let paid = squad_store::free_quota::paid_binding(db, work.contest_id, binding.model.as_str())?;
    squad_store::free_quota::blocked(db, paid.as_deref().unwrap_or(binding.model.as_str()), now)
}

/// Also called inside quota-failure settlement: closing before the next timer
/// tick must not retain a clock that expires while the free account is paused.
pub(crate) fn suspend_tournament_quota_deadlines_in(
    db: &rusqlite::Connection,
    now: DateTime,
) -> Result<()> {
    if squad_store::free_quota::active(db, now)?.is_none() {
        return Ok(());
    }
    let mut q = db.prepare("SELECT work_id FROM work WHERE status='queued' AND runnable=1 AND held_by_contest_id IS NULL AND epoch=(SELECT epoch FROM room_meta) AND json_type(scheduling_meta,'$.openModeDormant') IS NULL")?;
    let ids = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for raw in ids {
        let id = raw.parse().map_err(|_| StoreError::Unavailable)?;
        let (work, binding) =
            squad_store::work::template(db, id)?.ok_or(StoreError::Unavailable)?;
        if (is_tournament_work(db, &work)? || ordinary_reply(&work))
            && quota_blocks_work(db, &work, &binding, now)?
        {
            db.execute("UPDATE work SET execution_deadline=NULL,scheduling_meta=json_remove(scheduling_meta,'$.tournamentDispatchDeadline') WHERE work_id=? AND (execution_deadline IS NOT NULL OR json_type(scheduling_meta,'$.tournamentDispatchDeadline') IS NOT NULL)", [raw])?;
        }
    }
    Ok(())
}

