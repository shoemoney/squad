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
            let physical = super::accounting::native_source(tx, &record)?;
            record.day = physical.as_ref().map_or(day, |source| source.day.clone());
            record.started_at = started.parse().map_err(|_| StoreError::Unavailable)?;
            let (settled_before, reported_before): (Option<i64>, Option<i64>) =
                if let Some(source) = physical.as_ref() {
                    tx.query_row(
                        "SELECT settled_cost_micros,
                                CASE WHEN estimated=0 THEN settled_cost_micros END
                         FROM admission_starts WHERE start_id=?",
                        [&source.id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?
                } else {
                    tx.query_row(
                        "SELECT settled_cost_micros,reported_cost_micros
                         FROM attempts WHERE work_id=? AND attempt=?",
                        params![record.work_id.to_string(), record.attempt],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?
                };
            let spent_before = squad_store::accounting::daily(tx, &record.day)?.spent_micros;
            super::accounting::reconcile(tx, &owner, &record)?;
            if let Some(contest) = record.debate_id.or(record.contest_id) {
                super::stop::release_terminal_plan(tx, contest)?;
            }
            let physical_receipt = physical.as_ref().map(|source| {
                let receipt = crate::admission::ProviderReceipt::from_record(&record)
                    .map_err(|_| StoreError::Unavailable)?;
                let Some(receipt) = receipt else { return Ok::<_, StoreError>(None) };
                let (cost, sent_at, latest): (Option<i64>, Option<String>, bool) = tx.query_row(
                    "SELECT s.settled_cost_micros,s.sent_at,s.start_id=(
                       SELECT newest.start_id FROM admission_starts newest
                       WHERE newest.generation_work_id=s.generation_work_id
                         AND newest.generation_attempt=s.generation_attempt AND newest.state<>'abandoned'
                       ORDER BY newest.attempt_no DESC LIMIT 1)
                     FROM admission_starts s WHERE s.start_id=?",
                    [&source.id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get::<_, Option<bool>>(2)?.unwrap_or(false))),
                )?;
                Ok(Some((receipt.cost_micros(), cost, sent_at, latest)))
            }).transpose()?.flatten();
            if physical_receipt.as_ref().is_some_and(|(receipt, cost, _, _)| {
                cost.and_then(|cost| u64::try_from(cost).ok()) != Some(*receipt)
            }) {
                // An optional local zero or a superseded receipt is not a new
                // public charge. The committed ledger remains authoritative.
                return Ok(group.accepted(id));
            }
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
            if let Some(previous) = settled_before.or(reported_before)
                && billing::reported_cost_usd(&record).is_some()
                && !(spent_after > spent_before && spent_after > limit)
            {
                let actual: i64 = if let Some((_, Some(actual), _, _)) = physical_receipt.as_ref() {
                    *actual
                } else {
                    tx.query_row(
                        "SELECT reported_cost_micros FROM attempts WHERE work_id=? AND attempt=?",
                        params![record.work_id.to_string(), record.attempt],
                        |row| row.get(0),
                    )?
                };
                if reported_before.is_none() || actual != previous {
                    group.push(tx,envelope(id,Actor::System,vec![Recipient::Me],
                        EnvelopePayload::SystemNotice(SystemNotice {
                            code: Text::diagnostic(billing::COST_CORRECTION_NOTICE_CODE),
                            text: Text::diagnostic(billing::cost_correction_notice_text(record.work_id,previous,actual,reported_before.is_none())),
                            work_id:Some(record.work_id),debate_id:record.debate_id,case_id:record.case_id,contest_id:record.contest_id,
                        })))?;
                }
            }
            let updates_logical_proof = physical_receipt.as_ref().is_none_or(|(_, _, _, latest)| *latest);
            let mut record = if let Some((_, _, sent_at, _)) = physical_receipt {
                let mut record = record;
                if let Some(sent_at) = sent_at {
                    record.started_at = sent_at.parse().map_err(|_| StoreError::Unavailable)?;
                }
                let source = physical.as_ref().ok_or(StoreError::Unavailable)?;
                record.provider_metadata.insert(billing::NATIVE_SEND_START_ID_KEY.into(), serde_json::json!(source.id));
                record.estimated_cost_usd = None;
                record
            } else {
                stored_usage(tx, record)?
            };
            let current = squad_store::work::record(tx, record.work_id)?;
            let current_epoch:bool=tx.query_row("SELECT epoch=? FROM room_meta",[epoch as i64],|r|r.get(0))?;
            if !current_epoch || current.is_none() {
                // Late billing survives Clear/deletion, but visible result text
                // must never resurrect a cleared conversational answer.
                for key in ["providerResult","providerTerminalResponse","resultUnknownCause"] { record.provider_metadata.remove(key); }
            }
            if updates_logical_proof && current_epoch && current.is_some()
                && let Some(proof) = private_response_proof(&record)? {
                let path = format!("$.privateAttemptResults.attempt{}", record.attempt);
                tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,?,json(?)) WHERE work_id=? AND epoch=?",params![path,proof.to_string(),record.work_id.to_string(),epoch as i64])?;
            }
            if updates_logical_proof && current_epoch && let Some(current)=current
                && current.status == WorkStatus::Running && current.attempt == record.attempt {
                if record.provider_metadata.get("resultUnknown") == Some(&serde_json::Value::Bool(true)) {
                    let mut work = squad_store::work::template(tx, record.work_id)?.ok_or(StoreError::Unavailable)?.0;
                    work.attempt = record.attempt;
                    let code=record.provider_metadata.get("resultUnknownCode").cloned().map(serde_json::from_value::<ErrorCode>).transpose()?.unwrap_or(ErrorCode::PROVIDER_ERROR);
                    let mut cause = error(code, "The provider outcome is unknown because the stream ended without a committed local result");
                    cause.provider_message = record.provider_metadata.get("resultUnknownCause").and_then(serde_json::Value::as_str).map(str::to_owned);
                    live_unknown(tx, group, id, &work, cause)?;
                } else if record.provider_metadata.get("providerResult").is_some_and(|v|v.get("content").is_some_and(serde_json::Value::is_string) && v.get("finishReason").is_some_and(serde_json::Value::is_string))
                    || record.provider_metadata.get("providerTerminalResponse").is_some_and(|v|v.get("error").is_some_and(serde_json::Value::is_string))
                    || (record.provider_metadata.get("knownUnsent") == Some(&serde_json::Value::Bool(true)) && record.ended_at.is_some() && record.usage.as_ref().is_some_and(|u| u.input_tokens == 0 && u.output_tokens == 0 && u.cost_usd == Some(0.0))) {
                    tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.knownResponseAttempt',?) WHERE work_id=?",params![record.attempt,record.work_id.to_string()])?;
                }
            }
            // Raw terminal text is private attempt proof, not a public usage
            // diagnostic. An authorized Result publishes only accepted content.
            record.provider_metadata.remove("providerResult");
            record.provider_metadata.remove("providerTerminalResponse");
            // Cancellation can arrive after an executor submits Account for its
            // unsent preparation. An empty provisional attempt is not a public
            // report of an unknown provider outcome.
            if record.outcome != UsageOutcome::Unknown || unsent_native_status(tx, &record)?.is_none() {
                group.push(
                    tx,
                    envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::UsageRecord(record.clone())),
                )?;
            }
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

