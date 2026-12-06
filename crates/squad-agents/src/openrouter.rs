//! Credential-contained OpenRouter transport, independent of Work and ingress.
//!
//! Every stream performs at most one physical POST. An owner may sequence a
//! fresh invocation only after durable admission and acknowledgement. The caller owns
//! accounting, final-result validation and acknowledgement. Use `SingleAttempt`
//! for engine-owned work; only ordinary replies may use `OrdinaryReply`.

mod credentials;
mod failure;
mod rate_limit;
mod rejection;
pub use failure::{ProviderFailureKind, RecoveryClass};
mod sse;
pub use rate_limit::waiting_notices;

use futures::{Stream, StreamExt};
use reqwest::{
    Client,
    header::{HeaderValue, RETRY_AFTER},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squad_protocol::constants as limits;
use std::{
    fmt,
    pin::Pin,
    time::{Duration, SystemTime},
};
use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

use squad_protocol::free_quota::{
    is_daily_identifier as daily_resource_in_message, is_daily_limit_source as daily_limit_source,
};

const MAX_JSON_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
fn oversized_json() -> TransportError {
    TransportError::ProviderResponse {
        status: None,
        message: "Provider JSON response exceeded the 16 MiB limit; request a smaller response or try another model".into(),
        raw: String::new(),
    }
}
fn extend_json_body(body: &mut Vec<u8>, chunk: &[u8]) -> Result<(), TransportError> {
    if chunk.len() > MAX_JSON_RESPONSE_BYTES.saturating_sub(body.len()) {
        return Err(oversized_json());
    }
    body.extend_from_slice(chunk);
    Ok(())
}
async fn bounded_json(response: reqwest::Response) -> Result<Value, TransportError> {
    if response
        .content_length()
        .is_some_and(|len| len > MAX_JSON_RESPONSE_BYTES as u64)
    {
        return Err(oversized_json());
    }
    let mut stream = response.bytes_stream();
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        extend_json_body(&mut body, &chunk.map_err(|_| TransportError::Network)?)?;
    }
    let value: Value = serde_json::from_slice(&body).map_err(|_| TransportError::MalformedEvent)?;
    if !value.is_object() {
        return Err(TransportError::MalformedEvent);
    }
    Ok(value)
}

/// A provider message already assembled by the context/prompt layer.
#[derive(Clone, Debug, Serialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub content: String,
}

pub use squad_protocol::config::ReasoningEffort;
trait ReasoningReservation {
    fn reservation(self) -> (&'static str, u32);
}
impl ReasoningReservation for ReasoningEffort {
    fn reservation(self) -> (&'static str, u32) {
        match self {
            Self::Low => ("low", limits::REASONING_LOW_TOKENS),
            Self::Medium => ("medium", limits::REASONING_MEDIUM_TOKENS),
            Self::High => ("high", limits::REASONING_HIGH_TOKENS),
        }
    }
}

/// Deadline selection; every policy performs at most one physical POST.
/// OrdinaryReply remains compatible with ordinary deadlines, never retry consent.
#[derive(Clone, Copy, Debug)]
pub enum ExecutionPolicy {
    OrdinaryReply,
    SingleAttempt(DeadlineClass),
}
#[derive(Clone, Copy, Debug)]
pub enum DeadlineClass {
    Executor,
    Ordinary,
    DebateTurn,
    FinalJudge,
    RoundJudge,
    TournamentJudge,
    TournamentEntry { visible_tokens: u32 },
}
impl DeadlineClass {
    pub fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Executor => limits::DEBATE_TURN_DEADLINE_MS,
            Self::Ordinary => limits::TOTAL_TIMEOUT_MS,
            Self::DebateTurn => limits::DEBATE_TURN_DEADLINE_MS,
            Self::FinalJudge => limits::FINAL_JUDGE_DEADLINE_MS,
            Self::RoundJudge => limits::ROUND_JUDGE_DEADLINE_MS,
            Self::TournamentJudge => limits::TOURNAMENT_JUDGE_DEADLINE_MS,
            Self::TournamentEntry { visible_tokens } => {
                crate::agents::tournament::generation_timeout_ms(visible_tokens)
            }
        })
    }

    /// Once the provider is active, thinking may use the entire call budget.
    pub fn first_output_ms(self) -> u64 {
        // duration() constructs Duration from a u64 millisecond count, so this is exact.
        self.duration().as_millis() as u64
    }

    pub fn silent_ms(self, reasoning: bool) -> u64 {
        if matches!(self, Self::Ordinary) && reasoning {
            limits::REASONING_SILENT_TIMEOUT_MS
        } else {
            limits::FIRST_TOKEN_TIMEOUT_MS
        }
    }

    /// First line is the live summary; remaining lines belong in help/details.
    pub fn footer(self, reasoning: bool) -> String {
        let seconds = self.duration().as_secs();
        let duration = if seconds.is_multiple_of(60) {
            format!("{} min", seconds / 60)
        } else {
            format!("{seconds} s")
        };
        let wait = if matches!(self, Self::TournamentEntry { .. }) {
            format!(
                " Model cooldown can add up to {} s per attempt.",
                limits::TOURNAMENT_WAIT_CREDIT_MS / 1000
            )
        } else {
            String::new()
        };
        format!(
            "each model has up to {duration}\nEach attempt: up to {seconds} s total; first visible output within {} s. Before any response: stop after {} s of silence. After a response: stop after {} s without provider activity.{wait}",
            self.first_output_ms() / 1000,
            self.silent_ms(reasoning) / 1000,
            limits::IDLE_TIMEOUT_MS / 1000
        )
    }
}

#[derive(Clone, Debug)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    /// Owning work kind's canonical visible ceiling.
    pub visible_ceiling: u32,
    pub published_output_limit: u32,
    pub supports_reasoning: bool,
    /// Catalog advertises both response_format and structured_outputs.
    pub supports_structured_output: bool,
    pub reasoning_effort: ReasoningEffort,
    pub reasoning_explicit: bool,
    pub response_format: Option<Value>,
    pub policy: ExecutionPolicy,
}
impl ChatRequest {
    /// Effort this request actually sends and reserves: the requested effort
    /// lowered by the one `fundable_effort` rule the quote and the store
    /// reservation also read, so sent, reserved and quoted can never differ.
    pub fn sent_effort(&self) -> ReasoningEffort {
        if self.supports_reasoning {
            squad_protocol::constants::fundable_effort(
                self.reasoning_effort,
                self.published_output_limit,
            )
        } else {
            self.reasoning_effort
        }
    }
    /// Seal the exact rendered request before quoting or optional-hint repair.
    pub fn prepared(&self) -> Result<PreparedChatRequest, TransportError> {
        Ok(PreparedChatRequest {
            request: self.clone(),
            body: self.body()?,
        })
    }
    /// Reserve reasoning first, then clamp visible output to the remaining limit.
    pub fn body(&self) -> Result<Value, TransportError> {
        if self.model.is_empty()
            || self.model.starts_with('~')
            || !self.model.contains('/')
            || self.model.split(':').any(|v| v == "online")
        {
            return Err(TransportError::InvalidModel);
        }
        if !self.supports_reasoning && self.reasoning_explicit {
            return Err(TransportError::UnsupportedReasoning);
        }
        let effort = self.sent_effort();
        let (_, reservation) = effort.reservation();
        let reservation = if self.supports_reasoning {
            reservation
        } else {
            0
        };
        let remaining = self
            .published_output_limit
            .checked_sub(reservation)
            .filter(|n| *n > 0)
            .ok_or(TransportError::OutputLimit)?;
        let visible = self.visible_ceiling.min(remaining);
        if visible == 0 || self.visible_ceiling > limits::PATCH_MAX_VISIBLE_TOKENS {
            return Err(TransportError::OutputLimit);
        }
        // Disable account-default web plugins explicitly. No tools, search
        // options, provider search settings or online suffix are admitted here.
        // https://openrouter.ai/docs/guides/features/plugins/overview
        let mut body = json!({"model": self.model, "messages": self.messages,
            "stream": true,
            "max_tokens": visible + reservation,
            "plugins": [{"id": "web", "enabled": false}]});
        if self.supports_reasoning {
            // OpenRouter rejects effort together with a token budget. Keep the
            // explicit budget so provider limits match admission reservations.
            body["reasoning"] = if self.model.starts_with("openai/")
                || self.model.starts_with("x-ai/")
                || self.model.starts_with("anthropic/")
            {
                // OpenAI and xAI reasoning ignores a token budget (live: 1,984
                // reasoning tokens against a 1,024 budget, truncating the JSON).
                // Anthropic 5.x does too: Fable 5.2 spent 5,121 to 8,191 reasoning
                // tokens against `max_tokens: 4096` and ended `length` in two of
                // three probe reports, while effort medium finished three of three
                // on 888 to 1,699 reasoning tokens. They honour effort, which keeps
                // the reply inside max_tokens.
                json!({"effort": match effort {
                    ReasoningEffort::Low => "low",
                    ReasoningEffort::Medium => "medium",
                    ReasoningEffort::High => "high",
                }})
            } else if self.model.starts_with("google/") {
                // Gemini ignores a token budget too, and at medium it spent the
                // whole 6,144-token ceiling thinking: eight of eight live
                // crosscheck cells ended `length` with empty content. Low
                // finished seven of eight, so it is the ceiling for Gemini.
                json!({"effort": "low"})
            } else {
                json!({"max_tokens": reservation})
            };
        }
        // Anthropic's constrained decoding answered a conforming but empty
        // placeholder (`{"gaps":[{"localId":"x","omission":"","consequence":""}]}`,
        // zero reasoning tokens) for six of eight live Opus census hunts; the same
        // request without `response_format` never did (0 of 8). The prompt carries
        // the schema and the reply is validated locally, so Anthropic goes out
        // prompt-only. Perplexity Sonar Pro Search advertises structured_outputs
        // but not response_format: use the same prompt-schema/local-repair path.
        if self.supports_structured_output
            && !self.model.starts_with("anthropic/")
            && !self.model.starts_with("perplexity/")
            && let Some(format) = self
                .response_format
                .as_ref()
                .and_then(crate::wire_schema::sanitize_response_format)
        {
            body["response_format"] = format;
            body["provider"] = json!({"require_parameters": true});
        }
        Ok(body)
    }
}

/// An exact, validated streaming body. Financial callers can inspect it, but
/// cannot replace it with arbitrary JSON or silently change required fields.
#[derive(Clone, Debug)]
pub struct PreparedChatRequest {
    request: ChatRequest,
    body: Value,
}
impl PreparedChatRequest {
    pub fn body(&self) -> &Value {
        &self.body
    }
    pub fn request(&self) -> &ChatRequest {
        &self.request
    }
    /// Remove only optional hints, retaining the already-sized output budget,
    /// structured schema, messages and provider routing/price ceiling.
    pub fn without_optional_parameters(&self) -> Result<Self, TransportError> {
        if self.request.reasoning_explicit {
            return Err(TransportError::UnsupportedReasoning);
        }
        let mut repaired = self.clone();
        let fields = repaired
            .body
            .as_object_mut()
            .ok_or(TransportError::InvalidConfiguration)?;
        for field in [
            "reasoning",
            "temperature",
            "top_p",
            "top_k",
            "frequency_penalty",
            "presence_penalty",
        ] {
            fields.remove(field);
        }
        Ok(repaired)
    }
}

#[cfg(test)]
mod prepared_request_tests {
    use super::*;
    #[test]
    fn removing_optional_reasoning_keeps_the_exact_budget_and_required_schema() {
        let request = ChatRequest {
            model: "fixture/model".into(),
            messages: vec![ChatMessage {
                role: "user".into(),
                name: None,
                content: "hello".into(),
            }],
            visible_ceiling: 16,
            published_output_limit: 8192,
            supports_reasoning: true,
            supports_structured_output: true,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: Some(
                json!({"type":"json_schema","json_schema":{"name":"answer","strict":true,"schema":{"type":"object"}}}),
            ),
            policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
        };
        let original = request.prepared().unwrap();
        let repaired = original.without_optional_parameters().unwrap();
        assert_eq!(original.body()["max_tokens"], 1040);
        let mut expected = original.body().clone();
        expected.as_object_mut().unwrap().remove("reasoning");
        assert_eq!(repaired.body(), &expected);
        assert!(
            original.body().get("reasoning").is_some(),
            "repair cannot mutate the original accepted body"
        );
        assert_eq!(repaired.body()["provider"]["require_parameters"], true);
        let mut explicit = request;
        explicit.reasoning_explicit = true;
        assert!(matches!(
            explicit.prepared().unwrap().without_optional_parameters(),
            Err(TransportError::UnsupportedReasoning)
        ));
    }
}

