//! Canonical parser AST.
use crate::{CellId, ContestId, DebateId, ErrorCode, EventId, MessageId, Nick};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
} // UTF-8 byte offsets into raw; end exclusive.

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum VariableName {
    #[serde(rename = "PRD_HUMAN_REVIEW")]
    PrdHumanReview,
    #[serde(rename = "TUNE_GENERATIONS")]
    TuneGenerations,
    #[serde(rename = "NEGOTIATE_ROUNDS")]
    NegotiateRounds,
    #[serde(rename = "READBACK_ROUNDS")]
    ReadbackRounds,
    #[serde(rename = "DEBUG_ROUNDS")]
    DebugRounds,

    #[serde(rename = "ROUNDS")]
    Rounds,
    #[serde(rename = "GRILL_ROUNDS")]
    GrillRounds,
    #[serde(rename = "CENSUS_PASSES")]
    CensusPasses,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VariableUpdate {
    pub name: VariableName,
    pub value: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationalInput {
    pub raw: String,
    #[serde(default)]
    pub quote: Vec<EventId>,
    #[serde(default)]
    pub variable_updates: Vec<VariableUpdate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportScope {
    #[serde(rename = "tune")]
    Tune,
    #[serde(rename = "bass_ackwards_prd")]
    BassAckwardsPrd,

    #[serde(rename = "forge")]
    Forge,
    #[serde(rename = "forecast")]
    Forecast,
    #[serde(rename = "decide")]
    Decide,
    #[serde(rename = "negotiate")]
    Negotiate,
    #[serde(rename = "blow_it_up")]
    BlowItUp,
    #[serde(rename = "negative_nancy")]
    NegativeNancy,
    #[serde(rename = "readback")]
    Readback,
    #[serde(rename = "debug")]
    Debugging,
    #[serde(rename = "trace")]
    Trace,
    #[serde(rename = "rank")]
    Rank,

    Room,
    Debate,
    Grill,
    Tournament,
    Census,
    Crosscheck,
    Survey,
    Probe,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JudgeRecipient {
    #[serde(rename = "judge")]
    Judge,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionFirstMode {
    Debate,
    Grill,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PlanSource {
    Pasted { text: String },
    Quoted { event_id: EventId },
    LatestReply { nick: Nick },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SurveySource {
    Question { text: String },
    LatestParallelAnswers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingPick {
    pub contest_id: ContestId,
    pub mode: QuestionFirstMode,
    pub eligible: Vec<Nick>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "name",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum SlashAction {
    Settings,
    Answer {
        text: String,
    },
    Set {
        variable: VariableName,
        value: u8,
    },
    Stop {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        nick: Option<Nick>,
    },
    Judge {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        debate_id: Option<DebateId>,
    },
    Regen {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        message_id: Option<MessageId>,
    },
    Export {
        scope: ExportScope,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<ContestId>,
    },
    Continue {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plan: Option<String>,
    },
    Accept {
        cell_ids: Vec<CellId>,
        reason: String,
    },
    /// Write the newest finished contest's headline result to a Markdown file.
    Save {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
    },
    Clear,
    Who,
    Ping,
    Models,
    Help,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum ParsedInput {
    #[serde(rename = "tune")]
    Tune {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        prompt: PlanSource,
        task: String,
        executor: Option<Nick>,
        generations: u8,
    },
    #[serde(rename = "bass_ackwards_prd")]
    BassAckwardsPrd {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        end_result: String,
        today: Option<String>,
    },

    #[serde(rename = "forge")]
    Forge {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        brief: String,
        constraints: Option<String>,
    },
    #[serde(rename = "forecast")]
    Forecast {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        question: String,
        background: Option<String>,
    },
    #[serde(rename = "decide")]
    Decide {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        decision: String,
        options: Vec<String>,
    },
    #[serde(rename = "negotiate")]
    Negotiate {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        our_side: String,
        counterpart: Option<String>,
        rounds: u8,
    },
    #[serde(rename = "blow_it_up")]
    BlowItUp {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        source: PlanSource,
        scope: Option<String>,
    },
    #[serde(rename = "negative_nancy")]
    NegativeNancy {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        source: PlanSource,
        scope: Option<String>,
        rounds: u8,
        author: Option<Nick>,
    },
    #[serde(rename = "readback")]
    Readback {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        source: PlanSource,
        rounds: u8,
    },
    #[serde(rename = "debug")]
    Debugging {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        brief: String,
        limits: Option<String>,
        rounds: u8,
    },
    #[serde(rename = "trace")]
    Trace {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        question: String,
        sources: Vec<TraceSource>,
    },
    #[serde(rename = "rank")]
    Rank {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        criterion: String,
        items: Vec<String>,
    },
    HumanChoices {
        raw: String,
        contest_id: ContestId,
        text: String,
    },

    Message {
        #[serde(flatten)]
        input: ConversationalInput,
        recipients: Vec<Nick>,
        body: String,
    },
    Debate {
        #[serde(flatten)]
        input: ConversationalInput,
        debaters: [Nick; 2],
        rounds: u8,
        instruction: String,
        judge_requested: bool,
        #[serde(default)]
        reply_to: Vec<EventId>,
    },
    Judge {
        #[serde(flatten)]
        input: ConversationalInput,
        recipients: [JudgeRecipient; 1],
        question: String,
    },
    Assignment {
        raw: String,
        updates: Vec<VariableUpdate>,
    },
    Slash {
        raw: String,
        action: SlashAction,
    },
    Tournament {
        #[serde(flatten)]
        input: ConversationalInput,
        entrants: Vec<Nick>,
        prompt: String,
    },
    Grill {
        #[serde(flatten)]
        input: ConversationalInput,
        leader: Nick,
        grillers: Vec<Nick>,
        rounds: u8,
        focus: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plan_selection: Option<EventId>,
    },
    QuestionFirst {
        #[serde(flatten)]
        input: ConversationalInput,
        mode: QuestionFirstMode,
        candidates: Vec<Nick>,
        question: String,
        rounds: u8,
        judge_requested: bool,
    },
    ContestPick {
        raw: String,
        contest_id: ContestId,
        nicks: Vec<Nick>,
    },
    Census {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        plan: PlanSource,
        passes: u8,
    },
    Crosscheck {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        plan: PlanSource,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        goal_constraints: Option<String>,
    },
    Survey {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        source: SurveySource,
    },
    Probe {
        #[serde(flatten)]
        input: ConversationalInput,
        participants: Vec<Nick>,
        brief: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseError {
    pub code: ErrorCode,
    pub message: String,
    pub span: Span,
}

pub type ParseResult = Result<ParsedInput, ParseError>;

/// Effective stored values (or environment seeds when a value is not stored).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomVariables {
    pub negotiate_rounds: u8,
    pub readback_rounds: u8,
    pub debug_rounds: u8,
    pub tune_generations: u8,
    pub prd_human_review: u8,

    pub rounds: u8,
    pub grill_rounds: u8,
    pub census_passes: u8,
}
impl Default for RoomVariables {
    fn default() -> Self {
        let mut vars = Self {
            rounds: 0,
            grill_rounds: 0,
            census_passes: 0,
            negotiate_rounds: 0,
            readback_rounds: 0,
            debug_rounds: 0,
            tune_generations: 0,
            prd_human_review: 0,
        };
        for spec in VARIABLE_INVENTORY {
            spec.name.set(&mut vars, spec.default);
        }
        vars
    }
}
/// One inventory for settings discovery, validation and environment seeds.
#[derive(Debug)]
pub struct VariableSpec {
    pub name: VariableName,
    pub min: u8,
    pub max: u8,
    pub default: u8,
    pub description: &'static str,
}
pub const VARIABLE_INVENTORY: &[VariableSpec] = &[
    VariableSpec {
        name: VariableName::Rounds,
        min: 1,
        max: 20,
        default: 10,
        description: "Debate argument rounds",
    },
    VariableSpec {
        name: VariableName::GrillRounds,
        min: 1,
        max: 10,
        default: 2,
        description: "Grill questioning rounds",
    },
    VariableSpec {
        name: VariableName::CensusPasses,
        min: 1,
        max: 5,
        default: 2,
        description: "Census refinement passes",
    },
    VariableSpec {
        name: VariableName::NegotiateRounds,
        min: 1,
        max: 6,
        default: 3,
        description: "Negotiation rehearsal rounds",
    },
    VariableSpec {
        name: VariableName::ReadbackRounds,
        min: 1,
        max: 4,
        default: 2,
        description: "Spec clarification rounds",
    },
    VariableSpec {
        name: VariableName::DebugRounds,
        min: 1,
        max: 6,
        default: 3,
        description: "Debugging experiment rounds",
    },
    VariableSpec {
        name: VariableName::TuneGenerations,
        min: 1,
        max: 6,
        default: 3,
        description: "Prompt evolution generations",
    },
    VariableSpec {
        name: VariableName::PrdHumanReview,
        min: 0,
        max: 1,
        default: 0,
        description: "Pause PRD for human review (1 enables)",
    },
];
pub fn variable_usage() -> String {
    VARIABLE_INVENTORY
        .iter()
        .map(|v| format!("{} <{}-{}>", v.name.as_str(), v.min, v.max))
        .collect::<Vec<_>>()
        .join(" | ")
}
pub fn settings_table(vars: &RoomVariables) -> String {
    let mut text = String::from("Setting | Current | Range | Default | Purpose\n");
    for v in VARIABLE_INVENTORY {
        text.push_str(&format!(
            "{} | {} | {}-{} | {} | {}\n",
            v.name.as_str(),
            v.name.value(vars),
            v.min,
            v.max,
            v.default,
            v.description
        ));
    }
    text.push_str("Changes apply to the next contest.\nTry: /set ROUNDS 2");
    text
}
impl VariableName {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rounds => "ROUNDS",
            Self::NegotiateRounds => "NEGOTIATE_ROUNDS",
            Self::ReadbackRounds => "READBACK_ROUNDS",
            Self::DebugRounds => "DEBUG_ROUNDS",
            Self::TuneGenerations => "TUNE_GENERATIONS",
            Self::PrdHumanReview => "PRD_HUMAN_REVIEW",

            Self::GrillRounds => "GRILL_ROUNDS",
            Self::CensusPasses => "CENSUS_PASSES",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        VARIABLE_INVENTORY
            .iter()
            .find(|v| v.name.as_str() == name)
            .map(|v| v.name.clone())
    }
    // VARIABLE_INVENTORY has one entry for each of the eight VariableName
    // variants above; process/config values cannot alter the static registry.
    pub fn spec(&self) -> &'static VariableSpec {
        VARIABLE_INVENTORY
            .iter()
            .find(|v| &v.name == self)
            .expect("registered variable")
    }

    pub fn value(&self, vars: &RoomVariables) -> u8 {
        match self {
            Self::Rounds => vars.rounds,
            Self::NegotiateRounds => vars.negotiate_rounds,
            Self::ReadbackRounds => vars.readback_rounds,
            Self::DebugRounds => vars.debug_rounds,
            Self::TuneGenerations => vars.tune_generations,
            Self::PrdHumanReview => vars.prd_human_review,

            Self::GrillRounds => vars.grill_rounds,
            Self::CensusPasses => vars.census_passes,
        }
    }
    pub fn set(&self, vars: &mut RoomVariables, value: u8) {
        match self {
            Self::Rounds => vars.rounds = value,
            Self::NegotiateRounds => vars.negotiate_rounds = value,
            Self::ReadbackRounds => vars.readback_rounds = value,
            Self::DebugRounds => vars.debug_rounds = value,
            Self::TuneGenerations => vars.tune_generations = value,
            Self::PrdHumanReview => vars.prd_human_review = value,

            Self::GrillRounds => vars.grill_rounds = value,
            Self::CensusPasses => vars.census_passes = value,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SubmissionMeta {
    pub quote: Vec<EventId>,
    pub reply_to: Vec<EventId>,
}

impl ParsedInput {
    #[allow(clippy::unwrap_used)] // Every remaining ParsedInput variant is conversational; the nonconversational variants are matched above.
    pub fn raw(&self) -> &str {
        match self {
            Self::Assignment { raw, .. }
            | Self::Slash { raw, .. }
            | Self::ContestPick { raw, .. }
            | Self::HumanChoices { raw, .. } => raw,
            _ => &self.conversational().unwrap().raw,
        }
    }
    pub fn conversational(&self) -> Option<&ConversationalInput> {
        match self {
            Self::Tune { input, .. }
            | Self::BassAckwardsPrd { input, .. }
            | Self::Forge { input, .. }
            | Self::Forecast { input, .. }
            | Self::Decide { input, .. }
            | Self::Negotiate { input, .. }
            | Self::BlowItUp { input, .. }
            | Self::NegativeNancy { input, .. }
            | Self::Readback { input, .. }
            | Self::Debugging { input, .. }
            | Self::Trace { input, .. }
            | Self::Rank { input, .. }
            | Self::Message { input, .. }
            | Self::Debate { input, .. }
            | Self::Judge { input, .. }
            | Self::Tournament { input, .. }
            | Self::Grill { input, .. }
            | Self::QuestionFirst { input, .. }
            | Self::Census { input, .. }
            | Self::Crosscheck { input, .. }
            | Self::Survey { input, .. }
            | Self::Probe { input, .. } => Some(input),
            _ => None,
        }
    }
    pub fn is_contest(&self) -> bool {
        matches!(
            self,
            Self::Tune { .. }
                | Self::BassAckwardsPrd { .. }
                | Self::Forge { .. }
                | Self::Forecast { .. }
                | Self::Decide { .. }
                | Self::Negotiate { .. }
                | Self::BlowItUp { .. }
                | Self::NegativeNancy { .. }
                | Self::Readback { .. }
                | Self::Debugging { .. }
                | Self::Trace { .. }
                | Self::Rank { .. }
                | Self::Debate { .. }
                | Self::Tournament { .. }
                | Self::Grill { .. }
                | Self::QuestionFirst { .. }
                | Self::Census { .. }
                | Self::Crosscheck { .. }
                | Self::Survey { .. }
                | Self::Probe { .. }
        )
    }
}

// This table is the single registration point for recognized mode verbs.
macro_rules! verbs {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Verb { $($variant),+ }
        impl Verb {
            pub const NAMES: &'static [&'static str] = &[$($name),+, "why_it_fails"];
            pub fn from_name(name: &str) -> Option<Self> {
                let name = if name == "why_it_fails" { "negative_nancy" } else { name };
                match name { $($name => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}
verbs! {
    Forge => "forge",
    Tune => "tune",
    BassAckwardsPrd => "bass_ackwards_prd",
    Forecast => "forecast",
    Decide => "decide",
    Negotiate => "negotiate",
    BlowItUp => "blow_it_up",
    NegativeNancy => "negative_nancy",
    Readback => "readback",
    Debugging => "debug",
    Trace => "trace",
    Rank => "rank",
    Debate => "debate", Tournament => "tournament", Grill => "grill",
    Census => "census", Crosscheck => "crosscheck", Survey => "survey", Probe => "probe",
    Review => "review", Reveal => "reveal", Vote => "vote", Summarize => "summarize",
}
impl Verb {
    pub fn reserved(self) -> bool {
        matches!(
            self,
            Self::Review | Self::Reveal | Self::Vote | Self::Summarize
        )
    }
}

/// Compatibility spelling for existing request consumers.
pub type SubmissionMetadata = SubmissionMeta;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TraceSource {
    Pasted { text: String },
    Quoted { event_id: EventId },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PendingHuman {
    pub contest_id: ContestId,
    pub kind: crate::ContestKind,
    pub state_version: u64,
    pub step_id: crate::StepId,
    pub prompt: String,
    pub items: Vec<String>,
    pub choices: Vec<Vec<String>>,
    pub outcome_labels: Vec<String>,
    #[serde(deserialize_with = "deserialize_human_answers")]
    pub answers: std::collections::BTreeMap<u32, String>,
}
// Internally tagged event replay buffers JSON object keys as strings. Decode
// those keys explicitly while keeping the existing numeric answer indices and
// identical wire representation; invalid and overflowing indices still fail.
fn deserialize_human_answers<'de, D>(
    deserializer: D,
) -> Result<std::collections::BTreeMap<u32, String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error as _;
    std::collections::BTreeMap::<String, String>::deserialize(deserializer)?
        .into_iter()
        .map(|(index, answer)| {
            index
                .parse::<u32>()
                .map(|index| (index, answer))
                .map_err(D::Error::custom)
        })
        .collect()
}
impl Verb {
    pub fn new_mode_kind(self) -> Option<crate::ContestKind> {
        match self {
            Self::Forge => Some(crate::ContestKind::Forge),
            Self::Tune => Some(crate::ContestKind::Tune),
            Self::BassAckwardsPrd => Some(crate::ContestKind::BassAckwardsPrd),
            Self::Forecast => Some(crate::ContestKind::Forecast),
            Self::Decide => Some(crate::ContestKind::Decide),
            Self::Negotiate => Some(crate::ContestKind::Negotiate),
            Self::BlowItUp => Some(crate::ContestKind::BlowItUp),
            Self::NegativeNancy => Some(crate::ContestKind::NegativeNancy),
            Self::Readback => Some(crate::ContestKind::Readback),
            Self::Debugging => Some(crate::ContestKind::Debugging),
            Self::Trace => Some(crate::ContestKind::Trace),
            Self::Rank => Some(crate::ContestKind::Rank),
            _ => None,
        }
    }
}