/// Total UTF-8 bytes retained across terminal raw-text fields per attempt.
const PRIVATE_RESULT_TEXT_BYTES: usize = 4096;

fn private_response_proof(record: &UsageRecord) -> Result<Option<serde_json::Value>> {
    fn prefix(text: &str, maximum: usize) -> &str {
        let mut end = text.len().min(maximum);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        &text[..end]
    }
    fn bounded(text: &str, remaining: &mut usize) -> Result<serde_json::Value> {
        let retained = prefix(text, *remaining);
        *remaining -= retained.len();
        Ok(serde_json::json!({
            "prefix":retained,"bytes":text.len(),"digest":squad_store::commit::digest(&text)?,
            "truncated":retained.len()!=text.len()
        }))
    }
    let completed = record
        .provider_metadata
        .get("providerResult")
        .filter(|value| value["content"].is_string() && value["finishReason"].is_string());
    let rejected = record
        .provider_metadata
        .get("providerTerminalResponse")
        .filter(|value| value["error"].is_string());
    if completed.is_none() && rejected.is_none() {
        return Ok(None);
    }
    let mut remaining = PRIVATE_RESULT_TEXT_BYTES;
    let mut proof = serde_json::json!({
        "attempt":record.attempt,"outcome":record.outcome,"model":prefix(record.model.as_str(),256),
        "modelDeclined":record.provider_metadata.get("modelDeclined").and_then(serde_json::Value::as_bool),
        "providerRequestId":record.provider_request_id.as_deref().map(|value|prefix(value,256)),
        "responseModel":record.response_model.as_ref().map(|value|prefix(value.as_str(),256)),
        "usage":record.usage
    });
    if let Some(value) = completed {
        proof["providerResult"] = serde_json::json!({
            "finishReason":prefix(value["finishReason"].as_str().expect("checked"),32),
            "content":bounded(value["content"].as_str().expect("checked"), &mut remaining)?
        });
    }
    if let Some(value) = rejected {
        proof["providerTerminalResponse"] = serde_json::json!({
            "status":value["status"].as_u64(),
            "kind":value["kind"].as_str().map(|kind|prefix(kind,128)),
            "error":bounded(value["error"].as_str().expect("checked"), &mut remaining)?
        });
    }
    Ok(Some(proof))
}

fn known_response(db: &rusqlite::Connection, work: &Work) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE work_id=?1 AND json_extract(scheduling_meta,'$.knownResponseAttempt')=?2) OR EXISTS(SELECT 1 FROM judge_repairs WHERE work_id=?1 AND attempt=?2+1) OR EXISTS(SELECT 1 FROM mode_repairs WHERE work_id=?1 AND attempt=?2+1)",params![work.work_id.to_string(),work.attempt],|r|r.get(0))?)
}

/// Local-sounding codes (worker fault, feed closed, storage) that arrive after a
/// request durably started are reported as a provider error: nothing proves no
/// call was made, so the public text must say the charge is unknown.
pub(crate) fn unknown_outcome_code(code: ErrorCode) -> ErrorCode {
    if matches!(
        code,
        ErrorCode::INTERNAL_ERROR
            | ErrorCode::NOT_READY
            | ErrorCode::UNAVAILABLE
            | ErrorCode::STORAGE_LIMIT
            | ErrorCode::DATA_DIR_NOT_WRITABLE
    ) {
        ErrorCode::PROVIDER_ERROR
    } else {
        code
    }
}