/// Exact non-streaming request assembled before financial admission. The shape
/// is sealed so a quoted ping cannot silently turn into a larger alias probe.
#[derive(Clone, Debug)]
pub struct ProbeRequest {
    model: String,
    kind: ProbeKind,
    max_tokens: u32,
    effort: Option<String>,
}
#[derive(Clone, Debug)]
enum ProbeKind {
    Ping,
    Contest(String),
    Alias,
}
impl ProbeRequest {
    pub fn ping(
        model: &str,
        max_tokens: u32,
        effort: Option<&str>,
    ) -> Result<Self, TransportError> {
        Self::new(model, ProbeKind::Ping, max_tokens, effort)
    }
    pub fn contest(
        model: &str,
        prompt: &str,
        max_tokens: u32,
        effort: Option<&str>,
    ) -> Result<Self, TransportError> {
        Self::new(model, ProbeKind::Contest(prompt.into()), max_tokens, effort)
    }
    pub fn alias(
        model: &str,
        max_tokens: u32,
        effort: Option<&str>,
    ) -> Result<Self, TransportError> {
        Self::new(model, ProbeKind::Alias, max_tokens, effort)
    }
    fn new(
        model: &str,
        kind: ProbeKind,
        max_tokens: u32,
        effort: Option<&str>,
    ) -> Result<Self, TransportError> {
        let request = Self {
            model: model.into(),
            kind,
            max_tokens,
            effort: effort.map(str::to_owned),
        };
        request.body()?;
        Ok(request)
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    /// The same body builder is used by admission and every raw probe adapter.
    pub fn body(&self) -> Result<Value, TransportError> {
        if self.model.is_empty()
            || !self.model.contains('/')
            || self.model.split(':').any(|part| part == "online")
            || self.max_tokens == 0
            || matches!(self.kind, ProbeKind::Alias)
                && (!self.model.starts_with('~') || !matches!(self.max_tokens, 16 | 2048))
            || !matches!(self.kind, ProbeKind::Alias) && self.model.starts_with('~')
        {
            return Err(TransportError::InvalidModel);
        }
        if self
            .effort
            .as_deref()
            .is_some_and(|e| !matches!(e, "none" | "minimal" | "low" | "medium" | "high" | "xhigh"))
        {
            return Err(TransportError::UnsupportedReasoning);
        }
        let prompt = match &self.kind {
            ProbeKind::Ping => "Answer with one word \"ping\".",
            ProbeKind::Contest(prompt) => prompt.as_str(),
            ProbeKind::Alias => "Reply OK.",
        };
        if prompt.trim().is_empty() {
            return Err(TransportError::InvalidConfiguration);
        }
        let mut body = json!({"model":self.model,"messages":[{"role":"user","content":prompt}],"stream":false,"max_tokens":self.max_tokens,"plugins":[{"id":"web","enabled":false}]});
        if let Some(effort) = &self.effort {
            body["reasoning"] = json!({"effort":effort});
        }
        Ok(body)
    }
}

/// Provider totals, with unknown values retained as None. Reasoning is already
/// included in completion_tokens and must never be added to it again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cost: Option<f64>,
    pub completion_tokens_details: Option<CompletionTokenDetails>,
    pub prompt_tokens_details: Option<PromptTokenDetails>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PromptTokenDetails {
    pub cached_tokens: Option<u64>,
    pub cache_write_tokens: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionTokenDetails {
    pub reasoning_tokens: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StreamEvent {
    /// Nonempty wire bytes, including private thinking and SSE comments. No payload.
    Activity,
    ResponseMetadata {
        fields: std::collections::BTreeMap<String, Value>,
    },
    AttemptStarted {
        attempt: u8,
    },
    Metadata {
        attempt: u8,
        generation_id: Option<String>,
        response_model: Option<String>,
    },
    Delta {
        attempt: u8,
        text: String,
    },
    Finish {
        attempt: u8,
        reason: String,
    },
    Usage {
        attempt: u8,
        usage: Usage,
    },
    /// Cumulative actual cooldown time credited to this tournament attempt.
    RateLimitWait {
        elapsed_ms: u64,
    },
    RetryAfter {
        delay: Duration,
    },
    AttemptFailed {
        attempt: u8,
        error: TransportError,
    },
    Complete {
        attempt: u8,
    },
}

/// Safe classifications only: never retain private reasoning or refusal text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyResponseKind {
    NoContent,
    ReasoningOnly,
    Truncated,
    ReasoningTruncated,
    Refusal,
    ToolCall,
    ProviderError,
}

impl EmptyResponseKind {
    pub fn public_message(self) -> &'static str {
        squad_protocol::public_failure::empty_response_cause(match self {
            Self::NoContent => 0,
            Self::ReasoningOnly => 1,
            Self::Truncated => 2,
            Self::ReasoningTruncated => 3,
            Self::Refusal => 4,
            Self::ToolCall => 5,
            Self::ProviderError => 6,
        })
    }
}

/// Terminal classification issued by the native sender after saving the outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFailureDisposition {
    OutcomeUnknown,
    DefiniteFailure,
}

/// Carries sanitized provider messages without attaching request URLs or headers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportError {
    RateLimitDeadline {
        seconds: u64,
    },
    /// A local durable admission gate refused before any HTTP request was sent.
    AdmissionRefused {
        code: squad_protocol::ErrorCode,
        message: String,
        receipt_id: Option<String>,
    },
    /// A native provider failure with the original transport cause retained.
    NativeFailure {
        disposition: NativeFailureDisposition,
        cause: Box<TransportError>,
    },
    /// A receipt exhausted the contest's approved allowance.
    ContestApprovalExceeded {
        message: String,
    },
    /// The request may have started; retain its hold for receipt recovery.
    AccountingFailed {
        message: String,
    },
    /// Classified HTTP, JSON or SSE rejection with credential-redacted diagnostics.
    Failure {
        kind: ProviderFailureKind,
        status: Option<u16>,
        message: String,
        raw: String,
    },
    InvalidConfiguration,
    InvalidModel,
    ModelNotFound,
    UnsupportedReasoning,
    OutputLimit,
    Http(u16),
    HttpMessage {
        status: u16,
        message: String,
    },
    ProviderResponse {
        status: Option<u16>,
        message: String,
        raw: String,
    },
    Network,
    /// Connection establishment failed before a request could be sent.
    RequestNotSent,
    MalformedEvent,
    Provider(Option<u16>),
    Disconnected,
    EmptyResponse(EmptyResponseKind),
    FirstTokenTimeout {
        seconds: u64,
    },
    IdleTimeout,
    Deadline,
    Cancelled,
}
impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::AccountingFailed { message } | Self::ContestApprovalExceeded { message } = self
        {
            return f.write_str(message);
        }
        if let Self::NativeFailure { disposition, cause } = self {
            return match disposition {
                NativeFailureDisposition::OutcomeUnknown => write!(
                    f,
                    "{cause}. The provider outcome is unknown and its possible charge is held. Review the saved request and billing, or cancel and keep the work."
                ),
                NativeFailureDisposition::DefiniteFailure => fmt::Display::fmt(cause, f),
            };
        }
        if let Self::AdmissionRefused {
            message,
            receipt_id,
            ..
        } = self
        {
            f.write_str(message)?;
            if let Some(id) = receipt_id {
                write!(f, " Approval receipt: {id}.")?;
            }
            return Ok(());
        }
        use squad_protocol::{ErrorCode, public_failure};
        let sentence = match self {
            Self::NativeFailure { .. } => unreachable!("handled before general provider output"),
            Self::AdmissionRefused { message, .. }
            | Self::AccountingFailed { message }
            | Self::ContestApprovalExceeded { message } => {
                return f.write_str(message);
            }
            Self::RateLimitDeadline { seconds } => {
                return write!(
                    f,
                    "The provider asked for {seconds} s of waiting; that retry exceeds this call's deadline.\ndetails: HTTP 429"
                );
            }
            Self::Failure { kind, status, .. } => {
                if *kind == ProviderFailureKind::NoProviderWithinPrice {
                    kind.message()
                } else {
                    public_failure::cause(ErrorCode::PROVIDER_ERROR, *status, kind.message())
                }
            }
            Self::Http(status) | Self::HttpMessage { status, .. } => {
                public_failure::cause(ErrorCode::PROVIDER_ERROR, Some(*status), "")
            }
            Self::ProviderResponse {
                status: None,
                message,
                raw,
            } if raw.is_empty()
                && message
                    == "Provider JSON response exceeded the 16 MiB limit; request a smaller response or try another model" =>
            {
                "The provider response exceeds Squad's 16 MiB limit."
            }
            Self::ProviderResponse { status, .. } | Self::Provider(status) => {
                public_failure::cause(ErrorCode::PROVIDER_ERROR, *status, "")
            }
            Self::RequestNotSent => public_failure::NOT_SENT,
            Self::Network | Self::Disconnected => {
                "The connection dropped before the reply completed."
            }
            Self::FirstTokenTimeout { seconds } => {
                return write!(
                    f,
                    "The provider produced no output for {}.",
                    limits::timeout_duration(*seconds)
                );
            }
            Self::IdleTimeout => {
                return write!(
                    f,
                    "The provider sent no activity for {}.",
                    limits::timeout_duration(limits::IDLE_TIMEOUT_MS / 1000)
                );
            }
            Self::Deadline => "The provider timed out before completing the reply.",
            Self::InvalidConfiguration => "The configured provider credentials are malformed.",
            Self::InvalidModel => "The configured model name is invalid.",
            Self::ModelNotFound => "The selected model is missing or retired.",
            Self::UnsupportedReasoning => {
                "The selected model does not support the reasoning setting."
            }
            Self::OutputLimit => "The requested output allowance is invalid.",
            Self::MalformedEvent => "The provider returned an unreadable stream event.",
            Self::EmptyResponse(kind) => kind.public_message(),
            Self::Cancelled => {
                "The provider operation was cancelled; already started calls may remain billable."
            }
        };
        f.write_str(sentence)?;
        if self.failure_kind() == Some(ProviderFailureKind::FreeQuotaExhausted) {
            f.write_str(" Stop free calls; completed work is saved.")?;
            if let Some(reset) = self
                .free_quota_reset_ms()
                .and_then(chrono::DateTime::<chrono::Utc>::from_timestamp_millis)
            {
                write!(f, " Reset: {}.", reset.format("%Y-%m-%d %H:%M:%S UTC"))?;
            }
        }
        if let Some(status) = self.http_status() {
            write!(f, "\ndetails: HTTP {status}")?;
        }
        Ok(())
    }
}
impl std::error::Error for TransportError {}
impl TransportError {
    /// Use this trusted classification before interpreting a raw transport cause.
    pub fn native_failure(&self) -> Option<(NativeFailureDisposition, &TransportError)> {
        match self {
            Self::NativeFailure { disposition, cause } => Some((*disposition, cause)),
            _ => None,
        }
    }

