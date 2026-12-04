//! Attempt snapshots submitted to router-owned atomic persistence.
use crate::openrouter::{OpenRouterClient, Usage as ProviderUsage};
use squad_protocol::*;

/// A writable native owner receives the actual rendered request. Logical
/// generation identity is preserved while the owner admits each physical send.
/// The supplied client retains its price limits and has this hook detached.
pub trait NativeGenerationSender: Send + Sync {
    fn supports(&self, grant: &ExecutionGrant) -> bool;
    fn stream(
        &self,
        client: OpenRouterClient,
        request: crate::openrouter::ChatRequest,
        grant: ExecutionGrant,
        cancel: tokio_util::sync::CancellationToken,
        deadline: Option<tokio::time::Instant>,
    ) -> crate::openrouter::EventStream;
}

pub fn known_usage(usage: &ProviderUsage) -> Option<Usage> {
    Some(Usage {
        input_tokens: usage.prompt_tokens?,
        output_tokens: usage.completion_tokens?,
        cost_usd: usage.cost.filter(|cost| cost.is_finite() && *cost >= 0.0),
    })
}
/// Who a provider call belongs to in a multi-step contest: contest, step, pass,
/// execution identity (the fresh step-bound context, or the owning executor
/// for judge work), work and attempt. It is derived only from the authorized
/// grant, never from model output, and is what step-level cost attribution
/// (including optional extraction and fresh audits) keys on. The persisted
/// `UsageRecord` carries `contest_id`, `work_id`, `attempt`, `context_id` and
/// `target`; the step and pass ride alongside it here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptAttribution {
    pub contest_id: Option<ContestId>,
    pub step_id: Option<StepId>,
    pub pass: Option<u32>,
    pub execution: ContextId,
    pub target: Target,
    pub work_id: WorkId,
    pub attempt: u32,
}
impl AttemptAttribution {
    pub fn from_grant(grant: &ExecutionGrant, pass: Option<u32>) -> Self {
        Self {
            contest_id: grant.work.contest_id,
            step_id: grant.work.step_id,
            pass,
            execution: grant.work.context_id.clone(),
            target: grant.work.target.clone(),
            work_id: grant.work.work_id,
            attempt: grant.work.attempt,
        }
    }
    /// The persisted record must describe exactly this attempt.
    pub fn matches(&self, record: &UsageRecord) -> bool {
        record.contest_id == self.contest_id
            && record.context_id == self.execution
            && record.target == self.target
            && record.work_id == self.work_id
            && record.attempt == self.attempt
    }
}
/// One instance per admitted provider call. Repeated submissions upsert the same
/// `(work_id, attempt)`; accounting never owns a daily total or increments money.
pub struct AttemptAccounting {
    pub record: UsageRecord,
    fence: u64,
    epoch: u64,
    observed: ProviderUsage,
}
impl AttemptAccounting {
    pub fn new(grant: &ExecutionGrant, started_at: DateTime, day: String) -> Self {
        Self {
            record: UsageRecord {
                provider_metadata: Default::default(),
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                target: grant.work.target.clone(),
                context_id: grant.work.context_id.clone(),
                provider_request_id: None,
                model: grant.binding.model.clone(),
                started_at,
                ended_at: None,
                outcome: UsageOutcome::Unknown,
                usage: None,
                estimated_cost_usd: None,
                debate_id: grant.work.debate_id,
                case_id: grant.work.case_id,
                contest_id: grant.work.contest_id,
                response_model: None,
                day,
            },
            fence: grant.fence,
            epoch: grant.epoch,
            observed: ProviderUsage::default(),
        }
    }
    /// Rehydrate the original accounting identity for delayed reconciliation.
    pub fn from_record(record: UsageRecord, fence: u64, epoch: u64) -> Result<Self, ReaderError> {
        record.validate().map_err(|_| ReaderError::StaleWork)?;
        let observed = ProviderUsage {
            prompt_tokens: record.usage.as_ref().map(|u| u.input_tokens),
            completion_tokens: record.usage.as_ref().map(|u| u.output_tokens),
            cost: billing::reported_cost_usd(&record),
            ..ProviderUsage::default()
        };
        Ok(Self {
            record,
            fence,
            epoch,
            observed,
        })
    }
    /// Contest, step, pass and execution identity for this call. `pass` is the
    /// authorized census pass from the work's prompt values, when it has one.
    pub fn attribution(&self, grant: &ExecutionGrant, pass: Option<u32>) -> AttemptAttribution {
        let attribution = AttemptAttribution::from_grant(grant, pass);
        debug_assert!(attribution.matches(&self.record));
        tracing::debug!(
            contest_id=?attribution.contest_id,
            step_id=?attribution.step_id,
            pass=?attribution.pass,
            execution=%attribution.execution.0,
            target=?attribution.target,
            work_id=%attribution.work_id,
            attempt=attribution.attempt,
            "Provider attempt attributed"
        );
        attribution
    }
    /// Returns true only when the identity actually changed, so a stream that
    /// repeats the same id and model on every chunk is accounted once.
    pub fn metadata(&mut self, id: Option<String>, model: Option<String>) -> bool {
        let mut changed = false;
        if let Some(id) = id.filter(|id| !id.is_empty())
            && self.record.provider_request_id.as_ref() != Some(&id)
        {
            self.record.provider_request_id = Some(id);
            changed = true;
        }
        if let Some(model) = model.and_then(|m| Text::new(m).ok())
            && self.record.response_model.as_ref() != Some(&model)
        {
            self.record.response_model = Some(model);
            changed = true;
        }
        changed
    }
    pub fn usage(&mut self, usage: &ProviderUsage) {
        if let Some(details) = &usage.prompt_tokens_details {
            self.record.provider_metadata.insert("prompt_tokens_details".into(),
                serde_json::json!({"cached_tokens": details.cached_tokens, "cache_write_tokens": details.cache_write_tokens}));
        }
        if let Some(tokens) = usage.prompt_tokens {
            self.observed.prompt_tokens = Some(tokens);
        }
        if let Some(tokens) = usage.completion_tokens {
            self.observed.completion_tokens = Some(tokens);
        }
        if let Some(cost) = usage.cost.filter(|cost| cost.is_finite() && *cost >= 0.0) {
            self.observed.cost = Some(cost);
            self.record.provider_metadata.insert(
                billing::AUTHORITATIVE_COST_KEY.into(),
                serde_json::json!(cost),
            );
        }
        if let Some(mut incoming) = known_usage(&self.observed) {
            if incoming.cost_usd.is_none() {
                incoming.cost_usd = self.record.usage.as_ref().and_then(|u| u.cost_usd);
            }
            self.record.usage = Some(incoming);
        }
    }
    pub fn finish(&mut self, outcome: UsageOutcome, ended_at: DateTime) {
        self.record.outcome = outcome;
        self.record.ended_at = Some(ended_at);
    }
    /// Whether reconciliation will actually make a provider receipt request.
    pub fn needs_reconciliation(&self) -> bool {
        self.record.provider_request_id.is_some()
            && !self
                .record
                .usage
                .as_ref()
                .is_some_and(|usage| usage.cost_usd.is_some())
    }
    /// Unknown values remain unknown. Lookups retain the original billing day
    /// and requested concrete identity.
    pub async fn reconcile(
        &mut self,
        client: &OpenRouterClient,
    ) -> Result<(), crate::openrouter::TransportError> {
        if billing::reported_cost_usd(&self.record).is_some() {
            return Ok(());
        }
        let Some(id) = self.record.provider_request_id.as_ref() else {
            return Ok(());
        };
        let value = tokio::time::timeout(
            std::time::Duration::from_millis(constants::RECONCILE_TIMEOUT_MS),
            client.generation(id),
        )
        .await
        .map_err(|_| crate::openrouter::TransportError::Deadline)??;
        let data = value.get("data").unwrap_or(&value);
        let old = self.record.usage.as_ref();
        let usage = ProviderUsage {
            prompt_tokens: data
                .get("native_tokens_prompt")
                .filter(|v| !v.is_null())
                .or_else(|| data.get("tokens_prompt"))
                .or_else(|| data.get("prompt_tokens"))
                .and_then(serde_json::Value::as_u64)
                .or(self.observed.prompt_tokens)
                .or(old.map(|u| u.input_tokens)),
            completion_tokens: data
                .get("native_tokens_completion")
                .filter(|v| !v.is_null())
                .or_else(|| data.get("tokens_completion"))
                .or_else(|| data.get("completion_tokens"))
                .and_then(serde_json::Value::as_u64)
                .or(self.observed.completion_tokens)
                .or(old.map(|u| u.output_tokens)),
            cost: data
                .get("total_cost")
                .or_else(|| data.get("cost"))
                .and_then(serde_json::Value::as_f64),
            ..ProviderUsage::default()
        };
        self.usage(&usage);
        self.metadata(
            None,
            data.get("model")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        );
        Ok(())
    }
    pub async fn submit(&self, ingress: &dyn ExecutorSubmit) -> Result<(), ReaderError> {
        self.record.validate().map_err(|_| ReaderError::StaleWork)?;
        acknowledged(
            ingress
                .submit(ExecutorRequest::Account {
                    fence: self.fence,
                    epoch: self.epoch,
                    record: self.record.clone(),
                })
                .await,
        )
    }
}
/// An acknowledgement is required; a rejected result never counts as success.
pub fn acknowledged(result: RequestResult) -> Result<(), ReaderError> {
    match result {
        RequestResult::Accepted { .. } => Ok(()),
        RequestResult::Rejected { error, .. } => Err(match error.code {
            ErrorCode::WORK_CANCELLED | ErrorCode::STALE_WORK_ATTEMPT | ErrorCode::ROOM_CLEARED => {
                ReaderError::StaleWork
            }
            ErrorCode::UNAVAILABLE => ReaderError::StoreUnavailable {
                message: error.text.to_string(),
            },
            _ => ReaderError::SubmissionRejected {
                error: Box::new(error),
            },
        }),
        _ => Err(ReaderError::StaleWork),
    }
}

