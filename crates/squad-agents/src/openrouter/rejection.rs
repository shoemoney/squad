//! Bounded provider diagnostics shared by HTTP and SSE error responses.
use super::*;
impl TransportError {
    pub fn request_rejected(&self) -> bool {
        matches!(self.http_status(), Some(400 | 404 | 413 | 422))
    }
    pub fn provider_reason(&self) -> Option<&str> {
        match self {
            Self::HttpMessage { message, .. } | Self::ProviderResponse { message, .. } => {
                Some(message)
            }
            _ => None,
        }
    }
    pub fn provider_raw(&self) -> Option<&str> {
        match self {
            Self::ProviderResponse { raw, .. } => Some(raw),
            Self::HttpMessage { message, .. } => Some(message),
            _ => None,
        }
    }
    pub fn size_rejected(&self) -> bool {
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
        matches!(self, Self::ModelNotFound)
            || self.http_status() == Some(404)
            || model_not_found(&json!({"message": self.provider_reason().unwrap_or_default()}))
    }
}
impl OpenRouterClient {
    fn sanitize_error(&self, text: &str, multiline: bool) -> String {
        let credential = self.authorization.to_str().unwrap_or_default();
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
    pub(super) fn provider_error(
        &self,
        value: &Value,
        fallback_status: Option<u16>,
        raw: &str,
    ) -> TransportError {
        let error = value.get("error").unwrap_or(value);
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
        if message.is_empty() {
            return status.map_or(TransportError::Provider(None), TransportError::Http);
        }
        // Simple HTTP messages retain the legacy carrier; rich and SSE errors
        // keep the original JSON including provider name and nested raw reason.
        if nested.is_none()
            && error.get("metadata").is_none()
            && fallback_status.is_some()
            && outer.is_some()
        {
            return TransportError::HttpMessage {
                status: status.expect("HTTP status"),
                message,
            };
        }
        TransportError::ProviderResponse {
            status,
            message,
            raw: self.sanitize_error(raw, true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
