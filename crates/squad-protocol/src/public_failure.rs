//! Shareable failure text. Provider bodies and reflected requests are never evidence
//! for a diagnosis: only typed codes, statuses and exact local classification hints are.
/// Shared charge uncertainty wording; a later reconciled receipt takes precedence.
pub const UNKNOWN_CHARGE: &str = "Cost unknown: unknown counts calls without a final cost. Already started provider calls may remain billable. Check the accompanying usage total or OpenRouter usage at https://openrouter.ai/activity before retrying; a retry starts a new potentially billable call.";

use crate::ErrorCode;
use serde_json::Value;

pub const NO_MODEL_CHARGE: &str = "No model call was started for this operation; no new provider charge is possible for it. Earlier work may have charges; inspect its usage separately.";

pub const PATCH_CUT_OFF: &str = "The answer was cut off after its shorter-patch repair allowance.";
/// The first Patch answer was cut off and the approved budget has no room for the retry.
pub const PATCH_RETRY_UNFUNDED: &str = "The answer was cut off, and the budget approved for this Patch has no room for a shorter retry. Try another member, review a fresh Patch quote, or leave.";
pub const PATCH_INVALID: &str = "The patch did not include a usable revised plan and finding dispositions after its repair allowance.";
pub const RATE_LIMIT_DEADLINE: &str =
    "The provider asked to wait longer than this call's remaining time.";

pub const NOT_SENT: &str =
    "The connection failed before a request was sent; no provider call started.";