fn live_unknown(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    work: &Work,
    mut failure: ErrorPayload,
) -> Result<ErrorPayload> {
    failure.work_id = Some(work.work_id);
    failure.contest_id = work.contest_id;
    failure.case_id = work.case_id;
    failure.debate_id = work.debate_id;
    failure.retryable = false;
    failure.retry_action = None;
    // The request may have reached the provider, so a local-sounding code
    // (worker fault, feed closed, storage) must not tell the user nothing was
    // started or charged. The outcome is unknown: report it as a provider error.
    failure.code = unknown_outcome_code(failure.code);
    failure.text = Text::diagnostic(format!(
        "{} This request durably started, but no local result was committed. Its result and possible charge are unknown. It will not be submitted again automatically; saved answers and unresolved charges are retained. Waiting can resolve billing, not retrieve an unsaved answer. Stop before reviewing a fresh request and its price.",
        failure.text.as_str()
    ));
    failure.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "Enter".into(),
                label:
                    "Keep saved results; return without another request (recommended, $0 new spend)"
                        .into(),
                selected: true,
                action: RecoveryAction::Cancel,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "m".into(),
                label: "After Stop: choose models, then submit a fresh request for price review"
                    .into(),
                selected: false,
                action: RecoveryAction::Models,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "s".into(),
                label: "Stop this saved run; keep answers and charges".into(),
                selected: false,
                action: RecoveryAction::Submit,
                draft: Some("/stop".into()),
            },
        ],
        details: serde_json::json!({"resultUnknown":true,"automaticResubmission":false}),
    });
    tx.execute("UPDATE work SET status='failed',runnable=0,lease_owner=NULL,lease_until=NULL,lease_fence=lease_fence+1,execution_deadline=NULL,error_json=?,scheduling_meta=json_set(scheduling_meta,'$.resultUnknown',json('true')) WHERE work_id=?",params![serde_json::to_string(&failure)?,work.work_id.to_string()])?;
    super::recovery::settle_unknown(tx, group, id, work.work_id)?;
    Ok(failure)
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
        // A failed accounting snapshot is not by itself a saved provider
        // result. Only known-unsent/terminal-response or committed repair facts
        // can authorize another attempt; live transport loss never can.
        let (legacy_start, managed, physical_send): (bool, bool, bool) = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=?1 AND attempt=?2),
                    EXISTS(SELECT 1 FROM work WHERE work_id=?1 AND json_type(scheduling_meta,?3)='object'),
                    EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=?1
                           AND generation_attempt=?2 AND state IN ('sending','unknown','settled'))",
            params![work_id.to_string(), attempt, format!("$.nativeGenerations.\"{attempt}\"")],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        let may_have_sent = if managed {
            !squad_store::accounting::generation_is_known_unsent(tx, work_id, attempt)? && physical_send
        } else {
            legacy_start
        };
        let explicit_response=failure.provider_status.is_some();
        if explicit_response {
            // A definitive HTTP rejection is itself a terminal local response;
            // persist its typed status and exact sanitized cause before retry.
            tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.knownResponseAttempt',?,'$.knownProviderRejection',json(?)) WHERE work_id=?",params![attempt,serde_json::to_string(&failure)?,work_id.to_string()])?;
        }
        let committed_repair=repair.as_ref().is_some_and(|r|r.attempt==attempt+1 && !r.rejected_output.is_empty());
        if may_have_sent && !known_response(tx,&work)? && !explicit_response && !committed_repair && !squad_protocol::free_quota::is_allowance_refusal(&failure) {
            live_unknown(tx,group,id,&work,failure)?;
            return Ok(group.accepted(id));
        }
        if managed && !may_have_sent && !explicit_response && failure.code == ErrorCode::COST_UNKNOWN {
            // Local admission refusals need review. Do not rewrite their cause
            // as an unknown outcome or send them into provider retry policy.
            terminal(tx, group, id, &work, failure)?;
            return Ok(group.accepted(id));
        }
        if managed && !may_have_sent && work.contest_id.is_some() && failure.code == ErrorCode::CONTEST_BUSY {
            // The final send gate found the contest paused. Keep the public
            // cause and return the unsent hold instead of scheduling a retry.
            failure.retryable = false;
            failure.retry_action = None;
            terminal(tx, group, id, &work, failure)?;
            return Ok(group.accepted(id));
        }
        if work.kind == WorkKind::JudgeTournament
            && matches!(failure.code, ErrorCode::DAILY_MAX_REACHED | ErrorCode::COST_EXCEEDED_APPROVAL) {
            failure.retryable = false;
            failure.retry_action = None;
            terminal(tx, group, id, &work, failure)?;
            super::picks::refresh(tx, group, id)?;
            return Ok(group.accepted(id));
        }
        failure = super::quota_pause::normalize(&failure, group.accepted_at);
        if squad_protocol::free_quota::reset_at(&failure, group.accepted_at.timestamp_millis()).is_some() {
            failure.retryable = false;
            failure.retry_action = None;
            if super::failover::try_next(tx, group, id, &work, &failure)? { return Ok(group.accepted(id)); }
            terminal(tx, group, id, &work, failure)?;
            return Ok(group.accepted(id));
        }
        if work.kind == WorkKind::Reply && work.round.is_some() && failure.code == ErrorCode::MODE_INVALID_OUTPUT
            && failure.recovery.as_ref().is_some_and(|r|r.details["boundedReminderExhausted"] == true) {
            terminal(tx,group,id,&work,failure)?;
            super::tournaments::publish_forfeit(tx,group,id,&work)?;
            super::picks::refresh(tx,group,id)?;
            return Ok(group.accepted(id));
        }
        // Request rejections cannot succeed unchanged. An executor may admit
        // a genuinely smaller input before reporting failure; never requeue it here.
        if matches!(failure.provider_status, Some(400 | 404 | 413 | 422)) || failure.code == ErrorCode::CONTEXT_TOO_LARGE {
            failure.retryable = false;
            failure.retry_action = None;
            if super::failover::try_next(tx, group, id, &work, &failure)? { return Ok(group.accepted(id)); }
            terminal(tx, group, id, &work, failure)?;
            super::tournaments::publish_forfeit(tx, group, id, &work)?;
            super::picks::refresh(tx,group,id)?;
            return Ok(group.accepted(id));
        }
        // The native sender owns the complete physical 429 retry budget.
        // Only a fully rejected generation can hand off to a different model.
        if failure.provider_status == Some(429) {
            let native_send: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM admission_starts WHERE generation_work_id=? AND generation_attempt=? AND state<>'abandoned')",
                params![work_id.to_string(), attempt],
                |row| row.get(0),
            )?;
            if native_send {
                if work.kind != WorkKind::BlowItUpRule
                    && squad_store::accounting::generation_zero_exhausted(tx, work_id)?
                    && super::failover::try_next(tx, group, id, &work, &failure)?
                {
                    return Ok(group.accepted(id));
                }
                terminal(tx,group,id,&work,failure)?;
                super::tournaments::publish_forfeit(tx,group,id,&work)?;
                super::picks::refresh(tx,group,id)?;
                return Ok(group.accepted(id));
            }
        }
        if (failure.provider_status == Some(429) || failure.code == ErrorCode::PROVIDER_TIMEOUT)
            && super::failover::try_next(tx, group, id, &work, &failure)? {
            return Ok(group.accepted(id));
        }
        let repair_used: bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM judge_repairs WHERE work_id=?1 UNION ALL SELECT 1 FROM mode_repairs WHERE work_id=?1)",[work_id.to_string()],|r|r.get(0))?;
        let failure_class=if matches!(failure.code,ErrorCode::JUDGE_INVALID_VERDICT|ErrorCode::JUDGE_INVALID_MODE_OUTPUT|ErrorCode::MODE_INVALID_OUTPUT) { crate::orchestrator::types::FailureClass::InvalidOutput } else if failure.code==ErrorCode::PROVIDER_TIMEOUT { crate::orchestrator::types::FailureClass::Timeout } else { crate::orchestrator::types::FailureClass::Transport };
        // Judge transport/deadline failures are terminal; only invalid output
        // receives a repair attempt. The shared policy still chooses the outcome.
        let budget=if work.kind == WorkKind::BlowItUpRule {
            let ordinal:u32=tx.query_row("SELECT ordinal FROM contest_steps WHERE step_id=?",[work.step_id.ok_or(StoreError::Unavailable)?.to_string()],|r|r.get(0))?;
            if ordinal==4 {1}else{2}
        } else if matches!(work.kind,WorkKind::Judge|WorkKind::JudgeRound|WorkKind::SurveyExtract|WorkKind::SurveyReport) && failure_class!=crate::orchestrator::types::FailureClass::InvalidOutput { attempt as u8 } else {crate::orchestrator::rounds::attempt_limit(&work.kind)};
        let decision=if work.kind==WorkKind::JudgeTournament && attempt<u32::from(constants::attempt_limit(&work.kind)) { crate::orchestrator::types::AttemptDecision::Retry{work_id,next_attempt:attempt+1,repair:failure_class==crate::orchestrator::types::FailureClass::InvalidOutput} } else { crate::orchestrator::rounds::failure_policy(work_id,&work.kind,attempt,budget,repair_used,failure_class) };
        if failure.code == ErrorCode::PROVIDER_TIMEOUT && failure.provider_message.is_some()
            && matches!(decision, crate::orchestrator::types::AttemptDecision::Retry { repair: false, .. }) {
            group.push(tx, envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("PROVIDER_RETRY").expect("notice code"),
                text: Text::new(format!("{}; retrying (attempt {}).", failure.text.as_str().trim_end_matches('.'), attempt + 1)).map_err(|_| StoreError::Unavailable)?,
                work_id: Some(work_id), debate_id: work.debate_id, case_id: work.case_id, contest_id: work.contest_id,
            })))?;
        }
        if work.kind.new_mode_kind().is_some()
            && let crate::orchestrator::types::AttemptDecision::Retry {repair: needs_repair,..}=decision {
                if needs_repair {
                    let repair=repair.ok_or(StoreError::Domain(ErrorCode::INVALID_STATE_TRANSITION,"Invalid mode output requires repair diagnostics"))?;
                    let started:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND epoch=?)",params![work_id.to_string(),attempt,epoch as i64],|r|r.get(0))?;
                    if !started || repair_used || repair.attempt!=attempt+1 {return Err(super::authorization::forbidden());}
                    squad_store::judge_repairs::save_mode(tx,&work,&repair)?;
                } else if repair.is_some() {return Err(super::authorization::forbidden());}
                tx.execute("UPDATE work SET status='queued',lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL,execution_deadline=NULL WHERE work_id=?",[work_id.to_string()])?;
                return Ok(group.accepted(id));
        }
        if work.kind.census_composition().is_some() && attempt < u32::from(constants::attempt_limit(&work.kind)) && !(work.kind.census_judge() && repair_used && failure.code==ErrorCode::JUDGE_INVALID_MODE_OUTPUT) {
            if let Some(repair)=repair {
                if !work.kind.census_judge() || repair.attempt!=attempt+1 || failure.code!=ErrorCode::JUDGE_INVALID_MODE_OUTPUT {return Err(super::authorization::forbidden());}
                tx.execute("UPDATE work SET attempt=? WHERE work_id=?",params![repair.attempt,work_id.to_string()])?;
                squad_store::judge_repairs::save(tx,work_id,work.case_id.ok_or(StoreError::Unavailable)?,&repair)?;
                tx.execute("UPDATE work SET attempt=? WHERE work_id=?",params![attempt,work_id.to_string()])?;
            }
            tx.execute("UPDATE work SET status='queued',lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL WHERE work_id=?",[work_id.to_string()])?;
            return Ok(group.accepted(id));
        }
        // The participant ruling has a one-attempt budget. An invalid
        // response still completes that slot so the contest can publish Unruled.
        let repair = if work.kind == WorkKind::BlowItUpRule && budget == 1 {
            None
        } else {
            repair
        };
        if let Some(mut repair) = repair {
            if work.kind==WorkKind::JudgeTournament {
                let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'",[work.contest_id.ok_or(StoreError::Unavailable)?.to_string()],|r|r.get(0))?;
                let value:serde_json::Value=serde_json::from_str(&raw)?;let tokens:Vec<String>=serde_json::from_value(value["tokens"].clone())?;
                repair.rejected_output=crate::orchestrator::tournament::redact(&repair.rejected_output,&tokens);
                if super::bounds::json_text(&repair.rejected_output) > u64::from(constants::FINAL_JUDGE_VISIBLE_TOKENS) * super::bounds::OUTPUT_BYTES_PER_TOKEN {
                    repair.rejected_output = "Previous output exceeded the repair evidence allowance. Return a fresh complete ranking.".into();
                }
                if serde_json::to_string(&repair.validation_errors)?.len() > 1024 {
                    repair.validation_errors = vec!["Ranking failed validation. Follow the supplied schema and include every label exactly once.".into()];
                }
            }

            if !matches!(decision, crate::orchestrator::types::AttemptDecision::Retry { repair: true, .. }) { return Err(super::authorization::forbidden()); }
            let limit = u32::from(constants::attempt_limit(&work.kind));
            if !matches!(owner, ExecutorKey::Case(_)) || !matches!(work.kind, WorkKind::Judge | WorkKind::JudgeRound | WorkKind::JudgeTournament | WorkKind::CrosscheckGoal | WorkKind::CrosscheckNormalize | WorkKind::CrosscheckRule | WorkKind::SurveyExtract | WorkKind::SurveyReport | WorkKind::ProbeReport) || !matches!(failure.code,ErrorCode::JUDGE_INVALID_VERDICT|ErrorCode::JUDGE_INVALID_MODE_OUTPUT) || repair.attempt != attempt + 1 || attempt >= limit {
                return Err(super::authorization::forbidden());
            }
            let started:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND epoch=?)",params![work_id.to_string(),attempt,epoch as i64],|r|r.get(0))?;
            if !started { return Err(StoreError::Domain(ErrorCode::INVALID_STATE_TRANSITION,"Repair requires a durable provider start")); }
            // Consume the old attempt and authorize the repair atomically. Its
            // rejected body lives exclusively in this private table.
            tx.execute("UPDATE work SET status='queued',attempt=?,lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL,execution_deadline=CASE WHEN kind LIKE 'probe.%' OR kind LIKE 'grill.%' THEN NULL ELSE execution_deadline END WHERE work_id=?", params![repair.attempt, work_id.to_string()])?;
            squad_store::judge_repairs::save(tx, work_id, work.case_id.ok_or(StoreError::Unavailable)?, &repair)?;
            // claim() increments attempt, so retain the consumed attempt count.
            tx.execute("UPDATE work SET attempt=? WHERE work_id=?", params![attempt, work_id.to_string()])?;
            return Ok(group.accepted(id));
        }
        if work.contest_id.is_some() && matches!(decision, crate::orchestrator::types::AttemptDecision::Retry { repair: false, .. }) {
            tx.execute("UPDATE work SET status='queued',lease_fence=lease_fence+1,lease_owner=NULL,lease_until=NULL,execution_deadline=CASE WHEN kind LIKE 'probe.%' OR kind LIKE 'grill.%' THEN NULL ELSE execution_deadline END WHERE work_id=?",[work_id.to_string()])?;
            return Ok(group.accepted(id));
        }
        if super::failover::try_next(tx, group, id, &work, &failure)? {
            return Ok(group.accepted(id));
        }
        let stops_contest = matches!(failure.code, ErrorCode::DAILY_MAX_REACHED | ErrorCode::COST_EXCEEDED_APPROVAL);
        terminal(tx, group, id, &work, failure)?;
        if !stops_contest {
            super::tournaments::publish_forfeit(tx, group, id, &work)?;
        }
        super::picks::refresh(tx,group,id)?;
        Ok(group.accepted(id))
    })
}

