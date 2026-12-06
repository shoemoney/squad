//! Shared protocol contract. Wire shapes follow PRD section 02.
use crate::config::ReasoningEffort;
use crate::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    content = "id",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum ExecutorKey {
    Member(MemberNick),
    Case(CaseId),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromptRef {
    pub template_id: Text,
    pub pack_version: Text,
    pub template_hash: Text,
}

#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub nick: Actor, // Member or Judge only
    pub requested_slug: Text,
    pub resolved_slug: Text,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roster_order: Option<u32>,
    pub context_length: u64,
    pub pricing: serde_json::Value,
    pub resolved_at: DateTime,
}

impl Model {
    pub fn free(&self) -> bool {
        pricing_is_free(&self.pricing)
    }
}
pub fn pricing_is_free(pricing: &serde_json::Value) -> bool {
    fn zero(value: &serde_json::Value) -> bool {
        let text = match value {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => return false,
        };
        let mantissa = text.split(['e', 'E']).next().unwrap_or("");
        text.parse::<f64>().is_ok_and(|n| n == 0.0)
            && !text.starts_with('-')
            && mantissa.bytes().any(|c| c == b'0')
            && mantissa.bytes().all(|c| b"0.+".contains(&c))
    }
    pricing.get("prompt").is_some_and(zero)
        && pricing.get("completion").is_some_and(zero)
        && pricing
            .as_object()
            .is_some_and(|prices| prices.values().all(zero))
}
impl Serialize for Model {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("nick", &self.nick)?;
        map.serialize_entry("requestedSlug", &self.requested_slug)?;
        map.serialize_entry("resolvedSlug", &self.resolved_slug)?;
        if let Some(order) = self.roster_order {
            map.serialize_entry("rosterOrder", &order)?;
        }
        map.serialize_entry("contextLength", &self.context_length)?;
        map.serialize_entry("pricing", &self.pricing)?;
        map.serialize_entry("resolvedAt", &self.resolved_at)?;
        map.serialize_entry("free", &self.free())?;
        map.end()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase", rename_all_fields = "camelCase")]
pub enum HistoryRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum HistoryMetadata {
    Attributed {
        origin_event_id: EventId,
        origin_seq: Cursor,
        author: Actor,
        projection_key: Text,
    },
    Anonymous {
        anonymous: True,
    }, // always true; no additional fields
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub position: HistoryPosition,
    pub role: HistoryRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub content: String,
    pub meta: HistoryMetadata,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkRecord {
    pub work_id: WorkId,
    pub message_id: MessageId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to_message_id: Option<MessageId>,
    pub kind: WorkKind,
    pub target: Target,
    pub context_id: ContextId,
    pub status: WorkStatus,
    pub attempt: u32,
    pub runnable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<Work>, // absent until historyThrough is frozen
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_until: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPayload>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all_fields = "camelCase")]
pub enum ReaderError {
    Forbidden,
    NotFound,
    NotRunnable,
    StaleWork,
    StoreUnavailable {
        message: String,
    },
    /// Work-local refusal, retaining its original cause and recovery choices.
    SubmissionRejected {
        error: Box<ErrorPayload>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExecutorBinding {
    pub model: Text,
    pub effort: ReasoningEffort,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionGrant {
    /// Per-million token ceilings frozen in the same transaction as the hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_ceiling: Option<serde_json::Value>,
    pub binding: ExecutorBinding,
    pub work: Work,
    pub owner: ExecutorKey,
    pub fence: u64,
    pub epoch: u64,
    pub lease_until: DateTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<DateTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct HistoryProjection {
    pub context_id: ContextId,
    pub origin_event_id: EventId,
    pub projection_key: Text,
    pub role: HistoryRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub content: String,
    pub meta: HistoryMetadata,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct BarrierCommit {
    pub contest_id: ContestId,
    pub step_id: StepId,
    pub expected_state_version: u64,
    pub barrier_event: ProducerEnvelope,
    pub projections: Vec<HistoryProjection>,
    pub next_work: Vec<Work>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct JudgeRepairData {
    pub attempt: u32,
    pub rejected_output: String,
    pub validation_errors: Vec<String>,
}

pub type ReaderFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, ReaderError>> + Send + 'a>>;
pub type SubmitFuture<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = RequestResult> + Send + 'a>>;
pub trait HistoryReader: Send + Sync {
    fn for_work(&self, work_id: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>>;
}
/// Server-issued patch validation contract, never inferred from message prose.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchValidation {
    pub finding_ids: Vec<String>,
    /// Words in the plan being rewritten. Zero means no coverage check.
    #[serde(default)]
    pub source_words: u32,
    /// Normalized section headings of the plan being rewritten.
    #[serde(default)]
    pub source_sections: Vec<String>,
}
pub trait WorkReader: Send + Sync {
    fn patch_validation(&self, _work_id: WorkId) -> ReaderFuture<'_, Option<PatchValidation>> {
        Box::pin(async { Ok(None) })
    }
    /// True for the closing final-PRD write: one long answer on the judge's model.
    fn final_write(&self, _work_id: WorkId) -> ReaderFuture<'_, bool> {
        Box::pin(async { Ok(false) })
    }
    /// Frozen, authorized, router-supplied prompt metadata for this work (e.g.
    /// opponent nick, round, total rounds, final-round flag and word limits).
    /// Already filtered by the visibility table; never another member's content.
    fn prompt_values_for_work(
        &self,
        _work_id: WorkId,
    ) -> ReaderFuture<'_, std::collections::BTreeMap<String, String>> {
        Box::pin(async { Err(ReaderError::NotFound) })
    }
    /// Authorized unfinished work in durable admission FIFO order.
    fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>>;
    fn get(&self, work_id: WorkId) -> ReaderFuture<'_, Option<WorkRecord>>;
    fn repair_for_attempt(
        &self,
        work_id: WorkId,
        attempt: u32,
    ) -> ReaderFuture<'_, Option<JudgeRepairData>>;
}
pub trait ExecutorSubmit: Send + Sync {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_>;
}
pub trait PromptRenderer: Send + Sync {
    fn render(
        &self,
        prompt: &PromptRef,
        values: &std::collections::BTreeMap<String, String>,
    ) -> Result<String, ReaderError>;
}
#[derive(Debug, Clone, Copy)]
pub struct Wakeup;
pub struct AgentContext {
    pub executor: ExecutorKey,
    pub mailbox: tokio::sync::mpsc::Receiver<Wakeup>,
    pub history: std::sync::Arc<dyn HistoryReader>,
    pub work: std::sync::Arc<dyn WorkReader>,
    pub submit: std::sync::Arc<dyn ExecutorSubmit>,
    pub render: std::sync::Arc<dyn PromptRenderer>,
    pub cancel: tokio_util::sync::CancellationToken,
}
pub type FeedReceiver = tokio::sync::broadcast::Receiver<FeedItem>;
/// Shared bus interface; executors receive only ExecutorSubmit, never this capability.
pub trait Bus: Send + Sync {
    fn send(&self, request: Request) -> SubmitFuture<'_>;
    fn subscribe(&self) -> FeedReceiver;
    fn wake_mailbox(&self, executor: &ExecutorKey);
}

impl ExecutorKey {
    /// Checks target and context syntax together; step assignments additionally require a frozen assignment.
    pub fn owns(&self, work: &Work) -> bool {
        match (self, &work.target) {
            (Self::Member(nick), Target::Member(target)) => {
                nick == target
                    && (work.context_id.0 == nick.as_str()
                        || (work.kind == WorkKind::Reply
                            && work.contest_id.is_none()
                            && work.step_id.is_none()
                            && work.context_id.0
                                == format!("followup:{}:{nick}", work.trigger_event_id))
                        || (matches!(work.kind, WorkKind::Reply | WorkKind::DebateTurn)
                            && work.step_id.is_none()
                            && work.contest_id.is_some_and(|contest| {
                                work.context_id.0 == format!("contest:{contest}:followup:{nick}")
                            }))
                        || match (work.contest_id, work.step_id) {
                            (Some(contest), Some(step)) => {
                                work.context_id.0 == format!("contest:{contest}:{step}:{nick}")
                            }
                            _ => false,
                        })
            }
            (Self::Case(case), Target::Judge) => {
                work.case_id == Some(*case) && work.context_id.0 == format!("judge:{case}")
            }
            _ => false,
        }
    }
}

/// Declaration-level anonymity marker: only the literal `true` is accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "bool", into = "bool")]
#[schemars(with = "bool", extend("const" = true))]
pub struct True;
impl TryFrom<bool> for True {
    type Error = &'static str;
    fn try_from(value: bool) -> Result<Self, Self::Error> {
        if value {
            Ok(Self)
        } else {
            Err("anonymous must be true")
        }
    }
}
impl From<True> for bool {
    fn from(_: True) -> bool {
        true
    }
}

#[cfg(test)]
mod review_pricing_tests {
    #[test]
    fn review_per_request_fee_is_not_free() {
        assert!(!super::pricing_is_free(
            &serde_json::json!({"prompt":"0","completion":"0","request":"0.01"})
        ));
        assert!(!super::pricing_is_free(
            &serde_json::json!({"prompt":"1e-999","completion":"0"})
        ));
    }
}

/// Convert the provider's decimal USD/token rates without binary multiplication.
/// Fixed-fee endpoints are conservatively excluded by the zero request ceiling.
pub fn provider_price_ceiling(pricing: &serde_json::Value) -> Option<serde_json::Value> {
    fn scaled(value: &serde_json::Value) -> Option<serde_json::Value> {
        let text = value
            .as_str()
            .map(str::to_owned)
            .or_else(|| value.as_number().map(ToString::to_string))?;
        if text.len() > 256 {
            return None;
        }
        let mut scientific = text.split(['e', 'E']);
        let mantissa = scientific.next()?;
        let exponent: i32 = scientific.next().unwrap_or("0").parse().ok()?;
        if scientific.next().is_some() || !(-400..=400).contains(&exponent) {
            return None;
        }
        let mut decimal = mantissa.split('.');
        let whole = decimal.next()?;
        let fraction = decimal.next().unwrap_or("");
        if whole.is_empty()
            || decimal.next().is_some()
            || !whole
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let digits = format!("{whole}{fraction}");
        let position = i32::try_from(whole.len()).ok()? + exponent + 6;
        let shifted = if position <= 0 {
            format!(
                "0.{}{}",
                "0".repeat(usize::try_from(-position).ok()?),
                digits
            )
        } else {
            let position = usize::try_from(position).ok()?;
            if position >= digits.len() {
                format!("{}{}", digits, "0".repeat(position - digits.len()))
            } else {
                format!("{}.{}", digits.get(..position)?, digits.get(position..)?)
            }
        };
        let number = shifted
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n >= 0.0)?;
        Some(serde_json::json!(number))
    }
    Some(
        serde_json::json!({"prompt":scaled(&pricing["prompt"])?,"completion":scaled(&pricing["completion"])?,"request":0}),
    )
}
#[cfg(test)]
mod price_ceiling_tests {
    #[test]
    fn decimal_and_scientific_catalogue_rates_have_exact_wire_units() {
        for value in [
            serde_json::json!({"prompt":"0.00000002","completion":"0.00000020"}),
            serde_json::json!({"prompt":"2e-8","completion":"2e-7"}),
            serde_json::json!({"prompt":0.00000002,"completion":0.00000020}),
        ] {
            assert_eq!(
                super::provider_price_ceiling(&value),
                Some(serde_json::json!({"prompt":0.02,"completion":0.2,"request":0}))
            );
        }
        for invalid in ["-0.1", "NaN", "Infinity", "1e9999", ""] {
            assert!(
                super::provider_price_ceiling(
                    &serde_json::json!({"prompt":invalid,"completion":"0"})
                )
                .is_none()
            );
        }
    }
}