pub fn cause(code: ErrorCode, status: Option<u16>, hint: &str) -> &'static str {
    use ErrorCode::*;
    if matches!(code, CONTEXT_TOO_LARGE | MESSAGE_TOO_LARGE) {
        return if status == Some(413) {
            "The request exceeds the provider's body size limit."
        } else {
            "The material exceeds a selected model's size or context limit."
        };
    }
    if crate::free_quota::public_metadata(status, hint).is_some() {
        return "The account's daily free-request quota is exhausted; completed work is saved.";
    }
    // These are exact locally authored transport classifications, never substrings.
    if hint == NOT_SENT && status.is_none() {
        return NOT_SENT;
    }
    if hint == RATE_LIMIT_DEADLINE {
        return RATE_LIMIT_DEADLINE;
    }
    for (prefix, sentence) in [
        (
            "The API key is invalid or disabled.",
            "Key rejected; OpenRouter refused this key.",
        ),
        (
            "The account or key has insufficient credits.",
            "The OpenRouter account or key has insufficient credits.",
        ),
        (
            "This model is missing or retired.",
            "The selected model is missing or retired.",
        ),
        (
            "The request exceeds the model's context limit.",
            "The material exceeds the selected model's context limit.",
        ),
        (
            "The account daily free-request quota is exhausted.",
            "The account's daily free-request quota is exhausted; completed work is saved.",
        ),
        (
            "Too many requests.",
            "The provider is rate limiting this request; the reset time is unknown.",
        ),
        (
            "The provider timed out.",
            "The provider timed out before completing the reply.",
        ),
        (
            "The request was rejected.",
            "The provider rejected the request parameters.",
        ),
        (
            "A message in the request is invalid.",
            "The provider rejected an invalid message in the request.",
        ),
        (
            "The output token limit was reached.",
            "The provider's output allowance was exhausted.",
        ),
        (
            "The request exceeds a token budget.",
            "The request exceeds the provider's token budget.",
        ),
        (
            "A message field is too long.",
            "A message exceeds the provider's field length limit.",
        ),
        (
            "The key lacks permission or a guardrail blocked this request.",
            "Account permissions or a guardrail blocked this request.",
        ),
        (
            "A request precondition failed.",
            "The provider refused a request whose prerequisites were not met.",
        ),
        (
            "The request body is too large.",
            "The request exceeds the provider's body size limit.",
        ),
        (
            "The provider cannot process these parameters.",
            "The provider cannot process these request parameters.",
        ),
        (
            "The model declined the request.",
            "The model declined this request under its usage policy.",
        ),
        (
            "An image is unreadable.",
            "The provider could not read an attached image.",
        ),
        (
            "An image exceeds the size limit.",
            "An attached image exceeds the provider's size limit.",
        ),
        (
            "An image is below the size limit.",
            "An attached image is below the provider's minimum size.",
        ),
        (
            "The image format is unsupported.",
            "The provider does not support an attached image's format.",
        ),
        (
            "The referenced image could not be found.",
            "The provider could not find a referenced image.",
        ),
        (
            "The provider could not download an image.",
            "The provider could not download a referenced image.",
        ),
        (
            "An account budget was reached.",
            "The OpenRouter account's spending limit was reached.",
        ),
        (
            "Other requests are using the available spending budget.",
            "Other requests are holding the available account budget.",
        ),
        (
            "The request was blocked by permissions, a guardrail or moderation.",
            "Account policy or moderation blocked this request.",
        ),
        (
            "No endpoint supports this parameter combination.",
            "No provider supports the selected parameter combination.",
        ),
        (
            "This model cannot take this kind of request right now.",
            "This model does not support the requested parameters.",
        ),
        (
            "No provider is available for this model and routing policy.",
            "No provider is available for this model and routing policy.",
        ),
        (
            "The upstream provider failed.",
            "The upstream provider failed while processing this request.",
        ),
        (
            "The provider encountered an internal error.",
            "The provider encountered an internal failure.",
        ),
    ] {
        // A complete known classifier sentence plus its fixed remedy is accepted;
        // arbitrary text beginning with it must not be treated as trusted metadata.
        if trusted_hints().contains(&hint) && hint.starts_with(prefix) {
            return sentence;
        }
    }
    match status {
        Some(401) => return "Key rejected; OpenRouter refused this key.",
        Some(402) => return "The OpenRouter account or key has insufficient credits.",
        Some(403) => {
            return "OpenRouter refused access; account permissions, guardrails or spending limits may block this request.";
        }
        Some(404) => return "The selected model is missing or retired.",
        Some(413) => return "The request exceeds the provider's body size limit.",
        Some(429) => {
            return "The provider is rate limiting this request; the reset time is unknown.";
        }
        Some(400 | 422) => return "The provider rejected the request parameters.",
        Some(500..=503) => return "The provider service could not process this request.",
        Some(504) => return "The provider timed out before completing the reply.",
        _ => {}
    }
    match code {
        CONTEXT_TOO_LARGE | MESSAGE_TOO_LARGE => {
            "The material exceeds a selected model's size or context limit."
        }
        PROVIDER_TIMEOUT => "The provider timed out before completing the reply.",
        PROVIDER_NETWORK_ERROR => "The connection dropped before the reply completed.",
        MODEL_UNAVAILABLE => "The selected model is unavailable.",
        MODEL_PARAMETER_UNSUPPORTED => {
            "The selected model does not support these request settings."
        }
        MODE_INVALID_OUTPUT
        | JUDGE_INVALID_MODE_OUTPUT
        | JUDGE_INVALID_VERDICT
        | JUDGE_INVALID_RANKING => {
            "The model returned an answer that did not match the required format."
        }
        RATE_LIMITED => "The provider is rate limiting this request; the reset time is unknown.",
        CREDENTIALS_MISSING => "No OpenRouter key is configured.",
        CONFIG_INVALID => "A configuration setting cannot be used.",
        DAILY_MAX_REACHED => "This request exceeds the remaining spending allowance.",
        WORK_CANCELLED => "The work was cancelled before completion.",
        PROVIDER_ERROR => {
            "The provider could not complete this reply; it supplied no recognized failure classification."
        }
        SESSION_NOT_FOUND | ROOM_NOT_FOUND => "This saved session could not be found.",
        CONTEST_NOT_FOUND | DEBATE_NOT_FOUND | CASE_NOT_FOUND => "Run not found.",
        INVALID_ENVELOPE | UNSUPPORTED_VERSION => {
            "This request uses an unsupported format or version."
        }
        INVALID_COMMAND | COMMAND_NOT_IMPLEMENTED => "This command or option is not supported.",
        RECIPIENT_REQUIRED => "The message needs a recipient.",
        UNKNOWN_RECIPIENT => "This recipient is not a configured room member.",
        INVALID_REFERENCE | JUDGE_QUOTE_REQUIRED => {
            "This saved reference could not be used; choose an available saved reply to quote."
        }
        STORAGE_LIMIT => "The saved-data limit prevents this request from continuing.",
        DATA_DIR_NOT_WRITABLE => "Squad could not write to the saved-data folder.",
        UNAVAILABLE | NOT_READY => "The room is not available to complete this command yet.",
        COST_UNKNOWN => {
            "Required cost information is unavailable; this operation cannot be priced or accounted for safely."
        }
        INTERNAL_ERROR => {
            "The operation failed inside Squad; existing files are kept for inspection."
        }
        _ => {
            "This operation could not complete in the current room state; inspect retained work before submitting again."
        }
    }
}

fn trusted_hints() -> &'static [&'static str] {
    &[
        "The API key is invalid or disabled. Replace the key",
        "The account or key has insufficient credits. Add credits or raise the key limit",
        "This model is missing or retired. Choose another model",
        "The request exceeds the model's context limit. Shorten it or choose a model with a larger context",
        "The account daily free-request quota is exhausted. Stop free calls. Completed work is saved; wait for the reset or review a paid roster quote",
        "Too many requests. Wait before retrying",
        "The provider timed out. Retry the request",
        "The request was rejected. Edit it before trying again",
        "A message in the request is invalid. Edit the message or choose another model",
        "The output token limit was reached. Increase the output allowance or request a shorter answer",
        "The request exceeds a token budget. Reduce its size or review account limits",
        "A message field is too long. Shorten that field",
        "The key lacks permission or a guardrail blocked this request. Review the account policy with your administrator",
        "A request precondition failed. Refresh the request before trying again",
        "The request body is too large. Shorten it before trying again",
        "The provider cannot process these parameters. Edit the request",
        "The model declined the request. Review the request and the provider's usage policy",
        "An image is unreadable. Replace it",
        "An image exceeds the size limit. Reduce its dimensions or file size",
        "An image is below the size limit. Use a larger image",
        "The image format is unsupported. Convert the image",
        "The referenced image could not be found. Replace its reference",
        "The provider could not download an image. Check its address and access",
        "An account budget was reached. Ask your administrator to raise it or wait for its reset",
        "Other requests are using the available spending budget. Wait for Retry-After before retrying",
        "The request was blocked by permissions, a guardrail or moderation. Review the request and account policy",
        "No endpoint supports this parameter combination. Check endpoint capabilities, use validated prompt-only output when permitted, or choose a compatible model",
        "This model cannot take this kind of request right now. Retry without optional parameters or choose another model",
        "No provider is available for this model and routing policy. Retry later or choose another model",
        "The upstream provider failed. Retry later or choose another model",
        "The provider encountered an internal error. Retry later",
    ]
}

