//! Convert allowance facts into an anchored, conservative durable pause.
use squad_protocol::*;

pub const FALLBACK_WAIT_SECONDS: i64 = 3_600;

pub(crate) fn normalize(failure: &ErrorPayload, received: DateTime) -> ErrorPayload {
    if !squad_protocol::free_quota::is_allowance_refusal(failure) {
        return failure.clone();
    }
    let mut failure = failure.clone();
    let received_ms = received.timestamp_millis();
    let parsed = squad_protocol::free_quota::reset_at(&failure, received_ms);
    let implausible = squad_protocol::free_quota::implausible_reset_at(&failure, received_ms);
    let reset = parsed.filter(|reset| *reset > received);
    let mut value: serde_json::Value = failure
        .provider_message
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    if !value.is_object() {
        value = serde_json::json!({});
    }
    if !value["error"].is_object() {
        value["error"] = serde_json::json!({});
    }
    if !value["error"]["metadata"].is_object() {
        value["error"]["metadata"] = serde_json::json!({});
    }
    let meta = &mut value["error"]["metadata"];
    meta["limit_source"] = "openrouter_free_tier_daily".into();
    if let Some(reset) = reset {
        // Preserve the transport receipt when it exists; legacy failures use
        // this original local commit receipt, never a replay's wall clock.
        if meta
            .get("quota_received_ms")
            .and_then(squad_protocol::free_quota::reset_millis)
            .is_none()
        {
            meta["quota_received_ms"] = received_ms.into();
        }
        meta["quota_reset_ms"] = reset.timestamp_millis().into();
    } else {
        let reset = received + chrono::Duration::seconds(FALLBACK_WAIT_SECONDS);
        if let Some(original) = meta.get("quota_received_ms").cloned() {
            meta["quota_source_received_ms"] = original;
        }
        // This is our explicitly labelled next-check time, not a claim about
        // the provider's reset. Remove every original reset candidate so an
        // invalid timestamp can never become believable on replay.
        if let Some(original) = meta.get("quota_reset_ms").cloned() {
            meta["quota_provider_reset_ms"] = original;
        }
        if let Some(headers) = meta
            .get_mut("headers")
            .and_then(serde_json::Value::as_object_mut)
        {
            headers.retain(|name, _| !name.eq_ignore_ascii_case("x-ratelimit-reset"));
        }
        meta["quota_received_ms"] = received_ms.into();
        meta["quota_reset_ms"] = reset.timestamp_millis().into();
        meta["quota_reset_fallback"] = true.into();
        meta["quota_reset_reason"] = if implausible {
            "implausible"
        } else if parsed.is_some() {
            "stale"
        } else {
            "missing_or_invalid"
        }
        .into();
        if implausible {
            meta["quota_reset_ignored"] = true.into();
        }
        failure.text = Text::diagnostic(format!(
            "Account daily free allowance refused. The provider supplied no usable reset; fallback: retry free work no earlier than {} (one hour). Completed work is saved. [Enter] Wait (selected); [p] Review a labelled paid quote without approval; [q] Quit and keep this session.",
            reset
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
        ));
    }
    failure.provider_message = Some(value.to_string());
    failure.retryable = false;
    failure.retry_action = None;
    failure
}

pub(crate) fn fallback(failure: &ErrorPayload) -> bool {
    failure
        .provider_message
        .as_deref()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .and_then(|value| {
            value
                .pointer("/error/metadata/quota_reset_fallback")
                .and_then(serde_json::Value::as_bool)
        })
        == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn refusal(reset: i64) -> ErrorPayload {
        serde_json::from_value(json!({"code":"RATE_LIMITED","text":"Daily allowance",
            "retryable":true,"providerStatus":429,"providerMessage":json!({"error":{
            "message":"free-models-per-day","metadata":{"quota_reset_ms":reset}}}).to_string()}))
        .unwrap()
    }

    #[test]
    fn quota_fallback_uses_original_receipt_for_stale_and_implausible_resets() {
        let received = chrono::DateTime::from_timestamp_millis(1_800_000_000_000).unwrap();
        for reset in [
            received.timestamp_millis() - 1,
            received.timestamp_millis() + free_quota::DAILY_RESET_HORIZON_MS + 1,
        ] {
            let normalized = normalize(&refusal(reset), received);
            assert!(fallback(&normalized));
            let next = received + chrono::Duration::hours(1);
            assert_eq!(free_quota::reset(&normalized), Some(next));
            assert_eq!(
                free_quota::reset_at(&normalized, next.timestamp_millis() + 86_400_000),
                Some(next)
            );
            assert!(!normalized.retryable);
        }
    }

    #[test]
    fn quota_velocity_refusal_does_not_create_account_pause() {
        let mut failure = refusal(1_800_000_000_000);
        failure.text = Text::new("Requests per minute exceeded").unwrap();
        failure.provider_message =
            Some(json!({"error":{"message":"Requests per minute exceeded"}}).to_string());
        assert!(!free_quota::is_allowance_refusal(&failure));
        assert_eq!(normalize(&failure, chrono::Utc::now()), failure);
    }
}
