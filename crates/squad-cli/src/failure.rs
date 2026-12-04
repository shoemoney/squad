//! The CLI error boundary. Untrusted diagnostics are used only for classification.
//! Never echo an error chain, provider body, credential, path, or request here.
use squad_protocol::ErrorCode;

pub const ACCESS_REFUSED: &str = "OpenRouter refused access. Check account permissions, guardrails and spending limits; this does not necessarily mean the key is invalid.";
pub const KEY_REFUSED: &str = "Key rejected; OpenRouter refused this key.";
pub const NO_MODELS: &str = "None of these models answered.";

/// HTTP status is structured data; an upstream body must never choose the repair.
pub fn cause(error: &squad_protocol::ErrorPayload) -> &str {
    match error.provider_status {
        Some(401) => KEY_REFUSED,
        Some(403) => ACCESS_REFUSED,
        Some(402) => "The OpenRouter account needs credits.",
        Some(429) => "The provider is rate limiting this request.",
        _ => error.text.as_str(),
    }
}

/// Preserve actionable recovery types without reflecting drafts or diagnostics.
pub fn recovery(decision: &squad_protocol::RecoveryDecision) -> squad_protocol::RecoveryDecision {
    use squad_protocol::RecoveryAction::*;
    let mut safe = decision.clone();
    safe.details = serde_json::json!({"privateDiagnosticWithheld": true});
    for (index, option) in safe.options.iter_mut().enumerate() {
        option.key = if option.action == Cancel {
            "Esc".into()
        } else {
            (index + 1).to_string()
        };
        let label = match option.action {
            RaiseLimit => "Review a higher spending limit",
            Submit => "Review this smaller request before submitting",
            Edit => "Edit the request and review it before retrying",
            Models => "Choose other models with squad setup",
            Cancel => "Cancel; keep the draft",
        };
        option.label = if option.selected {
            format!("Recommended: {label}")
        } else {
            label.into()
        };
        option.draft = None;
    }
    safe
}

/// A failed transport does not establish whether the provider billed the call.
#[derive(Clone, Copy)]
pub enum Charge {
    Unknown,
    Known(f64),
    NotStarted,
}

pub fn charge_text(charge: Charge) -> String {
    match charge {
        Charge::Unknown => "Cost unknown: unknown counts calls without a final cost. Already started provider calls may remain billable. Check OpenRouter usage at https://openrouter.ai/activity before retrying; a retry starts a new potentially billable call.".into(),
        Charge::Known(amount) => format!("Known cost ${amount:.6}. Check OpenRouter usage at https://openrouter.ai/activity before retrying; a retry starts a new potentially billable call."),
        Charge::NotStarted => "No work started; no new provider charge is possible for this refused request.".into(),
    }
}

