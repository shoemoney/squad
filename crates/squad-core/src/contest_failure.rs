//! Plain display causes; original ErrorPayload stays in committed evidence.
use squad_protocol::{ErrorCode, ErrorPayload};
pub fn reason(error: &ErrorPayload) -> String {
    // The bounded summary contains the provider's readable reason. Keep it in
    // the room while the original raw diagnostic stays in F7 and reports.
    if matches!(error.provider_status, Some(400 | 404 | 413 | 422))
        && let Some((_, reason)) = error
            .text
            .as_str()
            .split_once("provider rejected the request: ")
    {
        return format!("its provider rejected the request: {reason}");
    }
    if error.text.as_str().contains("answer was cut off") {
        return "the answer was cut off".into();
    }
    let message = error.provider_message.as_deref().unwrap_or("");
    let lower = message.to_lowercase();
    if error.code == ErrorCode::PROVIDER_TIMEOUT {
        for prefix in ["produced no output for ", "sent no provider activity for "] {
            if let Some(duration) = message.strip_prefix(prefix)
                && duration.chars().all(|c| {
                    c.is_ascii_digit() || c.is_ascii_whitespace() || c.is_ascii_alphabetic()
                })
            {
                return format!(
                    "its provider sent no response for {}",
                    duration.trim_end_matches('.')
                );
            }
        }
        return "it ran out of time".into();
    }
    if lower.contains("output limit") {
        return "its provider reached the answer length limit without finishing".into();
    }
    if lower.contains("reasoning only") {
        return "its provider thought about the question but returned no answer".into();
    }
    if lower.contains("no visible answer") {
        return "its provider returned no answer".into();
    }
    match (error.code, error.provider_status) {
        (_, Some(429)) | (ErrorCode::RATE_LIMITED, _) => "its provider was rate limiting it".into(),
        (_, Some(401 | 403)) => "its provider refused account access".into(),
        (_, Some(402)) => "its provider required account credits".into(),
        (_, Some(400 | 422)) => "its provider rejected the request".into(),
        (_, Some(404)) => "its provider could not find the model".into(),
        (_, Some(502..=504)) => "its provider was temporarily unavailable".into(),
        (ErrorCode::PROVIDER_NETWORK_ERROR, _) => "the connection to its provider failed".into(),
        (
            ErrorCode::JUDGE_INVALID_VERDICT
            | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
            | ErrorCode::MODE_INVALID_OUTPUT
            | ErrorCode::JUDGE_INVALID_RANKING,
            _,
        ) => "its answer could not be used for this step".into(),
        (ErrorCode::WORK_CANCELLED, _) => "it was stopped".into(),
        (ErrorCode::DAILY_MAX_REACHED, _) => "the daily spending limit was reached".into(),
        (ErrorCode::COST_EXCEEDED_APPROVAL, _) => {
            "its provider charged more than the contest approved".into()
        }
        _ => "its provider could not complete the request".into(),
    }
}

pub(crate) fn saved_reason(error: &ErrorPayload) -> String {
    match error.provider_status {
        Some(400 | 404 | 413 | 422) => "its provider rejected the request".into(),
        _ => reason(error),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_causes_keep_known_facts_without_raw_codes() {
        for (code, status, message, expected) in [
            (
                "PROVIDER_ERROR",
                Some(429),
                "retry-after: 43.632 seconds",
                "rate limiting",
            ),
            (
                "PROVIDER_ERROR",
                Some(400),
                "Bad request",
                "rejected the request",
            ),
            (
                "PROVIDER_ERROR",
                Some(503),
                "Unavailable",
                "temporarily unavailable",
            ),
            (
                "PROVIDER_TIMEOUT",
                None,
                "produced no output for 90 seconds",
                "no response for 90 seconds",
            ),
            (
                "PROVIDER_TIMEOUT",
                None,
                "sent no provider activity for 30 seconds",
                "no response for 30 seconds",
            ),
            (
                "COST_EXCEEDED_APPROVAL",
                None,
                "",
                "provider charged more than the contest approved",
            ),
            (
                "PROVIDER_NETWORK_ERROR",
                None,
                "network failure",
                "connection",
            ),
            (
                "JUDGE_INVALID_VERDICT",
                None,
                "bad JSON",
                "could not be used",
            ),
            (
                "PROVIDER_ERROR",
                None,
                "provider exhausted its output limit without a visible answer",
                "answer length limit",
            ),
        ] {
            let error = serde_json::from_value(serde_json::json!({"code":code,"providerStatus":status,"providerMessage":message,"text":code,"retryable":false})).unwrap();
            let plain = super::reason(&error);
            assert!(plain.contains(expected), "{plain}");
            assert!(
                !plain.contains(code) && !plain.contains("43.632"),
                "{plain}"
            );
        }
    }
}
