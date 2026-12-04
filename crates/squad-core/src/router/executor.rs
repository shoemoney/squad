//! Attempt lifecycle extensions. All transitions and billing run on the writer.
use super::{envelope, error};
use rusqlite::params;
use squad_protocol::*;
use squad_store::{
    Result, Store, StoreError,
    commit::{CommitGroup, CommitOutcome},
};

pub fn account(
    store: &Store,
    owner: ExecutorKey,
    epoch: u64,
    mut record: UsageRecord,
    max: i64,
) -> Result<CommitOutcome> {
    record.validate().map_err(|_| {
        StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            "Invalid accounting record",
        )
    })?;
    let id = EventId::new();
    let digest = squad_store::commit::digest(&(epoch, &record))?;
    store.commit(
        id,
        serde_json::to_string(&owner)?,
        digest,
        move |tx, group| {
            // Billing survives cancellation, restart and clear. Authenticate against
            // the original durable provider start rather than the current work lease.
            let valid: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND epoch=?)",
                params![record.work_id.to_string(), record.attempt, epoch as i64],
                |r| r.get(0),
            )?;
            if !valid {
                return Err(StoreError::Domain(
                    ErrorCode::STALE_WORK_ATTEMPT,
                    "Accounting has no matching provider start",
                ));
            }
            let (day, started): (String, String) = tx.query_row(
                "SELECT day,started_at FROM attempts WHERE work_id=? AND attempt=?",
                params![record.work_id.to_string(), record.attempt],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            record.day = day;
            record.started_at = started.parse().map_err(|_| StoreError::Unavailable)?;
            let spent_before = squad_store::accounting::daily(tx, &record.day)?.spent_micros;
            super::accounting::reconcile(tx, &owner, &record)?;
            let spent_after = squad_store::accounting::daily(tx, &record.day)?.spent_micros;
            let limit = squad_store::accounting::effective_daily_max(tx, &record.day, max)?;
            if billing::reported_cost_usd(&record).is_some()
                && spent_after > spent_before
                && spent_after > limit
            {
                group.push(
                    tx,
                    envelope(
                        id,
                        Actor::System,
                        vec![Recipient::Me],
                        EnvelopePayload::SystemNotice(SystemNotice {
                            code: Text::diagnostic(billing::CORRECTION_NOTICE_CODE),
                            text: Text::diagnostic(billing::correction_notice_text(
                                record.work_id,
                                &record.day,
                                spent_after,
                                limit,
                            )),
                            work_id: Some(record.work_id),
                            debate_id: record.debate_id,
                            case_id: record.case_id,
                            contest_id: record.contest_id,
                        }),
                    ),
                )?;
            }
            let record = stored_usage(tx, record)?;
            group.push(
                tx,
                envelope(
                    id,
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::UsageRecord(record.clone()),
                ),
            )?;
            group.push(
                tx,
                envelope(
                    id,
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::BudgetState(squad_store::accounting::budget(
                        tx,
                        &record.day,
                        max,
                    )?),
                ),
            )?;
            Ok(group.accepted(id))
        },
    )
}