/// Unwrap serialized domain errors, bounded so a reflected body cannot exhaust
/// the parser. Only enum codes and numeric HTTP status survive this operation.
pub fn unwrap_error(code: ErrorCode, text: &str) -> (ErrorCode, Option<u16>) {
    if !matches!(
        code,
        ErrorCode::INTERNAL_ERROR | ErrorCode::UNAVAILABLE | ErrorCode::PROVIDER_ERROR
    ) {
        return (code, None);
    }
    if text.len() > 65_536 {
        return (code, None);
    }
    serde_json::from_str::<Value>(text)
        .ok()
        .map_or((code, None), |value| unwrap_error_value(code, &value))
}
fn unwrap_error_value(code: ErrorCode, value: &Value) -> (ErrorCode, Option<u16>) {
    fn visit(value: &Value, depth: usize) -> Option<(ErrorCode, Option<u16>)> {
        if depth > 8 {
            return None;
        }
        if let Some(text) = value.as_str() {
            if text.len() > 65_536 {
                return None;
            }
            return serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| visit(&v, depth + 1));
        }
        if value.get("messages").is_some() || value.get("requestBody").is_some() {
            return None;
        }
        if let Some(error) = value.get("error").and_then(|v| visit(v, depth + 1)) {
            return Some(error);
        }
        if let Some(found) = value
            .get("code")
            .and_then(|v| serde_json::from_value::<ErrorCode>(v.clone()).ok())
        {
            let status = value
                .get("providerStatus")
                .or_else(|| value.get("status"))
                .and_then(Value::as_u64)
                .and_then(|n| u16::try_from(n).ok());
            return Some((found, status));
        }
        for key in ["message", "text", "cause"] {
            if let Some(found) = value.get(key).and_then(|v| visit(v, depth + 1)) {
                return Some(found);
            }
        }
        None
    }
    if !matches!(
        code,
        ErrorCode::INTERNAL_ERROR | ErrorCode::UNAVAILABLE | ErrorCode::PROVIDER_ERROR
    ) {
        return (code, None);
    }
    if let Some(found) = visit(value, 0)
        && (code != ErrorCode::PROVIDER_ERROR
            || matches!(
                found.0,
                ErrorCode::PROVIDER_ERROR
                    | ErrorCode::PROVIDER_TIMEOUT
                    | ErrorCode::PROVIDER_NETWORK_ERROR
                    | ErrorCode::CONTEXT_TOO_LARGE
                    | ErrorCode::MODE_INVALID_OUTPUT
            ))
    {
        return found;
    }
    (code, None)
}

pub fn message(code: ErrorCode, status: Option<u16>, hint: &str, reference: &str) -> String {
    // This formatter receives no durable send record.
    let hint = if hint == NOT_SENT { "" } else { hint };
    let cost = UNKNOWN_CHARGE;
    format!(
        "{}\n1. Recommended: inspect retained evidence and account settings before starting more work.\n2. Edit the request or model settings without submitting new work.\n3. Exit; keep saved work.\nReference: {reference}\n{cost}\ndetails: {code:?}",
        cause(code, status, hint)
    )
}

/// Covers ErrorPayloads wherever nested, including work/debate/contest state and
/// legacy JSON-in-a-string errors. Non-error result content remains intact.
pub fn sanitize_value(value: &mut Value) {
    sanitize_with_reference(value, None, true);
}

/// Project a CLI record without interpreting successful text or objects as
/// reflected provider requests. Only error fields own diagnostic redaction.
pub fn sanitize_cli_record(value: &mut Value) {
    sanitize_with_reference(value, None, false);
}

