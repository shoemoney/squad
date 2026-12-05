//! Durable account-wide daily free quota facts shared by clients and scheduler.
use crate::*;

/// Recognize either published daily allowance identifier as a complete token.
/// Hyphens and underscores belong to identifiers, so related allowance names
/// cannot accidentally acquire the account-wide daily-quota behavior.
pub fn is_daily_identifier(text: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-')))
        .any(|token| {
            token.eq_ignore_ascii_case("free-models-per-day")
                || token.eq_ignore_ascii_case("free-models-per-day-high-balance")
        })
}

#[cfg(test)]
mod daily_identifier_tests {
    #[test]
    fn matches_exact_identifier_case_insensitively_with_public_punctuation() {
        for text in [
            "free-models-per-day",
            "free-models-per-day-high-balance",
            "Rate limit exceeded: free-models-per-day.",
            "Quota \"FREE-MODELS-PER-DAY\" reached",
            "[free-models-per-day]",
            "Rate limit exceeded: free-models-per-day-high-balance.",
            "[FREE-MODELS-PER-DAY-HIGH-BALANCE]",
        ] {
            assert!(super::is_daily_identifier(text), "{text}");
        }
    }

    #[test]
    fn rejects_cousin_identifiers_and_missing_allowance() {
        for text in [
            "free-models-per-min",
            "not-free-models-per-day",
            "free-models-per-day-per-minute",
            "free-models-per-day-high-balance-per-minute",
            "free-models-per-day-high-balance2",
            "prefix-free-models-per-day-high-balance",
            "prefix-free-models-per-day",
            "free-models-per-day_extra",
            "extra_free-models-per-day",
            "free-models-per-day2",
            "2free-models-per-day",
            "ordinary request rate limit",
            "",
        ] {
            assert!(!super::is_daily_identifier(text), "{text}");
        }
    }
}

/// Durable screen facts carried in `ErrorPayload.recovery.details.freeQuotaHold`.
/// Eligibility is not proof that a provider call started.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeQuotaHoldFacts {
    pub work_id: WorkId,
    pub marker_epoch: u64,
    pub marker_seq: Cursor,
    pub expected_reset_at: Option<DateTime>,
    pub reset_received_at: Option<DateTime>,
    pub check_after: Option<DateTime>,
    pub reset_kind: FreeQuotaResetKind,
    pub state: FreeQuotaHoldState,
    /// Why a hold became eligible; absent in older saved facts and while held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_reason: Option<FreeQuotaReleaseReason>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FreeQuotaResetKind {
    Provider,
    Fallback,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FreeQuotaHoldState {
    Held,
    Rearmed,
}

/// Additive release provenance. Existing Held/Rearmed states stay readable.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FreeQuotaReleaseReason {
    ProviderReset,
    ManualReopen,
    PaidApproval,
}

impl FreeQuotaHoldFacts {
    pub fn from_error(error: &ErrorPayload) -> Option<Self> {
        serde_json::from_value(
            error
                .recovery
                .as_ref()?
                .details
                .get("freeQuotaHold")?
                .clone(),
        )
        .ok()
    }
}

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
    // No replay-wall-clock fallback: persisted legacy errors need a durable
    // local event/attempt receipt supplied through reset_at instead.
    let received = meta.get("quota_received_ms").and_then(reset_millis)?;
    metadata_reset_at(meta, received)
}

pub fn reset(error: &ErrorPayload) -> Option<DateTime> {
    reset_with_receipt(error, None)
}

/// Parse a saved legacy error against its original local acceptance time.
/// A normalized transport receipt, when present, remains authoritative.
pub fn reset_at(error: &ErrorPayload, received_ms: i64) -> Option<DateTime> {
    reset_with_receipt(error, Some(received_ms))
}

