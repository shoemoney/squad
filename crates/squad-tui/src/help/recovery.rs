//! Specific repair text for every protocol refusal. Matches are exhaustive.
use squad_protocol::ErrorCode;

pub const ERRORS: &[ErrorCode] = &[
    ErrorCode::INVALID_ENVELOPE,
    ErrorCode::UNSUPPORTED_VERSION,
    ErrorCode::NOT_READY,
    ErrorCode::INVALID_COMMAND,
    ErrorCode::COMMAND_NOT_IMPLEMENTED,
    ErrorCode::RECIPIENT_REQUIRED,
    ErrorCode::UNKNOWN_RECIPIENT,
    ErrorCode::MESSAGE_TOO_LARGE,
    ErrorCode::INVALID_REFERENCE,
    ErrorCode::JUDGE_QUOTE_REQUIRED,
    ErrorCode::ROOM_NOT_FOUND,
    ErrorCode::SESSION_NOT_FOUND,
    ErrorCode::ROOM_CLEARED,
    ErrorCode::PRODUCER_FORBIDDEN,
    ErrorCode::IDEMPOTENCY_CONFLICT,
    ErrorCode::CURSOR_EXPIRED,
    ErrorCode::CURSOR_INVALID,
    ErrorCode::CONFIG_INVALID,
    ErrorCode::CREDENTIALS_MISSING,
    ErrorCode::MODEL_CATALOG_UNAVAILABLE,
    ErrorCode::MODEL_UNAVAILABLE,
    ErrorCode::MODEL_PARAMETER_UNSUPPORTED,
    ErrorCode::AGENT_QUEUE_FULL,
    ErrorCode::CONTEXT_TOO_LARGE,
    ErrorCode::PROVIDER_TIMEOUT,
    ErrorCode::PROVIDER_NETWORK_ERROR,
    ErrorCode::PROVIDER_ERROR,
    ErrorCode::RATE_LIMITED,
    ErrorCode::DEBATE_SOURCE_MISSING,
    ErrorCode::DEBATE_TOPIC_MISMATCH,
    ErrorCode::DEBATE_BUSY,
    ErrorCode::DEBATE_NOT_FOUND,
    ErrorCode::DEBATE_PLAN_EXPIRED,
    ErrorCode::DEBATE_PLAN_STALE,
    ErrorCode::INVALID_STATE_TRANSITION,
    ErrorCode::JUDGE_INVALID_VERDICT,
    ErrorCode::CASE_NOT_FOUND,
    ErrorCode::CASE_REFERENCE_AMBIGUOUS,
    ErrorCode::REGEN_NOT_ALLOWED,
    ErrorCode::NOTHING_TO_STOP,
    ErrorCode::STALE_WORK_ATTEMPT,
    ErrorCode::WORK_CANCELLED,
    ErrorCode::COST_UNKNOWN,
    ErrorCode::COST_EXCEEDED_APPROVAL,
    ErrorCode::DAILY_MAX_REACHED,
    ErrorCode::STORAGE_LIMIT,
    ErrorCode::DATA_DIR_NOT_WRITABLE,
    ErrorCode::UNAVAILABLE,
    ErrorCode::INTERNAL_ERROR,
    ErrorCode::CONTEST_BUSY,
    ErrorCode::CONTEST_NOT_FOUND,
    ErrorCode::CONTEST_PLAN_EXPIRED,
    ErrorCode::CONTEST_PLAN_STALE,
    ErrorCode::CONTEST_PICK_INVALID,
    ErrorCode::CONTEST_NOT_ENOUGH_ANSWERS,
    ErrorCode::TOURNAMENT_ENTRANTS_REQUIRED,
    ErrorCode::JUDGE_INVALID_RANKING,
    ErrorCode::GRILL_SOURCE_MISSING,
    ErrorCode::GRILL_PARTICIPANTS_REQUIRED,
    ErrorCode::CENSUS_SOURCE_MISSING,
    ErrorCode::CENSUS_PARTICIPANTS_REQUIRED,
    ErrorCode::CROSSCHECK_SOURCE_MISSING,
    ErrorCode::CROSSCHECK_PARTICIPANTS_REQUIRED,
    ErrorCode::CROSSCHECK_ASSIGNMENT_INVALID,
    ErrorCode::CROSSCHECK_ACCEPTANCE_STALE,
    ErrorCode::SURVEY_SOURCE_MISSING,
    ErrorCode::SURVEY_PARTICIPANTS_REQUIRED,
    ErrorCode::PROBE_INPUT_REQUIRED,
    ErrorCode::PROBE_PARTICIPANTS_REQUIRED,
    ErrorCode::MODE_INVALID_OUTPUT,
    ErrorCode::JUDGE_INVALID_MODE_OUTPUT,
];

