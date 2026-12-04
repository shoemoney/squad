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
const NOTICE: &str = "Automatic free-quota retry is held until a validated provider reset; if none was supplied, review the saved fallback check before retrying. Automatic free-quota retry stopped: at most 3 replacements and 25 hours of automatic waiting are allowed per retry episode. Completed work, inputs and charges are saved. 1. Keep this work saved without automatic calls (recommended). 2. Retry free later: reopen with squad -r. 3. Discard this room explicitly with /clear. Paid continuation still requires its displayed quote and approval within the current cap.";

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
    if super::recovery::unknown_result_refusal(db, id, None)?.is_some() {
        return Ok(None);
    }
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
    let mut meta: serde_json::Value = serde_json::from_str(&raw)?;
    if meta.get(HOLD).and_then(|v| v.as_bool()) == Some(true) || !expired(&meta, group.accepted_at)
    {
        return Ok(());
    }
    if let Some((at, received, provider)) = reset_info(tx, work.work_id, &meta)? {
        meta[RESUME_AT] = at.into();
        meta[RESUME_RECEIVED] = received.into();
        meta[RESUME_KIND] = if provider { "provider" } else { "fallback" }.into();
    }
    meta[HOLD] = true.into();
    meta.as_object_mut()
        .ok_or(StoreError::Unavailable)?
        .remove("tournamentDispatchDeadline");
    tx.execute("UPDATE work SET runnable=0,execution_deadline=NULL,scheduling_meta=? WHERE work_id=? AND status='queued'", params![serde_json::to_string(&meta)?,work.work_id.to_string()])?;
    let marker = group.push(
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
    publish_hold_facts(tx, group, id, work, &meta, marker, None)?;
    Ok(())
}

const RESUME_AT: &str = "quotaResumeAtMs";
const RESUME_RECEIVED: &str = "quotaResumeReceivedMs";
const RESUME_KIND: &str = "quotaResumeKind";
const REARMED: &str = "quotaRearmedResetMs";

fn reset_info(
    db: &Connection,
    work_id: WorkId,
    meta: &serde_json::Value,
) -> Result<Option<(i64, i64, bool)>> {
    if let (Some(at), Some(received)) = (
        meta.get(RESUME_AT).and_then(|v| v.as_i64()),
        meta.get(RESUME_RECEIVED).and_then(|v| v.as_i64()),
    ) {
        let control = serde_json::json!({"quota_reset_ms":at,"quota_received_ms":received});
        return Ok(
            squad_protocol::free_quota::metadata_reset_at(&control, received)
                .filter(|validated| *validated == at)
                .map(|_| {
                    (
                        at,
                        received,
                        meta.get(RESUME_KIND).and_then(|v| v.as_str()) == Some("provider"),
                    )
                }),
        );
    }
    // Upgrade a saved hold from its predecessor's original committed refusal.
    // A later replay's wall clock is never a receipt anchor.
    let source:Option<(String,Option<String>)>=db.query_row(
        "SELECT w.error_json,COALESCE((SELECT e.accepted_at FROM events e WHERE e.kind='work.state' AND e.epoch=w.epoch AND json_extract(e.payload,'$.workId')=w.work_id AND json_extract(e.payload,'$.error.code')=json_extract(w.error_json,'$.code') AND json_extract(e.payload,'$.error.providerStatus') IS json_extract(w.error_json,'$.providerStatus') AND json_extract(e.payload,'$.error.providerMessage')=json_extract(w.error_json,'$.providerMessage') ORDER BY e.seq LIMIT 1),(SELECT MIN(a.ended_at) FROM attempts a WHERE a.work_id=w.work_id)) FROM work w WHERE w.error_json IS NOT NULL AND (CASE WHEN json_valid(w.scheduling_meta) THEN json_extract(w.scheduling_meta,'$.replacedBy') ELSE NULL END)=? ORDER BY w.rowid DESC LIMIT 1",
        [work_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?)),
    ).optional()?;
    let Some((error, accepted)) = source else {
        return Ok(None);
    };
    let error: ErrorPayload = serde_json::from_str(&error)?;
    let raw: serde_json::Value = error
        .provider_message
        .as_deref()
        .and_then(|v| serde_json::from_str(v).ok())
        .unwrap_or_default();
    let received = raw
        .pointer("/error/metadata/quota_received_ms")
        .and_then(squad_protocol::free_quota::reset_millis)
        .or_else(|| {
            accepted
                .as_deref()
                .and_then(|v| v.parse::<DateTime>().ok())
                .map(|at| at.timestamp_millis())
        });
    let Some(received) = received else {
        return Ok(None);
    };
    Ok(
        squad_protocol::free_quota::reset_at(&error, received).map(|at| {
            (
                at.timestamp_millis(),
                received,
                raw.pointer("/error/metadata/quota_reset_fallback")
                    .and_then(|v| v.as_bool())
                    != Some(true),
            )
        }),
    )
}