    /// Source classification only. Provider bodies and model text never enter
    /// this field, even when retained privately for transport recovery.
    pub fn public_cause(&self) -> squad_protocol::PublicCause {
        use squad_protocol::{ErrorCode, PublicCause as C, TimeoutPhase};
        match self {
            Self::RateLimitDeadline { seconds } => C::Cooldown { seconds: *seconds },
            Self::FirstTokenTimeout { seconds } => C::Timeout {
                phase: TimeoutPhase::FirstOutput,
                seconds: *seconds,
            },
            Self::IdleTimeout => C::Timeout {
                phase: TimeoutPhase::ProviderActivity,
                seconds: limits::IDLE_TIMEOUT_MS / 1000,
            },
            Self::EmptyResponse(kind) => C::source(kind.public_message()),
            Self::ProviderResponse {
                status: None,
                message,
                raw,
            } if raw.is_empty()
                && message
                    == "Provider JSON response exceeded the 16 MiB limit; request a smaller response or try another model" =>
            {
                C::source("The provider response exceeds Squad's 16 MiB limit.")
            }
            Self::Failure { kind, status, .. } => C::source(squad_protocol::public_failure::cause(
                ErrorCode::PROVIDER_ERROR,
                *status,
                kind.message(),
            )),
            Self::RequestNotSent => C::source(squad_protocol::public_failure::NOT_SENT),
            Self::Network | Self::Disconnected => {
                C::source("The connection dropped before the reply completed.")
            }
            Self::InvalidConfiguration => {
                C::source("The configured provider credentials are malformed.")
            }
            Self::InvalidModel => C::source("The configured model name is invalid."),
            Self::ModelNotFound => C::source("The selected model is missing or retired."),
            Self::UnsupportedReasoning => {
                C::source("The selected model does not support the reasoning setting.")
            }
            Self::OutputLimit => C::source("The requested output allowance is invalid."),
            Self::MalformedEvent => C::source("The provider returned an unreadable stream event."),
            Self::Deadline => C::source("The provider timed out before completing the reply."),
            Self::Cancelled => C::source(
                "The provider operation was cancelled; already started calls may remain billable.",
            ),
            _ => C::Provider {
                code: ErrorCode::PROVIDER_ERROR,
                status: self.http_status(),
            },
        }
    }
    pub fn http_status(&self) -> Option<u16> {
        match self {
            Self::Failure { status, .. } => *status,
            Self::NativeFailure { cause, .. } => cause.http_status(),
            Self::Http(status) | Self::HttpMessage { status, .. } => Some(*status),
            Self::ProviderResponse { status, .. } | Self::Provider(status) => *status,
            Self::ModelNotFound => Some(404),
            Self::RateLimitDeadline { .. } => Some(429),
            _ => None,
        }
    }

    pub fn rate_limited(&self) -> bool {
        if self.native_failure().is_some() {
            return false;
        }
        if let Some(kind) = self.failure_kind() {
            return kind == ProviderFailureKind::RateLimited;
        }
        self.http_status() == Some(429) || matches!(self, Self::Provider(Some(429)))
    }

    pub fn retryable(&self) -> bool {
        if let Some((disposition, cause)) = self.native_failure() {
            return disposition == NativeFailureDisposition::DefiniteFailure
                && (cause.retryable()
                    || matches!(
                        cause,
                        Self::Network
                            | Self::Disconnected
                            | Self::FirstTokenTimeout { .. }
                            | Self::IdleTimeout
                    ));
        }
        if let Some(kind) = self.failure_kind() {
            return kind.recovery() == RecoveryClass::Retry;
        }
        matches!(
            self,
            Self::RequestNotSent
                | Self::EmptyResponse(
                    EmptyResponseKind::NoContent
                        | EmptyResponseKind::ReasoningOnly
                        | EmptyResponseKind::Truncated
                        | EmptyResponseKind::ReasoningTruncated
                )
                | Self::Http(429 | 500..=599)
                | Self::HttpMessage {
                    status: 429 | 500..=599,
                    ..
                }
                | Self::ProviderResponse {
                    status: Some(429 | 500..=599),
                    ..
                }
                | Self::Provider(Some(429 | 500..=599))
        )
    }
}

/// Called only for a missing model. Implementations must bound repair attempts
/// and account alias probes; they must not replay a frozen work request.
pub trait ModelRecovery: Send + Sync {
    fn recover(
        &self,
        client: OpenRouterClient,
        model: String,
    ) -> Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>>;
}

/// Transport-created proof of an actual HTTP rejection. In-band JSON/SSE
/// failures cannot manufacture this immutable HTTP provenance.
#[derive(Debug, Clone)]
pub struct HttpRejectionProof {
    status: u16,
    body: Value,
    complete: bool,
    envelope_complete: bool,
    body_received: bool,
}
impl HttpRejectionProof {
    pub fn status(&self) -> u16 {
        self.status
    }
    pub fn body(&self) -> &Value {
        &self.body
    }
    /// A clipped body, interrupted read or opaque nesting boundary cannot
    /// establish that all billing evidence was inspected.
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    /// A complete valid envelope can carry an authoritative top-level receipt
    /// even when unrelated diagnostic detail exceeds its display depth.
    pub fn has_complete_envelope(&self) -> bool {
        self.envelope_complete
    }
    /// A server error can be generated by an intermediary after dispatch.
    pub fn may_be_gateway_failure(&self) -> bool {
        (500..600).contains(&self.status)
    }
    /// Transport received the complete HTTP failure, irrespective of whether
    /// the response body supplies structured billing evidence.
    pub fn body_received(&self) -> bool {
        self.body_received
    }
}

/// The writable authority owner runs this at the final POST boundary, after
/// cooldowns. A refusal is known unsent and never retryable.
pub trait ProviderAdmission: Send + Sync {
    fn before_send(&self, body: &Value) -> Result<(), TransportError>;
    /// Connection establishment failed conclusively before an HTTP request
    /// could be sent. Timeouts and failures after connection never use this.
    fn request_not_sent(&self) -> Result<(), TransportError> {
        Ok(())
    }
    /// Preserve billing/lookup evidence even when a successful HTTP envelope
    /// contains a provider failure and cannot be returned as a successful probe.
    fn observe_response(&self, _body: &Value) -> Result<(), TransportError> {
        Ok(())
    }
    fn observe_http_rejection(&self, proof: &HttpRejectionProof) -> Result<(), TransportError> {
        self.observe_response(proof.body())
    }
}

#[derive(Clone)]
pub struct OpenRouterClient {
    http: Client,
    endpoint: reqwest::Url,
    authorization: HeaderValue,
    model_recovery: Option<std::sync::Arc<dyn ModelRecovery>>,
    price_limits: Option<std::sync::Arc<std::collections::BTreeMap<String, Value>>>,
    admission_gate: Option<std::sync::Arc<dyn ProviderAdmission>>,
    native_sender: Option<std::sync::Arc<dyn crate::accounting::NativeGenerationSender>>,
}
impl fmt::Debug for OpenRouterClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenRouterClient")
            .field("authorization", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}
pub type EventStream = Pin<Box<dyn Stream<Item = StreamEvent> + Send>>;

impl OpenRouterClient {
    /// Restore an observed model cooldown from a durable native retry. It
    /// shares the existing monotonic pacing state and cannot shorten a wait.
    pub fn restore_model_cooldown(&self, model: &str, remaining: Duration) {
        if !remaining.is_zero() {
            rate_limit::cool_down((self.endpoint.to_string(), model.to_owned()), remaining);
        }
    }

    pub fn with_native_generation_sender(
        mut self,
        sender: std::sync::Arc<dyn crate::accounting::NativeGenerationSender>,
    ) -> Self {
        self.native_sender = Some(sender);
        self
    }

    /// Route the immutable rendered request through its native financial owner.
    /// Transport-only clients retain their existing single-POST behavior.
    pub fn stream_native_generation(
        &self,
        request: ChatRequest,
        grant: squad_protocol::ExecutionGrant,
        cancel: CancellationToken,
        deadline: Option<Instant>,
    ) -> EventStream {
        self.stream_native_generation_with_deadlines(request, grant, cancel, deadline, deadline)
    }

    /// A saved generation deadline can earn the existing tournament cooldown
    /// credit. A caller cutoff passed to the public method remains strict.
    pub(crate) fn stream_leased_native_generation(
        &self,
        request: ChatRequest,
        grant: squad_protocol::ExecutionGrant,
        cancel: CancellationToken,
    ) -> EventStream {
        let deadline = grant.deadline.map(|deadline| {
            let now = Instant::now();
            now.checked_add((deadline - chrono::Utc::now()).to_std().unwrap_or_default())
                .unwrap_or(now)
        });
        self.stream_native_generation_with_deadlines(request, grant, cancel, deadline, None)
    }

    fn stream_native_generation_with_deadlines(
        &self,
        request: ChatRequest,
        grant: squad_protocol::ExecutionGrant,
        cancel: CancellationToken,
        raw_deadline: Option<Instant>,
        caller_cutoff: Option<Instant>,
    ) -> EventStream {
        if let Some(sender) = &self.native_sender
            && sender.supports(&grant)
        {
            let mut raw = self.clone();
            raw.native_sender = None;
            return sender.stream(raw, request, grant, cancel, caller_cutoff);
        }
        self.stream_until(request, cancel, raw_deadline)
    }
    pub fn with_admission_gate(mut self, gate: std::sync::Arc<dyn ProviderAdmission>) -> Self {
        self.admission_gate = Some(gate);
        self
    }
    /// Bind all retries and provider fallbacks to the catalog used for admission.
    pub fn with_price_limits(
        mut self,
        mut limits: std::collections::BTreeMap<String, Value>,
    ) -> Self {
        // Rebinding a startup or attempt quote must never loosen an existing cap.
        // Reuse the request intersection rule; an invalid old bound fails closed.
        limits.retain(|model, ceiling| {
            if self
                .price_limits
                .as_ref()
                .is_some_and(|old| old.contains_key(model))
            {
                let mut body = json!({"provider":{"max_price":ceiling.clone()}});
                if self.apply_price_limits(model, &mut body).is_err() {
                    return false;
                }
                *ceiling = body["provider"]["max_price"].take();
            }
            true
        });
        self.price_limits = Some(std::sync::Arc::new(limits));
        self
    }

    pub fn with_model_recovery(mut self, recovery: std::sync::Arc<dyn ModelRecovery>) -> Self {
        self.model_recovery = Some(recovery);
        self
    }

    /// Production constructor keeps credentials in their sensitive header wrapper.
    pub fn from_config(config: &squad_protocol::SquadConfig) -> Result<Self, TransportError> {
        let authorization = config
            .openrouter_api_key
            .authorization_header()
            .map_err(|_| TransportError::InvalidConfiguration)?;
        let mut client = Self::new(&config.openrouter_base_url, "unused")?;
        client.authorization = authorization;
        Ok(client)
    }

