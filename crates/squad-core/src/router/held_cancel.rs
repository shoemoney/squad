//! Cancellation requires the exact durable held-work marker selected by the person.
use rusqlite::Transaction;
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};

fn stale() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_REFERENCE,
        "This held item changed. Refresh the held-work list; keep it saved or select its current Cancel action.",
    )
}

pub fn apply(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work_id: WorkId,
    marker_seq: Cursor,
) -> Result<()> {
    // Match the marker and the current epoch before touching any accounting.
    // A newer hold on the same work identity requires its own explicit consent.
    let current: Option<i64> = tx.query_row(
        "SELECT MAX(seq) FROM events WHERE epoch=(SELECT epoch FROM room_meta) AND kind='system.notice' AND sender='system' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(payload,'$.workId')=?",
        [work_id.to_string()], |r| r.get(0),
    )?;
    if current != Some(marker_seq.get()) {
        return Err(stale());
    }
    let held: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM work WHERE work_id=? AND epoch=(SELECT epoch FROM room_meta) AND status='queued' AND runnable=0 AND (CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.quotaAutomaticHold') ELSE NULL END)='true' AND (CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL)",
        [work_id.to_string()], |r| r.get(0),
    )?;
    if !held {
        return Err(stale());
    }
    let work = squad_store::work::template(tx, work_id)?
        .ok_or_else(stale)?
        .0;
    // Mode contests have their own explicit stop command. A debate is a
    // standalone logical job, even though its state lives in the contest table.
    if work.contest_id.is_some() && work.debate_id != work.contest_id {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_REFERENCE,
            "Use this contest's labelled Stop action to cancel its held work.",
        ));
    }
    // The selected marker identifies one logical job. Debate turns share a
    // barrier, so stopping one requires fencing that debate's pending turns
    // and judges, never another debate or an ordinary room request.
    let ids = if let Some(debate) = work.debate_id {
        let mut query=tx.prepare("SELECT work_id FROM work WHERE debate_id=? AND epoch=(SELECT epoch FROM room_meta) AND status IN ('queued','running') ORDER BY trigger_event_seq,rowid")?;
        query
            .query_map([debate.to_string()], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    } else {
        vec![work_id.to_string()]
    };
    super::stop::cancel_work(tx, group, id, ids.clone())?;
    for row in ids {
        let cancelled: WorkId = row.parse().map_err(|_| StoreError::Unavailable)?;
        tx.execute("UPDATE work SET scheduling_meta=json_remove(scheduling_meta,'$.quotaAutomaticHold','$.quotaResumeAtMs','$.quotaResumeReceivedMs','$.quotaResumeKind','$.tournamentDispatchDeadline'),lease_owner=NULL,lease_until=NULL,execution_deadline=NULL WHERE work_id=?",[&row])?;
        let related = squad_store::work::template(tx, cancelled)?
            .ok_or(StoreError::Unavailable)?
            .0;
        if let Some(case) = related.case_id {
            let open:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM cases WHERE case_id=? AND epoch=(SELECT epoch FROM room_meta) AND decision_event_seq IS NULL)",[case.to_string()],|r|r.get(0))?;
            if open {
                let seq: i64 = tx.query_row(
                    "SELECT completed_event_seq FROM work WHERE work_id=?",
                    [&row],
                    |r| r.get(0),
                )?;
                squad_store::cases::seal(
                    tx,
                    case,
                    Cursor::new(seq).map_err(|_| StoreError::Unavailable)?,
                )?;
            }
        }
    }
    if let Some(debate) = work.debate_id {
        let mut state = squad_store::contests::debate(tx, debate)?;
        if !state.state.is_terminal() {
            let expected = state.state_version;
            state.state_version = state.state_version.saturating_add(1);
            state.state = DebateStatus::Stopped;
            state.terminal_reason=Some("Held work cancelled by the user; saved answers and unresolved charges are retained".into());
            super::debates::save(tx, group, id, &state, Some(expected))?;
        }
    }
    super::picks::refresh(tx, group, id)?;
    group.push(tx,super::envelope(id,Actor::System,vec![Recipient::Me],EnvelopePayload::SystemNotice(SystemNotice {
        code:Text::new("FREE_QUOTA_HELD_CANCELLED").expect("literal"),
        text:Text::new("This held job was cancelled. Its saved answers remain readable; charges for calls already started remain recorded. Continue with another item, or quit (recommended)." ).expect("literal"),
        work_id:Some(work_id),debate_id:work.debate_id,case_id:work.case_id,contest_id:work.contest_id,
    })))?;
    Ok(())
}

#[cfg(test)]
#[path = "held_cancel_tests.rs"]
mod tests;