pub fn repair(code: ErrorCode) -> &'static str {
    use ErrorCode::*;
    match code {
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => {
            "The client and server disagree about the request format. Update both to compatible versions and reconnect."
        }
        NOT_READY | UNAVAILABLE | MODEL_CATALOG_UNAVAILABLE => {
            "The requested service is not ready. Run squad doctor, check the configured endpoint, then reconnect or retry when it is available."
        }
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => {
            "The command is not supported here. Open /help commands, choose a listed command and edit the draft."
        }
        RECIPIENT_REQUIRED | UNKNOWN_RECIPIENT => {
            "Add @all or a configured member name before the message. Use Tab to check recipient spelling."
        }
        MESSAGE_TOO_LARGE => {
            "Shorten the input before sending it again. Keep the full material in your own file."
        }
        INVALID_REFERENCE
        | JUDGE_QUOTE_REQUIRED
        | DEBATE_SOURCE_MISSING
        | GRILL_SOURCE_MISSING
        | CENSUS_SOURCE_MISSING
        | CROSSCHECK_SOURCE_MISSING
        | SURVEY_SOURCE_MISSING => {
            "The source is missing or cannot be used. Select a source reply in this room or supply the material explicitly, then retry."
        }
        ROOM_NOT_FOUND | SESSION_NOT_FOUND => {
            "The selected room or session does not exist. Open /sessions and choose an existing session, or start a new one."
        }
        ROOM_CLEARED | CURSOR_EXPIRED | CURSOR_INVALID => {
            "The saved position is no longer valid. Reopen the session and refresh its history before retrying."
        }
        PRODUCER_FORBIDDEN => {
            "This client cannot write that event. Use a supported room command or reconnect with the intended client."
        }
        IDEMPOTENCY_CONFLICT => {
            "That request identifier was already used for different input. Keep the original result or send the changed input as a new request."
        }
        CONFIG_INVALID | CREDENTIALS_MISSING => {
            "Check configuration with squad doctor. Correct the selected configuration or credential source and restart before retrying."
        }
        MODEL_UNAVAILABLE | MODEL_PARAMETER_UNSUPPORTED => {
            "The selected model cannot run this request. Use /models to choose an available model with the required capabilities, then retry."
        }
        AGENT_QUEUE_FULL => {
            "This member already has too much queued work. Wait for it to finish, stop active work, or choose another member."
        }
        CONTEXT_TOO_LARGE => {
            "The material exceeds a selected model’s context. Choose a computed smaller plan when offered, shorten the material, or inspect limits with /models and use the offered model-change repair."
        }
        PROVIDER_TIMEOUT | PROVIDER_NETWORK_ERROR | PROVIDER_ERROR => {
            "Check model configuration with squad doctor. For a failed ordinary reply, focus it before retrying; a contest must be started again after it ends."
        }
        RATE_LIMITED => {
            "Wait for the provider’s retry time. Retry only the failed ordinary reply; start a failed contest again after it ends."
        }
        DEBATE_TOPIC_MISMATCH => {
            "The replies do not share a debate topic. Start a new debate with one explicit topic."
        }
        DEBATE_BUSY | CONTEST_BUSY => {
            "Another contest is active. Wait for it to finish or use /stop before starting another."
        }
        DEBATE_NOT_FOUND | CONTEST_NOT_FOUND | CASE_NOT_FOUND => {
            "The requested result is not in this room. Select an existing result here or switch to the session that owns it."
        }
        DEBATE_PLAN_EXPIRED | DEBATE_PLAN_STALE | CONTEST_PLAN_EXPIRED | CONTEST_PLAN_STALE => {
            "The cost preview expired or the room changed. Cancel the old preview and submit the draft again for a fresh one."
        }
        INVALID_STATE_TRANSITION | CROSSCHECK_ACCEPTANCE_STALE => {
            "The task has already moved to another step. Read its current status before answering or continuing again."
        }
        JUDGE_INVALID_VERDICT
        | JUDGE_INVALID_RANKING
        | MODE_INVALID_OUTPUT
        | JUDGE_INVALID_MODE_OUTPUT => {
            "A model returned unusable output. Let remaining work finish, inspect retained evidence, then start the contest again if needed."
        }
        CASE_REFERENCE_AMBIGUOUS => {
            "More than one result matches that reference. Select the intended result and use its exact reference."
        }
        REGEN_NOT_ALLOWED | STALE_WORK_ATTEMPT => {
            "This reply cannot be regenerated from the selected attempt. Select the latest reply or send a new message."
        }
        NOTHING_TO_STOP => {
            "No active work needs stopping. Return to the composer and start a new task when ready."
        }
        WORK_CANCELLED => {
            "The reply was cancelled. Up recalls your previous message so you can send it again."
        }
        COST_EXCEEDED_APPROVAL => {
            "This work exceeds the approved amount. Return to the result or review a new quote before starting more work."
        }
        COST_UNKNOWN => {
            "The final cost is unavailable or missing prices prevent a future quote. Recommended: inspect accounting details and wait for receipts. Choose models with published prices before starting new work. Esc: keep the draft and go back."
        }
        DAILY_MAX_REACHED => {
            "The selected step cannot fit the available session funds. Recommended: inspect the remaining balance without submitting. Choose a fitting option below, reduce the request, or wait until the next local calendar day. Approval cannot bypass the session limit. Applies to this session only; resets each local calendar day. New sessions have separate ledgers. Esc: keep the draft and go back."
        }
        STORAGE_LIMIT | DATA_DIR_NOT_WRITABLE => {
            "Storage could not accept the change. Keep your draft, free space or repair directory permissions, then retry. Reopen the session if work was interrupted."
        }
        INTERNAL_ERROR => {
            "The operation failed inside the application. Keep your draft, inspect squad doctor and the visible diagnostic, then reopen the session before retrying."
        }
        CONTEST_PICK_INVALID => {
            "Choose exactly the requested number of eligible member names. Read the current participant list before pressing Enter again."
        }
        CONTEST_NOT_ENOUGH_ANSWERS => {
            "Too few usable answers remain. Review which models failed, then choose available models and start the contest again."
        }
        TOURNAMENT_ENTRANTS_REQUIRED
        | GRILL_PARTICIPANTS_REQUIRED
        | CENSUS_PARTICIPANTS_REQUIRED
        | CROSSCHECK_PARTICIPANTS_REQUIRED
        | SURVEY_PARTICIPANTS_REQUIRED
        | PROBE_PARTICIPANTS_REQUIRED => {
            "The participant count is wrong for this mode. Keep the draft and choose the number of available members shown by the refusal."
        }
        CROSSCHECK_ASSIGNMENT_INVALID => {
            "The review assignments cannot be used. Choose available participants and start the audit again."
        }
        PROBE_INPUT_REQUIRED => {
            "Supply the question and evidence to investigate, then submit the corrected draft."
        }
    }
}