fn summary(code: ErrorCode) -> &'static str {
    use ErrorCode::*;
    match code {
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => {
            "This request uses an unsupported format or version."
        }
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => "This command or option is not supported.",
        RECIPIENT_REQUIRED => "The message needs a recipient.",
        UNKNOWN_RECIPIENT => "This recipient is not a configured room member.",
        INVALID_REFERENCE | JUDGE_QUOTE_REQUIRED => {
            "This saved reference could not be used; choose an available saved reply to quote."
        }
        ROOM_NOT_FOUND | SESSION_NOT_FOUND => "This saved session could not be found.",
        ROOM_CLEARED => "The room was cleared; this request belongs to its earlier state.",
        PRODUCER_FORBIDDEN => "This action is not allowed from this room connection.",
        IDEMPOTENCY_CONFLICT => {
            "This request identifier already belongs to a different submission."
        }
        CURSOR_EXPIRED | CURSOR_INVALID => {
            "The saved position is no longer available in this session."
        }
        MODEL_PARAMETER_UNSUPPORTED => "A selected model does not support these request settings.",
        AGENT_QUEUE_FULL => "The selected member already has too much queued work.",
        DEBATE_SOURCE_MISSING
        | GRILL_SOURCE_MISSING
        | CENSUS_SOURCE_MISSING
        | CROSSCHECK_SOURCE_MISSING
        | SURVEY_SOURCE_MISSING => "This mode needs saved source replies before it can start.",
        DEBATE_BUSY | CONTEST_BUSY => "Another run is already using these participants.",
        DEBATE_PLAN_EXPIRED | CONTEST_PLAN_EXPIRED => "The cost estimate has expired.",
        DEBATE_PLAN_STALE | CONTEST_PLAN_STALE | CROSSCHECK_ACCEPTANCE_STALE => {
            "The room changed after this request was previewed."
        }
        INVALID_STATE_TRANSITION | STALE_WORK_ATTEMPT => {
            "This request no longer matches the current work state."
        }
        CASE_REFERENCE_AMBIGUOUS => "More than one saved case matches this reference.",
        REGEN_NOT_ALLOWED => "This reply cannot be regenerated from its current state.",
        NOTHING_TO_STOP => "No work is currently running to stop.",
        WORK_CANCELLED => {
            "The work was cancelled; already started provider calls may remain billable."
        }
        STORAGE_LIMIT => "The saved-data limit prevents this request from continuing.",
        DATA_DIR_NOT_WRITABLE => "Squad could not write to the saved-data folder.",
        UNAVAILABLE | NOT_READY => "The room is not available to complete this command yet.",
        CONTEST_PICK_INVALID => "This participant selection cannot be used for the run.",
        CONTEST_NOT_ENOUGH_ANSWERS => "Too few usable answers are available to finish this run.",
        TOURNAMENT_ENTRANTS_REQUIRED
        | GRILL_PARTICIPANTS_REQUIRED
        | CENSUS_PARTICIPANTS_REQUIRED
        | CROSSCHECK_PARTICIPANTS_REQUIRED
        | SURVEY_PARTICIPANTS_REQUIRED
        | PROBE_PARTICIPANTS_REQUIRED => "This mode needs more distinct configured participants.",
        CROSSCHECK_ASSIGNMENT_INVALID => "These crosscheck assignments cannot be used together.",
        PROBE_INPUT_REQUIRED => "The probe needs material to examine before it can start.",
        _ => "Squad could not complete this command.",
    }
}