fn natural_due(
    db: &Connection,
    work_id: WorkId,
    meta: &serde_json::Value,
    now: DateTime,
) -> Result<bool> {
    if meta.get(HOLD).and_then(|v| v.as_bool()) != Some(true) && !expired(meta, now) {
        return Ok(false);
    }
    Ok(
        reset_info(db, work_id, meta)?.is_some_and(|(at, _, provider)| {
            provider
                && at <= now.timestamp_millis()
                && meta.get(REARMED).and_then(|v| v.as_i64()) != Some(at)
        }),
    )
}

fn release_at_reset(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    mut meta: serde_json::Value,
    now: DateTime,
) -> Result<()> {
    let Some((at, received, true)) = reset_info(tx, work.work_id, &meta)? else {
        return Ok(());
    };
    if at > now.timestamp_millis() || meta.get(REARMED).and_then(|v| v.as_i64()) == Some(at) {
        return Ok(());
    }
    meta[COUNT] = 0.into();
    // This starts a new allowance episode, not a new provider receipt. The
    // original receipt and validated reset remain unchanged below.
    meta[FIRST] = now.timestamp_millis().into();
    meta[RESUME_AT] = at.into();
    meta[RESUME_RECEIVED] = received.into();
    meta[RESUME_KIND] = "provider".into();
    meta[REARMED] = at.into();
    meta.as_object_mut()
        .ok_or(StoreError::Unavailable)?
        .remove(HOLD);
    meta.as_object_mut()
        .ok_or(StoreError::Unavailable)?
        .remove("tournamentDispatchDeadline");
    tx.execute("UPDATE work SET runnable=1,execution_deadline=NULL,scheduling_meta=? WHERE work_id=? AND status='queued'",params![serde_json::to_string(&meta)?,work.work_id.to_string()])?;
    publish_release(
        tx,
        group,
        id,
        work,
        &meta,
        squad_protocol::free_quota::FreeQuotaReleaseReason::ProviderReset,
    )?;
    Ok(())
}

/// Re-evaluate saved automatic quota holds using their original receipt-anchored
/// provider reset. This may publish eligibility facts, never claim work, start
/// a provider call or approve a different price class.
pub fn resume_after_reset(router: &mut super::Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    maintain(router, now)
}

fn publish_hold_facts(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    meta: &serde_json::Value,
    marker: Cursor,
    release_reason: Option<squad_protocol::free_quota::FreeQuotaReleaseReason>,
) -> Result<()> {
    let rearmed = release_reason.is_some();
    let marker_epoch: u64 = tx
        .query_row(
            "SELECT epoch FROM events WHERE seq=?",
            [marker.get()],
            |r| r.get::<_, i64>(0),
        )?
        .try_into()
        .map_err(|_| StoreError::Unavailable)?;
    use squad_protocol::free_quota::{FreeQuotaHoldFacts, FreeQuotaHoldState, FreeQuotaResetKind};
    let reset = reset_info(tx, work.work_id, meta)?;
    let (expected, check_after, received, kind) = match reset {
        Some((at, received, provider)) => (
            if provider {
                DateTime::from_timestamp_millis(at)
            } else {
                None
            },
            if provider {
                None
            } else {
                DateTime::from_timestamp_millis(at)
            },
            DateTime::from_timestamp_millis(received),
            if provider {
                FreeQuotaResetKind::Provider
            } else {
                FreeQuotaResetKind::Fallback
            },
        ),
        None => (None, None, None, FreeQuotaResetKind::Unknown),
    };
    let mut error = super::error(
        ErrorCode::RATE_LIMITED,
        match release_reason {
            Some(squad_protocol::free_quota::FreeQuotaReleaseReason::ProviderReset) => {
                "The saved free request is eligible after its recorded allowance reset. This eligibility notice is not a provider-start event. Return to saved work; free continuation stays within your limit."
            }
            Some(squad_protocol::free_quota::FreeQuotaReleaseReason::ManualReopen) => {
                "Your interactive reopening made this saved free request eligible again. Its original reset or fallback facts are retained; reopening does not claim a provider reset or provider start."
            }
            Some(squad_protocol::free_quota::FreeQuotaReleaseReason::PaidApproval) => {
                "Your explicit paid quote approval released this saved request's free-quota hold. Paid work remains subject to the approved quote and current account limit; no provider call is claimed to have started."
            }
            None => {
                "Automatic free retry is held. The recorded reset facts below belong to this saved request and its original provider receipt; an unknown reset is not an automatic-resume promise. Keep the work saved, or use the labelled request controls."
            }
        },
    );
    error.work_id = Some(work.work_id);
    error.contest_id = work.contest_id;
    error.debate_id = work.debate_id;
    error.case_id = work.case_id;
    error.recovery = Some(RecoveryDecision {
        options: vec![RecoveryOption {
            key: "Enter".into(),
            label: match release_reason {
                Some(squad_protocol::free_quota::FreeQuotaReleaseReason::PaidApproval) => {
                    "Return to saved work (recommended; only the approved paid quote may run)"
                }
                Some(_) => {
                    "Return to saved work (recommended; free continuation stays within your limit)"
                }
                None => "Wait with saved work (recommended; no paid continuation approved)",
            }
            .into(),
            selected: true,
            action: RecoveryAction::Cancel,
            draft: None,
            entry_tokens: None,
        }],
        details: serde_json::json!({"freeQuotaHold": serde_json::to_value(FreeQuotaHoldFacts {
            work_id: work.work_id,
            marker_epoch,
            marker_seq: marker,
            expected_reset_at: expected,
            reset_received_at: received,
            check_after,
            reset_kind: kind,
            state: if rearmed { FreeQuotaHoldState::Rearmed } else { FreeQuotaHoldState::Held },
            release_reason,
        })?}),
    });
    group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::Error(error),
        ),
    )?;
    Ok(())
}