/// Terminal reasons are strings in the protocol. Unknown ones retain the outcome
/// guidance; the source-site audit records those open-ended assignments.
pub fn terminal_repair(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "complete" | "reported" | "rehearsed" | "ranked" | "converged" | "rounds_complete" => {
            "The planned work finished. Review the result before saving it or choosing another task."
        }
        "reported_unruled" => {
            "Findings were retained without a ruling. Read the unruled evidence before patching or relying on the report."
        }
        "daily_max_reached" => {
            "The session limit stopped this run. Keep partial evidence; wait for the next local day's reset, or change the configured limit before starting again."
        }
        "cancelled" | "stopped" => {
            "Work was stopped. Keep useful partial evidence and start again when ready."
        }
        "expired" | "plan_expired" | "preflight_expired" => {
            "Approval expired before this run could start. Submit the draft again to get a fresh cost preview."
        }
        "judge_failed" | "judge_attempts_exhausted" => {
            "The judge could not produce a usable result. Read retained member evidence, check model availability, then start again if you need a ruling."
        }
        "insufficient_attacks" => {
            "Too few usable attacks arrived. Read model failures and choose available reviewers before trying again."
        }
        "no_hunts" => {
            "No usable findings arrived. Check reviewer failures and the supplied plan before starting again."
        }
        "no_ratings" => {
            "No usable ratings arrived. Review retained findings and choose available reviewers before starting again."
        }
        "no_shared_rubric" => {
            "A shared scoring rubric could not be fixed. Clarify the decision criteria and start again."
        }
        "insufficient_hypotheses" => {
            "Too few possible causes survived. Add concrete symptoms and observations, then start the investigation again."
        }
        "insufficient_forecasts" => {
            "Too few usable forecasts arrived. Check model failures and make the event and deadline explicit before retrying."
        }
        "not_forecastable" => {
            "The question cannot be forecast as written. State an observable event and a deadline, then try again."
        }
        "insufficient_ballots" => {
            "Too few usable votes arrived. Review available drafts and model failures before starting again."
        }
        "insufficient_drafts" => {
            "Too few drafts arrived to combine. Choose available authors and start again."
        }
        "empty_claims" => {
            "No claims could be extracted. Supply source text that addresses your question, then start again."
        }
        "insufficient_extractions" => {
            "Too few source extractions were usable. Check the supplied sources and model failures before starting again."
        }
        "insufficient_done" | "no_shared_done" => {
            "The desired outcome could not be agreed. State a concrete success condition and start again."
        }
        "insufficient_trees" => {
            "Too few requirement plans arrived. Review model failures and choose available authors before starting again."
        }
        "insufficient_comparisons" => {
            "Too few item comparisons arrived. Check item separation and model failures before starting again."
        }
        "insufficient_maps" => {
            "Too few interest maps arrived. Make both sides and their constraints explicit before trying again."
        }
        "insufficient_readings" | "no_readings_chosen" => {
            "Too few readings were usable. Clarify the specification and choose available readers before starting again."
        }
        "holdout_unavailable" => {
            "Held-out evaluation could not finish. Keep the candidate prompt, but do not treat training scores as held-out evidence."
        }
        "insufficient_cases" => {
            "Too few evaluation cases were usable. Supply a clearer task and examples before tuning again."
        }
        "failed" => {
            "The run could not finish. Read its diagnostic and partial evidence before starting it again."
        }
        _ => return None,
    })
}