pub fn start(
    store: &Store,
    owner: ExecutorKey,
    work_id: WorkId,
    attempt: u32,
    fence: u64,
    input_tokens: Option<u64>,
    max: i64,
) -> Result<CommitOutcome> {
    start_with_budget(
        store,
        owner,
        work_id,
        attempt,
        fence,
        StartBudget {
            input_tokens,
            max,
            day: None,
        },
    )
}

pub(crate) struct StartBudget {
    pub input_tokens: Option<u64>,
    pub max: i64,
    pub day: Option<String>,
}

pub(crate) fn start_with_budget(
    store: &Store,
    owner: ExecutorKey,
    work_id: WorkId,
    attempt: u32,
    fence: u64,
    budget: StartBudget,
) -> Result<CommitOutcome> {
    let StartBudget {
        input_tokens,
        max,
        day,
    } = budget;
    let id = EventId::new();
    store.commit(id, serde_json::to_string(&owner)?, squad_store::commit::digest(&(work_id, attempt, fence))?, move |tx, group| {
        let epoch: i64 = tx.query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))?;
        let mut record = squad_store::work::record(tx, work_id)?.ok_or(StoreError::Unavailable)?;
        // A completed tournament answer needs time to request its one reminder
        // and to commit the retained answer even if reminder admission is refused.
        // Extend before checking the old execution deadline; lease, owner, epoch
        // and fence checks still apply, and a failed check rolls this back.
        let reminder = attempt == 2 && record.attempt == 1
            && tx.query_row("SELECT EXISTS(SELECT 1 FROM work w JOIN attempts a ON a.work_id=w.work_id AND a.attempt=1 WHERE w.work_id=? AND ((w.kind IN ('reply','negative_nancy.attack') AND w.contest_id IS NOT NULL AND w.round IS NOT NULL) OR (w.kind='reply' AND w.context_id LIKE 'followup:%')) AND a.ended_at IS NOT NULL AND a.outcome='completed')", [work_id.to_string()], |r| r.get::<_, bool>(0))?;
        if reminder {
            let work = squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?.0;
            let ms = squad_agents::agents::tournament::generation_timeout_ms(work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS));
            record.deadline = Some(group.accepted_at + chrono::Duration::milliseconds(ms as i64));
            tx.execute("UPDATE work SET execution_deadline=? WHERE work_id=?", params![record.deadline.map(|d| d.to_rfc3339()), work_id.to_string()])?;
        }
        let mut work = squad_store::work::check_fence(tx, work_id, &owner, record.attempt, fence, epoch as u64, group.accepted_at)?;
        // Crosscheck may wait on a daily quota barrier for hours. Its execution
        // allowance starts with the provider attempt, not queue allocation.
        if work.kind.is_crosscheck() && record.deadline.is_none() {
            let ms = if work.kind.is_crosscheck_judge() { 300_000 } else { 180_000 };
            let deadline = crate::orchestrator::rounds::checked_deadline(group.accepted_at, ms)?;
            tx.execute("UPDATE work SET execution_deadline=? WHERE work_id=?", params![deadline.to_rfc3339(), work_id.to_string()])?;
            record.deadline = Some(deadline);
        }
        if let Some(error)=super::recovery::unknown_result_refusal(tx,work_id,Some(attempt))? {
            return Ok(RequestResult::Rejected {request_id:id,error});
        }
        if work.kind == WorkKind::DebateTurn
            && let Some(debate) = work.debate_id
            && squad_store::contests::debate(tx, debate)?.state.is_terminal()
        {
            super::stop::cancel_work(tx, group, id, vec![work_id.to_string()])?;
            let mut failure = error(ErrorCode::WORK_CANCELLED, "The debate has ended; the saved turn and any outstanding charge are kept.");
            failure.work_id = Some(work_id);
            failure.debate_id = Some(debate);
            failure.contest_id = work.contest_id;
            return Ok(RequestResult::Rejected {request_id:id,error:failure});
        }
        let original_attempt = work.attempt;
        if attempt != work.attempt {
            // Completed replies may advance only for the single tournament reminder.
            let prior_ended: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND ended_at IS NOT NULL AND outcome='failed')", params![work_id.to_string(), work.attempt], |r| r.get(0))?;
            if !matches!(work.kind, WorkKind::Reply|WorkKind::NegativeNancyAttack) || attempt != work.attempt + 1 || attempt > u32::from(constants::REPLY_ATTEMPTS) || !(prior_ended || reminder) {
                return Err(StoreError::Domain(ErrorCode::STALE_WORK_ATTEMPT, "Unauthorized attempt"));
            }
        }
            if attempt != work.attempt && !known_response(tx,&work)? {
                let refusal=live_unknown(tx,group,id,&work,error(ErrorCode::PROVIDER_ERROR,"The previous provider attempt has no committed local result"))?;
                return Ok(RequestResult::Rejected {request_id:id,error:refusal});
            }
        if let Some(error) = super::quota_limits::hold_before_start(tx, group, id, &work, attempt)? { return Ok(RequestResult::Rejected { request_id: id, error }); }
        if attempt != work.attempt {
            tx.execute("UPDATE work SET attempt=? WHERE work_id=?", params![attempt, work_id.to_string()])?;
            work.attempt = attempt;
        }
        if matches!(work.kind,WorkKind::NegativeNancyAttack|WorkKind::NegativeNancyRevision) || work.kind==WorkKind::JudgeTournament || (work.kind==WorkKind::Reply && work.round.is_some()) {
            let ms=if work.kind==WorkKind::JudgeTournament {constants::TOURNAMENT_JUDGE_DEADLINE_MS}else{squad_agents::agents::tournament::generation_timeout_ms(work.max_output_tokens.unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS))};
            let deadline=record.deadline.unwrap_or(group.accepted_at+chrono::Duration::milliseconds(ms as i64));
            tx.execute("UPDATE work SET execution_deadline=COALESCE(execution_deadline,?) WHERE work_id=?",params![deadline.to_rfc3339(),work_id.to_string()])?;record.deadline=Some(deadline);
        }
        let (_, binding) = squad_store::work::template(tx, work_id)?.ok_or(StoreError::Unavailable)?;
        let mut grant = ExecutionGrant { price_ceiling: None, binding, work, owner, fence, epoch: epoch as u64, lease_until: record.lease_until.ok_or(StoreError::Unavailable)?, deadline: record.deadline };
        let day = day.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
        let already_started: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=?)", params![work_id.to_string(), attempt], |row| row.get(0))?;
        let owned_runtime: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM admission_runs WHERE run_id=?)",
            [crate::runtime::NATIVE_RUN_ID],
            |row| row.get(0),
        )?;
        let start = if owned_runtime {
            crate::admission::prepare_native_generation_in(tx, &mut grant, group.accepted_at, &day, input_tokens, max).map(|_| ())
        } else {
            // Direct router callers have no installed native sender.
            squad_store::accounting::start_budgeted(tx, &mut grant, group.accepted_at, &day, input_tokens, max)
        }.and_then(|()| freeze_attempt_price(tx, &mut grant, input_tokens, already_started));
        match start {
            Ok(()) => {
                if !already_started { tx.execute("UPDATE work SET scheduling_meta=json_remove(scheduling_meta,'$.knownResponseAttempt') WHERE work_id=?",[work_id.to_string()])?; }
                super::quota_limits::publish_resumed_start(tx, group, id, &grant.work, already_started)?;
                Ok(RequestResult::Internal(InternalResult::Started(grant)))
            },
            Err(refusal) if refusal.domain_code().is_some() => {
                let code = refusal.domain_code().expect("matched domain refusal");
                let text = refusal.to_string();
                let mut failure = error(code, text);
                failure.work_id = Some(work_id);
                if reminder {
                    // Admission failed before a call. Keep the first completed answer runnable.
                    tx.execute("UPDATE work SET attempt=? WHERE work_id=?", params![original_attempt, work_id.to_string()])?;
                } else {
                    terminal(tx, group, id, &grant.work, failure.clone())?;
                }
                Ok(RequestResult::Rejected { request_id: id, error: failure })
            },
            Err(e) => Err(e),
        }
    })
}

