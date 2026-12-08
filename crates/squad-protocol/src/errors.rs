//! Shared protocol error codes.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[allow(non_camel_case_types)]
pub enum ErrorCode {
    INVALID_ENVELOPE,
    UNSUPPORTED_VERSION,
    NOT_READY,
    INVALID_COMMAND,
    COMMAND_NOT_IMPLEMENTED,
    RECIPIENT_REQUIRED,
    UNKNOWN_RECIPIENT,
    MESSAGE_TOO_LARGE,
    INVALID_REFERENCE,
    JUDGE_QUOTE_REQUIRED,
    ROOM_NOT_FOUND,
    SESSION_NOT_FOUND,
    ROOM_CLEARED,
    PRODUCER_FORBIDDEN,
    IDEMPOTENCY_CONFLICT,
    CURSOR_EXPIRED,
    CURSOR_INVALID,
    CONFIG_INVALID,
    CREDENTIALS_MISSING,
    MODEL_CATALOG_UNAVAILABLE,
    MODEL_UNAVAILABLE,
    MODEL_PARAMETER_UNSUPPORTED,
    AGENT_QUEUE_FULL,
    CONTEXT_TOO_LARGE,
    PROVIDER_TIMEOUT,
    PROVIDER_NETWORK_ERROR,
    PROVIDER_ERROR,
    RATE_LIMITED,
    DEBATE_SOURCE_MISSING,
    DEBATE_TOPIC_MISMATCH,
    DEBATE_BUSY,
    DEBATE_NOT_FOUND,
    DEBATE_PLAN_EXPIRED,
    DEBATE_PLAN_STALE,
    INVALID_STATE_TRANSITION,
    JUDGE_INVALID_VERDICT,
    CASE_NOT_FOUND,
    CASE_REFERENCE_AMBIGUOUS,
    REGEN_NOT_ALLOWED,
    NOTHING_TO_STOP,
    STALE_WORK_ATTEMPT,
    WORK_CANCELLED,
    COST_UNKNOWN,
    DAILY_MAX_REACHED,
    COST_EXCEEDED_APPROVAL,
    STORAGE_LIMIT,
    DATA_DIR_NOT_WRITABLE,
    UNAVAILABLE,
    INTERNAL_ERROR,
    CONTEST_BUSY,
    CONTEST_NOT_FOUND,
    CONTEST_PLAN_EXPIRED,
    CONTEST_PLAN_STALE,
    CONTEST_PICK_INVALID,
    CONTEST_NOT_ENOUGH_ANSWERS,
    TOURNAMENT_ENTRANTS_REQUIRED,
    JUDGE_INVALID_RANKING,
    GRILL_SOURCE_MISSING,
    GRILL_PARTICIPANTS_REQUIRED,
    CENSUS_SOURCE_MISSING,
    CENSUS_PARTICIPANTS_REQUIRED,
    CROSSCHECK_SOURCE_MISSING,
    CROSSCHECK_PARTICIPANTS_REQUIRED,
    CROSSCHECK_ASSIGNMENT_INVALID,
    CROSSCHECK_ACCEPTANCE_STALE,
    SURVEY_SOURCE_MISSING,
    SURVEY_PARTICIPANTS_REQUIRED,
    PROBE_INPUT_REQUIRED,
    PROBE_PARTICIPANTS_REQUIRED,
    MODE_INVALID_OUTPUT,
    JUDGE_INVALID_MODE_OUTPUT,
}

