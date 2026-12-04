//! Stable recovery decisions; provider prose is diagnostic data, never control flow.
use super::{TransportError, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryClass {
    Retry,
    SwitchModel,
    FixKey,
    AddCredits,
    EditRequest,
    ContactAdmin,
    WaitForReset,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderFailureKind {
    BadRequest,
    InvalidPrompt,
    MaxTokens,
    TokenBudget,
    StringTooLong,
    PermissionDenied,
    PreconditionFailed,
    PayloadTooLarge,
    Unprocessable,
    Refusal,
    InvalidImage,
    ImageTooLarge,
    ImageTooSmall,
    UnsupportedImageFormat,
    ImageNotFound,
    ImageDownloadFailed,
    Server,
    Unmapped,
    BadKey,
    NoCredits,
    BudgetExceeded,
    InFlightBudget,
    Moderation,
    ModelUnavailable,
    NoProviderWithinPrice,
    // Legacy routing prose: optional hints may be retried, then switch model.
    UnsupportedParameters,
    // Canonical endpoint metadata identifies an incompatible combination.
    ParameterCombinationRejected,
    ContextLength,
    RateLimited,
    FreeQuotaExhausted,
    Timeout,
    Overloaded,
    Upstream,
    Unknown,
}
impl ProviderFailureKind {
    pub(super) fn classify(status: Option<u16>, error: &Value, message: &str) -> Self {
        let message = message.to_ascii_lowercase();
        if status == Some(429)
            && (squad_protocol::free_quota::is_daily_identifier(&message)
                || error
                    .pointer("/metadata/limit_source")
                    .and_then(Value::as_str)
                    .is_some_and(super::daily_limit_source))
        {
            return Self::FreeQuotaExhausted;
        }
        let code = error
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let limit = error
            .pointer("/metadata/limit_source")
            .and_then(Value::as_str);
        if status == Some(403)
            && matches!(
                limit,
                Some(
                    "openrouter_guardrail_budget"
                        | "openrouter_workspace_budget"
                        | "openrouter_key_limit"
                )
            )
        {
            return Self::BudgetExceeded;
        }
        // Canonical metadata survives provider status-code normalization and
        // takes precedence over heuristic matching of provider prose.
        let error_type = error
            .pointer("/metadata/error_type")
            .or_else(|| error.get("error_type"))
            .and_then(Value::as_str)
            .unwrap_or(code);
        let typed = match error_type {
            "context_length_exceeded" => Some(Self::ContextLength),
            "max_tokens_exceeded" => Some(Self::MaxTokens),
            "token_limit_exceeded" => Some(Self::TokenBudget),
            "string_too_long" => Some(Self::StringTooLong),
            "authentication" => Some(Self::BadKey),
            "permission_denied" => Some(Self::PermissionDenied),
            "payment_required" => Some(Self::NoCredits),
            "rate_limit_exceeded" => Some(Self::RateLimited),
            "provider_overloaded" => Some(Self::Overloaded),
            "provider_unavailable" => Some(Self::Upstream),
            "invalid_request" => Some(Self::BadRequest),
            "invalid_prompt" => Some(Self::InvalidPrompt),
            "not_found" => Some(Self::ModelUnavailable),
            "precondition_failed" => Some(Self::PreconditionFailed),
            "payload_too_large" => Some(Self::PayloadTooLarge),
            "unprocessable" => Some(Self::Unprocessable),
            "content_policy_violation" => Some(Self::Moderation),
            "refusal" => Some(Self::Refusal),
            "invalid_image" => Some(Self::InvalidImage),
            "image_too_large" => Some(Self::ImageTooLarge),
            "image_too_small" => Some(Self::ImageTooSmall),
            "unsupported_image_format" => Some(Self::UnsupportedImageFormat),
            "image_not_found" => Some(Self::ImageNotFound),
            "image_download_failed" => Some(Self::ImageDownloadFailed),
            "server" => Some(Self::Server),
            "timeout" => Some(Self::Timeout),
            "unmapped" => Some(Self::Unmapped),
            _ => None,
        };
        if let Some(kind) = typed {
            return kind;
        }
        // Preserve the precise combination rejection separately from legacy
        // prose so its edit-request recovery survives optional-hint retries.
        if status == Some(404)
            && error
                .pointer("/metadata/failed_routing_step")
                .and_then(Value::as_str)
                == Some("Filter by Parameters")
        {
            return Self::ParameterCombinationRejected;
        }
        // A routing rejection says nothing about whether the model exists.
        // This recorded discriminator is more precise than the generic 404.
        if status == Some(404)
            && (message.contains("no endpoints found that can handle the requested parameters")
                || message.contains("no endpoints support the requested parameters")
                || message.contains("filter by parameters")
                || message.contains("filtering by parameters"))
        {
            return Self::UnsupportedParameters;
        }
        // Legacy providers sometimes mask context rejection as 404 or 422.
        // Only use this prose fallback when no canonical type was supplied.
        if matches!(status, None | Some(400 | 404 | 413 | 422))
            && (status == Some(413)
                || [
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
                .any(|s| message.contains(s)))
        {
            return Self::ContextLength;
        }
        match status {
            Some(401) => Self::BadKey,
            Some(402) => Self::NoCredits,
            Some(403)
                if matches!(
                    limit,
                    Some(
                        "openrouter_guardrail_budget"
                            | "openrouter_workspace_budget"
                            | "openrouter_key_limit"
                    )
                ) =>
            {
                Self::BudgetExceeded
            }
            Some(403) => Self::Moderation,
            Some(404 | 410) => Self::ModelUnavailable,
            Some(408 | 504) => Self::Timeout,
            Some(429) => Self::RateLimited,
            Some(503 | 529) => Self::Overloaded,
            Some(500..=599) => Self::Upstream,
            _ if super::model_not_found(&serde_json::json!({"message": message}))
                || message.contains("model") && message.contains("deprecated") =>
            {
                Self::ModelUnavailable
            }
            Some(412) => Self::PreconditionFailed,
            Some(400 | 422) => Self::BadRequest,
            _ => Self::Unknown,
        }
    }
    pub fn recovery(self) -> RecoveryClass {
        match self {
            Self::FreeQuotaExhausted => RecoveryClass::WaitForReset,
            Self::BadKey => RecoveryClass::FixKey,
            Self::NoCredits => RecoveryClass::AddCredits,
            Self::BudgetExceeded | Self::PermissionDenied => RecoveryClass::ContactAdmin,
            Self::ModelUnavailable | Self::UnsupportedParameters | Self::NoProviderWithinPrice => {
                RecoveryClass::SwitchModel
            }
            Self::InvalidPrompt
            | Self::ParameterCombinationRejected
            | Self::MaxTokens
            | Self::TokenBudget
            | Self::StringTooLong
            | Self::PreconditionFailed
            | Self::PayloadTooLarge
            | Self::Unprocessable
            | Self::Refusal
            | Self::InvalidImage
            | Self::ImageTooLarge
            | Self::ImageTooSmall
            | Self::UnsupportedImageFormat
            | Self::ImageNotFound
            | Self::ImageDownloadFailed
            | Self::BadRequest
            | Self::ContextLength
            | Self::Moderation => RecoveryClass::EditRequest,
            Self::Server
            | Self::Unmapped
            | Self::RateLimited
            | Self::Timeout
            | Self::Overloaded
            | Self::Upstream
            | Self::InFlightBudget => RecoveryClass::Retry,
            Self::Unknown => RecoveryClass::SwitchModel,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidPrompt => {
                "A message in the request is invalid. Edit the message or choose another model"
            }
            Self::MaxTokens => {
                "The output token limit was reached. Increase the output allowance or request a shorter answer"
            }
            Self::TokenBudget => {
                "The request exceeds a token budget. Reduce its size or review account limits"
            }
            Self::StringTooLong => "A message field is too long. Shorten that field",
            Self::PermissionDenied => {
                "The key lacks permission or a guardrail blocked this request. Review the account policy with your administrator"
            }
            Self::PreconditionFailed => {
                "A request precondition failed. Refresh the request before trying again"
            }
            Self::PayloadTooLarge => {
                "The request body is too large. Shorten it before trying again"
            }
            Self::Unprocessable => "The provider cannot process these parameters. Edit the request",
            Self::Refusal => {
                "The model declined the request. Review the request and the provider's usage policy"
            }
            Self::InvalidImage => "An image is unreadable. Replace it",
            Self::ImageTooLarge => {
                "An image exceeds the size limit. Reduce its dimensions or file size"
            }
            Self::ImageTooSmall => "An image is below the size limit. Use a larger image",
            Self::UnsupportedImageFormat => "The image format is unsupported. Convert the image",
            Self::ImageNotFound => "The referenced image could not be found. Replace its reference",
            Self::ImageDownloadFailed => {
                "The provider could not download an image. Check its address and access"
            }
            Self::Server => "The provider encountered an internal error. Retry later",
            Self::Unmapped => {
                "The upstream provider returned an unclassified error. Retry later or choose another model"
            }
            Self::BadRequest => "The request was rejected. Edit it before trying again",
            Self::BadKey => "The API key is invalid or disabled. Replace the key",
            Self::NoCredits => {
                "The account or key has insufficient credits. Add credits or raise the key limit"
            }
            Self::BudgetExceeded => {
                "An account budget was reached. Ask your administrator to raise it or wait for its reset"
            }
            Self::InFlightBudget => {
                "Other requests are using the available spending budget. Wait for Retry-After before retrying"
            }
            Self::Moderation => {
                "The request was blocked by permissions, a guardrail or moderation. Review the request and account policy"
            }
            Self::UnsupportedParameters => {
                "This model cannot take this kind of request right now. Retry without optional parameters or choose another model"
            }
            Self::ParameterCombinationRejected => {
                "No endpoint supports this parameter combination. Check endpoint capabilities, use validated prompt-only output when permitted, or choose a compatible model"
            }
            Self::NoProviderWithinPrice => {
                "No provider within the selected price. Retry later with the same cap, choose a cheaper model, refresh prices and review a new quote, or cancel"
            }
            Self::ModelUnavailable => "This model is missing or retired. Choose another model",
            Self::ContextLength => {
                "The request exceeds the model's context limit. Shorten it or choose a model with a larger context"
            }
            Self::FreeQuotaExhausted => {
                "The account daily free-request quota is exhausted. Stop free calls. Completed work is saved; wait for the reset or review a paid roster quote"
            }
            Self::RateLimited => "Too many requests. Wait before retrying",
            Self::Timeout => "The provider timed out. Retry the request",
            Self::Overloaded => {
                "No provider is available for this model and routing policy. Retry later or choose another model"
            }
            Self::Upstream => "The upstream provider failed. Retry later or choose another model",
            Self::Unknown => {
                "The provider returned an unrecognized error. Choose another model or review the provider details"
            }
        }
    }
}
impl TransportError {
    pub fn failure_kind(&self) -> Option<ProviderFailureKind> {
        match self {
            Self::Failure { kind, .. } => Some(*kind),
            Self::RateLimitDeadline { .. } => Some(ProviderFailureKind::RateLimited),
            Self::ModelNotFound => Some(ProviderFailureKind::ModelUnavailable),
            _ => None,
        }
    }
    pub fn recovery_class(&self) -> RecoveryClass {
        if let Some(kind) = self.failure_kind() {
            return kind.recovery();
        }
        if self.retryable() {
            return RecoveryClass::Retry;
        }
        match self {
            Self::Cancelled => RecoveryClass::Cancel,
            Self::InvalidConfiguration => RecoveryClass::FixKey,
            Self::InvalidModel | Self::UnsupportedReasoning | Self::OutputLimit => {
                RecoveryClass::SwitchModel
            }
            _ => RecoveryClass::EditRequest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_metadata_overrides_lossy_status_and_provider_prose() {
        for (error_type, kind, recovery) in [
            (
                "context_length_exceeded",
                ProviderFailureKind::ContextLength,
                RecoveryClass::EditRequest,
            ),
            (
                "authentication",
                ProviderFailureKind::BadKey,
                RecoveryClass::FixKey,
            ),
            (
                "payment_required",
                ProviderFailureKind::NoCredits,
                RecoveryClass::AddCredits,
            ),
            (
                "refusal",
                ProviderFailureKind::Refusal,
                RecoveryClass::EditRequest,
            ),
            (
                "rate_limit_exceeded",
                ProviderFailureKind::RateLimited,
                RecoveryClass::Retry,
            ),
            (
                "provider_overloaded",
                ProviderFailureKind::Overloaded,
                RecoveryClass::Retry,
            ),
        ] {
            let error = serde_json::json!({"code":500,"metadata":{"error_type":error_type},"message":"unknown error"});
            let actual = ProviderFailureKind::classify(Some(500), &error, "unknown error");
            assert_eq!(actual, kind);
            assert_eq!(actual.recovery(), recovery);
            let error = TransportError::Failure {
                kind: actual,
                status: Some(500),
                message: "context length exceeded; model not found".into(),
                raw: "context length exceeded; model not found".into(),
            };
            assert_eq!(
                error.rate_limited(),
                actual == ProviderFailureKind::RateLimited
            );
            assert_eq!(
                error.request_rejected(),
                recovery == RecoveryClass::EditRequest
            );
            assert_eq!(
                error.size_rejected(),
                actual == ProviderFailureKind::ContextLength
            );
            assert!(!error.missing_model());
        }
    }
}

#[cfg(test)]
mod parameter_routing_tests {
    use super::*;
    #[test]
    fn canonical_type_outranks_misleading_parameter_routing_prose() {
        let message = "No endpoints found that can handle the requested parameters";
        let error = serde_json::json!({
            "code": 404,
            "message": message,
            "metadata": { "error_type": "context_length_exceeded" }
        });
        assert_eq!(
            ProviderFailureKind::classify(Some(404), &error, message),
            ProviderFailureKind::ContextLength
        );
    }

    #[test]
    fn routing_404_is_not_a_missing_catalog_model() {
        for message in [
            "No endpoints found that can handle the requested parameters. To learn more about provider routing, visit: https://openrouter.ai/docs/guides/routing/provider-selection",
            "No endpoints found. Filter by Parameters",
            "No endpoints found after filtering by parameters",
        ] {
            let error = serde_json::json!({"code":404,"message":message});
            let kind = ProviderFailureKind::classify(Some(404), &error, message);
            assert_eq!(kind, ProviderFailureKind::UnsupportedParameters);
            let failure = TransportError::Failure {
                kind,
                status: Some(404),
                message: message.into(),
                raw: error.to_string(),
            };
            assert!(!failure.missing_model());
            assert!(failure.request_rejected());
            assert_eq!(failure.recovery_class(), RecoveryClass::SwitchModel);
            assert!(!kind.message().contains("retired"));
        }
    }
}
