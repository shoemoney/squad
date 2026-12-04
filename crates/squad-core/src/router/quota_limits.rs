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
    tx.execute("UPDATE work SET runnable=0,execution_deadline=NULL,scheduling_meta=json_set(scheduling_meta,'$.quotaAutomaticHold',json('true')) WHERE work_id=? AND status='queued'", [work.work_id.to_string()])?;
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
    tx.execute("UPDATE work SET runnable=1,scheduling_meta=json_remove(json_set(scheduling_meta,'$.quotaAutomaticReplacements',0,'$.quotaFirstPauseMs',?),'$.quotaAutomaticHold') WHERE epoch=(SELECT epoch FROM room_meta) AND status='queued' AND (json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 OR json_extract(scheduling_meta,'$.quotaAutomaticReplacements')>=3 OR json_extract(scheduling_meta,'$.quotaFirstPauseMs')<=?)", params![now.timestamp_millis(), now.timestamp_millis().saturating_sub(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)])?;
    Ok(())
}