/// Only fixed, locally authored strings cross this boundary. Details deliberately
/// contain the stable error code rather than potentially reflected private input.
pub fn render(code: ErrorCode, diagnostic: &str) -> String {
    use ErrorCode::*;
    // Provider prose can reflect a prompt. Only structured status-derived causes
    // may override a provider error's family; words in a body cannot diagnose a key.
    let diagnostic = if matches!(
        code,
        PROVIDER_ERROR
            | PROVIDER_TIMEOUT
            | PROVIDER_NETWORK_ERROR
            | MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) && ![
        KEY_REFUSED,
        ACCESS_REFUSED,
        "The OpenRouter account needs credits.",
        "The provider is rate limiting this request.",
    ]
    .contains(&diagnostic)
    {
        ""
    } else {
        diagnostic
    };
    let lower = diagnostic.to_ascii_lowercase();
    let default_repair = match code {
        ErrorCode::INTERNAL_ERROR | ErrorCode::UNAVAILABLE => {
            "Check configuration and saved data: squad doctor".into()
        }
        _ => crate::explain::fix(code),
    };
    let model_check = serde_json::from_str::<squad_core::ping::PingReport>(diagnostic).ok();
    let interrupted_check = model_check.as_ref().is_some_and(|report| {
        report.models.iter().any(|model| {
            matches!(
                model.failure(),
                Some(
                    squad_core::ping::FailureKind::TimedOut
                        | squad_core::ping::FailureKind::Connection
                )
            )
        })
    });
    let (sentence, recommended, alternative) = if code == CREDENTIALS_MISSING
        || lower.contains("openrouter_api_key is required")
        || lower.contains("no openrouter key is configured")
    {
        (
            "No OpenRouter key is configured.",
            "Configure a key: squad setup",
            "Check configuration: squad doctor",
        )
    } else if lower.contains("openrouter_api_key must contain valid utf-8") {
        (
            "OPENROUTER_API_KEY must contain valid UTF-8.",
            "Replace the unreadable key: squad setup",
            "Check the corrected key: squad doctor --online",
        )
    } else if lower.contains("invalid key")
        || lower.contains("key has an invalid format")
        || lower.contains("whitespace")
        || lower.contains("openrouter_api_key is a placeholder")
    {
        (
            "The configured OpenRouter key has an invalid format.",
            "Correct the key: squad setup",
            "Check the key without generating replies: squad doctor --online",
        )
    } else if lower.contains("key rejected")
        || lower.contains("key was refused")
        || diagnostic == KEY_REFUSED
    {
        (
            KEY_REFUSED,
            "Replace or correct the key: squad setup",
            "Check the key without generating replies: squad doctor --online",
        )
    } else if diagnostic == ACCESS_REFUSED {
        (
            ACCESS_REFUSED,
            "Review account permissions and limits: https://openrouter.ai/settings",
            "Check access again: squad doctor --online",
        )
    } else if diagnostic == "OpenRouter returned an unreadable account check response." {
        (
            "OpenRouter returned an unreadable account check response.",
            "Check the account endpoint: squad doctor --online",
            "Try setup later: squad setup",
        )
    } else if diagnostic == "HTTP client unavailable." {
        (
            "Squad could not prepare the account check.",
            "Check system connection settings: squad doctor --online",
            "Try setup later: squad setup",
        )
    } else if diagnostic == "OpenRouter could not complete this account check." {
        (
            "OpenRouter could not complete this account check.",
            "Check connection and try the free account check later: squad doctor --online",
            "Leave setup and try again later: squad setup",
        )
    } else if diagnostic == "The OpenRouter account needs credits." {
        (
            "The OpenRouter account needs credits.",
            "Review credits before retrying: https://openrouter.ai/settings/credits",
            "Choose other models: squad setup",
        )
    } else if diagnostic == "The provider is rate limiting this request." {
        (
            "The provider is rate limiting this request; the reset time is unknown.",
            "Wait before checking again: squad doctor --online",
            "Choose another model: squad setup",
        )
    } else if lower.contains("none of") && lower.contains("answered")
        || model_check
            .as_ref()
            .is_some_and(|report| report.models.iter().all(|model| !model.ok))
    {
        (
            NO_MODELS,
            "Check again or choose other models: squad setup",
            "Check connection and access: squad doctor --online",
        )
    } else if model_check.is_some()
        || diagnostic == "Some model checks failed; review the selected members and judge."
    {
        (
            "Some model checks failed; review the selected members and judge.",
            "Check again or choose other models: squad setup",
            "Check connection and access: squad doctor --online",
        )
    } else if lower.contains("input exceeds") || code == MESSAGE_TOO_LARGE {
        (
            "Material exceeds the room input limit. File input must be at most 1 MiB of UTF-8 text.",
            "Choose a smaller text file: squad send --file <path>",
            "Paste a shorter message: squad send '<message>'",
        )
    } else if lower.contains("input is empty") || lower.starts_with("supply a message") {
        (
            "The input contains no text.",
            "Choose a nonempty text file: squad send --file <path>",
            "Supply a message: squad send '<message>'",
        )
    } else if lower.contains("input file") || lower.contains("readable utf-8") {
        (
            "The input could not be read as UTF-8 text.",
            "Choose a readable text file: squad send --file <path>",
            "Supply a message: squad send '<message>'",
        )
    } else if lower.contains("could not read export snapshot")
        || lower.contains("invalid committed export snapshot")
    {
        (
            "The saved result could not be read safely; its files are kept.",
            "Inspect saved sessions before restoring a backup: squad sessions list",
            "Open another session: squad",
        )
    } else if lower.contains("report path is not valid utf-8") {
        (
            "The export destination name could not be read as UTF-8 text.",
            "Choose a simple destination name: squad export room -o transcript.md",
            "Inspect saved sessions: squad sessions list",
        )
    } else if lower.contains("could not write export output") {
        (
            "The exported result could not be written to the output stream.",
            "Save to a writable file instead: squad export room -o <path>",
            "Inspect saved sessions: squad sessions list",
        )
    } else if lower.contains("could not write export")
        || lower.contains("could not save")
        || lower.contains("cannot save")
    {
        (
            "The file was not saved. Keep the session and recover the result before generating more work.",
            "Save the retained transcript to a writable folder: squad export room -o <path>",
            "Inspect saved sessions: squad sessions list",
        )
    } else if code == MODEL_CATALOG_UNAVAILABLE || lower.contains("model_resolution_failed catalog")
    {
        (
            "Could not reach OpenRouter to load the model list.",
            "Check connection and access: squad doctor --online",
            "Choose models later: squad setup",
        )
    } else if lower.contains("model_resolution_failed")
        || lower.starts_with("unknown model")
        || lower.starts_with("unknown openrouter model")
    {
        (
            "This model name could not be resolved.",
            "Choose a current catalog model: squad setup",
            "Check connection and access: squad doctor --online",
        )
    } else if code == MODEL_UNAVAILABLE {
        (
            "A selected model is unavailable.",
            "Choose a current available model: squad setup",
            "Check connection and access: squad doctor --online",
        )
    } else if matches!(code, PROVIDER_TIMEOUT | PROVIDER_NETWORK_ERROR)
        || lower.contains("room feed closed")
        || lower.contains("ran out of time")
        || lower.contains("no provider activity")
        || lower.contains("produced no output")
    {
        (
            "The reply stopped before completion; accepted work may still have run.",
            "Inspect OpenRouter usage before retrying: https://openrouter.ai/activity",
            "Inspect saved sessions before reopening the same session: squad sessions list",
        )
    } else if matches!(
        code,
        MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) || lower.contains("required format")
        || lower.contains("usable decision")
    {
        (
            "The model returned an unusable answer; review any retained evidence before retrying.",
            "Export retained evidence: squad export room",
            "Choose other models; new calls may cost money: squad setup",
        )
    } else if code == PROVIDER_ERROR || lower.contains("provider rejected") {
        (
            "The provider could not complete this reply.",
            "Check connection, account access and limits: squad doctor --online",
            "Choose another model: squad setup",
        )
    } else if lower.starts_with("cannot start async runtime")
        || lower.starts_with("executor runtime")
        || lower.starts_with("cannot start the room router")
    {
        (
            "The room could not start its background worker.",
            "Check system resources and saved data: squad doctor",
            "Open another session later: squad",
        )
    } else if lower.contains("already open in another squad process") {
        (
            "This session is already open in another Squad process.",
            "Close the other Squad process before reopening this session",
            "Start another session: squad",
        )
    } else if lower.starts_with("no sessions yet") {
        (
            "No sessions yet.",
            "Create a session: run squad in an interactive terminal",
            "Read help: squad --help",
        )
    } else if lower.starts_with("confirmation required") {
        (
            "Confirmation required. Review the request and its cost before approving work.",
            "Review the preview above before explicitly approving its cost",
            "Change models before requesting another preview: squad setup",
        )
    } else if code == CONFIG_INVALID {
        (
            "The configuration contains an invalid setting.",
            "Find and correct the setting: squad doctor",
            "Review accepted settings: squad doctor --env",
        )
    } else if code == SESSION_NOT_FOUND
        || lower
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .any(|word| word == "store")
        || lower.contains("database")
        || lower.contains("wal sidecar")
    {
        if lower.contains("permission") || lower.contains("cannot access") {
            (
                "This session could not be opened because its files could not be accessed.",
                "Check session locations and restore access without deleting files: squad sessions list",
                "Start another session: squad",
            )
        } else if lower.contains("damaged") || lower.contains("corrupt") {
            (
                "This session could not be read safely; keep its files for recovery.",
                "Restore this session from a backup; locate it with: squad sessions list",
                "Start another session: squad",
            )
        } else {
            (
                "Saved session data could not be accessed.",
                "Inspect saved sessions and file access: squad sessions list",
                "Start another session: squad",
            )
        }
    } else if code == DEBATE_TOPIC_MISMATCH {
        (
            "Debaters' solutions must answer the same user message.",
            "Send one shared question to both debaters: squad send '@alice @bob <question>'; wait for both replies",
            "Read debate help: squad --help",
        )
    } else if diagnostic.contains(crate::onboarding::TERMINAL_HELP) {
        (
            "Squad needs an interactive terminal to open the room.",
            "Open an interactive terminal and run: squad",
            "Use headless commands: squad send '@all <question>'; squad export room; squad doctor; squad run plan '<request>' -o <path>",
        )
    } else if matches!(code, CONTEST_NOT_FOUND | DEBATE_NOT_FOUND | CASE_NOT_FOUND) {
        (
            "Run not found.",
            "Inspect saved history: squad export room",
            "Inspect sessions: squad sessions list",
        )
    } else if code == COST_UNKNOWN
        && (lower.contains("pricing is unavailable")
            || lower.contains("cannot price")
            || lower.contains("published prices"))
    {
        (
            "No usable price is available for a selected model, so this call cannot be quoted safely.",
            "Choose a model with published prices: squad setup",
            "Refresh the model list: squad catalog --refresh",
        )
    } else if code == COST_UNKNOWN
        && (lower.contains("receipt")
            || lower.contains("unreconciled")
            || lower.contains("pending"))
    {
        (
            "Cost unknown: this call has no final receipt.",
            "Inspect pending usage: https://openrouter.ai/activity",
            "Wait, then inspect accounting: squad doctor",
        )
    } else if code == COST_UNKNOWN {
        (
            "The cost cannot be confirmed; a missing price and a missing final receipt need different repairs.",
            "Inspect pending usage and prices: squad doctor",
            "Review provider usage: https://openrouter.ai/activity",
        )
    } else if code == DAILY_MAX_REACHED {
        (
            "This request exceeds the remaining spending allowance.",
            "Choose fewer or cheaper models: squad setup",
            "Inspect spending and limits: squad doctor",
        )
    } else if code == CONTEXT_TOO_LARGE {
        (
            "The material exceeds a selected model's context.",
            "Shorten the material and review the request: squad --help",
            "Choose a model with more room: squad setup",
        )
    } else if code == RATE_LIMITED {
        (
            "The provider is rate limiting this request; the reset time is unknown.",
            "Wait before checking again: squad doctor --online",
            "Choose another model: squad setup",
        )
    } else if diagnostic == crate::onboarding::NO_SESSIONS || lower.contains("no sessions") {
        (
            "No sessions yet.",
            "Create a session in an interactive terminal: squad",
            "Read help: squad --help",
        )
    } else {
        (
            summary(code),
            default_repair.as_str(),
            "Read command help: squad --help",
        )
    };
    let mut text = format!(
        "{sentence}\n1. Recommended — {recommended}\n2. {alternative}\n3. Exit; keep saved files: stop here (Ctrl+C if still running)."
    );
    if matches!(
        code,
        PROVIDER_ERROR
            | PROVIDER_TIMEOUT
            | PROVIDER_NETWORK_ERROR
            | MODE_INVALID_OUTPUT
            | JUDGE_INVALID_MODE_OUTPUT
            | JUDGE_INVALID_VERDICT
            | JUDGE_INVALID_RANKING
    ) || interrupted_check
        || lower.contains("room feed closed")
        || lower.contains("ran out of time")
        || lower.contains("no provider activity")
        || lower.contains("produced no output")
    {
        text.push('\n');
        text.push_str(&charge_text(Charge::Unknown));
    }
    text.push_str(&format!(
        "\nFix: {recommended}\ndetails: {code:?}; private diagnostic withheld."
    ));
    if lower.contains("already open in another squad process")
        && let Some(pid) = lower
            .split("pid ")
            .nth(1)
            .and_then(|tail| tail.split(|ch: char| !ch.is_ascii_digit()).next())
            .and_then(|digits| digits.parse::<u32>().ok())
    {
        text.push_str(&format!("\ndetails: owner pid {pid}"));
    }

    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_keys_tokens_bodies_paths_and_error_chains_in_every_family() {
        for code in [
            ErrorCode::PROVIDER_ERROR,
            ErrorCode::INTERNAL_ERROR,
            ErrorCode::CONFIG_INVALID,
            ErrorCode::PROVIDER_TIMEOUT,
        ] {
            let text = render(
                code,
                "HTTP 500 sk-or-v1-0123456789abcdef token=secret /private/db: SQL failure request body: private prompt",
            );
            for private in [
                "sk-or-v1-0123456789abcdef",
                "secret",
                "/private/db",
                "SQL failure",
                "private prompt",
            ] {
                assert!(!text.contains(private), "{text}");
            }
            assert!(text.contains("Recommended"));
            assert!(text.contains("3. Exit"));
            assert!(text.contains("details:"));
        }
    }

    #[test]
    fn translates_each_reachable_family() {
        for (code, raw, expected) in [
            (ErrorCode::CREDENTIALS_MISSING, "", "No OpenRouter key"),
            (
                ErrorCode::CONFIG_INVALID,
                "Invalid key format",
                "invalid format",
            ),
            (
                ErrorCode::MODEL_UNAVAILABLE,
                "None of the 3 models answered",
                NO_MODELS,
            ),
            (
                ErrorCode::INTERNAL_ERROR,
                "Input exceeds 1 MiB",
                "Material exceeds the room input limit.",
            ),
            (ErrorCode::INTERNAL_ERROR, "Input is empty", "no text"),
            (
                ErrorCode::INTERNAL_ERROR,
                "Input must be readable UTF-8",
                "read as UTF-8",
            ),
            (
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                "Could not write export: /secret",
                "file was not saved",
            ),
            (
                ErrorCode::UNAVAILABLE,
                "Session store is damaged",
                "read safely",
            ),
            (
                ErrorCode::MODEL_UNAVAILABLE,
                "MODEL_RESOLUTION_FAILED alias",
                "model name could not be resolved",
            ),
            (
                ErrorCode::MODE_INVALID_OUTPUT,
                "raw schema",
                "unusable answer",
            ),
        ] {
            let text = render(code, raw);
            assert!(text.contains(expected), "{text}");
            assert!(text.contains("1. Recommended"));
            assert!(text.contains("3. Exit"));
        }
    }

    #[test]
    fn interruption_never_claims_no_charge_and_explains_readback() {
        for (code, raw) in [
            (ErrorCode::PROVIDER_TIMEOUT, "timeout"),
            (
                ErrorCode::INTERNAL_ERROR,
                "Room feed closed before request completion.",
            ),
        ] {
            let text = render(code, raw);
            assert!(text.contains("Cost unknown"));
            assert!(text.contains("https://openrouter.ai/activity"));
            assert!(text.contains("new potentially billable call"));
            assert!(!text.contains("No work started"));
        }
        assert!(charge_text(Charge::NotStarted).contains("no new provider charge"));
        assert!(charge_text(Charge::Known(0.25)).contains("$0.250000"));
    }
}
