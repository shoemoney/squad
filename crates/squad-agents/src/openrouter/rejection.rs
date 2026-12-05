//! Bounded provider diagnostics shared by HTTP and SSE error responses.
use super::*;

pub(super) const DIAGNOSTIC_NESTING_LIMIT: &str = "[diagnostic nesting limit]";

// Recorded daily rejections carry quota headers in metadata even when the
// HTTP headers omit them. Retain only a validated public timestamp as control
// data; never copy arbitrary provider header names/values into human advice.
fn valid_reset(value: &str) -> Option<i64> {
    squad_protocol::free_quota::reset_millis(&json!(value)).filter(|reset| {
        *reset
            <= chrono::Utc::now()
                .timestamp_millis()
                .saturating_add(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)
    })
}
fn daily_reset(error: &Value) -> Option<i64> {
    squad_protocol::free_quota::metadata_reset(error.get("metadata")?)
}
impl TransportError {
    /// Known public daily reset, including legacy HTTP-header receipt markers.
    /// The account scheduler must authorize a fresh attempt after this instant;
    /// this does not itself schedule or permit a paid fallback.
    pub fn free_quota_reset_ms(&self) -> Option<i64> {
        let reason = self.provider_reason()?;
        let named_daily = self.failure_kind() == Some(ProviderFailureKind::FreeQuotaExhausted)
            || self.http_status() == Some(429)
                && squad_protocol::free_quota::is_daily_identifier(reason);
        if !named_daily {
            return None;
        }
        if let Some(meta) = self
            .provider_raw()
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            .and_then(|value| value.pointer("/error/metadata").cloned())
            && meta.get("quota_received_ms").is_some()
        {
            return squad_protocol::free_quota::metadata_reset(&meta);
        }
        reason
            .split("[free-quota-reset-ms=")
            .skip(1)
            .filter_map(|part| valid_reset(part.split_once(']')?.0))
            .max()
    }
    pub(super) fn classify_price_filter(&mut self, price_filtered: bool) {
        if price_filtered
            && self.http_status() == Some(404)
            && self
                .provider_reason()
                .is_some_and(|reason| reason.to_ascii_lowercase().contains("no endpoints found"))
            && let Self::Failure { kind, .. } = self
            && *kind == ProviderFailureKind::ModelUnavailable
        {
            *kind = ProviderFailureKind::NoProviderWithinPrice;
        }
    }

