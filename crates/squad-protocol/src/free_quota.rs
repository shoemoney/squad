//! Durable account-wide daily free quota facts shared by clients and scheduler.
use crate::*;

pub fn reset(error: &ErrorPayload) -> Option<DateTime> {
    if error.provider_status != Some(429) {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(error.provider_message.as_deref()?).ok()?;
    reset_metadata(&value)
}

fn reset_metadata(value: &serde_json::Value) -> Option<DateTime> {
    let meta = value.pointer("/error/metadata")?;
    if meta.get("limit_source").and_then(serde_json::Value::as_str)
        != Some("openrouter_free_tier_daily")
        && !value
            .pointer("/error/message")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|s| s.contains("free-models-per-day"))
    {
        return None;
    }
    let reset = meta
        .get("quota_reset_ms")
        .or_else(|| meta.pointer("/headers/X-RateLimit-Reset"))?;
    let millis = reset.as_i64().or_else(|| reset.as_str()?.parse().ok())?;
    chrono::DateTime::from_timestamp_millis(millis)
}

/// Retain only validated quota facts, never the upstream message or body.
pub fn public_metadata(status: Option<u16>, raw: &str) -> Option<String> {
    if status != Some(429) {
        return None;
    }
    let value = serde_json::from_str::<serde_json::Value>(raw).ok()?;
    let reset = reset_metadata(&value)?;
    Some(serde_json::json!({"error":{"message":"Account daily free-request quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":reset.timestamp_millis()}}}).to_string())
}

pub fn line(reset: DateTime) -> String {
    format!(
        "Account daily free-request quota exhausted; completed work is saved. Resets {}. \n1. Recommended: keep the saved session and inspect usage without another call: https://openrouter.ai/activity\n2. After the reset, review settings before choosing whether to resume this session with squad -r; paid work needs a new approval.\n3. Quit; keep completed work.",
        reset
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
    )
}

pub fn now() -> DateTime {
    chrono::Utc::now()
}
