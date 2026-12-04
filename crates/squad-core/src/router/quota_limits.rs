//! Bound automatic account-quota retry episodes without discarding saved work.
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{
    Result, StoreError,
    commit::{CommitGroup, CommitOutcome},
};

pub(crate) const MAX_AUTOMATIC_REPLACEMENTS: u64 = 3;
const COUNT: &str = "quotaAutomaticReplacements";
const FIRST: &str = "quotaFirstPauseMs";
const HOLD: &str = "quotaAutomaticHold";
const NOTICE: &str = "Automatic free-quota retry stopped: at most 3 replacements and 25 hours of automatic waiting are allowed per retry episode. Completed work, inputs and charges are saved. 1. Keep this work saved without automatic calls (recommended). 2. Retry free later: reopen with squad -r. 3. Discard this room explicitly with /clear. Paid continuation still requires its displayed quote and approval within the current cap.";

pub(crate) fn copy_episode(
    meta: &serde_json::Value,
    replacement: &mut serde_json::Value,
    quota: bool,
    now: DateTime,
) {
    for key in [COUNT, FIRST] {
        if let Some(value) = meta.get(key) {
            replacement[key] = value.clone();
        }
    }
    if quota {
        replacement[COUNT] = serde_json::json!(
            meta.get(COUNT)
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
                .saturating_add(1)
        );
        replacement[FIRST] = meta
            .get(FIRST)
            .cloned()
            .unwrap_or_else(|| serde_json::json!(now.timestamp_millis()));
    }
}

fn expired(meta: &serde_json::Value, now: DateTime) -> bool {
    meta.get(COUNT)
        .and_then(|v| v.as_u64())
        .is_some_and(|n| n >= MAX_AUTOMATIC_REPLACEMENTS)
        || meta
            .get(FIRST)
            .and_then(|v| v.as_i64())
            .is_some_and(|first| {
                now.timestamp_millis()
                    >= first.saturating_add(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)
            })
}

pub(crate) fn paused(db: &Connection, id: WorkId, now: DateTime) -> Result<bool> {
    let raw: Option<String> = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?",
            [id.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    let Some(raw) = raw else {
        return Ok(false);
    };
    let meta: serde_json::Value = serde_json::from_str(&raw)?;
    // Approved paid substitutions retain the normal paid admission/cap path.
    let (work, binding) = squad_store::work::template(db, id)?.ok_or(StoreError::Unavailable)?;
    if squad_store::free_quota::paid_binding(db, work.contest_id, binding.model.as_str())?.is_some()
    {
        return Ok(false);
    }
    Ok(meta.get(HOLD).and_then(|v| v.as_bool()) == Some(true) || expired(&meta, now))
}

/// All core dispatch paths check the episode before entering the store lease gate.
pub(crate) fn claim(
    db: &Connection,
    id: WorkId,
    key: &ExecutorKey,
    now: DateTime,
    scope: Option<&[WorkId]>,
) -> Result<Option<ExecutionGrant>> {
    if paused(db, id, now)? {
        return Ok(None);
    }
    squad_store::leases::claim(db, id, key, now, scope)
}

pub(crate) fn park_if_expired(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
) -> Result<()> {
    let raw: String = tx.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |r| r.get(0),
    )?;
    let meta: serde_json::Value = serde_json::from_str(&raw)?;
    if meta.get(HOLD).and_then(|v| v.as_bool()) == Some(true) || !expired(&meta, group.accepted_at)
    {
        return Ok(());
    }
    tx.execute("UPDATE work SET runnable=0,execution_deadline=NULL,scheduling_meta=json_set(json_remove(scheduling_meta,'$.tournamentDispatchDeadline'),'$.quotaAutomaticHold',json('true')) WHERE work_id=? AND status='queued'", [work.work_id.to_string()])?;
    group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("FREE_QUOTA_AUTOMATIC_LIMIT").expect("code"),
                text: Text::diagnostic(NOTICE),
                work_id: Some(work.work_id),
                debate_id: work.debate_id,
                case_id: work.case_id,
                contest_id: work.contest_id,
            }),
        ),
    )?;
    Ok(())
}