/// Publish the merged durable snapshot, so a result with omitted usage or an
/// older pending snapshot cannot regress an already reconciled usage event.
pub fn stored_usage(db: &rusqlite::Connection, mut record: UsageRecord) -> Result<UsageRecord> {
    let (usage,provider,response,outcome,ended): (Option<String>,Option<String>,Option<String>,String,Option<String>)=db.query_row(
        "SELECT usage_json,provider_request_id,response_model,outcome,ended_at FROM attempts WHERE work_id=? AND attempt=?",
        params![record.work_id.to_string(),record.attempt],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
    )?;
    record.usage = usage.map(|json| serde_json::from_str(&json)).transpose()?;
    record.provider_request_id = provider;
    record.response_model = response
        .map(Text::new)
        .transpose()
        .map_err(|_| StoreError::Unavailable)?;
    record.outcome = serde_json::from_value(serde_json::Value::String(outcome))?;
    record.ended_at = ended
        .map(|value| value.parse())
        .transpose()
        .map_err(|_| StoreError::Unavailable)?;
    if record.outcome == UsageOutcome::Unknown
        && unsent_native_status(db, &record)?.as_deref() == Some("cancelled")
    {
        record.outcome = UsageOutcome::Cancelled;
        record.usage = Some(Usage {
            input_tokens: 0,
            output_tokens: 0,
            cost_usd: Some(0.0),
        });
        record.estimated_cost_usd = None;
    }
    Ok(record)
}

