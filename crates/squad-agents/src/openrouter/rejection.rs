//! Bounded provider diagnostics shared by HTTP and SSE error responses.
use super::*;
impl TransportError {
    pub fn request_rejected(&self) -> bool {
        if let Some(kind) = self.failure_kind() {
            return matches!(kind.recovery(), RecoveryClass::EditRequest)
                || kind == ProviderFailureKind::ModelUnavailable;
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
            return Value::String("[diagnostic nesting limit]".into());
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
        let error = response_error(value).unwrap_or(value);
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
        let message = self.sanitize_error(redacted_reason.as_str().unwrap_or_default(), false);
        let kind = ProviderFailureKind::classify(status, error, &message);
        let diagnostic = if value.get("usage").is_some() || value.get("id").is_some() {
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
                Some(ProviderFailureKind::ParametersUnsupported)
            );
            assert_eq!(error.recovery_class(), RecoveryClass::EditRequest);
            assert!(error.request_rejected());
            assert!(!error.missing_model());
            assert!(!error.retryable());
            assert!(!error.size_rejected());
            assert!(!error.to_string().contains("retired"));
            assert!(error.to_string().contains("endpoint capabilities"));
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