pub(crate) fn terminal(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    mut failure: ErrorPayload,
) -> Result<()> {
    let meta: String = tx.query_row(
        "SELECT scheduling_meta FROM work WHERE work_id=?",
        [work.work_id.to_string()],
        |row| row.get(0),
    )?;
    let meta: serde_json::Value = serde_json::from_str(&meta)?;
    if meta
        .get("patchValidation")
        .is_some_and(|value| !value.is_null())
    {
        let model = meta["binding"]["model"]
            .as_str()
            .ok_or(StoreError::Unavailable)?;
        let recovery = failure.recovery.get_or_insert_with(|| RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "m".into(),
                    label: "Choose different models".into(),
                    selected: true,
                    action: RecoveryAction::Models,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "e".into(),
                    label: "Edit a fresh brief; keep the saved result".into(),
                    selected: false,
                    action: RecoveryAction::Edit,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "q".into(),
                    label: "Back to the saved result".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                },
            ],
            details: serde_json::json!({}),
        });
        if !recovery.details.is_object() {
            let previous = std::mem::replace(&mut recovery.details, serde_json::json!({}));
            if !previous.is_null() {
                recovery.details["previousDetails"] = previous;
            }
        }
        recovery.details["patchFailedModel"] = model.into();
        if let Some(reason) = meta
            .get("patchAutomaticStop")
            .and_then(|value| value.as_str())
        {
            recovery.details["patchAutomaticStop"] = reason.into();
            if let Some(models) = meta.get("patchAutomaticStopModels") {
                recovery.details["patchAutomaticStopModels"] = models.clone();
            }
        }
    }
    if squad_protocol::bass_ackwards_prd::judge(&work.kind)
        && work.kind.new_mode_kind() == Some(ContestKind::BassAckwardsPrd)
        && (failure.provider_status.is_some()
            || matches!(
                failure.code,
                ErrorCode::PROVIDER_TIMEOUT
                    | ErrorCode::RATE_LIMITED
                    | ErrorCode::PROVIDER_ERROR
                    | ErrorCode::PROVIDER_NETWORK_ERROR
                    | ErrorCode::CONTEXT_TOO_LARGE
                    | ErrorCode::MODE_INVALID_OUTPUT
                    | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
                    | ErrorCode::JUDGE_INVALID_VERDICT
            ))
    {
        let model = meta["binding"]["model"]
            .as_str()
            .ok_or(StoreError::Unavailable)?;
        let mut failed: std::collections::BTreeSet<String> = meta
            .get("failedModels")
            .cloned()
            .map(serde_json::from_value)
            .transpose()?
            .unwrap_or_default();
        failed.insert(model.to_owned());
        let recovery = failure.recovery.get_or_insert_with(|| RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "m".into(),
                    label: "Choose another judge".into(),
                    selected: true,
                    action: RecoveryAction::Models,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "q".into(),
                    label: "Keep the saved work and return".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                },
            ],
            details: serde_json::json!({}),
        });
        if !recovery.details.is_object() {
            let previous = std::mem::replace(&mut recovery.details, serde_json::json!({}));
            if !previous.is_null() {
                recovery.details["previousDetails"] = previous;
            }
        }
        recovery.details["prdFailedJudgeModel"] = model.into();
        recovery.details["failedJudgeModels"] = serde_json::to_value(failed)?;
        recovery.details["prdJudgeStage"] =
            squad_protocol::bass_ackwards_prd::composition(&work.kind)
                .ok_or(StoreError::Unavailable)?
                .into();
    }
    if matches!(work.target, Target::Member(_))
        && work.kind.new_mode_kind().is_some()
        && (failure.provider_status.is_some()
            || matches!(
                failure.code,
                ErrorCode::PROVIDER_TIMEOUT
                    | ErrorCode::RATE_LIMITED
                    | ErrorCode::PROVIDER_ERROR
                    | ErrorCode::PROVIDER_NETWORK_ERROR
                    | ErrorCode::CONTEXT_TOO_LARGE
                    | ErrorCode::MODE_INVALID_OUTPUT
                    | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
                    | ErrorCode::JUDGE_INVALID_VERDICT
            ))
    {
        let model = meta["binding"]["model"]
            .as_str()
            .ok_or(StoreError::Unavailable)?;
        let recovery = failure.recovery.get_or_insert_with(|| RecoveryDecision {
            options: vec![
                RecoveryOption {
                    entry_tokens: None,
                    key: "m".into(),
                    label: "Choose different models".into(),
                    selected: true,
                    action: RecoveryAction::Models,
                    draft: None,
                },
                RecoveryOption {
                    entry_tokens: None,
                    key: "q".into(),
                    label: "Keep the saved work and return".into(),
                    selected: false,
                    action: RecoveryAction::Cancel,
                    draft: None,
                },
            ],
            details: serde_json::json!({}),
        });
        if !recovery.details.is_object() {
            let previous = std::mem::replace(&mut recovery.details, serde_json::json!({}));
            if !previous.is_null() {
                recovery.details["previousDetails"] = previous;
            }
        }
        recovery.details["failedModel"] = model.into();
        recovery.details["failedStage"] = serde_json::to_value(&work.kind)?;
    }
    let seq = group.push(
        tx,
        envelope(
            id,
            Actor::System,
            vec![Recipient::Me],
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work.work_id,
                trigger_event_id: work.trigger_event_id,
                target: work.target.clone(),
                context_id: work.context_id.clone(),
                attempt: work.attempt,
                status: WorkStatus::Failed,
                error: Some(failure.clone()),
                debate_id: work.debate_id,
                case_id: work.case_id,
                contest_id: work.contest_id,
            }),
        ),
    )?;
    squad_store::work::finish(tx, work.work_id, WorkStatus::Failed, seq)?;
    squad_store::accounting::release_unstarted_work(tx, work.work_id)?;
    tx.execute(
        "UPDATE work SET error_json=? WHERE work_id=?",
        params![serde_json::to_string(&failure)?, work.work_id.to_string()],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn failed(
    store: &Store,
    owner: ExecutorKey,
    work_id: WorkId,
    attempt: u32,
    fence: u64,
    epoch: u64,
    mut failure: ErrorPayload,
    repair: Option<JudgeRepairData>,
) -> Result<CommitOutcome> {
    let id = EventId::new();
    let digest = squad_store::commit::digest(&(work_id, attempt, fence, epoch, &failure))?;
    store.commit(id, serde_json::to_string(&owner)?, digest, move |tx, group| {
        let work = squad_store::work::check_failure_fence(tx, work_id, &owner, attempt, fence, epoch)?;
        if work.kind == WorkKind::Reply && work.round.is_some() && failure.code == ErrorCode::PROVIDER_TIMEOUT && failure.provider_message.is_none() {
            failure.text = Text::new(super::tournaments::entry_timeout_text(&work)).map_err(|_| StoreError::Unavailable)?;
        }
        if failure.work_id != Some(work_id) || failure.case_id != work.case_id || failure.contest_id != work.contest_id || failure.debate_id != work.debate_id {
            return Err(super::authorization::forbidden());
        }
        failure = super::quota_pause::normalize(&failure, group.accepted_at);
        if squad_protocol::free_quota::reset_at(&failure, group.accepted_at.timestamp_millis()).is_some() {