/// A prepared native attempt with no wire exposure is not an unknown charge.
fn unsent_native_status(db: &rusqlite::Connection, record: &UsageRecord) -> Result<Option<String>> {
    use rusqlite::OptionalExtension;
    Ok(db
        .query_row(
            "SELECT w.status FROM attempts a JOIN work w USING(work_id)
             WHERE a.work_id=?1 AND a.attempt=?2 AND w.attempt=a.attempt
               AND w.provider_may_have_started=0
               AND json_type(w.scheduling_meta,'$.nativeGenerations.'||a.attempt)='object'
               AND COALESCE(json_extract(w.scheduling_meta,'$.resultUnknown'),0)=0
               AND a.unresolved=0 AND a.provider_request_id IS NULL
               AND a.reported_cost_micros IS NULL AND a.settled_cost_micros IS NULL
               AND NOT EXISTS(SELECT 1 FROM admission_starts s
                 WHERE s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt
                   AND (s.state IN ('sending','unknown','settled')
                        OR s.sent_at IS NOT NULL OR s.provider_request_id IS NOT NULL))",
            params![record.work_id.to_string(), record.attempt],
            |row| row.get(0),
        )
        .optional()?)
}

/// Frozen candidate execution is deliberately separate from every prompt adapter.
pub fn executor_call(
    grant: &ExecutionGrant,
    prompt: &str,
    input: &str,
    published_output_limit: u32,
    supports_reasoning: bool,
    supports_structured_output: bool,
) -> std::result::Result<
    squad_agents::openrouter::ChatRequest,
    squad_agents::openrouter::TransportError,
