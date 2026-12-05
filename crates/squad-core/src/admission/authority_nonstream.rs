//! Non-streaming execution consumes the same committed admission capability.
use super::*;
use serde_json::Value;
use squad_agents::openrouter::{OpenRouterClient, TransportError};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

#[derive(Debug)]
pub enum ProviderStartError {
    Admission(Refusal),
    AdmissionReview { receipt_id: String },
    Transport(TransportError),
}
impl std::fmt::Display for ProviderStartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Admission(error) => f.write_str(error.message()),
            Self::AdmissionReview { receipt_id } => write!(
                f,
                "{} Approval receipt: {receipt_id}.",
                Refusal::ApprovalRequired.message()
            ),
            Self::Transport(error) => std::fmt::Display::fmt(error, f),
        }
    }
}
impl std::error::Error for ProviderStartError {}
impl From<Refusal> for ProviderStartError {
    fn from(error: Refusal) -> Self {
        Self::Admission(error)
    }
}
impl From<TransportError> for ProviderStartError {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}

impl RunPermit {
    /// Consume one committed invocation and send its exact typed non-streaming
    /// body once. A funding or streaming permit cannot enter this adapter.
    pub async fn start_nonstreaming(
        self,
        owner: &AdmissionOwner,
        client: &OpenRouterClient,
        cancel: CancellationToken,
        timeout: Duration,
    ) -> Result<Value, ProviderStartError> {
        owner.probe(self, client, cancel, timeout).await
    }
}