fn sanitize_with_reference(value: &mut Value, inherited: Option<&str>, redact_content: bool) {
    match value {
        Value::Array(items) => items
            .iter_mut()
            .for_each(|value| sanitize_with_reference(value, inherited, redact_content)),
        Value::Object(map) => {
            if redact_content && map.contains_key("messages") && map.contains_key("model") {
                *value = Value::String("[private request body withheld]".into());
                return;
            }
            let inherited_reference = map
                .get("workId")
                .or_else(|| map.get("id"))
                .and_then(Value::as_str)
                .filter(|id| uuid::Uuid::parse_str(id).is_ok())
                .or(inherited)
                .map(str::to_owned);
            if let Some(raw) = map
                .get("error")
                .filter(|raw| matches!(raw, Value::String(_) | Value::Array(_) | Value::Object(_)))
            {
                let structured = raw.as_object().is_some_and(|fields| {
                    fields.get("code").is_some_and(|code| {
                        serde_json::from_value::<ErrorCode>(code.clone()).is_ok()
                    }) && ["text", "message"]
                        .iter()
                        .any(|field| fields.get(*field).and_then(Value::as_str).is_some())
                });
                if !structured {
                    // A diagnostic string is not a source-owned payload, even
                    // if its JSON claims publicCause. Keep recognized family
                    // and status facts only; discard all decoded body fields.
                    let fallback = map
                        .get("code")
                        .and_then(|code| serde_json::from_value::<ErrorCode>(code.clone()).ok())
                        .unwrap_or(ErrorCode::INTERNAL_ERROR);
                    let (code, nested_status) = unwrap_error_value(fallback, raw);
                    let status = map
                        .get("providerStatus")
                        .and_then(Value::as_u64)
                        .and_then(|status| u16::try_from(status).ok())
                        .or(nested_status);
                    let text = message(
                        code,
                        status,
                        "",
                        inherited_reference
                            .as_deref()
                            .unwrap_or("saved event; use its event or run identifier"),
                    );
                    map.insert("error".into(), serde_json::json!({"code":code,"text":text,"retryable":false,"providerStatus":status}));
                }
            }
            if let Some(provider) = map.get_mut("provider_error") {
                let status = provider
                    .get("status")
                    .and_then(Value::as_u64)
                    .and_then(|n| u16::try_from(n).ok());
                let specific = provider
                    .get("message")
                    .and_then(Value::as_str)
                    .and_then(recognized_cause);
                let mut public = message(
                    ErrorCode::PROVIDER_ERROR,
                    status,
                    "",
                    inherited_reference
                        .as_deref()
                        .unwrap_or("owning usage record"),
                );
                if let Some(specific) = specific {
                    public =
                        public.replacen(cause(ErrorCode::PROVIDER_ERROR, status, ""), specific, 1);
                }
                *provider = serde_json::json!({"message":public,"status":status});
            }
            let error = map
                .get("code")
                .and_then(|v| serde_json::from_value::<ErrorCode>(v.clone()).ok());
            if let Some(code) =
                error.filter(|_| map.contains_key("text") || map.contains_key("message"))
            {
                let key = if map.contains_key("text") {
                    "text"
                } else {
                    "message"
                };
                let raw = map.get(key).and_then(Value::as_str).unwrap_or("");
                let (code, nested_status) = unwrap_error(code, raw);
                let status = map
                    .get("providerStatus")
                    .and_then(Value::as_u64)
                    .and_then(|n| u16::try_from(n).ok())
                    .or(nested_status);
                let declared = map
                    .get("publicCause")
                    .and_then(|value| {
                        serde_json::from_value::<crate::PublicCause>(value.clone()).ok()
                    })
                    .filter(|cause| !cause.proves_request_not_sent());
                let raw_hint = map
                    .get("providerMessage")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let hint = if raw_hint == NOT_SENT { "" } else { raw_hint };
                let reference = map
                    .get("workId")
                    .or_else(|| map.get("relatedEventId"))
                    .and_then(Value::as_str)
                    .filter(|s| uuid::Uuid::parse_str(s).is_ok())
                    .or(inherited_reference.as_deref())
                    .unwrap_or("saved event; use its event or run identifier");
                let quota_hint = crate::free_quota::public_metadata(status, hint);
                let keep_hint = hint == NOT_SENT || quota_hint.is_some();

                let mut safe = message(code, status, hint, reference);
                let specific = if let Some(cause) = &declared {
                    Some(cause.sentence())
                } else if code == ErrorCode::DAILY_MAX_REACHED {
                    budget_cause(raw)
                } else if code == ErrorCode::INTERNAL_ERROR && raw == "Invalid stored contract" {
                    Some("The saved result does not match its expected data format; existing files are kept.".into())
                } else {
                    raw.lines()
                        .next()
                        .and_then(recognized_cause)
                        .map(str::to_owned)
                };
                if let Some(specific) = specific.filter(|specific| specific != NOT_SENT) {
                    safe = safe.replacen(cause(code, status, hint), &specific, 1);
                }
                if let Some(cause) = declared {
                    map.insert(
                        "publicCause".into(),
                        serde_json::to_value(cause).unwrap_or(Value::Null),
                    );
                } else {
                    map.remove("publicCause");
                }
                // Generic legacy errors may carry both fields. Neither field
                // is a safe diagnostic side channel.
                for field in ["text", "message"] {
                    if map.contains_key(field) {
                        map.insert(field.into(), Value::String(safe.clone()));
                    }
                }
                map.insert(
                    "code".into(),
                    serde_json::to_value(code).unwrap_or(Value::Null),
                );
                if let Some(quota_hint) = quota_hint {
                    map.insert("providerMessage".into(), Value::String(quota_hint));
                } else if !keep_hint {
                    map.remove("providerMessage");
                }
                for field in [
                    "relatedEventId",
                    "workId",
                    "debateId",
                    "caseId",
                    "contestId",
                ] {
                    if !map
                        .get(field)
                        .and_then(Value::as_str)
                        .is_some_and(|id| uuid::Uuid::parse_str(id).is_ok())
                    {
                        map.remove(field);
                    }
                }
                let retry = map
                    .remove("retryAction")
                    .and_then(|value| serde_json::from_value::<crate::RetryAction>(value).ok());
                if let Some(retry) = retry {
                    map.insert("retryAction".into(), serde_json::json!(retry));
                }
                let cursor = map
                    .remove("earliestCursor")
                    .and_then(|value| serde_json::from_value::<crate::Cursor>(value).ok());
                if let Some(cursor) = cursor {
                    map.insert("earliestCursor".into(), serde_json::json!(cursor));
                }
                if !map.get("retryable").is_some_and(Value::is_boolean) {
                    map.remove("retryable");
                }
                map.remove("providerStatus");
                if let Some(status) = status {
                    map.insert("providerStatus".into(), Value::from(status));
                }
                // Legacy nested JSON can add arbitrary diagnostic fields beside
                // the typed payload. Only public protocol fields may survive.
                map.retain(|key, _| {
                    [
                        "code",
                        "text",
                        "message",
                        "retryable",
                        "relatedEventId",
                        "workId",
                        "debateId",
                        "caseId",
                        "contestId",
                        "earliestCursor",
                        "retryAction",
                        "providerStatus",
                        "providerMessage",
                        "publicCause",
                    ]
                    .contains(&key.as_str())
                });
            }
            if map.get("status").and_then(Value::as_str) == Some("forfeit") {
                let code = if map.get("reasonCode").and_then(Value::as_str) == Some("timeout") {
                    ErrorCode::PROVIDER_TIMEOUT
                } else {
                    ErrorCode::PROVIDER_ERROR
                };
                map.insert(
                    "text".into(),
                    Value::String(message(
                        code,
                        None,
                        "",
                        inherited_reference
                            .as_deref()
                            .unwrap_or("saved forfeit event"),
                    )),
                );
            }
            for child in map.values_mut() {
                sanitize_with_reference(child, inherited_reference.as_deref(), redact_content);
            }
        }
        Value::String(text) if redact_content => {
            *text = redact_text(text);
        }
        _ => {}
    }
}

