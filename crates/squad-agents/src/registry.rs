//! Registry derived exclusively from Foundations configuration.
use crate::openrouter::{
    ChatRequest, DeadlineClass, ExecutionPolicy, ReasoningEffort as WireEffort,
};
use crate::resolver::Model;
use squad_protocol::config::{AgentConfig, ConfigError, ReasoningEffort, SquadConfig};
use squad_protocol::constants as limits;

pub const DEFAULT_MODELS: [(&str, &str); 7] = [
    ("claude", squad_protocol::config::DEFAULT_MODELS[0].1),
    ("fable", squad_protocol::config::DEFAULT_MODELS[1].1),
    ("openai", squad_protocol::config::DEFAULT_MODELS[2].1),
    ("gemini", squad_protocol::config::DEFAULT_MODELS[3].1),
    ("grok", squad_protocol::config::DEFAULT_MODELS[4].1),
    ("muse", squad_protocol::config::DEFAULT_MODELS[5].1),
    ("perplexity", squad_protocol::config::DEFAULT_MODELS[6].1),
];

#[derive(Clone, Copy, Debug)]
pub enum TaskKind {
    Reply,
    DebateTurn,
    Plan,
    Judge,
    TournamentJudge,
    RoundJudge,
    CensusJudge,
    CrosscheckJudge,
    SurveyJudge,
    ProbeJudge,
}

pub struct Registry<'a> {
    config: &'a SquadConfig,
}
impl<'a> Registry<'a> {
    pub fn new(config: &'a SquadConfig) -> Result<Self, ConfigError> {
        if !(limits::MIN_MEMBERS..=limits::MAX_MEMBERS).contains(&config.agents.len()) {
            return Err(ConfigError::MemberCount);
        }
        let mut seen = std::collections::BTreeSet::new();
        for member in &config.agents {
            if !seen.insert(&member.nick) {
                return Err(ConfigError::DuplicateNick(member.nick.to_string()));
            }
        }
        Ok(Self { config })
    }
    pub fn members(&self) -> &[AgentConfig] {
        &self.config.agents
    }
    /// Build a single-call request from the router's frozen dispatch binding.
    /// The worker, rather than the transport, admits each ordinary retry.
    pub fn work_request(
        &self,
        member: Option<&AgentConfig>,
        model: &Model,
        grant: &squad_protocol::ExecutionGrant,
    ) -> Result<ChatRequest, crate::openrouter::TransportError> {
        use squad_protocol::{ExecutorKey, WorkKind};
        if grant.work.kind.is_executor() {
            return Err(crate::openrouter::TransportError::InvalidConfiguration);
        }
        if model.id != grant.binding.model.as_str()
            || grant.work.validate().is_err()
            || !grant.owner.owns(&grant.work)
            || match &grant.owner {
                ExecutorKey::Member(nick) => member.is_none_or(|m| m.nick != *nick),
                ExecutorKey::Case(_) => member.is_some(),
            }
        {
            return Err(crate::openrouter::TransportError::InvalidModel);
        }
        let (kind, deadline) = match grant.work.kind {
            WorkKind::TuneCases => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::TuneFreeze => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::TuneExecute => (TaskKind::Reply, DeadlineClass::Executor),
            WorkKind::TuneScore => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::TuneMutate => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::BassAckwardsPrdDone => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::BassAckwardsPrdFreeze => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::BassAckwardsPrdTree => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::BassAckwardsPrdMerge => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::BassAckwardsPrdReview => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::BassAckwardsPrdRevise => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::BassAckwardsPrdMustHave => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::BassAckwardsPrdFinalize => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::BassAckwardsPrdApply => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),

            WorkKind::ForgeDraft => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::ForgeRank => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::ForgeFuse => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::ForgeJudge => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::ForecastFrame => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::ForecastEstimate => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::ForecastRevise => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::ForecastCruxes => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DecideOptions => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::DecideShortlist => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DecideCriteria => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::DecideFreeze => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DecideScore => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::DecideExplain => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::NegotiateMap => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegotiateBrief => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::NegotiatePackage => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegotiateMove => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegotiateCounter => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegotiatePlaybook => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::BlowItUpAttack => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegativeNancyAttack => (
                TaskKind::Reply,
                DeadlineClass::TournamentEntry {
                    visible_tokens: 2048,
                },
            ),
            WorkKind::BlowItUpChallenge => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::NegativeNancyRevision => (
                TaskKind::Plan,
                DeadlineClass::TournamentEntry {
                    visible_tokens: limits::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
                },
            ),
            WorkKind::BlowItUpRule => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::ReadbackInterpret => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::ReadbackDiff => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::ReadbackRewrite => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DebuggingHypothesize => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::DebuggingMerge => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DebuggingTest => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::DebuggingSelect => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DebuggingReport => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::TraceExtract => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::TraceMerge => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::TraceVerify => (TaskKind::Reply, DeadlineClass::DebateTurn),
            WorkKind::TraceAssemble => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::RankCompare => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::RankExplain => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),

