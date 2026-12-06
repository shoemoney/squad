use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError, commit::CommitGroup};
pub fn apply(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work_id: WorkId,
) -> Result<()> {
    let (mut work, binding) = squad_store::work::template(tx, work_id)?.ok_or(
        StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Unknown work"),
    )?;
    let record = squad_store::work::record(tx, work_id)?.ok_or(StoreError::Unavailable)?;
    let replaced: bool = tx.query_row(
        "SELECT json_type(scheduling_meta,'$.replacedBy') IS NOT NULL FROM work WHERE work_id=?",
        [work_id.to_string()],
        |row| row.get(0),
    )?;
    if replaced {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "This work already has a saved replacement. Inspect the saved replacement, send a new request, or leave and resume the session later",
        ));
    }
    if record.status != WorkStatus::Failed
        || work.kind != WorkKind::Reply
        || work.contest_id.is_some()
    {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "Only failed ordinary work can be retried",
        ));
    }
    if let Some(failure) = &record.error
        && let Some(status) = failure.provider_status
        && !failure.retryable
        // A 5xx is the provider failing, not the request being refused: an
        // explicit retry of the same request can succeed, so it stays allowed.
        && status < 500
    {
        let recovery = match status {
            401 => "Replace the API key before sending another request",
            402 => "Add credits or raise the key's spending limit before sending another request",
            403 => "Review the request and account permissions or budget with your administrator",
            _ => {
                "Edit the draft and send a changed request, choose a different model with /models, or cancel"
            }
        };
        return Err(StoreError::DomainOwned(
            ErrorCode::INVALID_COMMAND,
            format!(
                "This request was rejected by the provider (HTTP {}): {}. {recovery}; retrying the same request cannot fix it.",
                status, failure.text
            ),
        ));
    }
    let already: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM superseded WHERE superseded_message_id=?)",
        [work.message_id.to_string()],
        |r| r.get(0),
    )?;
    if already {
        return Err(StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "This failed work has already been retried",
        ));
    }
    let source: Option<String> = tx.query_row(
        "SELECT id FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1",
        [work_id.to_string()], |r| r.get(0),
    ).optional()?;
    let source = if let Some(source) = source {
        source
    } else {
        // Older/imported failures can have a terminal work row without a state event.
        let event = super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id,
                trigger_event_id: work.trigger_event_id,
                target: work.target.clone(),
                context_id: work.context_id.clone(),
                attempt: record.attempt,
                status: WorkStatus::Failed,
                error: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        let source = event.base.id.to_string();
        group.push(tx, event)?;
        source
    };
    let original_message = work.message_id;
    let Target::Member(member) = work.target.clone() else {
        return Err(super::authorization::forbidden());
    };
    // An explicit retry allocates a new identity, retaining the original reply anchor.
    work.work_id = WorkId::new();
    work.message_id = MessageId::new();
    work.attempt = 1;
    let marker_seq = group.push(
        tx,
        super::envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::MessageSuperseded(MessageSuperseded {
                superseded_event_id: source.parse().map_err(|_| StoreError::Unavailable)?,
                superseded_message_id: original_message,
                member: member.clone(),
                in_reply_to_message_id: work
                    .in_reply_to_message_id
                    .ok_or(StoreError::Unavailable)?,
                replacement_work_id: work.work_id,
                replacement_message_id: work.message_id,
            }),
        ),
    )?;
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
                attempt: 0,
                status: WorkStatus::Queued,
                error: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        ),
    )?;
    // Retry retains the original price choice and accepted quote through the
    // same durable predecessor relation used by automatic replacement.
    tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",
        params![work.work_id.to_string(), work_id.to_string()])?;
    squad_store::work::insert(tx, &work, &binding, None)?;
    tx.execute(
        "INSERT INTO superseded VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            source,
            original_message.to_string(),
            member.as_str(),
            work.in_reply_to_message_id
                .ok_or(StoreError::Unavailable)?
                .to_string(),
            work.work_id.to_string(),
            work.message_id.to_string(),
            marker_seq.get()
        ],
    )?;
    Ok(())
}
