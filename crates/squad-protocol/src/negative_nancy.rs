//! Repeated attack-only review with one complete rewrite in the middle.
pub use crate::blow_it_up::Severity;
use crate::{
    validation::{ValidationResult, ensure, unique},
    *,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub const ENABLED: bool = true;
pub const DESCRIPTION: &str = "Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again";
pub const ATTACK_WORDS: u32 = 700;
pub const ATTACK_TOKENS: u32 = 2048;
pub const REASON_TITLE_BYTES: usize = 64;
pub const REASON_EVIDENCE_BYTES: usize = 160;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NegativeNancyStatus {
    Preflight,
    WaitingForParticipants,
    Attacking,
    Revising,
    Complete,
    Stopped,
    Failed,
}
impl NegativeNancyStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Complete | Self::Stopped | Self::Failed)
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NegativeNancyState {
    pub contest_id: ContestId,
    pub state_version: u64,
    pub state: NegativeNancyStatus,
    pub step_id: Option<StepId>,
    pub round: u32,
    pub artifact_event_ids: Vec<EventId>,
    pub terminal_reason: Option<Text>,
    pub finished: Option<NancyFinished>,
}
impl NegativeNancyState {
    pub fn validate(&self) -> ValidationResult {
        ensure(
            (1..=i64::MAX as u64).contains(&self.state_version)
                && self.round <= 11
                && unique(&self.artifact_event_ids)
                && self.state.is_terminal() == self.terminal_reason.is_some(),
            "invalid Nancy state",
        )
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NegativeNancyTransition {
    #[serde(rename = "negative_nancy.participants_ready")]
    ParticipantsReady,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NegativeNancySetup {
    pub contest_id: ContestId,
    pub original_question: String,
    pub target: String,
    pub scope: String,
    pub participants: Vec<MemberNick>,
    pub author: MemberNick,
    pub rounds: u8,
    pub source_event_ids: Vec<EventId>,
    pub saved_result_path: String,
}
impl NegativeNancySetup {
    pub fn calls(&self) -> u32 {
        u32::from(self.rounds)
            .saturating_mul(2)
            .saturating_mul(u32::try_from(self.participants.len()).unwrap_or(u32::MAX))
            .saturating_add(1)
    }
    pub fn attempts(&self) -> u32 {
        self.calls().saturating_mul(2)
    }
    pub fn validate(&self) -> ValidationResult {
        ensure(
            (1..=5).contains(&self.rounds)
                && !self.target.trim().is_empty()
                && !self.participants.is_empty()
                && unique(&self.participants)
                && self.participants.contains(&self.author),
            "invalid Nancy setup",
        )
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NancyReason {
    pub title: Text,
    pub evidence: Text,
    pub severity: crate::blow_it_up::Severity,
    #[schemars(extend("x-required-nullable" = true))]
    pub duplicate_of: Option<Text>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NegativeNancyAttack {
    #[schemars(length(max = 6))]
    pub reasons: Vec<NancyReason>,
    #[schemars(extend("x-required-nullable" = true))]
    pub off_task: Option<Text>,
}
impl NegativeNancyAttack {
    pub fn validate(&self) -> ValidationResult {
        ensure(
            self.reasons.iter().all(|r| {
                r.title.as_str().len() <= REASON_TITLE_BYTES
                    && r.evidence.as_str().len() <= REASON_EVIDENCE_BYTES
                    && r.title
                        .as_str()
                        .chars()
                        .chain(r.evidence.as_str().chars())
                        .all(|c| !c.is_control())
            }),
            "keep each failure title within 64 UTF-8 bytes and its evidence within 160 UTF-8 bytes",
        )?;
        ensure(
            self.reasons.len() <= 6 && (!self.reasons.is_empty() || self.off_task.is_some()),
            "supply failure reasons or label the off-task reply",
        )
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NancyDisposition {
    pub reason_id: Text,
    pub addressed: bool,
    pub why: Text,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NegativeNancyRevision {
    pub plan: Text,
    pub dispositions: Vec<NancyDisposition>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReasonStatus {
    FixedByRevision,
    Survived,
    NewAfterRevision,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReasonOccurrence {
    pub member: MemberNick,
    pub after_revision: bool,
    pub round: u32,
    pub evidence: Text,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RankedReason {
    pub reason_id: Text,
    pub title: Text,
    pub severity: crate::blow_it_up::Severity,
    pub occurrences: Vec<ReasonOccurrence>,
    pub member_count: u32,
    pub already_raised: u32,
    pub status: ReasonStatus,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NancyFinished {
    pub saved_result_path: Option<String>,
    pub revised_plan: String,
    pub surviving_reasons: Vec<RankedReason>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NegativeNancyReport {
    pub reasons: Vec<RankedReason>,
    pub revision: NegativeNancyRevision,
    pub labelled_replies: Vec<String>,
    pub forfeits: Vec<String>,
    pub summary: String,
    pub finished: NancyFinished,
}
pub fn composition(kind: &WorkKind) -> Option<&'static str> {
    match kind {
        WorkKind::NegativeNancyAttack => Some("negative_nancy.attack"),
        WorkKind::NegativeNancyRevision => Some("negative_nancy.revision"),
        _ => None,
    }
}
pub fn output_schema(kind: &WorkKind) -> Option<serde_json::Value> {
    Some(match kind {
        WorkKind::NegativeNancyAttack => validation::schema::<NegativeNancyAttack>(),
        WorkKind::NegativeNancyRevision => validation::schema::<NegativeNancyRevision>(),
        _ => return None,
    })
}
pub fn validate_artifact(kind: &str, body: &serde_json::Value) -> ValidationResult {
    match kind {
        "negative_nancy.attack" => validation::decode::<NegativeNancyAttack>(body)?.validate(),
        "negative_nancy.revision" => {
            validation::decode::<NegativeNancyRevision>(body)?;
            Ok(())
        }
        "negative_nancy.report" => {
            validation::decode::<NegativeNancyReport>(body)?;
            Ok(())
        }
        _ => ensure(false, "unknown Nancy artifact"),
    }
}