/// Recognize only complete locally authored public causes, never provider prose.
pub fn empty_response_cause(kind: u8) -> &'static str {
    match kind {
        0 => "The provider returned no visible answer.",
        1 => "The provider returned reasoning without a visible answer.",
        2 => "The provider reached its output limit before completing a visible answer.",
        3 => "The provider exhausted its output limit on reasoning without a visible answer.",
        4 => "The model declined the request without a usable answer.",
        5 => "The provider returned a tool call instead of the required visible answer.",
        _ => "The provider returned an error instead of a visible answer.",
    }
}

pub fn recognized_cause(text: &str) -> Option<&'static str> {
    for known in [
        PATCH_CUT_OFF,
        PATCH_RETRY_UNFUNDED,
        PATCH_INVALID,
        RATE_LIMIT_DEADLINE,
    ] {
        if text == known {
            return Some(known);
        }
    }
    for kind in 0..=6 {
        let sentence = empty_response_cause(kind);
        if text == sentence {
            return Some(sentence);
        }
    }
    for status in [
        None,
        Some(400),
        Some(401),
        Some(402),
        Some(403),
        Some(404),
        Some(413),
        Some(422),
        Some(429),
        Some(500),
        Some(504),
    ] {
        let sentence = cause(ErrorCode::PROVIDER_ERROR, status, "");
        if text == sentence {
            return Some(sentence);
        }
    }
    for hint in trusted_hints() {
        let sentence = cause(ErrorCode::PROVIDER_ERROR, None, hint);
        if text == sentence {
            return Some(sentence);
        }
    }
    (text == NOT_SENT).then_some(NOT_SENT)
}

/// Last-mile protection for credential-shaped text and reflected HTTP requests.
/// Error bodies themselves are discarded before this helper; it is also used by
/// diagnostic logs so a different credential than the configured key is covered.
pub fn redact_text(text: &str) -> String {
    fn request(value: &Value, depth: usize) -> bool {
        if depth > 8 {
            return true;
        }
        match value {
            Value::Object(map) => {
                map.keys().any(|key| {
                    matches!(
                        key.as_str(),
                        "messages" | "authorization" | "requestBody" | "request_body"
                    )
                }) || map.values().any(|v| request(v, depth + 1))
            }
            Value::Array(values) => values.iter().any(|v| request(v, depth + 1)),
            Value::String(text) if text.len() < 1_048_576 => serde_json::from_str::<Value>(text)
                .ok()
                .is_some_and(|value| request(&value, depth + 1)),
            _ => false,
        }
    }
    let normalized = text.replace('\\', "");
    if (normalized.contains("\"messages\"")
        && (normalized.contains("\"model\"") || normalized.contains("\"role\"")))
        || (normalized.contains("messages:")
            && normalized.contains("model:")
            && normalized.contains("content:"))
    {
        return "[private request body withheld]".into();
    }
    if text.len() < 1_048_576
        && serde_json::from_str::<Value>(text)
            .ok()
            .is_some_and(|value| request(&value, 0))
    {
        return "[private request body withheld]".into();
    }
    if let (Some(start), Some(end)) = (text.find('{'), text.rfind('}'))
        && start <= end
        && end - start < 1_048_576
        && serde_json::from_str::<Value>(&text[start..=end])
            .ok()
            .is_some_and(|v| request(&v, 0))
    {
        return "[private request body withheld]".into();
    }
    if text.to_ascii_lowercase().contains("request body:") {
        return "[private request body withheld]".into();
    }
    redact_credentials(text)
}