    pub fn request_rejected(&self) -> bool {
        if let Some(kind) = self.failure_kind() {
            return matches!(kind.recovery(), RecoveryClass::EditRequest)
                || matches!(
                    kind,
                    ProviderFailureKind::ModelUnavailable
                        | ProviderFailureKind::UnsupportedParameters
                        | ProviderFailureKind::NoProviderWithinPrice
                );
        }
        matches!(self.http_status(), Some(400 | 404 | 413 | 422))
    }
    pub fn provider_reason(&self) -> Option<&str> {
        match self {
            Self::Failure { message, .. } => (!message.is_empty()).then_some(message),
            Self::HttpMessage { message, .. } | Self::ProviderResponse { message, .. } => {
                Some(message)
            }
            _ => None,
        }
    }
    pub fn provider_raw(&self) -> Option<&str> {
        match self {
            Self::Failure { raw, .. } | Self::ProviderResponse { raw, .. } => Some(raw),
            Self::HttpMessage { message, .. } => Some(message),
            _ => None,
        }
    }
    pub fn size_rejected(&self) -> bool {
        if let Some(kind) = self.failure_kind() {
            return matches!(
                kind,
                ProviderFailureKind::ContextLength | ProviderFailureKind::PayloadTooLarge
            );
        }
        if !self.request_rejected() && !matches!(self, Self::ProviderResponse { status: None, .. })
        {
            return false;
        }
        if self.http_status() == Some(413) {
            return true;
        }
        let reason = self.provider_raw().unwrap_or_default().to_lowercase();
        [
            "context_length_exceeded",
            "maximum context",
            "context length",
            "prompt too long",
            "input too long",
            "too many tokens",
            "request too large",
            "payload too large",
        ]
        .iter()
        .any(|phrase| reason.contains(phrase))
    }
    pub(super) fn missing_model(&self) -> bool {
        if let Some(kind) = self.failure_kind() {
            return kind == ProviderFailureKind::ModelUnavailable;
        }
        self.http_status() == Some(404)
            || model_not_found(&json!({"message": self.provider_reason().unwrap_or_default()}))
    }
}
impl OpenRouterClient {
    fn sanitize_error(&self, text: &str, multiline: bool) -> String {
        let credential = String::from_utf8_lossy(self.authorization.as_bytes());
        let credential = credential.as_ref();
        let key = credential.strip_prefix("Bearer ").unwrap_or(credential);
        // Decode JSON before redacting so escaped credential bytes in rich
        // diagnostics cannot bypass matching in the retained raw response.
        let mut text = match serde_json::from_str::<Value>(text) {
            Ok(mut value) => {
                self.redact_value(&mut value);
                value.to_string()
            }
            Err(_) => text.to_owned(),
        };
        for secret in [credential, key] {
            if !secret.is_empty() {
                text = text.replace(secret, "[REDACTED]");
                // Rich metadata can quote/escape the credential inside nested JSON.
                if let Ok(encoded) = serde_json::to_string(secret) {
                    let encoded = &encoded[1..encoded.len() - 1];
                    if !encoded.is_empty() {
                        text = text.replace(encoded, "[REDACTED]");
                    }
                }
            }
        }
        let mut text: String = text
            .chars()
            .filter(|c| {
                !c.is_control()
                    || if multiline {
                        matches!(c, '\n' | '\t')
                    } else {
                        c.is_whitespace()
                    }
            })
            .take(16_384)
            .collect();
        // Filtering controls can join fragments into the exact credential.
        for secret in [credential, key] {
            if !secret.is_empty() {
                text = text.replace(secret, "[REDACTED]");
            }
        }
        if multiline {
            text
        } else {
            text.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(1024)
                .collect()
        }
    }
    pub(super) fn redact_diagnostic(&self, value: &Value, depth: u8) -> Value {
        if depth >= 16 {
            return Value::String(DIAGNOSTIC_NESTING_LIMIT.into());
        }
        match value {
            Value::Object(fields) => Value::Object(
                fields
                    .iter()
                    .map(|(key, value)| {
                        (
                            self.sanitize_error(key, false),
                            self.redact_diagnostic(value, depth + 1),
                        )
                    })
                    .collect(),
            ),
            Value::Array(values) => Value::Array(
                values
                    .iter()
                    .map(|v| self.redact_diagnostic(v, depth + 1))
                    .collect(),
            ),
            Value::String(text) => {
                // Decode nested provider JSON before redacting, including Unicode
                // escapes and strings escaped more than once by error wrappers.
                let parsed = serde_json::from_str::<Value>(text).ok();
                if let Some(parsed) =
                    parsed.filter(|v| v.is_object() || v.is_array() || v.is_string())
                {
                    Value::String(self.redact_diagnostic(&parsed, depth + 1).to_string())
                } else {
                    Value::String(self.sanitize_error(text, true))
                }
            }
            other => other.clone(),
        }
    }
    pub(super) fn provider_error(
        &self,
        value: &Value,
        fallback_status: Option<u16>,
        raw: &str,
    ) -> TransportError {
        self.provider_error_at(
            value,
            fallback_status,
            raw,
            chrono::Utc::now().timestamp_millis(),
        )
    }
    pub(super) fn provider_error_at(
        &self,
        value: &Value,
        fallback_status: Option<u16>,
        raw: &str,
        received_ms: i64,
    ) -> TransportError {
        // This is a local receipt, never an upstream-supplied clock claim.
        let mut normalized = value.clone();
        if !normalized.is_object() {
            normalized = json!({});
        }
        normalized["error"] = response_error(value).unwrap_or(value).clone();
        if normalized["error"].is_object() {
            if !normalized["error"]["metadata"].is_object() {
                normalized["error"]["metadata"] = json!({});
            }
            normalized["error"]["metadata"]["quota_received_ms"] = json!(received_ms);
        }
        let value = &normalized;
        let error = response_error(value).unwrap_or(value);
        // An embedded status helps diagnose the error. Only the HTTP response
        // path supplies HttpRejectionProof for admission and accounting.
        let status = fallback_status.or_else(|| {
            error
                .get("code")
                .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
                .and_then(|n| u16::try_from(n).ok())
                .filter(|n| (400..600).contains(n))
        });
        let outer = error.get("message").and_then(Value::as_str);
        let nested = error.pointer("/metadata/raw");
        let nested_string = nested.map(|v| {
            v.as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| v.to_string())
        });
        let parsed = nested_string
            .as_deref()
            .and_then(|s| serde_json::from_str::<Value>(s).ok());
        let reason = parsed
            .as_ref()
            .and_then(|v| {
                v.pointer("/error/message")
                    .or_else(|| v.get("message"))
                    .or_else(|| v.get("detail"))
            })
            .and_then(Value::as_str)
            .or(nested_string.as_deref())
            .filter(|s| !s.trim().is_empty())
            .or(outer);
        let redacted_reason =
            self.redact_diagnostic(&Value::String(reason.unwrap_or(raw).to_owned()), 0);
        let mut message = self.sanitize_error(redacted_reason.as_str().unwrap_or_default(), false);
        let kind = ProviderFailureKind::classify(status, error, &message);
        if kind == ProviderFailureKind::FreeQuotaExhausted
            && let Some(reset) = daily_reset(error)
            && let Some(at) = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(reset)
        {
            message.push_str(&format!(
                " Daily free quota resets at {} UTC [free-quota-reset-ms={reset}]",
                at.format("%Y-%m-%d %H:%M:%S")
            ));
        }
        if kind == ProviderFailureKind::FreeQuotaExhausted
            && (error
                .pointer("/metadata/quota_reset_ignored")
                .and_then(Value::as_bool)
                == Some(true)
                || error.get("metadata").is_some_and(|meta| {
                    squad_protocol::free_quota::has_implausible_reset(meta, received_ms)
                }))
        {
            message.push_str(" Squad ignored an implausible daily reset; retry later, review a quote for paid members, or cancel.");
        }
        let mut diagnostic = if value.get("usage").is_some() || value.get("id").is_some() {
            // Retain a compact billing receipt even when a failed non-streaming
            // response has a very large raw provider diagnostic.
            let usage = value
                .get("usage")
                .and_then(|v| serde_json::from_value::<Usage>(v.clone()).ok());
            let raw = self
                .redact_diagnostic(value, 0)
                .to_string()
                .chars()
                .take(2048)
                .collect::<String>();
            json!({"id":value.get("id").and_then(Value::as_str).map(|s|self.sanitize_error(s,false)),
                "model":value.get("model").and_then(Value::as_str).map(|s|self.sanitize_error(s,false)),
                "usage":usage,"error":{"message":message,"metadata":{"raw":raw}}})
        } else {
            value.clone()
        };
        if kind == ProviderFailureKind::FreeQuotaExhausted {
            if !diagnostic["error"]["metadata"].is_object() {
                diagnostic["error"]["metadata"] = json!({});
            }
            let received = error
                .pointer("/metadata/quota_received_ms")
                .and_then(squad_protocol::free_quota::reset_millis)
                .unwrap_or(received_ms);
            diagnostic["error"]["metadata"]["quota_received_ms"] = json!(received);
            diagnostic["error"]["metadata"]["limit_source"] = json!("openrouter_free_tier_daily");
            // Billing envelopes retain the daily barrier's numeric reset facts.
            if let Some(reset) = daily_reset(error) {
                diagnostic["error"]["metadata"]["quota_reset_ms"] = json!(reset);
            }
        }
        TransportError::Failure {
            kind,
            status,
            // A simple error's metadata/headers have no diagnostic value.
            raw: if nested.is_some()
                || error.get("metadata").is_some()
                || value.get("usage").is_some()
                || value.get("id").is_some()
            {
                self.sanitize_error(&self.redact_diagnostic(&diagnostic, 0).to_string(), true)
            } else {
                message.clone()
            },
            message,
        }
    }
}