#[cfg(test)]
mod submission_rejection_tests {
    use super::*;

    #[test]
    fn rejected_acknowledgements_distinguish_store_stale_and_domain_causes() {
        for code in [
            ErrorCode::UNAVAILABLE,
            ErrorCode::WORK_CANCELLED,
            ErrorCode::STALE_WORK_ATTEMPT,
            ErrorCode::ROOM_CLEARED,
            ErrorCode::INTERNAL_ERROR,
            ErrorCode::INVALID_STATE_TRANSITION,
        ] {
            let error: ErrorPayload = serde_json::from_value(serde_json::json!({
                "code":code, "text":"Original cause", "retryable":false,
                "recovery":{"details":{}, "options":[
                    {"key":"1","label":"Stop (recommended)","selected":true,"action":"cancel"}
                ]}
            }))
            .unwrap();
            let actual = acknowledged(RequestResult::Rejected {
                request_id: EventId::new(),
                error: error.clone(),
            })
            .unwrap_err();
            match code {
                ErrorCode::UNAVAILABLE => assert_eq!(
                    actual,
                    ReaderError::StoreUnavailable {
                        message: "Original cause".into()
                    }
                ),
                ErrorCode::WORK_CANCELLED
                | ErrorCode::STALE_WORK_ATTEMPT
                | ErrorCode::ROOM_CLEARED => assert_eq!(actual, ReaderError::StaleWork),
                _ => assert_eq!(
                    serde_json::to_value(actual).unwrap(),
                    serde_json::json!({"SubmissionRejected":{"error":error}})
                ),
            }
        }
    }
}