/// Redact credentials in committed answer content without interpreting its examples.
pub fn redact_credentials(text: &str) -> String {
    static BEARER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r#"((?:^|[^\p{L}\p{N}/-])(?i:bearer)(?:~~)?)(?:([\s*_:=\"'`(\[{]+?)\[REDACTED\](?:[A-Za-z0-9._~+/-]+=*)?|([\s*_:=\"'`(\[{]+)[A-Za-z0-9._~+/-]+=*)"#,
        )
        .expect("valid Bearer credential pattern")
    });

    // Keep the marker and opening punctuation, but bound a hostile separator run.
    let text = BEARER.replace_all(text, |caps: &regex::Captures| {
        let separator = caps
            .get(2)
            .or_else(|| caps.get(3))
            .map_or("", |m| m.as_str());
        let bounded = if separator.chars().count() > 8 {
            let mut out = String::new();
            for c in separator.chars() {
                let last = out.chars().last();
                if c.is_whitespace() {
                    if last.is_some_and(char::is_whitespace) {
                        continue;
                    }
                    out.push(' ');
                } else if last != Some(c) {
                    out.push(c);
                }
            }
            out.chars().take(8).collect()
        } else {
            separator.to_owned()
        };
        format!("{}{bounded}[REDACTED]", &caps[1])
    });
    let mut out = String::new();
    let is_token = |c: char| c.is_ascii_alphanumeric() || "-._~+/=".contains(c);
    for word in text.split_inclusive(char::is_whitespace) {
        let token = word.trim_end_matches(char::is_whitespace);
        let whitespace = &word[token.len()..];
        let lower = token.to_ascii_lowercase();
        let mut written = 0;
        for (start, _) in lower.match_indices("sk-") {
            if start < written || token[..start].ends_with(|c: char| c.is_ascii_alphanumeric()) {
                continue;
            }
            let end = token[start..]
                .find(|c| !is_token(c))
                .map_or(token.len(), |i| start + i);
            if end - start >= 12 {
                out.push_str(&token[written..start]);
                out.push_str("[REDACTED]");
                written = end;
            }
        }
        out.push_str(&token[written..]);
        out.push_str(whitespace);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const KEY: &str = "sk-or-v1-0123456789abcdef0123456789abcdef";
    const TOKEN: &str = "Bearer a-different-private-token";
    const BODY: &str = r#"{"model":"private/model","messages":[{"role":"user","content":"PRIVATE_REQUEST_BODY"}]}"#;

    #[test]
    fn every_nested_error_shape_withholds_all_three_private_probes() {
        for field in ["work", "debate", "contest"] {
            for probe in [KEY, TOKEN, BODY] {
                let raw = serde_json::json!({"code":"PROVIDER_TIMEOUT","text":probe,"retryable":false,"providerMessage":probe,"metadata":{"raw":probe},"raw":probe});
                let mut event = serde_json::json!({"id":"01900000-0000-7000-8000-000000000001","payload":{field:{"workId":"01900000-0000-7000-8000-000000000001","error":raw},"providerMetadata":{"provider_error":{"raw":probe,"message":probe,"status":500}}}});
                sanitize_value(&mut event);
                let text = event.to_string();
                assert!(!text.contains(probe), "{field}");
                assert!(!text.contains("PRIVATE_REQUEST_BODY"));
                assert!(!text.contains("a-different-private-token"));
                assert!(!text.contains(KEY));
                assert!(text.contains("timed out"));
                assert!(text.contains("Reference"));
            }
        }
    }
    #[test]
    fn json_in_a_string_is_unwrapped_before_classification() {
        let raw = serde_json::json!({"error":{"code":"PROVIDER_TIMEOUT","text":KEY}}).to_string();
        assert_eq!(
            unwrap_error(ErrorCode::INTERNAL_ERROR, &raw).0,
            ErrorCode::PROVIDER_TIMEOUT
        );
        let twice = serde_json::to_string(&raw).unwrap();
        assert_eq!(
            unwrap_error(ErrorCode::INTERNAL_ERROR, &twice).0,
            ErrorCode::PROVIDER_TIMEOUT
        );
    }
    #[test]
    fn context_code_cannot_be_reclassified_by_a_reflected_key_sentence() {
        assert!(cause(ErrorCode::PROVIDER_ERROR, Some(403), "An account budget was reached. Ask your administrator to raise it or wait for its reset").contains("spending limit"));
        assert!(
            cause(
                ErrorCode::PROVIDER_ERROR,
                Some(400),
                "The provider could not download an image. Check its address and access"
            )
            .contains("download a referenced image")
        );
        assert!(
            cause(
                ErrorCode::CONTEXT_TOO_LARGE,
                Some(413),
                "The API key is invalid or disabled. Replace the key"
            )
            .contains("size limit")
        );
    }
    #[test]
    fn log_redaction_covers_other_keys_tokens_and_full_requests() {
        let mut structured =
            serde_json::json!({"diagnostic":serde_json::from_str::<Value>(BODY).unwrap()});
        sanitize_value(&mut structured);
        assert!(!structured.to_string().contains("PRIVATE_REQUEST_BODY"));
        for probe in [KEY, TOKEN, BODY] {
            let text = redact_text(probe);
            assert!(!text.contains(KEY));
            assert!(!text.contains("a-different-private-token"));
            assert!(!text.contains("PRIVATE_REQUEST_BODY"));
        }
    }
    #[test]
    fn budget_amounts_need_the_known_local_sentence() {
        assert!(
            budget_cause("This step may cost up to $4.20; $1.50 is left of today's $10.00 limit.")
                .unwrap()
                .contains("$4.20; $1.50")
        );
        assert!(budget_cause("receipt $10.00 versus price $1.50; $4.20").is_none());
    }
    #[test]
    fn escaped_requests_and_spaced_bearer_tokens_are_private() {
        for probe in [
            format!("debug: {}", serde_json::to_string(BODY).unwrap()),
            "Authorization: Bearer   a-different-private-token".into(),
        ] {
            let text = redact_text(&probe);
            assert!(!text.contains("PRIVATE_REQUEST_BODY"));
            assert!(!text.contains("a-different-private-token"));
        }
    }
    #[test]
    fn quota_metadata_keeps_only_validated_reset_facts() {
        let received = 1_800_000_000_000_i64;
        let plausible = received + 3_600_000;
        let bogus = received + 7 * 86_400_000;
        for (reset, should_keep) in [(plausible, true), (bogus, false)] {
            let raw = serde_json::json!({
                "error": {
                    "message": BODY,
                    "metadata": {
                        "limit_source": "openrouter_free_tier_daily",
                        "quota_reset_ms": reset,
                        "quota_received_ms": received,
                        "raw": KEY,
                        "authorization": TOKEN
                    }
                }
            })
            .to_string();
            let safe = crate::free_quota::public_metadata(Some(429), &raw).unwrap();
            for private in [KEY, "a-different-private-token", "PRIVATE_REQUEST_BODY"] {
                assert!(!safe.contains(private), "{reset}");
            }
            if should_keep {
                assert!(
                    safe.contains(&reset.to_string()),
                    "plausible reset should be kept"
                );
                assert!(
                    safe.contains("\"quota_reset_ignored\":false"),
                    "plausible reset should not be ignored"
                );
            } else {
                assert!(
                    !safe.contains(&reset.to_string()),
                    "future bogus reset should be dropped"
                );
                assert!(
                    safe.contains("\"quota_reset_ignored\":true"),
                    "future bogus reset should be flagged ignored"
                );
            }
        }
    }
    #[test]
    fn known_unsent_failure_remains_distinct_from_unknown_dispatch() {
        assert_eq!(cause(ErrorCode::PROVIDER_ERROR, None, NOT_SENT), NOT_SENT);
        assert_ne!(cause(ErrorCode::PROVIDER_NETWORK_ERROR, None, ""), NOT_SENT);
    }
}