#[cfg(test)]
mod escaped_credential_tests {
    use super::*;
    #[test]
    fn price_filter_classification_preserves_real_missing_and_parameter_rejections() {
        let client = OpenRouterClient::new("http://127.0.0.1:1/", "fixture").unwrap();
        for (message, filtered, expected) in [
            (
                "No endpoints found",
                true,
                ProviderFailureKind::NoProviderWithinPrice,
            ),
            (
                "No endpoints found",
                false,
                ProviderFailureKind::ModelUnavailable,
            ),
            (
                "Model not found",
                true,
                ProviderFailureKind::ModelUnavailable,
            ),
            (
                "No endpoints found that can handle the requested parameters",
                true,
                ProviderFailureKind::UnsupportedParameters,
            ),
        ] {
            let value = json!({"error":{"code":404,"message":message}});
            let mut error = client.provider_error(&value, Some(404), &value.to_string());
            error.classify_price_filter(filtered);
            assert_eq!(error.failure_kind(), Some(expected));
        }
    }

    #[test]
    fn local_receipt_overwrites_untrusted_anchor_and_survives_clock_rollback() {
        let client = OpenRouterClient::new("http://127.0.0.1:1/", "fixture").unwrap();
        let received = chrono::Utc::now().timestamp_millis() + 2 * 86_400_000;
        let reset = received + 86_400_000;
        let value = json!({"error":{"code":429,"message":"free-models-per-day quota reached",
            "metadata":{"quota_received_ms":received + 7 * 86_400_000,"quota_reset_ms":reset}}});
        let error = client.provider_error_at(&value, Some(429), &value.to_string(), received);
        assert_eq!(error.free_quota_reset_ms(), Some(reset));
        let raw: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
        assert_eq!(
            raw.pointer("/error/metadata/quota_received_ms"),
            Some(&json!(received))
        );
        let bogus = json!({"error":{"code":429,"message":"free-models-per-day quota reached",
            "metadata":{"quota_received_ms":received + 7 * 86_400_000,"quota_reset_ms":received + 7 * 86_400_000}}});
        let error = client.provider_error_at(&bogus, Some(429), &bogus.to_string(), received);
        assert_eq!(error.free_quota_reset_ms(), None);
        assert!(
            error
                .provider_reason()
                .unwrap()
                .contains("ignored an implausible daily reset")
        );
    }