            WorkKind::CensusHunt | WorkKind::CensusRate => {
                (TaskKind::Reply, DeadlineClass::DebateTurn)
            }
            WorkKind::CensusMerge | WorkKind::CensusFinal => {
                (TaskKind::CensusJudge, DeadlineClass::FinalJudge)
            }
            WorkKind::CrosscheckInventory
            | WorkKind::CrosscheckCell
            | WorkKind::CrosscheckAudit => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::CrosscheckGoal | WorkKind::CrosscheckNormalize | WorkKind::CrosscheckRule => {
                (TaskKind::CrosscheckJudge, DeadlineClass::FinalJudge)
            }
            WorkKind::SurveyExtract | WorkKind::SurveyReport => {
                (TaskKind::SurveyJudge, DeadlineClass::FinalJudge)
            }
            WorkKind::SurveyVote | WorkKind::SurveyRevote => {
                (TaskKind::Reply, DeadlineClass::Ordinary)
            }
            WorkKind::GrillQuestion | WorkKind::GrillAnswer => {
                (TaskKind::DebateTurn, DeadlineClass::DebateTurn)
            }
            WorkKind::GrillRebuild => (TaskKind::Plan, DeadlineClass::DebateTurn),
            WorkKind::Reply => (TaskKind::Reply, DeadlineClass::Ordinary),
            WorkKind::ProbeExplain | WorkKind::ProbeCheck | WorkKind::ProbePredict => {
                (TaskKind::Plan, DeadlineClass::DebateTurn)
            }
            WorkKind::ProbeReport => (TaskKind::ProbeJudge, DeadlineClass::FinalJudge),
            WorkKind::DebateTurn => (TaskKind::DebateTurn, DeadlineClass::DebateTurn),
            WorkKind::Judge => (TaskKind::Judge, DeadlineClass::FinalJudge),
            WorkKind::JudgeTournament => {
                (TaskKind::TournamentJudge, DeadlineClass::TournamentJudge)
            }
            WorkKind::JudgeRound => (TaskKind::RoundJudge, DeadlineClass::RoundJudge),
        };
        let mut request = self.request(member, model, kind)?;
        // The fixed-effort judges ignore whatever the binding says.
        request.reasoning_effort = match kind {
            TaskKind::CensusJudge
            | TaskKind::CrosscheckJudge
            | TaskKind::SurveyJudge
            | TaskKind::ProbeJudge => match limits::NEW_MODE_JUDGE_REASONING_EFFORT {
                ReasoningEffort::Low => WireEffort::Low,
                ReasoningEffort::Medium => WireEffort::Medium,
                ReasoningEffort::High => WireEffort::High,
            },
            TaskKind::RoundJudge => WireEffort::Low,
            _ => grant.binding.effort,
        };
        request.visible_ceiling = grant
            .work
            .max_output_tokens
            .unwrap_or(request.visible_ceiling);
        if let Some(visible) = grant.work.kind.new_mode_visible_tokens() {
            request.visible_ceiling = grant.work.max_output_tokens.unwrap_or(visible);
        }
        request.policy = ExecutionPolicy::SingleAttempt(deadline);
        request.body()?;
        Ok(request)
    }
    /// Builds the transport request with the startup-pinned concrete identity.
    /// Context assembly supplies messages and strict schemas afterwards.
    pub fn request(
        &self,
        member: Option<&AgentConfig>,
        model: &Model,
        kind: TaskKind,
    ) -> Result<ChatRequest, crate::openrouter::TransportError> {
        let (effort, explicit, visible, policy) = match kind {
            TaskKind::Reply | TaskKind::DebateTurn | TaskKind::Plan => {
                let effort = member
                    .and_then(|m| m.reasoning_effort)
                    .unwrap_or(self.config.defaults.reasoning_effort);
                let explicit = member.is_some_and(|m| m.reasoning_effort.is_some())
                    || self.config.defaults.reasoning_effort_explicit;
                let (visible, policy) = match kind {
                    TaskKind::Reply => {
                        (limits::REPLY_VISIBLE_TOKENS, ExecutionPolicy::OrdinaryReply)
                    }
                    TaskKind::Plan => (
                        limits::PLAN_VISIBLE_TOKENS,
                        ExecutionPolicy::SingleAttempt(DeadlineClass::DebateTurn),
                    ),
                    _ => (
                        limits::DEBATE_TURN_VISIBLE_TOKENS,
                        ExecutionPolicy::SingleAttempt(DeadlineClass::DebateTurn),
                    ),
                };
                (effort, explicit, visible, policy)
            }
            TaskKind::RoundJudge => (
                ReasoningEffort::Low,
                false,
                limits::ROUND_JUDGE_VISIBLE_TOKENS,
                ExecutionPolicy::SingleAttempt(DeadlineClass::RoundJudge),
            ),
            TaskKind::CensusJudge
            | TaskKind::CrosscheckJudge
            | TaskKind::SurveyJudge
            | TaskKind::ProbeJudge => (
                squad_protocol::constants::NEW_MODE_JUDGE_REASONING_EFFORT,
                false,
                squad_protocol::constants::NEW_MODE_JUDGE_VISIBLE_TOKENS,
                ExecutionPolicy::SingleAttempt(DeadlineClass::FinalJudge),
            ),
            TaskKind::Judge | TaskKind::TournamentJudge => (
                self.config.judge.reasoning_effort,
                self.config.judge.reasoning_effort_explicit,
                limits::FINAL_JUDGE_VISIBLE_TOKENS,
                ExecutionPolicy::SingleAttempt(if matches!(kind, TaskKind::TournamentJudge) {
                    DeadlineClass::TournamentJudge
                } else {
                    DeadlineClass::FinalJudge
                }),
            ),
        };
        let effort = if explicit || !model.supports_reasoning() {
            effort
        } else {
            squad_protocol::constants::fundable_effort(effort, model.output_limit)
        };
        let request = ChatRequest {
            model: model.id.clone(),
            messages: Vec::new(),
            visible_ceiling: visible,
            published_output_limit: model.output_limit,
            supports_reasoning: model.supports_reasoning(),
            supports_structured_output: model.supports_structured_output(),
            reasoning_effort: match effort {
                ReasoningEffort::Low => WireEffort::Low,
                ReasoningEffort::Medium => WireEffort::Medium,
                ReasoningEffort::High => WireEffort::High,
            },
            reasoning_explicit: explicit,
            response_format: None,
            policy,
        };
        request.body()?;
        Ok(request)
    }
}