/// The provider's recorded daily reset, excluding local fallback check times.
pub fn provider_reset_at(error: &ErrorPayload, received_ms: i64) -> Option<DateTime> {
    let meta = daily_metadata(error)?;
    if meta["quota_reset_fallback"] == true {
        return None;
    }
    let received = meta
        .get("quota_received_ms")
        .and_then(reset_millis)
        .unwrap_or(received_ms);
    let reset = metadata_reset_at(&meta, received).filter(|reset| *reset > received)?;
    chrono::DateTime::from_timestamp_millis(reset)
}

/// UI warning hook for saved errors. Use the event's accepted_at, never replay time.
pub fn implausible_reset_at(error: &ErrorPayload, received_ms: i64) -> bool {
    let Some(meta) = daily_metadata(error) else {
        return false;
    };
    let received = meta
        .get("quota_received_ms")
        .and_then(reset_millis)
        .unwrap_or(received_ms);
    meta.get("quota_reset_ignored")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
        || has_implausible_reset(&meta, received)
}

fn reset_with_receipt(error: &ErrorPayload, received_ms: Option<i64>) -> Option<DateTime> {
    let meta = daily_metadata(error)?;
    let received = meta
        .get("quota_received_ms")
        .and_then(reset_millis)
        .or(received_ms)?;
    chrono::DateTime::from_timestamp_millis(metadata_reset_at(&meta, received)?)
}

/// Exact canonical HTTP/metadata daily-allowance source identifier.
pub fn is_daily_limit_source(value: &str) -> bool {
    value
        .trim()
        .eq_ignore_ascii_case("openrouter_free_tier_daily")
}

fn has_identifier(message: &str, identifier: &str) -> bool {
    message
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .any(|token| token.eq_ignore_ascii_case(identifier))
}

/// Daily allowance identification is independent of reset control data.
/// Ordinary per-minute rate limiting is not an account-wide daily refusal.
pub fn is_allowance_refusal(error: &ErrorPayload) -> bool {
    if error.provider_status != Some(429) {
        return false;
    }
    let value: serde_json::Value = error
        .provider_message
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or(serde_json::Value::Null);
    value
        .pointer("/error/metadata/limit_source")
        .and_then(serde_json::Value::as_str)
        .is_some_and(is_daily_limit_source)
        || value
            .pointer("/error/message")
            .and_then(serde_json::Value::as_str)
            .is_some_and(is_daily_identifier)
        || is_daily_identifier(error.text.as_str())
        || has_identifier(error.text.as_str(), "openrouter_free_tier_daily")
}

fn daily_metadata(error: &ErrorPayload) -> Option<serde_json::Value> {
    if !is_allowance_refusal(error) {
        return None;
    }
    let value: serde_json::Value = error
        .provider_message
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or(serde_json::Value::Null);
    Some(
        value
            .pointer("/error/metadata")
            .filter(|meta| meta.is_object())
            .cloned()
            .unwrap_or_else(|| serde_json::json!({})),
    )
}

// The public projection accepts the same typed daily identity and retains
// only reset metadata, never provider-authored text.
fn reset_metadata(value: &serde_json::Value) -> Option<serde_json::Value> {
    let valid = value
        .pointer("/error/metadata/limit_source")
        .and_then(serde_json::Value::as_str)
        .is_some_and(is_daily_limit_source)
        || value
            .pointer("/error/message")
            .and_then(serde_json::Value::as_str)
            .is_some_and(is_daily_identifier);
    valid.then(|| {
        value
            .pointer("/error/metadata")
            .filter(|meta| meta.is_object())
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}))
    })
}

pub const IGNORED_RESET_LINE: &str = "Squad ignored an implausible daily free-quota reset time. Retry later with the same limits (recommended); resume with squad -r and review a paid quote; or cancel and keep the saved session.";