/// Dynamic reasons carry the actual committed cause rather than losing it behind
/// a generic outcome. Unknown machine labels are shown as words, never raw codes.
pub fn terminal_explanation(reason: &str) -> String {
    if let Some(repair) = terminal_repair(reason) {
        return repair.into();
    }
    let cause = crate::markdown::sanitize(reason).replace('_', " ");
    format!(
        "Why this run ended: {cause}\nReview retained evidence before starting again. Use /save when a result is available, or /export room to keep the transcript. Ctrl+C cancels running work first. When idle it exits."
    )
}

/// A safe presentation fallback for failures without a computed admission plan.
/// It never submits work; editing is preselected and the original draft stays.
pub fn fallback_decision() -> squad_protocol::RecoveryDecision {
    use squad_protocol::{RecoveryAction, RecoveryDecision, RecoveryOption};
    RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "Esc".into(),
                label: "Close this notice; keep the draft".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
            RecoveryOption {
                entry_tokens: None,
                key: "1".into(),
                label: "Read the repair above, then edit the draft".into(),
                selected: true,
                action: RecoveryAction::Edit,
                draft: None,
            },
        ],
        details: serde_json::json!({"displayOnly":true}),
    }
}

/// Explain the provider cause before generic result navigation.
pub fn provider_repair(error: &squad_protocol::ErrorPayload) -> String {
    let repair = match error.provider_status {
        Some(401) => {
            "Key rejected; OpenRouter refused this key. 1. Recommended: inspect and correct the configured key before any new call: squad setup. 2. Inspect account keys without generating work: https://openrouter.ai/keys. Esc: keep the result and leave."
        }
        Some(403) => {
            "OpenRouter refused access; account permissions, guardrails or spending limits may block this request. 1. Recommended: review account access and limits, then run squad doctor --online. 2. Choose another model. Esc: keep the result and leave."
        }
        Some(429) => {
            "The provider is rate limiting this request. 1. Recommended: inspect usage and the provider's published retry time before another call: https://openrouter.ai/activity. 2. Edit model settings locally. Esc: keep the result and leave."
        }
        Some(504) => {
            "The provider timed out before completing the reply. 1. Recommended: inspect retained evidence and usage before another call: https://openrouter.ai/activity. 2. Edit model settings locally. Esc: keep the result and leave."
        }
        _ if error.code == ErrorCode::PROVIDER_NETWORK_ERROR => {
            "The connection dropped before the reply completed. 1. Recommended: inspect retained evidence and usage: https://openrouter.ai/activity. 2. Repair the connection locally before considering another call. Esc: keep the result and leave."
        }
        _ => repair(error.code),
    };
    let cause = error.public_cause().map(|cause| cause.sentence());
    format!(
        "{}{repair}\n{}",
        cause.map_or_else(String::new, |cause| format!("{cause}\n")),
        squad_protocol::public_failure::UNKNOWN_CHARGE
    )
}

