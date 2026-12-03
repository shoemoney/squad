//! Durable account-wide daily free quota facts shared by clients and scheduler.
use crate::*;

pub fn reset(error: &ErrorPayload) -> Option<DateTime> {
    if error.provider_status != Some(429) {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(error.provider_message.as_deref()?).ok()?;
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

pub fn line(reset: DateTime) -> String {
    format!(
        "Account daily free-request quota exhausted; completed work is saved. Resets {}. Wait and resume this session later with squad -r, review a quote for paid members in the resumed session, or quit.",
        reset
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
    )
}

pub fn now() -> DateTime {
    chrono::Utc::now()
}