/// Shareable cause and recovery wording for typed failures. Provider status
/// wording follows the public failure formatter on the error-messages lane.
pub fn public_failure(code: ErrorCode, status: Option<u16>) -> (&'static str, &'static str) {
    use ErrorCode::*;
    if status == Some(413) {
        return (
            "The request exceeds the provider's body size limit.",
            "Shorten the request before retrying.",
        );
    }
    if !matches!(code, CONTEXT_TOO_LARGE | MESSAGE_TOO_LARGE)
        && let Some(message) = match status {
            Some(401) => Some((
                "Key rejected; OpenRouter refused this key.",
                "Check the configured OpenRouter credentials before retrying.",
            )),
            Some(402) => Some((
                "The OpenRouter account or key has insufficient credits.",
                "Check the account credits and key spending limit before retrying.",
            )),
            Some(403) => Some((
                "OpenRouter refused access; account permissions, guardrails or spending limits may block this request.",
                "Review account permissions and request policy before retrying.",
            )),
            Some(404) => Some((
                "The selected model is missing or retired.",
                "Choose an available model.",
            )),
            Some(408 | 504) => Some((
                "The provider timed out before completing the reply.",
                "Check the provider's availability before retrying.",
            )),
            Some(429) => Some((
                "The provider is rate limiting this request; the reset time is unknown.",
                "Wait for the provider limit to reset before retrying.",
            )),
            Some(400 | 422) => Some((
                "The provider rejected the request parameters.",
                "Review the request and supported model settings before retrying.",
            )),
            Some(500..=599) => Some((
                "The provider service could not process this request.",
                "Retry when the service recovers or choose an available model.",
            )),
            _ => None,
        }
    {
        return message;
    }
    match code {
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => (
            "This request uses an unsupported format or version.",
            "Check client compatibility before resubmitting.",
        ),
        NOT_READY | UNAVAILABLE => (
            "The room is not available to complete this command yet.",
            "Check room availability before resubmitting.",
        ),
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => (
            "This command or option is not supported.",
            "Review the supported commands and choose an available option.",
        ),
        RECIPIENT_REQUIRED => (
            "The message needs a recipient.",
            "Choose a room member before resubmitting.",
        ),
        UNKNOWN_RECIPIENT => (
            "This recipient is not a configured room member.",
            "Choose a configured member before resubmitting.",
        ),
        MESSAGE_TOO_LARGE | CONTEXT_TOO_LARGE => (
            "The material exceeds a selected model's size or context limit.",
            "Shorten the request or use a model with more context.",
        ),
        INVALID_REFERENCE | JUDGE_QUOTE_REQUIRED => (
            "This saved reference could not be used.",
            "Choose an available saved reply to quote.",
        ),
        ROOM_NOT_FOUND | SESSION_NOT_FOUND => (
            "This saved session could not be found.",
            "Check the session name or choose an available session.",
        ),
        ROOM_CLEARED => (
            "The room history was cleared.",
            "Inspect retained work before starting a new run.",
        ),
        PRODUCER_FORBIDDEN => (
            "The sender is not permitted to submit this request.",
            "Use an authorized client or ask the room owner to review access.",
        ),
        IDEMPOTENCY_CONFLICT => (
            "The request identity was already used for different work.",
            "Inspect the retained request before starting new work.",
        ),
        CURSOR_EXPIRED | CURSOR_INVALID => (
            "The saved history position can no longer be used.",
            "Reload the available history before continuing.",
        ),
        CONFIG_INVALID => (
            "A configuration setting cannot be used.",
            "Correct the configuration before retrying.",
        ),
        CREDENTIALS_MISSING => (
            "No OpenRouter key is configured.",
            "Configure OpenRouter credentials before retrying.",
        ),
        MODEL_CATALOG_UNAVAILABLE => (
            "The model catalog could not be loaded.",
            "Check the connection and wait for the catalog before choosing a model.",
        ),
        MODEL_UNAVAILABLE => (
            "The selected model is unavailable.",
            "Choose an available model.",
        ),
        MODEL_PARAMETER_UNSUPPORTED => (
            "The selected model does not support these request settings.",
            "Adjust the settings or choose a compatible model.",
        ),
        AGENT_QUEUE_FULL => (
            "The model's work queue is full.",
            "Wait for queued work to finish before resubmitting.",
        ),
        PROVIDER_TIMEOUT => (
            "The provider timed out before completing the reply.",
            "Check the provider's availability before retrying.",
        ),
        PROVIDER_NETWORK_ERROR => (
            "The connection dropped before the reply completed.",
            "Check the network connection before retrying.",
        ),
        PROVIDER_ERROR => (
            "The provider could not complete the reply and supplied no recognized cause.",
            "Check provider availability and account settings before retrying.",
        ),
        RATE_LIMITED => (
            "The provider is rate limiting this request; the reset time is unknown.",
            "Wait for the provider limit to reset before retrying.",
        ),
        DEBATE_SOURCE_MISSING
        | GRILL_SOURCE_MISSING
        | CENSUS_SOURCE_MISSING
        | CROSSCHECK_SOURCE_MISSING
        | SURVEY_SOURCE_MISSING => (
            "The source material required for the review is missing.",
            "Choose available source material before starting the review.",
        ),
        DEBATE_TOPIC_MISMATCH => (
            "The selected replies address different topics.",
            "Choose replies to the same question.",
        ),
        DEBATE_BUSY | CONTEST_BUSY => (
            "Another run is still active.",
            "Wait for that run to finish before starting another.",
        ),
        DEBATE_NOT_FOUND | CASE_NOT_FOUND | CONTEST_NOT_FOUND => (
            "The requested run could not be found.",
            "Choose an available run.",
        ),
        DEBATE_PLAN_EXPIRED | DEBATE_PLAN_STALE | CONTEST_PLAN_EXPIRED | CONTEST_PLAN_STALE => (
            "The run preview has expired or its inputs have changed.",
            "Review a fresh preview before proceeding.",
        ),
        INVALID_STATE_TRANSITION => (
            "The current run state does not allow this action.",
            "Inspect the retained run state before choosing the next action.",
        ),
        JUDGE_INVALID_VERDICT
        | JUDGE_INVALID_RANKING
        | MODE_INVALID_OUTPUT
        | JUDGE_INVALID_MODE_OUTPUT => (
            "The model returned an answer that did not match the required format.",
            "Review the accepted work and use a compatible model if you retry.",
        ),
        CASE_REFERENCE_AMBIGUOUS => (
            "The reference matches more than one case.",
            "Choose the specific case before continuing.",
        ),
        REGEN_NOT_ALLOWED => (
            "This reply cannot be regenerated.",
            "Keep the retained reply or start a separate request.",
        ),
        NOTHING_TO_STOP => (
            "There is no active work to stop.",
            "Inspect the saved run status.",
        ),
        STALE_WORK_ATTEMPT => (
            "A newer attempt replaced this attempt.",
            "Inspect the latest attempt before retrying.",
        ),
        WORK_CANCELLED => (
            "The work was cancelled before completion.",
            "Inspect the retained work before deciding whether to restart.",
        ),
        COST_UNKNOWN => (
            "Required cost information is unavailable.",
            "Review usage and confirm pricing before starting more paid work.",
        ),
        DAILY_MAX_REACHED | COST_EXCEEDED_APPROVAL => (
            "The remaining or approved spending allowance was exceeded.",
            "Review the budget and a fresh quote before approving more work.",
        ),
        STORAGE_LIMIT => (
            "The saved-data limit prevents this request from continuing.",
            "Free space or choose another data location before retrying.",
        ),
        DATA_DIR_NOT_WRITABLE => (
            "Squad could not write to the saved-data folder.",
            "Check its permissions or choose a writable destination.",
        ),
        INTERNAL_ERROR => (
            "The operation failed inside Squad.",
            "Inspect retained work and report the failure if it recurs.",
        ),
        CONTEST_PICK_INVALID => (
            "The selected entrants do not meet this run's rules.",
            "Review the selection and choose eligible entrants.",
        ),
        CONTEST_NOT_ENOUGH_ANSWERS => (
            "Too few usable answers were recorded to continue.",
            "Inspect the retained answers before choosing whether to run again.",
        ),
        TOURNAMENT_ENTRANTS_REQUIRED
        | GRILL_PARTICIPANTS_REQUIRED
        | CENSUS_PARTICIPANTS_REQUIRED
        | CROSSCHECK_PARTICIPANTS_REQUIRED
        | SURVEY_PARTICIPANTS_REQUIRED
        | PROBE_PARTICIPANTS_REQUIRED => (
            "The run needs more eligible participants.",
            "Choose enough available members before submitting.",
        ),
        CROSSCHECK_ASSIGNMENT_INVALID => (
            "The crosscheck assignments do not meet the review rules.",
            "Review the assignments before starting the crosscheck.",
        ),
        CROSSCHECK_ACCEPTANCE_STALE => (
            "The crosscheck changed after it was reviewed.",
            "Review the current crosscheck before accepting it.",
        ),
        PROBE_INPUT_REQUIRED => (
            "The diagnostic brief is missing.",
            "Supply the observations and constraints before running Probe.",
        ),
    }
}