> {
    squad_agents::agents::bare_executor_request(
        grant,
        prompt,
        input,
        published_output_limit,
        supports_reasoning,
        supports_structured_output,
    )
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutorCallFailure {
    Retry { next_attempt: u32 },
    Missing,
}
pub fn executor_call_failure(attempt: u32) -> ExecutorCallFailure {
    if attempt == 1 {
        ExecutorCallFailure::Retry { next_attempt: 2 }
    } else {
        ExecutorCallFailure::Missing
    }
}

/// Persist actual cooldown time as a bounded, per-attempt deadline extension.
#[allow(clippy::too_many_arguments)]
pub fn credit_rate_limit_wait(
    store: &Store,
    owner: ExecutorKey,
    work_id: WorkId,
    attempt: u32,
    fence: u64,
    epoch: u64,
    waited_ms: u64,
) -> Result<CommitOutcome> {
    let id = EventId::new();
    let digest = squad_store::commit::digest(&(work_id, attempt, fence, epoch, waited_ms))?;
    store.commit(id, serde_json::to_string(&owner)?, digest, move |tx, group| {
        let work = squad_store::work::check_fence(tx, work_id, &owner, attempt, fence, epoch, group.accepted_at)?;
        let started: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM attempts WHERE work_id=? AND attempt=? AND epoch=? AND ended_at IS NULL)", params![work_id.to_string(), attempt, epoch as i64], |r| r.get(0))?;
        if !matches!(work.kind,WorkKind::Reply|WorkKind::NegativeNancyAttack|WorkKind::NegativeNancyRevision) || work.contest_id.is_none() || work.round.is_none() || !started {
            return Err(super::authorization::forbidden());
        }
        let (deadline, prior): (String, u32) = tx.query_row(
            "SELECT execution_deadline,CASE WHEN json_extract(scheduling_meta,'$.tournamentWaitAttempt')=? THEN COALESCE(json_extract(scheduling_meta,'$.tournamentWaitMs'),0) ELSE 0 END FROM work WHERE work_id=?",
            params![attempt, work_id.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))?;
        let credited = (waited_ms.min(constants::TOURNAMENT_WAIT_CREDIT_MS) as u32).max(prior);
        let deadline: DateTime = deadline.parse().map_err(|_| StoreError::Unavailable)?;
        let deadline = crate::orchestrator::rounds::checked_deadline(deadline, u64::from(credited - prior))?;
        tx.execute("UPDATE work SET execution_deadline=?,scheduling_meta=json_set(scheduling_meta,'$.tournamentWaitAttempt',?,'$.tournamentWaitMs',?) WHERE work_id=?", params![deadline.to_rfc3339(), attempt, credited, work_id.to_string()])?;
        Ok(group.accepted(id))
    })
}