    #[test]
    fn implausible_only_daily_reset_is_visible_without_creating_a_barrier() {
        let client = OpenRouterClient::new("http://127.0.0.1:1/", "fixture").unwrap();
        let now = chrono::Utc::now().timestamp_millis();
        let value = json!({"error":{"code":429,"message":"free-models-per-day quota reached",
            "metadata":{"quota_reset_ms":now + 7 * 86_400_000}}});
        let error = client.provider_error(&value, Some(429), &value.to_string());
        assert_eq!(error.free_quota_reset_ms(), None);
        assert!(
            error
                .provider_reason()
                .unwrap()
                .contains("ignored an implausible daily reset")
        );
        let diagnostic: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
        assert!(
            diagnostic
                .pointer("/error/metadata/quota_received_ms")
                .and_then(Value::as_i64)
                .is_some()
        );
        assert_eq!(
            squad_protocol::free_quota::metadata_reset(
                diagnostic.pointer("/error/metadata").unwrap()
            ),
            None
        );
    }

    #[test]
    fn unicode_and_json_escaped_credentials_are_redacted_without_header_to_str() {
        for key in ["planted-key-é", "planted-key-\"quoted\\"] {
            let client = OpenRouterClient::new("http://127.0.0.1:1/", key).unwrap();
            let nested = json!({"error":{"message":format!("Provider echoed {key}")}}).to_string();
            let value = json!({"error":{"code":502,"message":format!("Rejected {key}"),"metadata":{"raw":nested}}});
            let error = client.provider_error(&value, None, &value.to_string());
            for text in [
                format!("{error}"),
                format!("{error:?}"),
                error.provider_raw().unwrap().into(),
                error.provider_reason().unwrap().into(),
            ] {
                assert!(!text.contains(key));
                let encoded = serde_json::to_string(key).unwrap();
                assert!(!text.contains(&encoded[1..encoded.len() - 1]));
            }
            assert!(error.provider_reason().unwrap().contains("[REDACTED]"));
            let raw: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
            let nested: Value = serde_json::from_str(
                raw.pointer("/error/metadata/raw")
                    .unwrap()
                    .as_str()
                    .unwrap(),
            )
            .unwrap();
            assert!(
                !nested
                    .pointer("/error/message")
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .contains(key)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_daily_quota_without_reset_preserves_source_in_billing_receipts() {
        let client = OpenRouterClient::new("http://127.0.0.1:1/", "fixture-key").unwrap();
        let received = 1_800_000_000_000;
        let mut evidence = Vec::new();
        for billing in [
            json!({"id":"gen-quota-no-reset"}),
            json!({"usage":{"prompt_tokens":3,"completion_tokens":0,"total_tokens":3,"cost":0.0}}),
            json!({"id":"gen-quota-with-usage","usage":{"prompt_tokens":3,"completion_tokens":0,"total_tokens":3,"cost":0.0}}),
        ] {
            let mut value = json!({"error":{"code":429,"message":"Too many requests","metadata":{"limit_source":"openrouter_free_tier_daily"}}});
            for (key, field) in billing.as_object().unwrap() {
                value[key] = field.clone();
            }
            let error = client.provider_error_at(&value, Some(429), &value.to_string(), received);
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted)
            );
            assert!(!error.retryable());
            assert_eq!(error.free_quota_reset_ms(), None);
            let diagnostic: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
            assert_eq!(
                diagnostic
                    .pointer("/error/metadata/limit_source")
                    .and_then(Value::as_str),
                Some("openrouter_free_tier_daily"),
                "typed allowance source must survive the compact billing envelope: {diagnostic}"
            );
            assert_eq!(
                diagnostic.pointer("/error/metadata/quota_received_ms"),
                Some(&json!(received))
            );
            if let Some(id) = billing.get("id") {
                assert_eq!(diagnostic.get("id"), Some(id));
            }
            if billing.get("usage").is_some() {
                assert_eq!(diagnostic.pointer("/usage/prompt_tokens"), Some(&json!(3)));
            }
            assert!(
                diagnostic
                    .pointer("/error/metadata/quota_reset_ms")
                    .is_none(),
                "normalization must not invent a reset"
            );
            let payload:squad_protocol::ErrorPayload=serde_json::from_value(json!({"code":"RATE_LIMITED","text":error.to_string(),"retryable":false,"providerStatus":429,"providerMessage":error.provider_raw().unwrap()})).unwrap();
            assert!(!payload.text.as_str().contains("free-models-per-day"));
            assert!(!payload.text.as_str().contains("openrouter_free_tier_daily"));
            assert_eq!(
                squad_protocol::free_quota::reset_at(&payload, received),
                None
            );
            // Exercise the existing reset parser as a recognition control. Only
            // this test copy gains a reset; the real normalized receipt has none.
            let mut control = diagnostic.clone();
            control["error"]["metadata"]["quota_reset_ms"] = json!(received + 86_400_000);
            let mut with_reset = payload.clone();
            with_reset.provider_message = Some(control.to_string());
            assert_eq!(
                squad_protocol::free_quota::reset_at(&with_reset, received)
                    .map(|at| at.timestamp_millis()),
                Some(received + 86_400_000)
            );
            evidence.push(payload);
        }
        println!(
            "QUOTA_BILLING_EVIDENCE:{}",
            serde_json::to_string(&evidence).unwrap()
        );
    }

    fn captured_daily_limit() -> Value {
        // provider-daily-limit.json, 2026-12-03-242939d7. No Retry-After.
        json!({"error":{"message":"Rate limit exceeded: free-models-per-day-high-balance. ",
            "code":429,"metadata":{"headers":{"X-RateLimit-Limit":"1000",
                "X-RateLimit-Remaining":"0","X-RateLimit-Reset":"1796342400000"},
                "limit_source":"openrouter_free_tier_daily",
                "remedy_hint":"Wait for the daily reset (see X-RateLimit-Reset), or purchase credits to raise your free-model daily limit.",
                "provider_name":null}}})
    }
    #[test]
    fn captured_daily_quota_is_terminal_and_retains_only_a_validated_body_reset() {
        let client = OpenRouterClient::new("http://127.0.0.1:9/", "fixture-key").unwrap();
        let body = captured_daily_limit();
        for status in [Some(429), None] {
            let error = client.provider_error(&body, status, &body.to_string());
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted)
            );
            assert_eq!(error.recovery_class(), RecoveryClass::WaitForReset);
            assert!(!error.retryable());
            assert!(
                !error.rate_limited(),
                "must not enter short model pacing retries"
            );
            assert!(!error.missing_model());
            assert_eq!(error.free_quota_reset_ms(), Some(1_796_342_400_000));
            assert!(error.to_string().contains("2026-12-04 00:00:00 UTC"));
            assert!(error.to_string().contains("Stop free calls"));
        }
        for reset in [
            "-1",
            "0",
            "soon",
            "9223372036854775807",
            "1796342400000\nprivate",
        ] {
            let mut body = body.clone();
            body["error"]["metadata"]["headers"]["X-RateLimit-Reset"] = json!(reset);
            let error = client.provider_error(&body, Some(429), &body.to_string());
            assert_eq!(error.free_quota_reset_ms(), None);
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted)
            );
            assert!(!error.to_string().contains("Daily free quota resets at"));
        }
        // The recorded upstream pool rejection remains eligible for backoff.
        let upstream = json!({"error":{"code":429,"message":"Provider returned error",
            "metadata":{"raw":"baidu/ernie-5.5-flash-preview:free is temporarily rate-limited upstream.",
                "provider_name":"Baidu","provider_error_code":"tpm_rate_limit_exceeded",
                "limit_source":"upstream_provider_shared_pool"}}});
        let error = client.provider_error(&upstream, Some(429), &upstream.to_string());
        assert_eq!(error.failure_kind(), Some(ProviderFailureKind::RateLimited));
        assert!(error.rate_limited() && error.retryable());
        assert_eq!(error.free_quota_reset_ms(), None);
    }
    #[tokio::test]
    async fn captured_daily_quota_never_replays_even_an_ordinary_reply() {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(429).set_body_json(captured_daily_limit()))
            .expect(1)
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let request = ChatRequest {
            model: "fixture/daily:free".into(),
            messages: vec![],
            visible_ceiling: 16,
            published_output_limit: 1024,
            supports_reasoning: false,
            supports_structured_output: false,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::OrdinaryReply,
        };
        let events: Vec<_> = client
            .stream(request, CancellationToken::new())
            .collect()
            .await;
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
                .count(),
            1
        );
        let error = events
            .iter()
            .find_map(|e| match e {
                StreamEvent::AttemptFailed { error, .. } => Some(error),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert_eq!(error.free_quota_reset_ms(), Some(1_796_342_400_000));
        assert!(!events.iter().any(|e| matches!(
            e,
            StreamEvent::RetryAfter { .. } | StreamEvent::Complete { .. }
        )));
        server.verify().await;
    }
    #[test]
    fn captured_parameter_filter_404_is_not_a_missing_or_retired_model() {
        // Free live run 2026-12-03-242939d7, requests 72 and 77 (Nano/Ultra).
        // The response identifies the combination, not an individual field.
        let body = json!({"error": {
            "message": "No endpoints found that can handle the requested parameters. To learn more about provider routing, visit: https://openrouter.ai/docs/guides/routing/provider-selection",
            "code": 404,
            "metadata": {"routing_funnel": [{"step":"Initial Endpoints","endpoint_count":1}],
                "failed_routing_step":"Filter by Parameters"}
        }});
        let client = OpenRouterClient::new("http://127.0.0.1:9/", "fixture-key").unwrap();
        for status in [Some(404), None] {
            let error = client.provider_error(&body, status, &body.to_string());
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::ParameterCombinationRejected)
            );
            assert_eq!(error.recovery_class(), RecoveryClass::EditRequest);
            assert!(error.request_rejected());
            assert!(!error.missing_model());
            assert!(!error.retryable());
            assert!(!error.size_rejected());
            assert!(!error.to_string().contains("retired"));
            assert!(error.to_string().contains("parameter combination"));
        }
        // A real missing model retains its existing alias-repair path.
        let missing = json!({"error":{"code":404,"message":"Model not found"}});
        assert!(
            client
                .provider_error(&missing, Some(404), &missing.to_string())
                .missing_model()
        );
    }
    #[test]
    fn diagnostics_redact_after_control_filtering_and_json_decoding() {
        let key = "fixture-diagnostic-credential";
        let client = OpenRouterClient::new("http://127.0.0.1:9/", key).unwrap();
        for raw in [
            "fixture-\u{001b}diagnostic-credential".to_owned(),
            r#"{"metadata":{"raw":"\u0066ixture-diagnostic-credential"}}"#.to_owned(),
            r#"{"fixture-diagnostic-credential":"denied"}"#.to_owned(),
        ] {
            for multiline in [true, false] {
                let clean = client.sanitize_error(&raw, multiline);
                assert!(!clean.contains(key), "{clean}");
                assert!(clean.contains("[REDACTED]"), "{clean}");
            }
        }
    }
}
