//! Bounded provider diagnostics shared by HTTP and SSE error responses.
use super::*;
impl TransportError {
    pub fn request_rejected(&self) -> bool {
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
        if matches!(
            self,
            Self::Failure {
                kind: ProviderFailureKind::ContextLength,
                ..
            }
        ) {
            return true;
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
        matches!(
            self,
            Self::ModelNotFound
                | Self::Failure {
                    kind: ProviderFailureKind::ModelUnavailable,
                    ..
                }
        ) || self.http_status() == Some(404)
            || model_not_found(&json!({"message": self.provider_reason().unwrap_or_default()}))
    }
}
impl OpenRouterClient {
    fn sanitize_error(&self, text: &str, multiline: bool) -> String {
        let credential = self.authorization.to_str().unwrap_or_default();
        let key = credential.strip_prefix("Bearer ").unwrap_or(credential);
        let mut text = text.to_owned();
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
        let text: String = text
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
        let message = self.sanitize_error(reason.unwrap_or(raw), false);
        let kind = ProviderFailureKind::classify(status, error, &message);
        TransportError::Failure {
            kind,
            status,
            // A simple error's metadata/headers have no diagnostic value.
            raw: if nested.is_some() || error.get("metadata").is_some() {
                self.sanitize_error(raw, true)
            } else {
                message.clone()
            },
            message,
        }
    }
}