/// Older saved Markdown may predate structured failure records. Reserved
/// diagnostic sections are replaced, not parsed as provider-authored Markdown.
pub fn shareable_report(text: &str) -> String {
    shareable_report_with_causes(text, &std::collections::BTreeMap::new())
}

/// The typed causes come from retained error records, never from Markdown.
/// Legacy documents still receive conservative cleaning. A matching work and
/// attempt lets freshly generated reports preserve all source-owned facts.
pub fn shareable_report_with_causes(
    text: &str,
    causes: &std::collections::BTreeMap<(String, u32), crate::PublicCause>,
) -> String {
    let lines = text.lines().collect::<Vec<_>>();
    let mut out = String::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let level = line
            .trim_start()
            .chars()
            .take_while(|ch| *ch == '#')
            .count();
        if level > 0
            && (line.contains("Provider diagnostic ·") || line.contains("Call failure details ·"))
        {
            let mut end = index + 1;
            while end < lines.len() {
                let next = lines[end]
                    .trim_start()
                    .chars()
                    .take_while(|ch| *ch == '#')
                    .count();
                if next > 0 && next <= level {
                    break;
                }
                end += 1;
            }
            let body = lines[index + 1..end].join("\n");
            let code = body
                .lines()
                .filter_map(|line| {
                    line.strip_prefix("Code: ")
                        .or_else(|| line.strip_prefix("details: "))
                })
                .find_map(|line| {
                    serde_json::from_value::<ErrorCode>(Value::String(
                        line.split(|ch: char| !ch.is_ascii_uppercase() && ch != '_')
                            .next()
                            .unwrap_or("")
                            .into(),
                    ))
                    .ok()
                })
                .unwrap_or(ErrorCode::PROVIDER_ERROR);
            let first = body
                .lines()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("");
            let mut safe_cause = if matches!(
                code,
                ErrorCode::CONTEXT_TOO_LARGE | ErrorCode::MESSAGE_TOO_LARGE
            ) {
                cause(code, None, "")
            } else {
                recognized_cause(first).unwrap_or_else(|| cause(code, None, ""))
            }
            .to_owned();
            let joined = format!("{line} {body}");
            let reference_text = body
                .lines()
                .find_map(|line| line.strip_prefix("Reference: "))
                .unwrap_or(&joined);
            let reference = reference_text
                .split_whitespace()
                .find(|word| {
                    uuid::Uuid::parse_str(
                        word.trim_matches(|ch: char| !ch.is_ascii_hexdigit() && ch != '-'),
                    )
                    .is_ok()
                })
                .unwrap_or("saved failure section");
            let attempt = line
                .rsplit_once(" · attempt ")
                .and_then(|(_, number)| number.parse::<u32>().ok())
                .unwrap_or(1);
            let key = reference.trim_matches(|ch: char| !ch.is_ascii_hexdigit() && ch != '-');
            let declared = causes.get(&(key.to_owned(), attempt));
            if let Some(cause) = declared.filter(|cause| !cause.proves_request_not_sent()) {
                safe_cause = cause.sentence();
            } else if safe_cause == NOT_SENT {
                safe_cause = cause(code, None, "").into();
            }
            let heading = if line.contains("Call failure details ·") {
                line.to_owned()
            } else {
                format!("{} Public call failure", "#".repeat(level))
            };
            let charge = UNKNOWN_CHARGE;
            out.push_str(&format!("{heading}\n\n{safe_cause}\n1. Recommended: inspect retained evidence before starting more work.\n2. Edit the request or settings without submitting.\n3. Stop; keep saved work.\nReference: {reference}\n{charge}\ndetails: {code:?}\n\n"));
            index = end;
            continue;
        }
        out.push_str(line);
        out.push('\n');
        index += 1;
    }
    if !text.ends_with('\n') && out.ends_with('\n') {
        out.pop();
    }
    redact_text(&out)
}