/// Retire the latest held marker inside the same transaction that releases it.
/// The caller owns admission and the runnable/paid-map write. This publishes
/// eligibility only, preserves original reset facts, and never starts work.
pub(crate) fn publish_release(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    pre_release_meta: &serde_json::Value,
    reason: squad_protocol::free_quota::FreeQuotaReleaseReason,
) -> Result<()> {
    let marker:Option<i64>=tx.query_row("SELECT e.seq FROM events e JOIN work w ON w.work_id=? AND w.epoch=e.epoch WHERE e.kind='system.notice' AND e.sender='system' AND json_extract(e.payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(e.payload,'$.workId')=w.work_id ORDER BY e.seq DESC LIMIT 1",[work.work_id.to_string()],|row|row.get(0)).optional()?;
    let Some(marker) = marker else {
        return Ok(());
    };
    let released:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM events e JOIN work w ON w.work_id=? AND w.epoch=e.epoch WHERE e.kind='error' AND e.sender='system' AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.workId')=w.work_id AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.markerEpoch')=w.epoch AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.markerSeq')=? AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.state')='rearmed')",params![work.work_id.to_string(),marker.to_string()],|row|row.get(0))?;
    if released {
        return Ok(());
    }
    use squad_protocol::free_quota::FreeQuotaReleaseReason;
    let text = match reason {
        FreeQuotaReleaseReason::ProviderReset => {
            "The recorded provider allowance reset made this saved free request eligible again. Its model and input are unchanged; no provider call has started."
        }
        FreeQuotaReleaseReason::ManualReopen => {
            "Your interactive reopening made this saved free request eligible again. Original provider or fallback facts are unchanged; no provider reset or provider start is claimed."
        }
        FreeQuotaReleaseReason::PaidApproval => {
            "Your explicit paid quote approval released this saved request's free-quota hold. Only approved paid work within the quote and current limit is eligible; no provider call has started."
        }
    };
    group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("FREE_QUOTA_REARMED").expect("literal"),
                text: Text::diagnostic(text),
                work_id: Some(work.work_id),
                debate_id: work.debate_id,
                case_id: work.case_id,
                contest_id: work.contest_id,
            }),
        ),
    )?;
    publish_hold_facts(
        tx,
        group,
        id,
        work,
        pre_release_meta,
        Cursor::new(marker).map_err(|_| StoreError::Unavailable)?,
        Some(reason),
    )
}

fn missing_held_facts(db: &Connection, work_id: WorkId) -> Result<Option<Cursor>> {
    let marker: Option<i64> = db.query_row("SELECT e.seq FROM events e JOIN work w ON json_extract(e.payload,'$.workId')=w.work_id AND e.epoch=w.epoch WHERE w.work_id=? AND e.kind='system.notice' AND json_extract(e.payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' ORDER BY e.seq DESC LIMIT 1", [work_id.to_string()], |r| r.get(0)).optional()?;
    let Some(marker) = marker else {
        return Ok(None);
    };
    let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM events e JOIN work w ON w.work_id=? WHERE e.epoch=w.epoch AND e.kind='error' AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.workId')=w.work_id AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.markerEpoch')=w.epoch AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.markerSeq')=? AND json_extract(e.payload,'$.recovery.details.freeQuotaHold.state')='held')", params![work_id.to_string(),marker.to_string()], |r| r.get(0))?;
    if exists {
        return Ok(None);
    }
    Ok(Some(
        Cursor::new(marker).map_err(|_| StoreError::Unavailable)?,
    ))
}

