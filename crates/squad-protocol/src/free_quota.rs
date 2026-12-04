//! Durable account-wide daily free quota facts shared by clients and scheduler.
use crate::*;

/// Accept only positive, representable Unix-millisecond quota resets.
pub fn reset_millis(value: &serde_json::Value) -> Option<i64> {
    let millis = value.as_i64().or_else(|| value.as_str()?.parse().ok())?;
    (millis > 0 && chrono::DateTime::from_timestamp_millis(millis).is_some()).then_some(millis)
}

/// Shared parser for normalized receipts and recorded provider quota headers.
/// Header names are case insensitive; conflicting valid values keep the later reset.
pub fn metadata_reset(meta: &serde_json::Value) -> Option<i64> {
    meta.get("quota_reset_ms")
        .and_then(reset_millis)
        .into_iter()
        .chain(
            meta.get("headers")
                .and_then(serde_json::Value::as_object)
                .into_iter()
                .flatten()
                .filter(|(name, _)| name.eq_ignore_ascii_case("x-ratelimit-reset"))
                .filter_map(|(_, value)| reset_millis(value)),
        )
        .max()
}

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
    chrono::DateTime::from_timestamp_millis(metadata_reset(meta)?)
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