/// Retain only validated quota facts, never the upstream message or body.
pub fn public_metadata(status: Option<u16>, raw: &str) -> Option<String> {
    if status != Some(429) {
        return None;
    }
    let value = serde_json::from_str::<serde_json::Value>(raw).ok()?;
    let meta = reset_metadata(&value)?;
    let received = meta
        .get("quota_received_ms")
        .and_then(reset_millis)
        .unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
    let reset = metadata_reset_at(&meta, received);
    Some(serde_json::json!({"error":{"message":"Account daily free-request quota exhausted","metadata":{
        "limit_source":"openrouter_free_tier_daily", "quota_reset_ms":reset,
        "quota_received_ms":received, "quota_reset_ignored":has_implausible_reset(&meta, received)
    }}}).to_string())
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn daily_allowance_identity_does_not_require_reset_control() {
        for raw in [
            json!({"error":{"message":"FREE-MODELS-PER-DAY exhausted"}}),
            json!({"error":{"message":"Generic refusal","metadata":{"limit_source":"OPENROUTER_FREE_TIER_DAILY"}}}),
        ] {
            let mut failure: ErrorPayload = serde_json::from_value(json!({"code":"RATE_LIMITED",
                "text":"Provider refused request","retryable":false,"providerStatus":429,"providerMessage":raw.to_string()})).unwrap();
            assert!(is_allowance_refusal(&failure));
            assert_eq!(reset_at(&failure, 1_800_000_000_000), None);
            failure.provider_status = Some(400);
            assert!(!is_allowance_refusal(&failure));
        }
    }

    #[test]
    fn provider_reset_excludes_fallback_stale_and_implausible_times() {
        let received = 1_800_000_000_000;
        for (reset, fallback, expected) in [
            (received + 3_600_000, false, Some(received + 3_600_000)),
            (received + 3_600_000, true, None),
            (received - 1, false, None),
            (received + DAILY_RESET_HORIZON_MS + 1, false, None),
        ] {
            let failure: ErrorPayload = serde_json::from_value(json!({
                "code":"RATE_LIMITED","text":"Daily allowance","retryable":false,
                "providerStatus":429,"providerMessage":json!({"error":{"metadata":{
                    "limit_source":"openrouter_free_tier_daily","quota_received_ms":received,
                    "quota_reset_ms":reset,"quota_reset_fallback":fallback
                }}}).to_string()
            }))
            .unwrap();
            assert_eq!(
                provider_reset_at(&failure, received + 86_400_000)
                    .map(|time| time.timestamp_millis()),
                expected,
            );
        }
    }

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
    fn legacy_warning_and_barrier_use_the_same_durable_receipt() {
        let received = 1_800_000_000_000;
        let mut error: ErrorPayload = serde_json::from_value(json!({"code":"RATE_LIMITED",
            "text":"Daily quota reached","retryable":false,"providerStatus":429,
            "providerMessage":json!({"error":{"message":"free-models-per-day","metadata":{
                "quota_reset_ms":received + 7 * 86_400_000}}}).to_string()}))
        .unwrap();
        assert!(implausible_reset_at(&error, received));
        assert_eq!(reset_at(&error, received), None);
        error.provider_message = Some(
            json!({"error":{"message":"free-models-per-day","metadata":{
            "quota_reset_ms":received + 86_400_000}}})
            .to_string(),
        );
        assert!(!implausible_reset_at(&error, received));
        assert_eq!(
            reset_at(&error, received).map(|v| v.timestamp_millis()),
            Some(received + 86_400_000)
        );
        assert_eq!(
            reset(&error),
            None,
            "saved legacy data requires local receipt evidence"
        );
    }

    #[test]
    fn receipt_anchor_survives_a_backward_clock_step() {
        let received = now().timestamp_millis() + 2 * 86_400_000;
        let reset = received + 86_400_000;
        assert_eq!(
            metadata_reset(&json!({"quota_received_ms":received,"quota_reset_ms":reset})),
            Some(reset)
        );
    }

    #[test]
    fn unanchored_metadata_never_uses_replay_wall_clock() {
        let reset = now().timestamp_millis() + 86_400_000;
        assert_eq!(metadata_reset(&json!({"quota_reset_ms":reset})), None);
    }

    #[test]
    fn receipt_anchor_prevents_replay_making_bogus_reset_believable() {
        let received = now().timestamp_millis() - 6 * 86_400_000;
        let meta = json!({"quota_received_ms":received,"quota_reset_ms":received + 7 * 86_400_000});
        assert_eq!(metadata_reset(&meta), None);
    }
    #[test]
    fn unit_review5_high_balance_saved_refusal_is_daily() {
        let received = 1_800_000_000_000;
        let reset = received + 43_200_000;
        for message in [
            "free-models-per-day-high-balance",
            "Rate limit exceeded: FREE-MODELS-PER-DAY-HIGH-BALANCE.",
        ] {
            let provider = json!({"error":{"message":message,"metadata":{"quota_received_ms":received,"quota_reset_ms":reset}}});
            let failure: ErrorPayload=serde_json::from_value(json!({"code":"RATE_LIMITED","text":"Provider rate limit","retryable":false,"providerStatus":429,"providerMessage":provider.to_string()})).unwrap();
            assert!(
                is_allowance_refusal(&failure),
                "the captured high-balance resource is daily"
            );
            assert_eq!(
                reset_at(&failure, received).map(|v| v.timestamp_millis()),
                Some(reset)
            );
            let legacy: ErrorPayload=serde_json::from_value(json!({"code":"RATE_LIMITED","text":message,"retryable":false,"providerStatus":429})).unwrap();
            assert!(is_allowance_refusal(&legacy));
        }
    }

    #[test]
    fn unit_review5_persisted_daily_identity_rejects_resource_and_source_cousins() {
        let received = 1_800_000_000_000;
        for value in [
            json!({"error":{"message":"Rate limit exceeded: not-free-models-per-day.","metadata":{"quota_reset_ms":received + 43_200_000}}}),
            json!({"error":{"message":"Rate limit exceeded: free-models-per-day-per-minute.","metadata":{"quota_reset_ms":received + 43_200_000}}}),
            json!({"error":{"message":"Rate limit exceeded","metadata":{"limit_source":"not-openrouter_free_tier_daily","quota_reset_ms":received + 43_200_000}}}),
            json!({"error":{"message":"Rate limit exceeded","metadata":{"limit_source":"openrouter_free_tier_daily_per_minute","quota_reset_ms":received + 43_200_000}}}),
        ] {
            let failure: ErrorPayload = serde_json::from_value(json!({"code":"RATE_LIMITED", "text":"Provider rate limit", "retryable":false,"providerStatus":429,"providerMessage":value.to_string()})).unwrap();
            assert!(
                !is_allowance_refusal(&failure),
                "different quota identity must remain an ordinary rate limit: {value}"
            );
            assert_eq!(reset_at(&failure, received), None);
        }
        for text in [
            "not-free-models-per-day",
            "free-models-per-day-per-minute",
            "not-openrouter_free_tier_daily",
            "openrouter_free_tier_daily_per_minute",
        ] {
            let failure: ErrorPayload = serde_json::from_value(
                json!({"code":"RATE_LIMITED", "text":text, "retryable":false,"providerStatus":429}),
            )
            .unwrap();
            assert!(
                !is_allowance_refusal(&failure),
                "legacy diagnostic text still requires a whole canonical identifier"
            );
        }
    }

    #[test]
    fn unit_review5_persisted_daily_identity_preserves_exact_trimmed_sources_and_body_tokens() {
        let received = 1_800_000_000_000;
        for value in [
            json!({"error":{"message":"Rate limit exceeded: FrEe-MoDeLs-PeR-DaY.","metadata":{"quota_reset_ms":received + 43_200_000}}}),
            json!({"error":{"message":"Rate limit exceeded","metadata":{"limit_source":"  OpEnRoUtEr_FrEe_TiEr_DaIlY  ","quota_reset_ms":received + 43_200_000}}}),
        ] {
            let failure: ErrorPayload = serde_json::from_value(json!({"code":"RATE_LIMITED", "text":"Provider rate limit", "retryable":false,"providerStatus":429,"providerMessage":value.to_string()})).unwrap();
            assert!(is_allowance_refusal(&failure));
            assert_eq!(
                reset_at(&failure, received).map(|at| at.timestamp_millis()),
                Some(received + 43_200_000)
            );
        }
    }
}