#[cfg(test)]
mod provider_cause_tests {
    #[test]
    fn forbidden_access_does_not_diagnose_a_bad_key() {
        let mut error = squad_core_fixture();
        error.provider_status = Some(403);
        let text = super::provider_repair(&error);
        assert!(text.contains("permissions, guardrails or spending limits"));
        assert!(text.contains("Recommended"));
        assert!(!text.contains("rejected key"));
        error.provider_status = Some(401);
        assert!(super::provider_repair(&error).contains("OpenRouter refused this key"));
    }

    fn squad_core_fixture() -> squad_protocol::ErrorPayload {
        serde_json::from_value(
            serde_json::json!({"code":"PROVIDER_ERROR","text":"refused","retryable":false}),
        )
        .unwrap()
    }
}

#[cfg(test)]
mod public_cost_repair_tests {
    #[test]
    fn money_repairs_inspect_without_submitting_and_offer_escape() {
        for code in [
            squad_protocol::ErrorCode::COST_UNKNOWN,
            squad_protocol::ErrorCode::DAILY_MAX_REACHED,
        ] {
            let text = super::repair(code);
            assert!(text.contains("Recommended:"));
            assert!(text.contains("Esc:"));
        }
        assert!(
            super::repair(squad_protocol::ErrorCode::COST_UNKNOWN)
                .contains("missing prices prevent a future quote")
        );
        assert!(
            super::repair(squad_protocol::ErrorCode::DAILY_MAX_REACHED)
                .contains("without submitting")
        );
    }
}