/// A repeated start reuses the funded attempt's ceiling, never a later catalogue.
fn freeze_attempt_price(
    tx: &rusqlite::Transaction<'_>,
    grant: &mut ExecutionGrant,
    input: Option<u64>,
    started: bool,
) -> Result<()> {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Frozen {
        model: String,
        input: Option<u64>,
        output: Option<u32>,
        ceiling: serde_json::Value,
    }
    let unreviewed = || {
        StoreError::Domain(
            ErrorCode::COST_UNKNOWN,
            "This saved attempt has no matching verified price ceiling. Review a fresh attempt before spending; your work is kept.",
        )
    };
    let path = format!("$.attemptPriceCeilings.\"{}\"", grant.work.attempt);
    if started {
        let raw: Option<String> = tx.query_row(
            "SELECT json_extract(scheduling_meta,?) FROM work WHERE work_id=?",
            params![path, grant.work.work_id.to_string()],
            |row| row.get(0),
        )?;
        let frozen: Frozen =
            serde_json::from_str(&raw.ok_or_else(unreviewed)?).map_err(|_| unreviewed())?;
        if frozen.model != grant.binding.model.as_str()
            || frozen.input != input
            || !["prompt", "completion"].iter().all(|key| {
                frozen.ceiling[*key]
                    .as_f64()
                    .is_some_and(|n| n.is_finite() && n >= 0.0)
            })
            || frozen.ceiling["request"].as_f64() != Some(0.0)
        {
            return Err(unreviewed());
        }
        grant.work.max_output_tokens = frozen.output;
        grant.price_ceiling = Some(frozen.ceiling);
    } else {
        let raw: String = tx.query_row(
            "SELECT pricing_json FROM catalog WHERE slug=?",
            [grant.binding.model.as_str()],
            |row| row.get(0),
        )?;
        let pricing: serde_json::Value = serde_json::from_str(&raw)?;
        let ceiling = provider_price_ceiling(&pricing).ok_or_else(unreviewed)?;
        let frozen = Frozen {
            model: grant.binding.model.to_string(),
            input,
            output: grant.work.max_output_tokens,
            ceiling: ceiling.clone(),
        };
        tx.execute(
            "UPDATE work SET scheduling_meta=json_set(scheduling_meta,?,json(?)) WHERE work_id=?",
            params![
                path,
                serde_json::to_string(&frozen)?,
                grant.work.work_id.to_string()
            ],
        )?;
        grant.price_ceiling = Some(ceiling);
    }
    Ok(())
}

#[cfg(test)]
mod unknown_outcome_tests {
    use super::*;
    #[test]
    fn local_codes_after_a_started_request_become_provider_errors() {
        for code in [
            ErrorCode::INTERNAL_ERROR,
            ErrorCode::NOT_READY,
            ErrorCode::UNAVAILABLE,
            ErrorCode::STORAGE_LIMIT,
            ErrorCode::DATA_DIR_NOT_WRITABLE,
        ] {
            assert_eq!(unknown_outcome_code(code), ErrorCode::PROVIDER_ERROR);
        }
        assert_eq!(
            unknown_outcome_code(ErrorCode::PROVIDER_TIMEOUT),
            ErrorCode::PROVIDER_TIMEOUT
        );
    }
}