    /// `base_url` includes `/api/v1/`; tests supply a loopback fake.
    pub fn new(base_url: &str, api_key: &str) -> Result<Self, TransportError> {
        let base =
            reqwest::Url::parse(base_url).map_err(|_| TransportError::InvalidConfiguration)?;
        if !matches!(base.scheme(), "http" | "https")
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
        {
            return Err(TransportError::InvalidConfiguration);
        }
        let endpoint = base
            .join("chat/completions")
            .map_err(|_| TransportError::InvalidConfiguration)?;
        let mut authorization = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|_| TransportError::InvalidConfiguration)?;
        authorization.set_sensitive(true);
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "http-referer",
            HeaderValue::from_static(env!("CARGO_PKG_REPOSITORY")),
        );
        headers.insert("x-openrouter-title", HeaderValue::from_static("Squad"));
        let http = Client::builder()
            .default_headers(headers)
            .connect_timeout(Duration::from_millis(limits::CONNECT_TIMEOUT_MS))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| TransportError::InvalidConfiguration)?;
        Ok(Self {
            http,
            endpoint,
            authorization,
            model_recovery: None,
            price_limits: None,
            admission_gate: None,
            native_sender: None,
        })
    }

    async fn http_error(&self, response: reqwest::Response, cost_post: bool) -> TransportError {
        let status = response.status().as_u16();
        let received_ms = chrono::Utc::now().timestamp_millis();
        let retry_after = retry_delay(response.headers(), status);
        // Remaining/reset headers describe ordinary throttles too. Only an
        // explicit daily-allowance identity authorizes the daily pause path;
        // never persist arbitrary provider header names or values.
        let header_daily_allowance = response
            .headers()
            .get("x-ratelimit-limit-source")
            .and_then(|value| value.to_str().ok())
            .is_some_and(daily_limit_source)
            || response
                .headers()
                .get("x-ratelimit-resource")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| {
                    let value = value.trim();
                    // The resource header is one identifier, unlike prose in
                    // an error body. The shared matcher owns the closed list.
                    value
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                        && daily_resource_in_message(value)
                });
        let quota_reset = response
            .headers()
            .get("x-ratelimit-reset")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| squad_protocol::free_quota::reset_millis(&json!(v)));
        // Keep a bounded, credential-redacted provider diagnostic, never headers.
        let mut bytes = response.bytes_stream();
        let mut body = Vec::new();
        let mut complete = true;
        while let Some(chunk) = bytes.next().await {
            let Ok(chunk) = chunk else {
                complete = false;
                break;
            };
            let left = 16_384usize.saturating_sub(body.len());
            body.extend_from_slice(&chunk[..chunk.len().min(left)]);
            if chunk.len() > left {
                complete = false;
                break;
            }
        }
        let raw = String::from_utf8_lossy(&body);
        let parsed = serde_json::from_slice::<Value>(&body);
        let body_received = complete;
        let envelope_complete = complete && parsed.is_ok();
        // A fully received empty 429 has no body that can contain billing
        // evidence. Nonempty malformed bodies cannot prove its absence.
        complete &= parsed.is_ok() || (status == 429 && body.is_empty());
        let mut value = parsed.unwrap_or(Value::Null);
        if cost_post && let Some(gate) = &self.admission_gate {
            self.redact_value(&mut value);
            let diagnostic = self.redact_diagnostic(&value, 0);
            complete &= !diagnostic
                .to_string()
                .contains(rejection::DIAGNOSTIC_NESTING_LIMIT);
            let proof = HttpRejectionProof {
                status,
                body: diagnostic,
                complete,
                envelope_complete,
                body_received,
            };
            if let Err(error) = gate.observe_http_rejection(&proof) {
                return error;
            }
        }
        // Retain only the numeric quota facts; never persist arbitrary headers.
        if status == 429
            && (header_daily_allowance
                || value
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .is_some_and(squad_protocol::free_quota::is_daily_identifier)
                || value
                    .pointer("/error/metadata/limit_source")
                    .and_then(Value::as_str)
                    .is_some_and(daily_limit_source))
        {
            // HTTP allowance identity can accompany a scalar, array or plain
            // error string. Normalize the JSON containers before indexing them;
            // the bounded raw response remains the provider diagnostic.
            if !value.is_object() {
                value = json!({"error":{"message":raw.as_ref()}});
            }
            if !value["error"].is_object() {
                let message = value["error"].as_str().unwrap_or(raw.as_ref()).to_owned();
                value["error"] = json!({"message":message});
            }
            if !value["error"]["metadata"].is_object() {
                value["error"]["metadata"] = json!({});
            }
            let meta = &mut value["error"]["metadata"];
            if header_daily_allowance {
                meta["limit_source"] = json!("openrouter_free_tier_daily");
            }
            let ignored = squad_protocol::free_quota::has_implausible_reset(meta, received_ms)
                || quota_reset.is_some_and(|reset| {
                    reset
                        > received_ms
                            .saturating_add(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)
                });
            let reset = squad_protocol::free_quota::metadata_reset_at(meta, received_ms)
                .into_iter()
                .chain(quota_reset.filter(|reset| {
                    *reset
                        <= received_ms
                            .saturating_add(squad_protocol::free_quota::DAILY_RESET_HORIZON_MS)
                }))
                .max();
            meta["quota_received_ms"] = json!(received_ms);
            meta["quota_reset_ignored"] = json!(ignored);
            // Remove a rejected canonical value; recorded headers remain bounded by the receipt anchor.
            if let Some(fields) = meta.as_object_mut() {
                fields.remove("quota_reset_ms");
            }
            if let Some(reset) = reset {
                meta["quota_reset_ms"] = json!(reset);
            }
        }
        let mut error = self.provider_error_at(&value, Some(status), &raw, received_ms);
        if status == 402
            && retry_after.is_some()
            && value
                .pointer("/error/metadata/limit_source")
                .and_then(Value::as_str)
                == Some("openrouter_in_flight_budget")
            && let TransportError::Failure { kind, .. } = &mut error
        {
            *kind = ProviderFailureKind::InFlightBudget;
        }
        if cost_post && self.admission_gate.is_none() && (500..600).contains(&status) {
            let identified = value
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| !id.trim().is_empty());
            let cost = value
                .get("usage")
                .and_then(|usage| serde_json::from_value::<Usage>(usage.clone()).ok())
                .and_then(|usage| usage.cost);
            let settled = cost.is_some_and(|cost| cost == 0.0 || (identified && cost > 0.0));
            if !envelope_complete || !settled {
                return TransportError::NativeFailure {
                    disposition: NativeFailureDisposition::OutcomeUnknown,
                    cause: Box::new(error),
                };
            }
        }
        error
    }

    /// Fresh startup catalog fetch. The resolver owns its three-failure policy.
    pub async fn fetch_catalog(&self) -> Result<Value, TransportError> {
        let url = self
            .endpoint
            .join("../models")
            .map_err(|_| TransportError::InvalidConfiguration)?;
        self.json_call(self.http.get(url)).await
    }

    /// Probe an alias without assuming unpublished reasoning capabilities.
    pub async fn probe_alias(&self, alias: &str, max_tokens: u32) -> Result<Value, TransportError> {
        self.probe_alias_with_reasoning(alias, max_tokens, None)
            .await
    }

    /// The resolver supplies only a catalog-supported lowest reasoning effort.
    pub async fn probe_alias_with_reasoning(
        &self,
        alias: &str,
        max_tokens: u32,
        effort: Option<&str>,
    ) -> Result<Value, TransportError> {
        let request = ProbeRequest::alias(alias, max_tokens, effort)?;
        self.probe(
            &request,
            &CancellationToken::new(),
            Duration::from_millis(limits::FIRST_TOKEN_TIMEOUT_MS),
        )
        .await
    }

    /// A bounded, non-streaming reachability request. Content is checked by the caller.
    pub async fn ping(
        &self,
        model: &str,
        max_tokens: u32,
        effort: Option<&str>,
        timeout: Duration,
    ) -> Result<Value, TransportError> {
        self.ping_with_cancel(
            model,
            max_tokens,
            effort,
            timeout,
            &CancellationToken::new(),
        )
        .await
    }

    /// A model check whose queueing and HTTP request honour caller cancellation.
    pub async fn ping_with_cancel(
        &self,
        model: &str,
        max_tokens: u32,
        effort: Option<&str>,
        timeout: Duration,
        cancel: &CancellationToken,
    ) -> Result<Value, TransportError> {
        let request = ProbeRequest::ping(model, max_tokens, effort)?;
        self.probe(&request, cancel, timeout).await
    }

    /// Bounded contest probe, priced from the same catalog rates as admission.
    /// Requiring the model prevents a caller from accidentally omitting pricing.
    pub async fn contest_probe(
        &self,
        model: &crate::resolver::Model,
        prompt: &str,
        max_tokens: u32,
        effort: Option<&str>,
        timeout: Duration,
    ) -> Result<Value, TransportError> {
        let request = ProbeRequest::contest(&model.id, prompt, max_tokens, effort)?;
        let ceiling = squad_protocol::provider_price_ceiling(&model.pricing)
            .ok_or(TransportError::InvalidConfiguration)?;
        self.send_probe(&request, &CancellationToken::new(), timeout, Some(ceiling))
            .await
    }

    /// Send exactly one typed non-streaming invocation. The caller binds the
    /// admitted current price ceiling; queueing cannot create a second POST.
    pub async fn probe(
        &self,
        request: &ProbeRequest,
        cancel: &CancellationToken,
        timeout: Duration,
    ) -> Result<Value, TransportError> {
        self.send_probe(request, cancel, timeout, None).await
    }
    async fn send_probe(
        &self,
        request: &ProbeRequest,
        cancel: &CancellationToken,
        timeout: Duration,
        ceiling: Option<Value>,
    ) -> Result<Value, TransportError> {
        if cancel.is_cancelled() {
            return Err(TransportError::Cancelled);
        }
        if timeout.is_zero() {
            return Err(TransportError::Deadline);
        }
        let mut body = request.body()?;
        if let Some(ceiling) = ceiling {
            body["provider"]["max_price"] = ceiling;
        }
        self.apply_model_price_limits(request.model(), &mut body)?;
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(TransportError::Deadline)?;
        tokio::select! {
            biased;
            _=cancel.cancelled()=>Err(TransportError::Cancelled),
            result=tokio::time::timeout_at(deadline,async {
                self.wait_for_model(request.model(),cancel,timeout).await?;
                self.json_model_call(self.http.post(self.endpoint.clone()).json(&body),Some(request.model()),true).await
            })=>result.unwrap_or(Err(TransportError::Deadline)),
        }
    }

    fn apply_model_price_limits(
        &self,
        model: &str,
        body: &mut Value,
    ) -> Result<(), TransportError> {
        self.apply_price_limits(model, body)?;
        let ceiling = body
            .pointer("/provider/max_price")
            .ok_or(TransportError::InvalidConfiguration)?;
        if ["prompt", "completion", "request"].iter().any(|field| {
            !ceiling[*field]
                .as_f64()
                .is_some_and(|n| n.is_finite() && n >= 0.0)
        }) {
            return Err(TransportError::InvalidConfiguration);
        }
        Ok(())
    }

    /// Apply the bound quote to either request shape, preserving stricter limits.
    fn apply_price_limits(&self, model: &str, body: &mut Value) -> Result<(), TransportError> {
        if let Some(limits) = &self.price_limits {
            let limit = limits
                .get(model)
                .ok_or(TransportError::InvalidConfiguration)?;
            if let Some(current) = body.pointer_mut("/provider/max_price") {
                for field in ["prompt", "completion", "request"] {
                    let bound = limit[field]
                        .as_f64()
                        .filter(|n| n.is_finite() && *n >= 0.0)
                        .ok_or(TransportError::InvalidConfiguration)?;
                    let existing = current[field]
                        .as_f64()
                        .ok_or(TransportError::InvalidConfiguration)?;
                    if bound < existing {
                        current[field] = limit[field].clone();
                    }
                }
            } else {
                body["provider"]["max_price"] = limit.clone();
            }
        }
        Ok(())
    }

    /// Reconcile a known provider generation without exposing credentials.
    pub async fn generation(&self, id: &str) -> Result<Value, TransportError> {
        let mut url = self
            .endpoint
            .join("../generation")
            .map_err(|_| TransportError::InvalidConfiguration)?;
        url.query_pairs_mut().append_pair("id", id);
        self.json_call(self.http.get(url)).await
    }

    // Probe queueing is bounded separately from HTTP reachability and stays out
    // of room notices. Dropping this future also cancels the wait.
    async fn wait_for_model(
        &self,
        model: &str,
        cancel: &CancellationToken,
        timeout: Duration,
    ) -> Result<(), TransportError> {
        rate_limit::wait_probe(
            &(self.endpoint.to_string(), model.to_owned()),
            cancel,
            Instant::now()
                .checked_add(timeout)
                .ok_or(TransportError::Deadline)?,
        )
        .await
    }

    async fn json_call(&self, request: reqwest::RequestBuilder) -> Result<Value, TransportError> {
        self.json_model_call(request, None, false).await
    }

    async fn json_model_call(
        &self,
        request: reqwest::RequestBuilder,
        model: Option<&str>,
        price_filtered: bool,
    ) -> Result<Value, TransportError> {
        let key = (
            self.endpoint.to_string(),
            model.unwrap_or("@metadata").to_owned(),
        );
        if model.is_none() {
            // Metadata refresh/reconciliation may fail fast during a server
            // cooldown, but must never dispatch another request prematurely.
            rate_limit::wait_probe(&key, &CancellationToken::new(), Instant::now()).await?;
        }
        let request = request
            .header(reqwest::header::AUTHORIZATION, self.authorization.clone())
            .timeout(Duration::from_millis(limits::TOTAL_TIMEOUT_MS))
            .build()
            .map_err(|_| TransportError::InvalidConfiguration)?;
        if model.is_some()
            && request.method() == reqwest::Method::POST
            && let Some(gate) = &self.admission_gate
        {
            let body = request
                .body()
                .and_then(reqwest::Body::as_bytes)
                .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
                .ok_or(TransportError::InvalidConfiguration)?;
            gate.before_send(&body)?;
        }
        let response = self.http.execute(request).await.map_err(|e| {
            if e.is_connect() && !e.is_timeout() {
                if model.is_some()
                    && let Some(gate) = &self.admission_gate
                    && let Err(error) = gate.request_not_sent()
                {
                    return error;
                }
                TransportError::RequestNotSent
            } else {
                TransportError::Network
            }
        })?;
        let header = retry_delay(response.headers(), response.status().as_u16());
        let mut result = if !response.status().is_success() {
            Err(self.http_error(response, model.is_some()).await)
        } else {
            let mut value = bounded_json(response).await?;
            self.redact_value(&mut value);
            if model.is_some()
                && let Some(gate) = &self.admission_gate
            {
                gate.observe_response(&value)?;
            }
            if response_error(&value).is_some() {
                Err(self.provider_error(&value, None, &value.to_string()))
            } else {
                Ok(value)
            }
        };
        if let Err(error) = &mut result {
            error.classify_price_filter(price_filtered);
        }
        if let Err(error) = &result
            && (error.rate_limited() || error.retryable() && header.is_some())
        {
            rate_limit::cool_down(key, rate_limit::delay(header, 1));
        }
        result.map(|mut value| {
            self.redact_value(&mut value);
            value
        })
    }

    /// Lazy stream: dropping it aborts HTTP reads and retry waiting. Cancellation
    /// wins over dispatch, including when the token was already cancelled.
    pub fn stream(&self, request: ChatRequest, cancel: CancellationToken) -> EventStream {
        self.stream_until(request, cancel, None)
    }

    /// The router can shorten the generation budget. Tournament cooldown time
    /// extends that budget only by actual waiting, capped at 180 seconds.
    pub fn stream_until(
        &self,
        request: ChatRequest,
        cancel: CancellationToken,
        authorized_deadline: Option<Instant>,
    ) -> EventStream {
        match request.prepared() {
            Ok(prepared) => self.stream_prepared_until(prepared, cancel, authorized_deadline),
            Err(error) => Box::pin(futures::stream::once(async move {
                StreamEvent::AttemptFailed { attempt: 0, error }
            })),
        }
    }

    /// Send the sealed body, including an explicitly selected optional-hint
    /// repair, without rebuilding output limits from changed capability flags.
    pub fn stream_prepared(
        &self,
        request: PreparedChatRequest,
        cancel: CancellationToken,
    ) -> EventStream {
        self.stream_prepared_until(request, cancel, None)
    }
    pub fn stream_prepared_until(
        &self,
        prepared: PreparedChatRequest,
        cancel: CancellationToken,
        authorized_deadline: Option<Instant>,
    ) -> EventStream {
        self.stream_prepared_with_pacing(
            prepared,
            cancel,
            authorized_deadline,
            None,
            limits::TOURNAMENT_WAIT_CREDIT_MS,
            1,
        )
    }
    /// One POST with an owner's remaining cooldown allowance and send ordinal.
    /// Timing inputs never create retry or financial authority.
    pub fn stream_prepared_with_pacing(
        &self,
        prepared: PreparedChatRequest,
        cancel: CancellationToken,
        authorized_deadline: Option<Instant>,
        strict_deadline: Option<Instant>,
        wait_credit_ms: u64,
        send_ordinal: u32,
    ) -> EventStream {
        let this = self.clone();
        Box::pin(async_stream::stream! {
            let PreparedChatRequest { request, mut body } = prepared;
            if let Err(error) = this.apply_price_limits(&request.model, &mut body) {
                yield StreamEvent::AttemptFailed { attempt: 0, error }; return;
            }
            let class = match request.policy {
                ExecutionPolicy::OrdinaryReply => DeadlineClass::Ordinary,
                ExecutionPolicy::SingleAttempt(class) => class,
            };
            let constant_deadline = Instant::now() + class.duration();
            let mut deadline = authorized_deadline.map_or(constant_deadline, |limit| limit.min(constant_deadline));
            if let Some(strict)=strict_deadline {deadline=deadline.min(strict);}
            let credit_waits = matches!(class, DeadlineClass::TournamentEntry { .. });
            let wait_credit_ms=wait_credit_ms.min(limits::TOURNAMENT_WAIT_CREDIT_MS);
            let mut credited_wait_ms = 0_u64;
            let attempt = 1_u8;
            let rate_retries = send_ordinal.clamp(1,squad_protocol::constants::MAX_RATE_LIMIT_SENDS)-1;
                if cancel.is_cancelled() {
                    yield StreamEvent::AttemptFailed { attempt, error: TransportError::Cancelled }; return;
                }
                let key = (this.endpoint.to_string(), request.model.clone());
                let wait_result = if credit_waits {
                    // Credit only actual time in the shared model cooldown. Periodic
                    // reports keep the durable router deadline current during a long
                    // wait; cumulative reports are safe to replay. Generation, HTTP
                    // latency and other work never receive this extension.
                    let began = Instant::now();
                    let prior_wait_ms = credited_wait_ms;
                    // This is the same final bound the stream can reach after
                    // consuming all remaining cooldown credit.
                    let wait_limit = deadline + Duration::from_millis(wait_credit_ms - credited_wait_ms);
                    let wait_limit=strict_deadline.map_or(wait_limit,|strict|wait_limit.min(strict));
                    let wait = rate_limit::wait(&key, &cancel, rate_retries.max(1), wait_limit);
                    tokio::pin!(wait);
                    if let std::task::Poll::Ready(result) = futures::poll!(wait.as_mut()) {
                        // No cooldown was awaited: do not credit scheduling or CPU time.
                        result
                    } else {
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            yield StreamEvent::AttemptFailed { attempt, error: TransportError::Deadline }; return;
                        }
                        let report_every = Duration::from_secs(10).min(remaining / 2).max(Duration::from_millis(1));
                        let mut tick = tokio::time::interval_at(Instant::now() + report_every, report_every);
                        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                        // Set both timer deadlines before publishing the wait observation.
                        yield StreamEvent::RateLimitWait { elapsed_ms: credited_wait_ms };
                        loop {
                            let result = tokio::select! {
                                biased;
                                result = &mut wait => Some(result),
                                _ = tick.tick() => None,
                            };
                            if !matches!(result, Some(Err(TransportError::Cancelled))) {
                                let elapsed = (began.elapsed().as_millis().min(u128::from(wait_credit_ms)) as u64 + prior_wait_ms).min(wait_credit_ms);
                                if elapsed > credited_wait_ms {
                                    deadline += Duration::from_millis(elapsed - credited_wait_ms);
                                    if let Some(strict)=strict_deadline {deadline=deadline.min(strict);}
                                    credited_wait_ms = elapsed;
                                    yield StreamEvent::RateLimitWait { elapsed_ms: credited_wait_ms };
                                }
                            }
                            if let Some(result) = result { break result; }
                        }
                    }
                } else {
                    rate_limit::wait(&key, &cancel, rate_retries.max(1), deadline).await
                };
                if let Err(error) = wait_result {
                    yield StreamEvent::AttemptFailed { attempt, error }; return;
                }
                yield StreamEvent::AttemptStarted { attempt };
                let first_ms = class.first_output_ms();
                let silent_ms = class.silent_ms(request.supports_reasoning);
                let mut retry_after = None;
                let mut call = this.call(&body, attempt, deadline, &mut retry_after);
                let mut activity_deadline = Instant::now() + Duration::from_millis(silent_ms);
                let mut got_activity = false;
                let mut got_token = false;
                let mut generation_started = false;
                let mut error = loop {
                    tokio::select! {
                        biased;
                        _ = cancel.cancelled() => break TransportError::Cancelled,
                        _ = sleep_until(deadline) => break if got_token { TransportError::Deadline } else { TransportError::FirstTokenTimeout { seconds: first_ms / 1000 } },
                        _ = sleep_until(activity_deadline) => break if got_activity { TransportError::IdleTimeout } else { TransportError::FirstTokenTimeout { seconds: silent_ms / 1000 } },
                        event = call.next() => match event {
                            Some(Ok(event)) => {
                                generation_started |= matches!(event, StreamEvent::Metadata { .. } | StreamEvent::Usage { .. } | StreamEvent::Delta { .. } | StreamEvent::Finish { .. });
                                if matches!(event, StreamEvent::Delta { .. }) {
                                    got_token = true;
                                }
                                if matches!(event, StreamEvent::Activity) {
                                    got_activity = true;
                                    activity_deadline = Instant::now() + Duration::from_millis(limits::IDLE_TIMEOUT_MS);
                                }
                                let complete = matches!(event, StreamEvent::Complete { .. });
                                yield event;
                                if complete { return; }
                            },
                            Some(Err(error)) => break error,
                            None => break TransportError::Disconnected,
                        }
                    }
                };
                drop(call);
                // With a hard price filter, no eligible endpoint does not prove
                // that the model itself disappeared. Never retire it on that basis.
                if !generation_started {
                    error.classify_price_filter(body.pointer("/provider/max_price").is_some());
                }
                if error.missing_model()
                    && let Some(recovery) = &this.model_recovery {
                    tokio::select! {
                        biased;
                        _ = cancel.cancelled() => {},
                        _ = sleep_until(deadline) => {},
                        _ = recovery.recover(this.clone(), request.model.clone()) => {},
                    }
                }
                let limited = error.rate_limited();
                let paced = limited || matches!(error, TransportError::Failure { kind: ProviderFailureKind::InFlightBudget, .. });
                if paced || error.retryable() && retry_after.is_some() {
                    let delay = rate_limit::delay(retry_after, rate_retries + 1);
                    rate_limit::cool_down(key, delay);
                    retry_after = Some(delay);
                }
                if let Some(delay) = retry_after
                    && !matches!(error.native_failure(), Some((NativeFailureDisposition::OutcomeUnknown, _)))
                {
                    yield StreamEvent::RetryAfter { delay };
                }
                // A raw client cannot prove that an external store committed
                // the failed attempt, quote and next hold. Yield its terminal
                // rejection and stop; only the writable owner can issue a new
                // invocation after durable acknowledgement.
                yield StreamEvent::AttemptFailed { attempt, error };
                return;
        })
    }

    fn call<'a>(
        &'a self,
        body: &'a Value,
        attempt: u8,
        deadline: Instant,
        retry_after: &'a mut Option<Duration>,
    ) -> Pin<Box<dyn Stream<Item = Result<StreamEvent, TransportError>> + Send + 'a>> {
        Box::pin(async_stream::try_stream! {
            if Instant::now() >= deadline {
                Err(TransportError::Deadline)?;
            }
            if let Some(gate) = &self.admission_gate {
                gate.before_send(body)?;
                // A queued writer may finish after the cutoff. Return the
                // funds as proved unsent before yielding any possible charge.
                if Instant::now() >= deadline {
                    gate.request_not_sent()?;
                    Err(TransportError::Deadline)?;
                }
            }
            let response = self.http.post(self.endpoint.clone())
                .header(reqwest::header::AUTHORIZATION, self.authorization.clone())
                .json(body).send().await.map_err(|error| {
                    if error.is_connect() && !error.is_timeout() {
                        if let Some(gate) = &self.admission_gate
                            && let Err(error) = gate.request_not_sent() { return error; }

                        TransportError::RequestNotSent
                    } else { TransportError::Network }
                })?;
            let status = response.status();
            if !status.is_success() {
                *retry_after = retry_delay(response.headers(), response.status().as_u16());
                Err(self.http_error(response, true).await)?;
                return;
            }
            // Some gateways return an error JSON envelope after committing 200,
            // even when the caller requested SSE. Preserve its billing receipt.
            if response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok())
                .is_some_and(|v|v.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("application/json")) {
                let mut value = bounded_json(response).await?;
                if response_error(&value).is_some() { value = self.redact_diagnostic(&value,0); }
                self.redact_value(&mut value);
                if let Some(usage) = value.get("usage").filter(|u|!u.is_null()) {
                    let usage = serde_json::from_value(usage.clone()).map_err(|_|TransportError::MalformedEvent)?;
                    yield StreamEvent::Usage { attempt, usage };
                }
                let id = value.get("id").and_then(Value::as_str).map(str::to_owned);
                let model = value.get("model").and_then(Value::as_str).map(str::to_owned);
                if id.is_some() || model.is_some() { yield StreamEvent::Metadata { attempt, generation_id:id, response_model:model }; }
                if response_error(&value).is_some() { Err(self.provider_error(&value,None,&value.to_string()))?; }
                Err(TransportError::MalformedEvent)?;
                return;
            }
            let mut bytes = response.bytes_stream();
            let mut parser = sse::SseParser::default();
            let mut finished = false;
            let mut visible = false;
            let mut reasoning = false;
            let mut refusal = false;
            let mut model_declined = false;
            let mut tool_call = false;
            let mut empty_kind = EmptyResponseKind::NoContent;
            let mut redactor = credentials::TextRedactor::new(self.credential());
            while let Some(chunk) = bytes.next().await {
                let chunk = chunk.map_err(|_| TransportError::Network)?;
                if !chunk.is_empty() { yield StreamEvent::Activity; }
                for event in parser.push(&chunk)? {
                    let payload = event.data;
                    if payload == "[DONE]" {
                        if !finished { Err(TransportError::Disconnected)?; }
                        let text = redactor.finish();
                        if !text.is_empty() {
                            visible |= !text.trim().is_empty();
                            yield StreamEvent::Delta { attempt, text };
                        }
                        if visible && empty_kind == EmptyResponseKind::ProviderError {
                            Err(TransportError::Failure { kind: ProviderFailureKind::Upstream, status: None,
                                message: "The stream ended with a provider error".into(), raw: String::new() })?;
                        }
                        if !visible {
                            let kind = if empty_kind == EmptyResponseKind::Truncated && reasoning {
                                EmptyResponseKind::ReasoningTruncated
                            } else if empty_kind == EmptyResponseKind::Truncated || empty_kind == EmptyResponseKind::ProviderError {
                                empty_kind
                            } else if refusal {
                                EmptyResponseKind::Refusal
                            } else if tool_call {
                                EmptyResponseKind::ToolCall
                            } else if reasoning {
                                EmptyResponseKind::ReasoningOnly
                            } else {
                                empty_kind
                            };
                            Err(TransportError::EmptyResponse(kind))?;
                        }
                        // Preserve a structured refusal independently of the finish reason:
                        // filtering and a model declining require different user choices.
                        if model_declined {
                            yield StreamEvent::ResponseMetadata { fields: std::collections::BTreeMap::from([("modelDeclined".into(), Value::Bool(true))]) };
                        }
                        yield StreamEvent::Complete { attempt };
                        return;
                    }
                    let mut value: Value = serde_json::from_str(&payload).map_err(|_| TransportError::MalformedEvent)?;
                    if event.is_error || response_error(&value).is_some() { value = self.redact_diagnostic(&value,0); }
                    self.redact_value(&mut value);
                    if let Some(usage) = value.get("usage").filter(|u| !u.is_null()) {
                        reasoning |= usage.pointer("/completion_tokens_details/reasoning_tokens").and_then(Value::as_u64).is_some_and(|n| n > 0);
                        let usage = serde_json::from_value(usage.clone()).map_err(|_|TransportError::MalformedEvent)?;
                        yield StreamEvent::Usage { attempt, usage };
                    }
                    // Only product metadata belongs in durable accounting. Routing
                    // diagnostics repeat on every chunk and are not response sources.
                    let fields = value.as_object().into_iter().flatten()
                        .filter(|(key, _)| matches!(key.as_str(), "citations" | "search_results"))
                        .map(|(key, value)| (key.clone(), value.clone())).collect::<std::collections::BTreeMap<_, _>>();
                    if !fields.is_empty() { yield StreamEvent::ResponseMetadata { fields }; }
                    let id = value.get("id").and_then(Value::as_str).map(str::to_owned);
                    let model = value.get("model").and_then(Value::as_str).map(str::to_owned);
                    if id.is_some() || model.is_some() {
                        yield StreamEvent::Metadata { attempt, generation_id: id, response_model: model };
                    }
                    if event.is_error || response_error(&value).is_some() {
                        Err(self.provider_error(&value, None, &payload))?;
                    }
                    if let Some(choices) = value.get("choices").and_then(Value::as_array) {
                        for choice in choices {
                            if choice.get("index").and_then(Value::as_u64).unwrap_or(0) != 0 { continue; }
                            // Content parts are typed: thinking/reasoning is never an answer.
                            let delta = choice.get("delta").or_else(|| choice.get("message"));
                            if let Some(delta) = delta {
                                reasoning |= delta.get("reasoning").is_some_and(nonempty)
                                    || delta.get("reasoning_details").is_some_and(nonempty);
                                model_declined |= delta.get("refusal").is_some_and(nonempty);
                                refusal |= model_declined;
                                tool_call |= delta.get("tool_calls").is_some_and(nonempty)
                                    || delta.get("function_call").is_some_and(nonempty);
                                if let Some(content) = delta.get("content") {
                                    if let Some(parts) = content.as_array() {
                                        reasoning |= parts.iter().any(|part| matches!(part.get("type").and_then(Value::as_str), Some("thinking" | "reasoning")));
                                    }
                                    let text = redactor.push(&answer_text(content));
                                    if !text.is_empty() {
                                        visible |= !text.trim().is_empty();
                                        yield StreamEvent::Delta { attempt, text };
                                    }
                                }
                            }
                            if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
                                empty_kind = match reason {
                                    "length" => EmptyResponseKind::Truncated,
                                    "error" => EmptyResponseKind::ProviderError,
                                    "content_filter" => EmptyResponseKind::Refusal,
                                    "tool_calls" | "function_call" => EmptyResponseKind::ToolCall,
                                    _ => EmptyResponseKind::NoContent,
                                };
                                refusal |= empty_kind == EmptyResponseKind::Refusal;
                                tool_call |= empty_kind == EmptyResponseKind::ToolCall;
                                finished = true;
                                yield StreamEvent::Finish { attempt, reason: reason.to_owned() };
                            }
                        }
                    }

                }
            }
            // A clean EOF without DONE is still incomplete, even after finish_reason:
            // terminal usage might have been lost.
            Err(TransportError::Disconnected)?;
        })
    }
}