pub(crate) fn maintain(router: &mut super::Router, now: DateTime) -> Result<Vec<CommitOutcome>> {
    let scope = router.engine_scope.clone();
    let ids=router.store.call(move|db|{
        let mut query=db.prepare("SELECT work_id,runnable,scheduling_meta FROM work WHERE status='queued' AND epoch=(SELECT epoch FROM room_meta) AND json_type(scheduling_meta,'$.openModeDormant') IS NULL AND (json_type(scheduling_meta,'$.quotaFirstPauseMs') IS NOT NULL OR json_extract(scheduling_meta,'$.quotaAutomaticHold')=1)")?;
        let rows=query.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,bool>(1)?,r.get::<_,String>(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut ids=Vec::new();
        for (raw,runnable,raw_meta) in rows {
            let work_id=raw.parse().map_err(|_|StoreError::Unavailable)?;
            let (work,_)=squad_store::work::template(db,work_id)?.ok_or(StoreError::Unavailable)?;
            if scope.as_ref().is_some_and(|scope|work.contest_id.is_none_or(|id|!scope.contains(&id))) {continue;}
            let meta:serde_json::Value=serde_json::from_str(&raw_meta)?;
            let backfill=meta.get(HOLD).and_then(|v|v.as_bool())==Some(true) && missing_held_facts(db,work_id)?.is_some();
            if natural_due(db,work_id,&meta,now)? || (runnable && expired(&meta,now)) || backfill {ids.push(work_id);}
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
            group.accepted_at = now;
            for work_id in ids {
                let (work, _) =
                    squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?;
                let raw: String = tx.query_row(
                    "SELECT scheduling_meta FROM work WHERE work_id=?",
                    [work_id.to_string()],
                    |r| r.get(0),
                )?;
                let meta: serde_json::Value = serde_json::from_str(&raw)?;
                if natural_due(tx, work_id, &meta, now)? {
                    release_at_reset(tx, group, id, &work, meta, now)?;
                } else {
                    park_if_expired(tx, group, id, &work)?;
                    if let Some(marker) = missing_held_facts(tx, work_id)? {
                        // Old saved markers receive facts once, never another
                        // hold marker, reset receipt, episode or provider start.
                        publish_hold_facts(tx, group, id, &work, &meta, marker, None)?;
                    }
                }
            }
            Ok(group.accepted(id))
        },
    )?])
}

/// Reopening never consumes a future provider reset. Unknown/reset-fallback
/// holds still require an explicit new free episode after their labelled check.
pub(crate) fn reopen(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    now: DateTime,
) -> Result<()> {
    let mut query=tx.prepare("SELECT work_id,scheduling_meta FROM work WHERE epoch=(SELECT epoch FROM room_meta) AND status='queued' AND (json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 OR json_extract(scheduling_meta,'$.quotaAutomaticReplacements')>=3 OR json_extract(scheduling_meta,'$.quotaFirstPauseMs')<=?)")?;
    let rows = query
        .query_map(
            [now.timestamp_millis()
                .saturating_sub(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for (raw, raw_meta) in rows {
        let work_id = raw.parse().map_err(|_| StoreError::Unavailable)?;
        let (work, _) = squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?;
        let meta: serde_json::Value = serde_json::from_str(&raw_meta)?;
        if let Some((at, _, provider)) = reset_info(tx, work_id, &meta)? {
            if at > now.timestamp_millis() {
                continue;
            }
            if provider && meta.get(REARMED).and_then(|v| v.as_i64()) != Some(at) {
                release_at_reset(tx, group, id, &work, meta, now)?;
                continue;
            }
        }
        tx.execute("UPDATE work SET runnable=1,execution_deadline=NULL,scheduling_meta=json_remove(json_set(scheduling_meta,'$.quotaAutomaticReplacements',0,'$.quotaFirstPauseMs',?),'$.quotaAutomaticHold','$.tournamentDispatchDeadline') WHERE work_id=?",params![now.timestamp_millis(),raw])?;
        publish_release(
            tx,
            group,
            id,
            &work,
            &meta,
            squad_protocol::free_quota::FreeQuotaReleaseReason::ManualReopen,
        )?;
    }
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
    let resumed: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM events e WHERE e.kind='system.notice' AND e.epoch=work.epoch AND json_extract(e.payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(e.payload,'$.workId')=work.work_id) FROM work WHERE work_id=?", [work.work_id.to_string()], |r|r.get(0))?;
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