#[cfg(test)]
mod public_failure_tests {
    use super::*;

    #[test]
    fn every_typed_code_has_public_cause_and_recovery() {
        let schema = serde_json::to_value(schemars::schema_for!(ErrorCode)).unwrap();
        for value in schema["enum"].as_array().unwrap() {
            let code = serde_json::from_value(value.clone()).unwrap();
            let (cause, next) = public_failure(code, None);
            assert!(cause.ends_with('.') && next.ends_with('.'), "{code:?}");
            assert_ne!(cause, "The request failed.", "{code:?}");
            assert_ne!(cause, next, "{code:?}");
        }
    }

    #[test]
    fn recognized_http_causes_offer_specific_recovery() {
        for (status, cause_word, next_word) in [
            (400, "parameters", "settings"),
            (401, "Key rejected", "credentials"),
            (402, "credits", "spending limit"),
            (403, "access", "permissions"),
            (404, "missing", "available model"),
            (408, "timed out", "availability"),
            (413, "body size", "Shorten"),
            (422, "parameters", "settings"),
            (429, "rate limiting", "reset"),
            (503, "provider service", "recovers"),
            (504, "timed out", "availability"),
        ] {
            let (cause, next) = public_failure(ErrorCode::PROVIDER_ERROR, Some(status));
            assert!(cause.contains(cause_word), "{status}: {cause}");
            assert!(next.contains(next_word), "{status}: {next}");
        }
    }
}