pub(crate) fn maintain(router: &mut super::Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    let scope = router.engine_scope.clone();
    let ids = router.store.call(move |db| {
        let mut query = db.prepare("SELECT work_id FROM work WHERE status='queued' AND runnable=1 AND epoch=(SELECT epoch FROM room_meta) AND json_type(scheduling_meta,'$.quotaFirstPauseMs') IS NOT NULL")?;
        let raw = query.query_map([], |r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut ids = Vec::new();
        for raw in raw {
            let id = raw.parse().map_err(|_|StoreError::Unavailable)?;
            let (work, _) = squad_store::work::template(db,id)?.ok_or(StoreError::Unavailable)?;
            if scope.as_ref().is_some_and(|scope| work.contest_id.is_some_and(|id|!scope.contains(&id))) {continue;}
            if paused(db,id,now)? {ids.push(id);}
        }
        Ok(ids)
    })?;
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let id = EventId::new();
    Ok(vec![router.store.commit(
        id,
        "quota-limits".into(),
        squad_store::commit::digest(&(id, &ids))?,
        move |tx, group| {
            // Clock injection is also used by the normal watchdog's deadline checks.
            group.accepted_at = now;
            for work_id in ids {
                let (work, _) =
                    squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?;
                park_if_expired(tx, group, id, &work)?;
            }
            Ok(group.accepted(id))
        },
    )?])
}

/// Only an explicit interactive open starts another free episode. No ordinals,
/// material, work identities, reservation rows or attempt ledgers are reset.
pub(crate) fn reopen(tx: &Transaction<'_>, now: DateTime) -> Result<()> {
    tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(json_set(scheduling_meta,'$.quotaAutomaticReplacements',0,'$.quotaFirstPauseMs',?),'$.quotaAutomaticHold','$.tournamentDispatchDeadline') WHERE epoch=(SELECT epoch FROM room_meta) AND status='queued' AND (json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 OR json_extract(scheduling_meta,'$.quotaAutomaticReplacements')>=3 OR json_extract(scheduling_meta,'$.quotaFirstPauseMs')<=?)", params![now.timestamp_millis(), now.timestamp_millis().saturating_sub(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)])?;
    Ok(())
}

/// The client can retire a durable hold only after the resumed provider start
/// commits. Reopening alone does not claim that a provider call has begun.
pub(crate) fn publish_resumed_start(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    already_started: bool,
) -> Result<()> {
    if already_started {
        return Ok(());
    }
    let resumed: bool = tx.query_row("SELECT json_type(scheduling_meta,'$.quotaFirstPauseMs') IS NOT NULL AND EXISTS(SELECT 1 FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(payload,'$.workId')=work.work_id) FROM work WHERE work_id=?", [work.work_id.to_string()], |r|r.get(0))?;
    if !resumed {
        return Ok(());
    }
    group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work.work_id,
                trigger_event_id: work.trigger_event_id,
                target: work.target.clone(),
                context_id: work.context_id.clone(),
                attempt: work.attempt,
                status: WorkStatus::Running,
                error: None,
                debate_id: work.debate_id,
                case_id: work.case_id,
                contest_id: work.contest_id,
            }),
        ),
    )?;
    Ok(())
}

/// A valid lease may cross the automatic episode boundary while material is
/// rendered. Recheck before a new durable provider start consumes its ordinal.
pub(crate) fn hold_before_start(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    attempt: u32,
) -> Result<Option<ErrorPayload>> {
    let started: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)",
        params![work.work_id.to_string(), attempt],
        |r| r.get(0),
    )?;
    if started || !paused(tx, work.work_id, group.accepted_at)? {
        return Ok(None);
    }
    // Reuse the store's established no-provider-start recovery rule. It fences
    // this claim and returns only a provably unused ordinal to the queue.
    tx.execute(
        "UPDATE work SET lease_until=? WHERE work_id=? AND status='running'",
        params![group.accepted_at.to_rfc3339(), work.work_id.to_string()],
    )?;
    let recovered = squad_store::leases::recover_work(tx, work.work_id, group.accepted_at)?;
    if !recovered.contains(&work.work_id) {
        return Err(StoreError::Unavailable);
    }
    super::contests::queued(tx, group, work)?;
    park_if_expired(tx, group, id, work)?;
    let mut failure = super::error(ErrorCode::STALE_WORK_ATTEMPT, NOTICE);
    failure.work_id = Some(work.work_id);
    failure.debate_id = work.debate_id;
    failure.case_id = work.case_id;
    failure.contest_id = work.contest_id;
    Ok(Some(failure))
}