pub fn cost_cause(text: &str) -> &'static str {
    let lower = text.to_ascii_lowercase();
    if lower.contains("price ceiling") {
        "This saved attempt has no matching verified price ceiling; it cannot authorize another call safely."
    } else if lower.contains("charges per web search") {
        "The selected model's per-search charges cannot be bounded safely."
    } else if lower.contains("forecast") || lower.contains("token samples") {
        "The cost forecast could not be computed from the saved token estimates."
    } else if lower.contains("pricing is unavailable")
        || lower.contains("cannot price")
        || lower.contains("published prices")
    {
        "No usable price is available for a selected model, so this call cannot be quoted safely."
    } else if lower.contains("receipt")
        || lower.contains("unreconciled")
        || lower.contains("pending")
    {
        "Cost unknown: this call has no final receipt."
    } else {
        "Required cost information is unavailable; this operation cannot be priced or accounted for safely."
    }
}

pub fn budget_cause(text: &str) -> Option<String> {
    if !text.starts_with("This step may cost up to $")
        || !(text.contains(" is left of today's $") || text.contains(" remains of today's $"))
        || !text.contains(" limit.")
    {
        return None;
    }
    let amounts = text
        .split('$')
        .skip(1)
        .filter_map(|part| {
            part.chars()
                .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
                .collect::<String>()
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite() && *number >= 0.0)
        })
        .take(3)
        .collect::<Vec<_>>();
    if let [needed, left, limit] = amounts.as_slice() {
        Some(format!(
            "This step may cost up to {}; {} remains of today's {} limit.",
            crate::human_money::usd(*needed, crate::human_money::Rounding::Up),
            crate::human_money::usd(*left, crate::human_money::Rounding::Down),
            crate::human_money::usd(*limit, crate::human_money::Rounding::Down)
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod round_three_regressions {
    use super::*;
    #[test]
    fn both_legacy_error_fields_and_retry_remedies_are_cleaned() {
        let mut value = serde_json::json!({"error":{"code":"PROVIDER_TIMEOUT","text":"OLD_INTERNAL_TEXT","message":"OLD_INTERNAL_MESSAGE","providerMessage":"The provider timed out. Retry the request","retryable":false}});
        sanitize_value(&mut value);
        let text = value.to_string();
        for private in [
            "OLD_INTERNAL_TEXT",
            "OLD_INTERNAL_MESSAGE",
            "Retry the request",
        ] {
            assert!(!text.contains(private), "{text}");
        }
    }
    #[test]
    fn every_dispatched_judge_failure_discloses_charge_uncertainty() {
        for code in [
            ErrorCode::JUDGE_INVALID_VERDICT,
            ErrorCode::JUDGE_INVALID_RANKING,
        ] {
            assert!(message(code, None, "", "saved work").contains(UNKNOWN_CHARGE));
        }
    }
    #[test]
    fn shareable_cleanup_preserves_the_charge_disclosure() {
        let text = format!(
            "### Call failure details · 01900000-0000-7000-8000-000000000001\n\n{}\n",
            message(
                ErrorCode::PROVIDER_TIMEOUT,
                None,
                "",
                "01900000-0000-7000-8000-000000000001"
            )
        );
        assert!(shareable_report(&text).contains(UNKNOWN_CHARGE));
    }
}
