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
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderFailureKind {
    BadRequest,
    BadKey,
    NoCredits,
    BudgetExceeded,
    InFlightBudget,
    Moderation,
    ModelUnavailable,
    ContextLength,
    RateLimited,
    Timeout,
    Overloaded,
    Upstream,
    Unknown,
}
impl ProviderFailureKind {
    pub(super) fn classify(status: Option<u16>, error: &Value, message: &str) -> Self {
        let message = message.to_ascii_lowercase();
        let code = error
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let limit = error
            .pointer("/metadata/limit_source")
            .and_then(Value::as_str);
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
            _ if status == Some(413)
                || code == "context_length_exceeded"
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
                .any(|s| message.contains(s)) =>
            {
                Self::ContextLength
            }
            Some(400 | 422) => Self::BadRequest,
            _ => Self::Unknown,
        }
    }
    pub fn recovery(self) -> RecoveryClass {
        match self {
            Self::BadKey => RecoveryClass::FixKey,
            Self::NoCredits => RecoveryClass::AddCredits,
            Self::BudgetExceeded => RecoveryClass::ContactAdmin,
            Self::ModelUnavailable => RecoveryClass::SwitchModel,
            Self::BadRequest | Self::ContextLength | Self::Moderation => RecoveryClass::EditRequest,
            Self::RateLimited
            | Self::Timeout
            | Self::Overloaded
            | Self::Upstream
            | Self::InFlightBudget => RecoveryClass::Retry,
            Self::Unknown => RecoveryClass::SwitchModel,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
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
            Self::ModelUnavailable => "This model is missing or retired. Choose another model",
            Self::ContextLength => {
                "The request exceeds the model's context limit. Shorten it or choose a model with a larger context"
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
