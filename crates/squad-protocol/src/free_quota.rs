//! Durable account-wide daily free quota facts shared by clients and scheduler.
use crate::*;

/// Accept only positive, representable Unix-millisecond quota resets.
pub fn reset_millis(value: &serde_json::Value) -> Option<i64> {
    let millis = value.as_i64().or_else(|| value.as_str()?.parse().ok())?;
    (millis > 0 && chrono::DateTime::from_timestamp_millis(millis).is_some()).then_some(millis)
}

/// Daily resets may be at most one day plus an hour of clock skew after receipt.
pub const DAILY_RESET_HORIZON_MS: i64 = 25 * 60 * 60 * 1_000;

fn reset_candidates(meta: &serde_json::Value) -> impl Iterator<Item = i64> + '_ {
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
}

/// Shared parser for normalized receipts and recorded provider quota headers.
/// Filter each candidate before taking the later believable daily reset.
pub fn metadata_reset_at(meta: &serde_json::Value, received_ms: i64) -> Option<i64> {
    reset_candidates(meta)
        .filter(|reset| *reset <= received_ms.saturating_add(DAILY_RESET_HORIZON_MS))
        .max()
}

pub fn has_implausible_reset(meta: &serde_json::Value, received_ms: i64) -> bool {
    reset_candidates(meta).any(|reset| reset > received_ms.saturating_add(DAILY_RESET_HORIZON_MS))
}

pub fn metadata_reset(meta: &serde_json::Value) -> Option<i64> {
    let now = now().timestamp_millis();
    // A receipt anchor prevents a rejected reset becoming believable on replay.
    let received = meta
        .get("quota_received_ms")
        .and_then(reset_millis)
        .unwrap_or(now)
        .min(now);
    metadata_reset_at(meta, received)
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn daily_reset_filters_each_candidate_before_choosing_later() {
        let received = 1_800_000_000_000;
        let valid = received + 24 * 60 * 60 * 1_000;
        let meta = json!({"quota_reset_ms":valid,
            "headers":{"X-RateLimit-Reset":received + 7 * 86_400_000}});
        assert_eq!(metadata_reset_at(&meta, received), Some(valid));
        assert!(has_implausible_reset(&meta, received));
        assert_eq!(
            metadata_reset_at(
                &json!({"quota_reset_ms":received + DAILY_RESET_HORIZON_MS}),
                received
            ),
            Some(received + DAILY_RESET_HORIZON_MS)
        );
        assert_eq!(
            metadata_reset_at(
                &json!({"quota_reset_ms":received + DAILY_RESET_HORIZON_MS + 1}),
                received
            ),
            None
        );
    }

    #[test]
    fn receipt_anchor_prevents_replay_making_bogus_reset_believable() {
        let received = now().timestamp_millis() - 6 * 86_400_000;
        let meta = json!({"quota_received_ms":received,"quota_reset_ms":received + 7 * 86_400_000});
        assert_eq!(metadata_reset(&meta), None);
    }
}