// Some providers attach errors to the selected choice after partial output.
fn response_error(value: &Value) -> Option<&Value> {
    value.get("error").filter(|e| !e.is_null()).or_else(|| {
        value
            .get("choices")?
            .as_array()?
            .iter()
            .find(|choice| choice.get("index").and_then(Value::as_u64).unwrap_or(0) == 0)?
            .get("error")
            .filter(|e| !e.is_null())
    })
}

fn nonempty(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(parts) => !parts.is_empty(),
        Value::Object(fields) => !fields.is_empty(),
        _ => true,
    }
}

fn answer_text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| match part.get("type").and_then(Value::as_str) {
            Some("text" | "output_text") => part.get("text").and_then(Value::as_str),
            _ => None,
        })
        .collect()
}

// Reset timestamps are Unix milliseconds, not seconds. Successful inference
// responses intentionally have no quota headers.
fn retry_delay(headers: &reqwest::header::HeaderMap, status: u16) -> Option<Duration> {
    let retry = headers
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(parse_retry_after);
    let reset = if status == 429 {
        headers
            .get("x-ratelimit-reset")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
            .map(|millis| {
                Duration::from_millis(millis).saturating_sub(
                    SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap_or_default(),
                )
            })
    } else {
        None
    };
    match (retry, reset) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

fn parse_retry_after(value: &str) -> Option<Duration> {
    value
        .trim()
        .parse::<u64>()
        .ok()
        .map(Duration::from_secs)
        .or_else(|| {
            httpdate::parse_http_date(value)
                .ok()
                .map(|when| when.duration_since(SystemTime::now()).unwrap_or_default())
        })
}

// Inspect only a safe classification; provider messages never enter diagnostics.
fn model_not_found(value: &Value) -> bool {
    let error = value.get("error").unwrap_or(value);
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    message.contains("no endpoints found")
        || message.contains("model")
            && [
                "not found",
                "does not exist",
                "no endpoints found",
                "not a valid model",
            ]
            .iter()
            .any(|needle| message.contains(needle))
}

#[cfg(test)]
fn priced_test_client(base: &str, key: &str) -> Result<OpenRouterClient, TransportError> {
    Ok(OpenRouterClient::new(base, key)?.with_price_limits(
        [
            "fixture/model",
            "fixture/probe",
            "fixture/idle",
            "fixture/free",
        ]
        .into_iter()
        .map(|id| (id.into(), json!({"prompt":0,"completion":0,"request":0})))
        .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn non_streaming_json_rejects_malformed_types_utf8_and_oversized_bodies() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture").unwrap();
        for body in [
            b"".to_vec(),
            b"{".to_vec(),
            b"null".to_vec(),
            b"[]".to_vec(),
            b"true".to_vec(),
            b"1".to_vec(),
            b"{\"text\":\"\xff\"}".to_vec(),
        ] {
            server.reset().await;
            Mock::given(method("GET"))
                .and(path("/models"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
                .mount(&server)
                .await;
            assert_eq!(
                client.fetch_catalog().await,
                Err(TransportError::MalformedEvent)
            );
        }
        server.reset().await;
        Mock::given(method("GET"))
            .and(path("/models"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![
                b' ';
                MAX_JSON_RESPONSE_BYTES
                    + 1
            ]))
            .mount(&server)
            .await;
        let error = client.fetch_catalog().await.unwrap_err();
        assert!(error.to_string().contains("16 MiB limit"), "{error}");
    }

    #[test]
    fn json_body_limit_is_checked_before_appending_the_extra_byte() {
        let mut body = vec![b' '; MAX_JSON_RESPONSE_BYTES - 1];
        extend_json_body(&mut body, b" ").unwrap();
        assert_eq!(body.len(), MAX_JSON_RESPONSE_BYTES);
        assert!(extend_json_body(&mut body, b" ").is_err());
        assert_eq!(body.len(), MAX_JSON_RESPONSE_BYTES);
    }

    #[tokio::test]
    async fn http_error_keeps_status_and_message_without_credentials_or_headers() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        Mock::given(method("GET")).and(path("/models"))
            .respond_with(ResponseTemplate::new(400)
                .insert_header("x-private", "header-secret")
                .set_body_json(json!({"error": {"message": "Only one reasoning option allowed; Bearer fixture-secret\u{1b}", "headers": {"secret": "header-secret"}}})))
            .mount(&server).await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture-secret").unwrap();
        let error = client.fetch_catalog().await.unwrap_err();
        let text = error.to_string();
        assert!(text.contains("rejected the request parameters"));
        assert!(text.contains("details: HTTP 400"));
        assert!(!text.contains("Only one reasoning option allowed"));
        assert!(!text.contains("fixture-secret"));
        assert!(!text.contains("header-secret"));
        assert!(!text.contains('\u{1b}'));
        assert!(!error.retryable());
    }

    #[tokio::test]
    async fn embedded_provider_error_keeps_its_reason_and_redacts_credentials() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        Mock::given(method("POST")).and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"error":{"code":503,"message":"Model overloaded; Bearer fixture-secret\u{1b}"}})))
            .expect(1).mount(&server).await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture-secret").unwrap();
        let error = client
            .ping("fixture/model", 16, None, Duration::from_secs(5))
            .await
            .unwrap_err();
        assert_eq!(error.http_status(), Some(503));
        assert!(
            error
                .to_string()
                .contains("No provider is available for this model and routing policy"),
            "{error}"
        );
        assert!(!error.to_string().contains("Model overloaded"));
        assert!(!error.to_string().contains("fixture-secret"));
        assert!(!error.to_string().contains('\u{1b}'));
    }

    #[tokio::test(start_paused = true)]
    async fn probes_are_bounded_silent_and_cancellable_even_after_cooldown_extension() {
        let client = priced_test_client("http://127.0.0.1:1/", "fixture").unwrap();
        let key = (client.endpoint.to_string(), "fixture/probe".to_owned());
        rate_limit::cool_down(key.clone(), Duration::from_secs(60));
        let start = Instant::now();
        let error = client
            .ping(&key.1, 16, None, Duration::from_secs(1))
            .await
            .unwrap_err();
        assert_eq!(error.http_status(), Some(429));
        assert_eq!(start.elapsed(), Duration::ZERO);
        let cancel = CancellationToken::new();
        let mut probe =
            Box::pin(client.ping_with_cancel(&key.1, 16, None, Duration::from_secs(120), &cancel));
        assert!(futures::poll!(&mut probe).is_pending());
        assert!(!rate_limit::has_waiter(&key));
        cancel.cancel();
        assert_eq!(probe.await, Err(TransportError::Cancelled));

        // A later caller can extend the cooldown past the probe's own budget.
        let cancel = CancellationToken::new();
        let mut probe =
            Box::pin(client.ping_with_cancel(&key.1, 16, None, Duration::from_secs(90), &cancel));
        assert!(futures::poll!(&mut probe).is_pending());
        tokio::time::advance(Duration::from_secs(30)).await;
        rate_limit::cool_down(key.clone(), Duration::from_secs(80));
        tokio::time::advance(Duration::from_secs(30)).await;
        let error = probe.await.unwrap_err();
        assert_eq!(error.http_status(), Some(429));
        assert_eq!(start.elapsed(), Duration::from_secs(60));
        assert!(!rate_limit::has_waiter(&key));
        cancel.cancel();
        // Cancellation wins even when the model has no cooldown.
        assert_eq!(
            client
                .ping_with_cancel("fixture/idle", 16, None, Duration::from_secs(1), &cancel)
                .await,
            Err(TransportError::Cancelled)
        );
    }

    #[tokio::test]
    async fn unrepresentable_probe_timeouts_fail_before_transport() {
        let client = priced_test_client("http://127.0.0.1:1/", "fixture").unwrap();
        assert_eq!(
            client.ping("fixture/model", 16, None, Duration::MAX).await,
            Err(TransportError::Deadline)
        );
        assert_eq!(
            client
                .contest_probe(
                    &crate::resolver::Model {
                        id: "fixture/model".into(),
                        context_length: 1024,
                        output_limit: 128,
                        supported_parameters: vec![],
                        reasoning_efforts: vec![],
                        pricing: json!({"prompt":"0","completion":"0"}),
                    },
                    "test",
                    16,
                    None,
                    Duration::MAX
                )
                .await,
            Err(TransportError::Deadline)
        );
    }

    #[tokio::test]
    async fn recorded_nebius_overrun_is_excluded_by_the_request_price_ceiling() {
        use futures::StreamExt;
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{body_partial_json, method},
        };
        let server = MockServer::start().await;
        let ceiling = json!({"prompt":0.02,"completion":0.20,"request":0});
        Mock::given(method("POST"))
            .and(body_partial_json(json!({"provider":{"max_price":ceiling}})))
            .respond_with(
                ResponseTemplate::new(503).insert_header("retry-after", "18446744073709551615"),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture")
            .unwrap()
            .with_price_limits(std::collections::BTreeMap::from([(
                "deepseek/fixture".into(),
                ceiling,
            )]));
        let _ = client
            .stream(
                ChatRequest {
                    model: "deepseek/fixture".into(),
                    messages: vec![],
                    visible_ceiling: 4096,
                    published_output_limit: 8192,
                    supports_reasoning: true,
                    supports_structured_output: true,
                    reasoning_effort: ReasoningEffort::Medium,
                    reasoning_explicit: false,
                    response_format: None,
                    policy: ExecutionPolicy::SingleAttempt(DeadlineClass::FinalJudge),
                },
                CancellationToken::new(),
            )
            .collect::<Vec<_>>()
            .await;
        // Sanitized recorded generation response: retain provider/cost/token field shapes.
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {
                "id":"gen-recorded-overrun","provider_name":"Nebius","tokens_prompt":2655,
                "tokens_completion":8192,"native_tokens_reasoning":8192,"total_cost":0.0106269,
                "finish_reason":"length","streamed":true
            }})))
            .expect(1)
            .mount(&server)
            .await;
        let receipt = client.generation("gen-recorded-overrun").await.unwrap();
        assert_eq!(receipt["data"]["provider_name"], "Nebius");
        assert_eq!(receipt["data"]["total_cost"], json!(0.0106269));
        // Recorded receipt: 2,655 input / 8,192 output tokens, Nebius $0.30/$1.20.
        let input = receipt["data"]["tokens_prompt"].as_u64().unwrap() as f64;
        let output = receipt["data"]["tokens_completion"].as_u64().unwrap() as f64;
        let recorded = input * 0.30 / 1e6 + output * 1.20 / 1e6;
        assert!((recorded - 0.0106269_f64).abs() < 1e-12);
        assert!(recorded > 0.003384);
        assert!(input * 0.02 / 1e6 + output * 0.20 / 1e6 < 0.003384);
        server.verify().await;
    }

    #[tokio::test]
    async fn price_filtered_404_keeps_the_model_available_without_relaxing_the_ceiling() {
        use futures::StreamExt;
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{body_partial_json, method},
        };
        let server = MockServer::start().await;
        let ceiling = json!({"prompt":0.02,"completion":0.20,"request":0});
        Mock::given(method("POST"))
            .and(body_partial_json(json!({"provider":{"max_price":ceiling}})))
            .respond_with(
                ResponseTemplate::new(404)
                    .set_body_json(json!({"error":{"code":404,"message":"No endpoints found"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture")
            .unwrap()
            .with_price_limits(std::collections::BTreeMap::from([(
                "fixture/price-filtered".into(),
                ceiling,
            )]));
        let events = client
            .stream(
                ChatRequest {
                    model: "fixture/price-filtered".into(),
                    messages: vec![],
                    visible_ceiling: 16,
                    published_output_limit: 32,
                    supports_reasoning: false,
                    supports_structured_output: false,
                    reasoning_effort: ReasoningEffort::Low,
                    reasoning_explicit: false,
                    response_format: None,
                    policy: ExecutionPolicy::SingleAttempt(DeadlineClass::FinalJudge),
                },
                CancellationToken::new(),
            )
            .collect::<Vec<_>>()
            .await;
        let error = events
            .iter()
            .find_map(|event| {
                if let StreamEvent::AttemptFailed { error, .. } = event {
                    Some(error)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::NoProviderWithinPrice)
        );
        assert!(!error.missing_model());
        server.verify().await;
    }

    #[tokio::test]
    async fn enormous_retry_after_keeps_the_first_rejection_without_a_second_post() {
        use futures::StreamExt;
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(503).insert_header("retry-after", "18446744073709551615"),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = priced_test_client(&format!("{}/", server.uri()), "fixture").unwrap();
        let events = client
            .stream(
                ChatRequest {
                    model: "fixture/model".into(),
                    messages: vec![],
                    visible_ceiling: 16,
                    published_output_limit: 32,
                    supports_reasoning: false,
                    supports_structured_output: true,
                    reasoning_effort: ReasoningEffort::Low,
                    reasoning_explicit: false,
                    response_format: None,
                    policy: ExecutionPolicy::OrdinaryReply,
                },
                CancellationToken::new(),
            )
            .collect::<Vec<_>>()
            .await;
        assert!(events.iter().any(|event| matches!(event,
            StreamEvent::AttemptFailed { error, .. } if error.http_status() == Some(503)
        )));
        assert!(!events.iter().any(|event| matches!(
            event,
            StreamEvent::AttemptFailed {
                error: TransportError::Deadline,
                ..
            }
        )));
        server.verify().await;
    }

    #[test]
    fn documented_header_shapes_and_reset_precedence() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../tests/fixtures/openrouter/headers.json"))
                .unwrap();
        for case in cases {
            let mut headers = reqwest::header::HeaderMap::new();
            for (key, value) in case["headers"].as_object().unwrap() {
                headers.insert(
                    reqwest::header::HeaderName::from_bytes(key.as_bytes()).unwrap(),
                    HeaderValue::from_str(value.as_str().unwrap()).unwrap(),
                );
            }
            assert_eq!(
                retry_delay(&headers, case["status"].as_u64().unwrap() as u16),
                case["seconds"].as_u64().map(Duration::from_secs)
            );
        }
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("retry-after", HeaderValue::from_static("1"));
        let reset = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            + Duration::from_secs(120);
        headers.insert(
            "x-ratelimit-reset",
            HeaderValue::from_str(&reset.as_millis().to_string()).unwrap(),
        );
        let delay = retry_delay(&headers, 429).unwrap();
        assert!((Duration::from_secs(119)..=Duration::from_secs(120)).contains(&delay));
    }

    #[test]
    fn retry_after_supports_http_dates_and_delta_seconds() {
        assert_eq!(parse_retry_after("13"), Some(Duration::from_secs(13)));
        let future = SystemTime::now() + Duration::from_secs(60);
        let delay = parse_retry_after(&httpdate::fmt_http_date(future)).unwrap();
        assert!(delay >= Duration::from_secs(58) && delay <= Duration::from_secs(60));
        assert_eq!(
            parse_retry_after("Wed, 21 Oct 2015 07:28:00 GMT"),
            Some(Duration::ZERO)
        );
        for value in ["invalid", "-1", "1.5", "18446744073709551616"] {
            assert_eq!(parse_retry_after(value), None);
        }
        assert_eq!(parse_retry_after("0"), Some(Duration::ZERO));
        assert_eq!(
            parse_retry_after("18446744073709551615"),
            Some(Duration::from_secs(u64::MAX))
        );
    }
    #[test]
    fn deadlines_are_protocol_constants_and_errors_are_sanitized() {
        for (class, ms) in [
            (DeadlineClass::Ordinary, limits::TOTAL_TIMEOUT_MS),
            (DeadlineClass::DebateTurn, limits::DEBATE_TURN_DEADLINE_MS),
            (DeadlineClass::FinalJudge, limits::FINAL_JUDGE_DEADLINE_MS),
            (DeadlineClass::RoundJudge, limits::ROUND_JUDGE_DEADLINE_MS),
            (
                DeadlineClass::TournamentJudge,
                limits::TOURNAMENT_JUDGE_DEADLINE_MS,
            ),
        ] {
            assert_eq!(class.duration(), Duration::from_millis(ms));
        }
        assert!(priced_test_client("http://user:password@localhost/", "key").is_err());
        assert!(priced_test_client("http://localhost/", "bad\nkey").is_err());
    }
}

#[cfg(test)]
mod setup_quota_header_tests {
    use super::*;
    #[tokio::test]
    async fn named_daily_free_quota_preserves_the_actual_reset_header_for_setup() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        let reset = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis()
            + 3_600_000;
        Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(429)
                .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                .set_body_json(serde_json::json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day."}})))
            .expect(1).mount(&server).await;
        let client =
            priced_test_client(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let error = client
            .ping("fixture/free", 16, None, Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(error.http_status(), Some(429));
        assert!(
            error
                .provider_reason()
                .unwrap_or_default()
                .contains(&format!("[free-quota-reset-ms={reset}]")),
            "the actual reset must survive as bounded safe metadata, without copying response headers"
        );
    }
    #[tokio::test]
    async fn uppercase_daily_wording_keeps_exact_header_only_reset_without_remaining() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        let reset = chrono::Utc::now().timestamp_millis() + 12 * 60 * 60 * 1000;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                    .set_body_json(json!({"error":{"code":429,"message":"FREE-MODELS-PER-DAY"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client =
            priced_test_client(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let error = client
            .ping("fixture/free", 16, None, Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert!(
            error
                .provider_reason()
                .unwrap_or_default()
                .contains(&format!("[free-quota-reset-ms={reset}]")),
            "preserve the provider's twelve-hour reset exactly; a fallback one-hour check loses known data"
        );
    }

    #[tokio::test]
    async fn unit_review4_daily_allowance_identified_only_in_http_headers_preserves_exact_reset() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        for (header, identity) in [
            ("x-ratelimit-limit-source", "OPENROUTER_FREE_TIER_DAILY"),
            ("x-ratelimit-resource", "FREE-MODELS-PER-DAY"),
        ] {
            let server = MockServer::builder()
                .listener(std::net::TcpListener::bind("127.0.0.1:0").unwrap())
                .start()
                .await;
            let reset = chrono::Utc::now().timestamp_millis() + 12 * 60 * 60 * 1000;
            Mock::given(method("POST"))
                .and(path("/api/v1/chat/completions"))
                .respond_with(
                    ResponseTemplate::new(429)
                        .insert_header(header, identity)
                        .insert_header("x-ratelimit-remaining", "0")
                        .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                        .set_body_json(
                            json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
                        ),
                )
                .expect(1)
                .mount(&server)
                .await;
            let client =
                priced_test_client(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
            let error = client
                .ping("fixture/free", 16, None, Duration::from_secs(2))
                .await
                .unwrap_err();
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted),
                "HTTP daily identity must not require body identity"
            );
            assert!(
                error
                    .provider_reason()
                    .unwrap_or_default()
                    .contains(&format!("[free-quota-reset-ms={reset}]")),
                "preserve exact original HTTP reset"
            );
        }
    }

    #[tokio::test]
    async fn unit_review4_generic_http_throttle_headers_do_not_invent_a_daily_allowance() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::builder()
            .listener(std::net::TcpListener::bind("127.0.0.1:0").unwrap())
            .start()
            .await;
        let reset = chrono::Utc::now().timestamp_millis() + 30_000;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("x-ratelimit-remaining", "0")
                    .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                    .set_body_json(json!({"error":{"code":429,"message":"Rate limit exceeded"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client = priced_test_client(
            &format!("{}/api/v1/", server.uri()),
            "review4-ordinary-throttle",
        )
        .unwrap();
        let error = client
            .ping("fixture/free", 16, None, Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(error.failure_kind(), Some(ProviderFailureKind::RateLimited));
        assert!(
            !error
                .provider_reason()
                .unwrap_or_default()
                .contains("[free-quota-reset-ms=")
        );
    }

    #[tokio::test]
    async fn unit_review4_header_only_daily_nonobject_bodies_preserve_reset_without_panicking() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        for body in [
            json!("Rate limit exceeded"),
            json!(["Rate limit exceeded"]),
            json!({"error":"Rate limit exceeded"}),
            Value::Null,
        ] {
            let server = MockServer::builder()
                .listener(std::net::TcpListener::bind("127.0.0.1:0").unwrap())
                .start()
                .await;
            let reset = chrono::Utc::now().timestamp_millis() + 12 * 60 * 60 * 1000;
            Mock::given(method("POST"))
                .and(path("/error"))
                .respond_with(
                    ResponseTemplate::new(429)
                        .insert_header("x-ratelimit-limit-source", "openrouter_free_tier_daily")
                        .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                        .set_body_json(body),
                )
                .expect(1)
                .mount(&server)
                .await;
            let client =
                priced_test_client(&format!("{}/api/v1/", server.uri()), "fake-key").unwrap();
            let response = reqwest::Client::new()
                .post(format!("{}/error", server.uri()))
                .send()
                .await
                .unwrap();
            let error = client.http_error(response, true).await;
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted)
            );
            assert!(
                error
                    .provider_reason()
                    .unwrap()
                    .contains(&format!("[free-quota-reset-ms={reset}]"))
            );
        }
    }

    #[tokio::test]
    async fn metadata_daily_quota_preserves_reset_without_the_named_provider_message() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::start().await;
        let reset = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis()
            + 3_600_000;
        Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(429)
                .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                .set_body_json(serde_json::json!({"error":{"code":429,"message":"Quota reached","metadata":{"limit_source":"openrouter_free_tier_daily"}}})))
            .expect(1).mount(&server).await;
        let client =
            priced_test_client(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let error = client
            .ping("fixture/free", 16, None, Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(error.http_status(), Some(429));
        assert!(
            error
                .provider_reason()
                .unwrap_or_default()
                .contains(&format!("[free-quota-reset-ms={reset}]")),
            "the actual reset must survive as bounded safe metadata, without copying response headers"
        );
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_api_reply_fields(value in squad_test_support::property::json(), raw in ".{0,256}") {
            let _ = nonempty(&value);
            let _ = answer_text(&value);
            let _ = model_not_found(&value);
            let _ = parse_retry_after(&raw);
            let content = serde_json::json!([
                {"type":"reasoning", "text":raw},
                {"type":"text", "text":raw},
                {"type":"thinking", "text":raw}
            ]);
            prop_assert_eq!(answer_text(&content), raw);
        }
    }
}

#[cfg(test)]
mod fit_reply_property_tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_api_reply_fields(value in squad_test_support::property::json(), raw in ".{0,256}") {
            let _ = nonempty(&value);
            let _ = answer_text(&value);
            let _ = model_not_found(&value);
            let _ = parse_retry_after(&raw);
            let content = serde_json::json!([
                {"type":"reasoning", "text":raw},
                {"type":"text", "text":raw},
                {"type":"thinking", "text":raw}
            ]);
            prop_assert_eq!(answer_text(&content), raw);
        }
    }
}

#[cfg(test)]
mod public_display_tests {
    use super::*;
    #[test]
    fn transport_display_never_copies_provider_diagnostics() {
        for private in [
            "sk-or-v1-0123456789abcdef0123456789abcdef",
            "Bearer a-different-private-token",
            r#"{"model":"private/model","messages":[{"role":"user","content":"PRIVATE_REQUEST_BODY"}]}"#,
        ] {
            let errors = [
                TransportError::ProviderResponse {
                    status: Some(500),
                    message: private.into(),
                    raw: private.into(),
                },
                TransportError::HttpMessage {
                    status: 403,
                    message: private.into(),
                },
                TransportError::Failure {
                    kind: ProviderFailureKind::BadKey,
                    status: Some(401),
                    message: private.into(),
                    raw: private.into(),
                },
            ];
            for error in errors {
                let text = error.to_string();
                assert!(!text.contains(private));
                assert!(!text.contains("PRIVATE_REQUEST_BODY"));
                assert!(text.contains("details: HTTP"));
            }
        }
    }
}

#[cfg(test)]
mod uncertain_stream_retry_tests {
    use super::*;
    #[test]
    fn unit_review4_incomplete_streams_are_not_retryable_but_known_terminal_responses_are() {
        for error in [
            TransportError::Network,
            TransportError::Disconnected,
            TransportError::FirstTokenTimeout { seconds: 1 },
            TransportError::IdleTimeout,
            TransportError::Deadline,
            TransportError::Cancelled,
            TransportError::MalformedEvent,
        ] {
            assert!(!error.retryable(), "{error:?} has no saved provider result");
        }
        assert!(
            TransportError::Http(500).retryable(),
            "a definitive rejection is a local result"
        );
        assert!(
            TransportError::EmptyResponse(EmptyResponseKind::NoContent).retryable(),
            "a completely received empty terminal response is a local result"
        );
    }
}

#[cfg(test)]
mod exact_daily_identity_tests {
    use super::*;

    async fn http_rejection(header: Option<(&str, &str)>, body: Value) -> TransportError {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        let server = MockServer::builder()
            .listener(std::net::TcpListener::bind("127.0.0.1:0").unwrap())
            .start()
            .await;
        let reset = chrono::Utc::now().timestamp_millis() + 12 * 60 * 60 * 1000;
        let mut response = ResponseTemplate::new(429)
            .insert_header("x-ratelimit-remaining", "0")
            .insert_header("x-ratelimit-reset", reset.to_string().as_str())
            .set_body_json(body);
        if let Some((name, value)) = header {
            response = response.insert_header(name, value);
        }
        Mock::given(method("POST"))
            .and(path("/error"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let response = reqwest::Client::new()
            .post(format!("{}/error", server.uri()))
            .send()
            .await
            .unwrap();
        let error = client.http_error(response, true).await;
        server.verify().await;
        error
    }

    #[tokio::test]
    async fn unit_review5_high_balance_header_is_daily() {
        let error = http_rejection(
            Some((
                "x-ratelimit-resource",
                "  FREE-MODELS-PER-DAY-HIGH-BALANCE  ",
            )),
            json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
        )
        .await;
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert!(error.free_quota_reset_ms().is_some());
    }

    #[tokio::test]
    async fn unit_review5_high_balance_body_is_daily() {
        let error = http_rejection(None,
            json!({"error":{"code":429,"message":"Rate limit exceeded: free-models-per-day-high-balance. "}}),
        ).await;
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert!(error.free_quota_reset_ms().is_some());
    }

    #[tokio::test]
    async fn unit_review5_high_balance_resource_cousins_remain_ordinary() {
        for resource in [
            "free-models-per-min",
            "free-models-per-day-high-balance-per-minute",
            "free-models-per-day-high-balance2",
            "not-free-models-per-day-high-balance",
        ] {
            assert_ordinary(
                http_rejection(
                    Some(("x-ratelimit-resource", resource)),
                    json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
                )
                .await,
            );
            assert_ordinary(http_rejection(None,json!({"error":{"code":429,"message":format!("Rate limit exceeded: {resource}.")}})).await);
        }
    }

    fn assert_ordinary(error: TransportError) {
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::RateLimited),
            "a different resource is not the account's daily free allowance"
        );
        assert_eq!(error.free_quota_reset_ms(), None);
        assert!(
            !error
                .provider_reason()
                .unwrap_or_default()
                .contains("[free-quota-reset-ms="),
            "ordinary throttle must not receive a daily reset control marker"
        );
        let raw: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
        let saved: squad_protocol::ErrorPayload = serde_json::from_value(json!({
            "code":"RATE_LIMITED", "text":"Provider rate limit", "retryable":false,
            "providerStatus":429, "providerMessage":raw.to_string(),
        }))
        .unwrap();
        assert!(
            !squad_protocol::free_quota::is_allowance_refusal(&saved),
            "an ordinary transport refusal must not become a saved daily pause"
        );
        assert_ne!(
            raw.pointer("/error/metadata/limit_source"),
            Some(&json!("openrouter_free_tier_daily")),
            "no canonical daily source may be synthesized for a substring cousin"
        );
    }

    #[tokio::test]
    async fn unit_review5_prefixed_daily_resource_header_is_an_ordinary_throttle() {
        assert_ordinary(
            http_rejection(
                Some(("x-ratelimit-resource", "not-free-models-per-day")),
                json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
            )
            .await,
        );
    }

    #[tokio::test]
    async fn unit_review5_suffixed_daily_resource_header_is_an_ordinary_throttle() {
        assert_ordinary(
            http_rejection(
                Some(("x-ratelimit-resource", "free-models-per-day-per-minute")),
                json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
            )
            .await,
        );
    }

    #[tokio::test]
    async fn unit_review5_daily_body_identifier_requires_a_whole_resource_token() {
        for resource in [
            "not-free-models-per-day",
            "free-models-per-day-per-minute",
            "free-models-per-day_extra",
        ] {
            assert_ordinary(
                http_rejection(
                    None,
                    json!({"error":{"code":429,
                "message":format!("Rate limit exceeded: {resource}.")}}),
                )
                .await,
            );
        }
    }

    #[tokio::test]
    async fn unit_review5_daily_limit_source_requires_an_exact_identifier() {
        for source in [
            "not-openrouter_free_tier_daily",
            "openrouter_free_tier_daily_per_minute",
        ] {
            assert_ordinary(
                http_rejection(
                    Some(("x-ratelimit-limit-source", source)),
                    json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
                )
                .await,
            );
            assert_ordinary(
                http_rejection(
                    None,
                    json!({"error":{"code":429,
                "message":"Rate limit exceeded","metadata":{"limit_source":source}}}),
                )
                .await,
            );
        }
    }

    #[tokio::test]
    async fn unit_review5_daily_identity_fields_trim_and_ignore_ascii_case() {
        for (name, identity) in [
            ("x-ratelimit-resource", "  FrEe-MoDeLs-PeR-DaY  "),
            ("x-ratelimit-limit-source", "  OpEnRoUtEr_FrEe_TiEr_DaIlY  "),
        ] {
            let error = http_rejection(
                Some((name, identity)),
                json!({"error":{"code":429,"message":"Rate limit exceeded"}}),
            )
            .await;
            assert_eq!(
                error.failure_kind(),
                Some(ProviderFailureKind::FreeQuotaExhausted)
            );
            assert!(error.free_quota_reset_ms().is_some());
        }
        let error = http_rejection(
            None,
            json!({"error":{"code":429,"message":"Rate limit exceeded",
            "metadata":{"limit_source":"  OpEnRoUtEr_FrEe_TiEr_DaIlY  "}}}),
        )
        .await;
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert!(error.free_quota_reset_ms().is_some());
        let error = http_rejection(
            None,
            json!({"error":{"code":429,
            "message":"Rate limit exceeded: FREE-MODELS-PER-DAY."}}),
        )
        .await;
        assert_eq!(
            error.failure_kind(),
            Some(ProviderFailureKind::FreeQuotaExhausted)
        );
        assert!(error.free_quota_reset_ms().is_some());
    }
}
