//! Contest-end guidance and fresh-context follow-ups. The room still owns admission.
use crate::{
    app::App,
    save::{self, SaveJob, SavedResult},
    session::LifecycleStatus,
    widgets::menu::{Choice, Menu, OptionRow},
};
use crossterm::event::{Event, KeyCode, KeyEventKind};
use squad_protocol::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

const ERROR_DETAILS_KEY: char = 'e';

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Action {
    Read,
    ErrorDetails,
    BlowUp,
    Nancy,
    Grill,
    Patch,
    Forge,
    Prd,
    Rematch,
    Ask,
    Models,
    ChangeJudge,
    CheckKey,
    Save,
    Leave,
    Back,
    FreshChain,
    ChainFolder,
    EditPlan,
}
impl Action {
    pub fn icon(self) -> &'static str {
        match self {
            Self::FreshChain | Self::ChainFolder | Self::EditPlan => "▤",
            Self::Read | Self::ErrorDetails => "▤",
            Self::BlowUp => "💣",
            Self::Nancy => "!",
            Self::Grill => "♨",
            Self::Patch => "✎",
            Self::Forge => "⚒",
            Self::Prd => "▤",
            Self::Rematch => "↻",
            Self::Ask => "?",
            Self::Models | Self::ChangeJudge | Self::CheckKey => "⚙",
            Self::Save => "↓",
            Self::Leave => "→",
            Self::Back => "←",
        }
    }
    pub fn suffix(self) -> &'static str {
        match self {
            Self::BlowUp => "blown-up",
            Self::Nancy => "nancy",
            Self::Patch => "patched",
            Self::Grill => "grilled",
            Self::Forge => "forged",
            Self::Prd => "prd",
            Self::Ask => "chat",
            _ => "rematch",
        }
    }
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ResultPlan {
    #[serde(default)]
    pub chain: Option<crate::plan_chain::PlanChain>,
    #[serde(default)]
    pub repeat: Option<SavedFollowup>,
    pub id: ContestId,
    pub kind: ContestKind,
    pub question: String,
    pub rematch_prompt: String,
    pub rematch_command: Option<String>,
    pub plan: Option<String>,
    pub action: Option<Action>,
    pub champion: Option<String>,
    pub members: Vec<String>,
    pub saved: Option<SavedResult>,
    pub root: Option<PathBuf>,
    pub findings: Option<String>,
    pub status: LifecycleStatus,
    pub error: Option<String>,
    pub can_save: bool,
}
#[derive(Clone)]
pub(crate) struct QuotedStage {
    pub request_id: EventId,
    pub source: SavedFollowup,
    pub authority: Option<FollowupQuoteAuthority>,
}

#[derive(Default)]
pub struct NowWhat {
    pub chain_limits: crate::chain_limit_recovery::State,
    pub failure_progress: crate::stage_failure_progress::FailureProgress,
    pub prd_recovery: crate::followup_recovery::PrdRecoveryState,
    pub chains: BTreeMap<EventId, crate::plan_chain::PlanChain>,
    pub chain_path: Option<PathBuf>,
    pub chain_error: Option<String>,
    pub blocked_action: Option<Action>,
    pub overrides: Option<crate::followup_recovery::Overrides>,
    pub unavailable_actions: BTreeMap<Action, String>,
    pub menu: Option<Menu<Action>>,
    pub resume_reminder: Option<(ContestId, String)>,
    pub result: Option<ResultPlan>,
    pub seen: BTreeSet<(ContestId, u64)>,
    pub saved: BTreeMap<ContestId, SavedResult>,
    pub lineage: Option<(ResultPlan, Action)>,
    pub pending_request: Option<Request>,
    pub confirmation: Option<Action>,
    pub quote_pending: bool,
    pub quoted_cost: Option<DebateEstimate>,
    pub(crate) quoted_stage: Option<QuotedStage>,
    pub saving: bool,
    pub reading: bool,
    pub read_scroll: usize,
    pub reader_height: usize,
    pub reading_details: bool,
    pub result_scroll: usize,
    pub details_scroll: usize,
    pub reader_details: Option<String>,
    pub reader_markdown: Option<crate::markdown::MarkdownRenderer>,
    /// Original bytes and their human projection; rebuilt only when the saved file changes.
    pub reader_source: Option<(String, String)>,
    pub return_to_start: bool,
    pub pending_reply: Option<(MessageId, EventId)>,
    pub retry_save: Option<(ContestId, SaveJob)>,
    pub retry_save_requested: bool,
}
/// One ordered chain table owns both the breadcrumb position and the Enter default.
/// Recovery overrides this only when the latest attempt or its save failed.
fn chain_next(result: &ResultPlan, open_findings: bool) -> (usize, Action) {
    const STEPS: [(&str, Action, Action); 5] = [
        ("plan", Action::BlowUp, Action::BlowUp),
        ("attack", Action::Nancy, Action::Patch),
        ("patched plan", Action::Nancy, Action::Nancy),
        ("nancy", Action::Prd, Action::Prd),
        ("PRD", Action::Read, Action::Read),
    ];
    let current = match (result.action, result.kind) {
        (Some(Action::Prd), _) | (_, ContestKind::BassAckwardsPrd) => 4,
        (Some(Action::Nancy), _) | (_, ContestKind::NegativeNancy) => 3,
        (Some(Action::Patch), _) => 2,
        (Some(Action::BlowUp), _) | (_, ContestKind::BlowItUp) => 1,
        _ => 0,
    };
    let current = result.chain.as_ref().map_or(current, |chain| {
        STEPS
            .iter()
            .enumerate()
            .filter(|(_, (label, _, _))| chain.files.iter().any(|file| file.label == *label))
            .map(|(index, _)| index)
            .fold(current, usize::max)
    });
    let (_, closed, open) = STEPS[current];
    let next = if current == 4 && result.saved.is_none() {
        Action::Leave
    } else if open_findings {
        open
    } else {
        closed
    };
    (current, next)
}

fn review_first_result(result: &ResultPlan) -> bool {
    result.action.is_none()
        && matches!(
            result.kind,
            ContestKind::Forecast
                | ContestKind::Negotiate
                | ContestKind::Decide
                | ContestKind::Rank
                | ContestKind::Survey
                | ContestKind::Probe
                | ContestKind::Crosscheck
                | ContestKind::Census
                | ContestKind::Readback
                | ContestKind::Tune
                | ContestKind::Debugging
                | ContestKind::Trace
        )
}

/// Both startup and result menus use the persisted guidance preference.
pub fn expert_mode(app: &App) -> bool {
    !app.guided_menus_enabled()
}

fn row(
    key: char,
    label: &str,
    description: &str,
    price: Option<String>,
    action: Action,
) -> OptionRow<Action> {
    OptionRow {
        key,
        label: label.into(),
        compact_label: Some(
            match action {
                _ if label.starts_with("Retry") => label,
                _ if label.starts_with("Write PRD") => label,
                Action::EditPlan => "Edit the plan or question",
                Action::FreshChain => "Start a fresh chain from this result",
                Action::ChainFolder => "Open the file's folder path",
                Action::Read if label == "Read the PRD" => "Read the PRD",
                Action::Read => "Read the result",
                Action::ErrorDetails => "Read full error",
                Action::BlowUp => "low it up",
                Action::Nancy => "ancy",
                Action::Patch => "atch",
                Action::Grill => "rill",
                Action::Forge => "orge",
                Action::Prd => {
                    if label.starts_with("Revise") {
                        "Revise PRD"
                    } else {
                        "rite PRD"
                    }
                }
                Action::Rematch => {
                    if label == "Blow it up again" {
                        "Blow it up again"
                    } else {
                        "ematch"
                    }
                }
                Action::Ask => "sk",
                Action::Models => "odels",
                Action::ChangeJudge => "Change the judge",
                Action::CheckKey => "Check key",
                Action::Save => "ave",
                Action::Leave => "Back to the room",
                Action::Back => "back",
            }
            .into(),
        ),
        description: description.into(),
        price: price.or_else(|| {
            matches!(
                action,
                Action::Read | Action::ErrorDetails | Action::Save | Action::Leave | Action::Back
            )
            .then(|| "free".into())
        }),
        action,
    }
}
pub(crate) fn display_member(nick: &str) -> String {
    match nick {
        "openai" => return "OpenAI".into(),
        "gemma_26b" => return "Gemma 26B".into(),
        _ => {}
    }
    nick.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
/// Conservative catalog ceiling; admission freezes the authoritative reservation.
pub fn price_preview(app: &App, action: Action, bytes: usize) -> String {
    price_for_targets(app, action, bytes, None, None)
}
fn price_for_targets(
    app: &App,
    action: Action,
    bytes: usize,
    targets: Option<&[MemberNick]>,
    leader: Option<&MemberNick>,
) -> String {
    let _ = bytes;
    match crate::followup_prices::preview(app, action, targets, leader) {
        Some(0.) => "free".into(),
        Some(_) => "priced when you start".into(),
        None => "quote at start".into(),
    }
}
fn result_price_preview(app: &App, result: &ResultPlan, action: Action) -> String {
    if matches!(
        action,
        Action::BlowUp | Action::Nancy | Action::Prd | Action::Forge
    ) {
        return if app.free_room() {
            "free"
        } else {
            "quote at start"
        }
        .into();
    }
    if let Ok((source, content)) = app.followup_preview(result, action) {
        price_for_targets(
            app,
            action,
            content.material(source.mode, source.summary).len(),
            Some(&source.participants),
            source.leader.as_ref(),
        )
    } else {
        price_preview(
            app,
            action,
            result
                .chain
                .as_ref()
                .map(|c| c.material().len())
                .unwrap_or_else(|| result.saved.as_ref().map_or(0, |s| s.markdown.len())),
        )
    }
}
/// Startup and result actions use the same engine step ceiling.
/// Core admission still computes the authoritative forecast and hard reservation.
pub fn mode_price_preview(app: &App, mode: &str, bytes: usize) -> String {
    let action = match mode.trim_start_matches('$') {
        "blow_it_up" => Action::BlowUp,
        "negative_nancy" | "why_it_fails" => Action::Nancy,
        "forge" => Action::Forge,
        "bass_ackwards_prd" => Action::Prd,
        _ => Action::Rematch,
    };
    price_preview(app, action, bytes)
}
impl App {
    /// A restored result may own the screen only while it represents the newest
    /// admitted user work. Scripted modes can start without a UserMessage event;
    /// their first state must follow the latest ordinary question. Later state
    /// updates cannot reclaim the screen from a newer question.
    fn result_matches_latest_user(&self, id: ContestId) -> bool {
        use crate::widgets::contest_status::{event_contest_id, is_contest_control};
        let events = &self.session.snapshot.events;
        let Some((latest, message)) = events.iter().enumerate().rev().find_map(|(i, event)| {
            let EnvelopePayload::UserMessage(message) = &event.content else {
                return None;
            };
            (!is_contest_control(message.input.text.as_str())).then_some((i, message))
        }) else {
            return true;
        };
        let expected = id.to_string();
        if message
            .contest_id
            .is_some_and(|id| id.to_string() == expected)
            || message
                .debate_id
                .is_some_and(|id| id.to_string() == expected)
            || message.case_id.is_some_and(|id| id.to_string() == expected)
            || message.input.message_id.to_string() == expected
        {
            return true;
        }
        events
            .iter()
            .position(|event| event_contest_id(&event.content) == Some(id))
            .is_some_and(|first| first > latest)
    }
    /// Called after committed feed reduction, also on resume. Exactly once per contest.
    pub fn prepare_now_what(&mut self) -> Option<(ContestId, SaveJob)> {
        // Consume results only after the complete atomic commit reaches the UI.
        let partial_commit = self
            .session
            .snapshot
            .events
            .last()
            .is_some_and(|event| event.commit.commit_index + 1 < event.commit.commit_size);
        if partial_commit {
            return None;
        }
        self.retire_prd_stage_admissions();
        if self.awaiting_ack || self.now_what.saving || self.session.active_contest() {
            return None;
        }
        if self.now_what.retry_save_requested {
            self.now_what.retry_save_requested = false;
            if let Some(job) = self.now_what.retry_save.clone() {
                self.now_what.saving = true;
                self.rebuild_now_what();
                return Some(job);
            }
        }
        if self.now_what.pending_reply.is_some() {
            return self.prepare_reply_result();
        }
        let lifecycle = self.session.latest_lifecycle()?;
        let version = self
            .session
            .contests
            .get(&lifecycle.id)
            .and_then(|v| v.state.as_ref())
            .map_or(0, |s| crate::widgets::contest_status::identity(s).1);
        if lifecycle.status == LifecycleStatus::Superseded {
            self.now_what.seen.insert((lifecycle.id, version));
            return None;
        }
        if !lifecycle.status.is_terminal() || self.now_what.seen.contains(&(lifecycle.id, version))
        {
            return None;
        }
        // A cancelled admission has no result to recover or export. Use durable
        // preflight results so replay and live reduction make the same decision.
        let cancelled_admission = self
            .session
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(|event| match &event.content {
                EnvelopePayload::ContestPreflightResult(p) if p.contest_id == lifecycle.id => {
                    Some(p.status == PreflightStatus::Cancelled)
                }
                EnvelopePayload::DebatePreflightResult(p)
                    if p.debate_id.to_string() == lifecycle.id.to_string() =>
                {
                    Some(p.status == PreflightStatus::Cancelled)
                }
                _ => None,
            })
            .unwrap_or(false);
        let admitted_work = self
            .session
            .snapshot
            .events
            .iter()
            .any(|event| match &event.content {
                EnvelopePayload::WorkState(work) => {
                    work.contest_id == Some(lifecycle.id) || work.debate_id == Some(lifecycle.id)
                }
                EnvelopePayload::TournamentEntry(entry) => entry.contest_id == lifecycle.id,
                EnvelopePayload::DebateTurn(turn) => turn.debate_id == lifecycle.id,
                _ => false,
            });
        if cancelled_admission
            && !admitted_work
            && matches!(
                lifecycle.status,
                LifecycleStatus::Stopped | LifecycleStatus::Cancelled
            )
        {
            self.now_what.seen.insert((lifecycle.id, version));
            self.composed.dismiss_outcome(Some(lifecycle.id));
            let cancellation_seq =
                self.session
                    .snapshot
                    .events
                    .iter()
                    .rev()
                    .find_map(|event| match &event.content {
                        EnvelopePayload::ContestPreflightResult(p)
                            if p.contest_id == lifecycle.id
                                && p.status == PreflightStatus::Cancelled =>
                        {
                            Some(event.commit.seq)
                        }
                        EnvelopePayload::DebatePreflightResult(p)
                            if p.debate_id == lifecycle.id
                                && p.status == PreflightStatus::Cancelled =>
                        {
                            Some(event.commit.seq)
                        }
                        _ => None,
                    });
            let newer_message = self
                .session
                .snapshot
                .events
                .iter()
                .rev()
                .find(|event| matches!(event.content, EnvelopePayload::UserMessage(_)))
                .is_some_and(|event| cancellation_seq.is_some_and(|seq| event.commit.seq > seq));
            if !newer_message {
                let input = self
                    .session
                    .snapshot
                    .cancelled_admissions
                    .get(&lifecycle.id)
                    .cloned()
                    .or_else(|| {
                        self.session.snapshot.events.iter().rev().find_map(|event| {
                            match &event.content {
                                EnvelopePayload::UserMessage(message)
                                    if message.contest_id == Some(lifecycle.id)
                                        || message.debate_id == Some(lifecycle.id) =>
                                {
                                    Some(message.input.clone())
                                }
                                _ => None,
                            }
                        })
                    });
                if let Some(input) = input {
                    if self.input.text().is_empty() {
                        self.quotes.ids = input.quote.unwrap_or_default();
                        self.quotes.reply_to = input.reply_to.unwrap_or_default();
                    }
                    self.restore_cancelled_admission(Some(input.text.as_str()));
                }
            }
            return None;
        }
        if !self.result_matches_latest_user(lifecycle.id) {
            self.now_what.seen.insert((lifecycle.id, version));
            return None;
        }
        if self.now_what.seen.iter().any(|(id, _)| *id == lifecycle.id) {
            self.now_what.saved.remove(&lifecycle.id);
        }
        self.now_what.seen.insert((lifecycle.id, version));
        self.guided.admission_origin = None;
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let job = save::plan(&self.session, None, None, EventId::new(), cwd).map(|mut job| {
            job.meta.session_id.clone_from(&self.session_id);
            job
        });
        let champion = self
            .session
            .tournaments
            .get(&lifecycle.id)
            .and_then(|v| v.champion.clone())
            .or_else(|| {
                self.session
                    .contests
                    .get(&lifecycle.id)?
                    .verdict
                    .as_ref()
                    .map(|v| v.verdict.verdict.winner.to_string())
            })
            .or_else(|| self.now_what.lineage.as_ref()?.0.champion.clone());
        let members = self
            .session
            .tournaments
            .get(&lifecycle.id)
            .map(|v| v.entrants.iter().map(|e| e.nick.clone()).collect())
            .or_else(|| {
                self.session
                    .debates
                    .get(&lifecycle.id)
                    .map(|v| v.state.debaters.iter().map(ToString::to_string).collect())
            })
            .or_else(|| {
                self.session
                    .contests
                    .get(&lifecycle.id)?
                    .setup
                    .as_ref()
                    .map(|s| s.participants.iter().map(ToString::to_string).collect())
            })
            .unwrap_or_else(|| {
                self.session
                    .snapshot
                    .context
                    .roster
                    .iter()
                    .map(ToString::to_string)
                    .collect()
            });
        let (root, findings, question) = if let Some((prior, _)) = &self.now_what.lineage {
            (
                prior
                    .root
                    .clone()
                    .or_else(|| prior.saved.as_ref().map(|s| s.path.clone())),
                prior.findings.clone(),
                prior.question.clone(),
            )
        } else {
            (
                None,
                None,
                job.as_ref().map(|j| j.prompt.clone()).unwrap_or_else(|_| {
                    self.session
                        .snapshot
                        .events
                        .iter()
                        .find_map(|e| match &e.content {
                            EnvelopePayload::UserMessage(m)
                                if m.contest_id == Some(lifecycle.id) =>
                            {
                                Some(m.input.text.to_string())
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| lifecycle.kind.as_str().into())
                }),
            )
        };
        let rematch_command = self
            .session
            .snapshot
            .events
            .iter()
            .find_map(|e| match &e.content {
                EnvelopePayload::UserMessage(m)
                    if m.contest_id == Some(lifecycle.id)
                        && m.input.quote.as_ref().is_none_or(Vec::is_empty)
                        && m.input.reply_to.as_ref().is_none_or(Vec::is_empty) =>
                {
                    Some(m.input.text.to_string())
                }
                _ => None,
            });
        let rematch_prompt = job
            .as_ref()
            .map(|j| j.prompt.clone())
            .unwrap_or_else(|_| question.clone());
        let plan = self.now_what.lineage.as_ref().and_then(|(prior, action)| {
            if matches!(action, Action::BlowUp | Action::Nancy) {
                prior.saved.as_ref().map(|s| s.markdown.clone())
            } else {
                prior
                    .plan
                    .clone()
                    .or_else(|| prior.saved.as_ref().map(|s| s.markdown.clone()))
            }
        });
        let action = self.now_what.lineage.as_ref().map(|(_, a)| *a);
        self.now_what.result = Some(ResultPlan {
            chain: self
                .now_what
                .lineage
                .as_ref()
                .and_then(|(p, _)| p.chain.clone()),
            // Read the committed admission, including a fitting recovery variant.
            // A volatile pending request may name the original rejected variant.
            repeat: self
                .session
                .snapshot
                .events
                .iter()
                .rev()
                .find_map(|event| {
                    let EnvelopePayload::UserMessage(message) = &event.content else {
                        return None;
                    };
                    if message.contest_id != Some(lifecycle.id) {
                        return None;
                    }
                    message
                        .input
                        .text
                        .as_str()
                        .strip_prefix(SAVED_FOLLOWUP_PREFIX)
                        .and_then(|raw| serde_json::from_str(raw).ok())
                })
                .or_else(|| {
                    (lifecycle.kind == ContestKind::BassAckwardsPrd)
                        .then(|| {
                            crate::followup_sources::prd_setup_source(
                                &self.session.snapshot.events,
                                lifecycle.id,
                                false,
                            )
                        })
                        .flatten()
                })
                .or_else(|| {
                    self.now_what.pending_request.as_ref().and_then(|r| {
                        if let Request::FollowupStart { source, .. }
                        | Request::FollowupApprove { source, .. } = r
                        {
                            Some(source.clone())
                        } else {
                            None
                        }
                    })
                })
                .or_else(|| {
                    (lifecycle.kind == ContestKind::BassAckwardsPrd)
                        .then(|| self.now_what.prd_recovery.source.clone())
                        .flatten()
                })
                .or_else(|| {
                    (lifecycle.kind == ContestKind::BassAckwardsPrd)
                        .then(|| {
                            crate::followup_sources::prd_setup_source(
                                &self.session.snapshot.events,
                                lifecycle.id,
                                true,
                            )
                        })
                        .flatten()
                }),
            id: lifecycle.id,
            kind: lifecycle.kind,
            question,
            rematch_prompt,
            rematch_command,
            plan,
            action,
            champion,
            members,
            saved: self.now_what.saved.get(&lifecycle.id).cloned(),
            root,
            findings,
            status: lifecycle.status,
            error: None,
            can_save: job.is_ok(),
        });
        self.refresh_chain_references();
        if let Some(saved) = self.now_what.result.as_ref().unwrap().saved.clone() {
            self.rebuild_now_what();
            self.finish_now_what_save(lifecycle.id, Ok(saved));
            return None;
        }
        match job {
            Ok(mut job) => {
                if let Some((prior, action)) = self.now_what.lineage.take()
                    && let Some(path) = prior
                        .root
                        .as_ref()
                        .or_else(|| prior.saved.as_ref().map(|s| &s.path))
                {
                    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                    let suffix = if lifecycle.kind == ContestKind::BassAckwardsPrd {
                        "prd"
                    } else {
                        action.suffix()
                    };
                    let partial = matches!(
                        job.source,
                        crate::save::SaveSource::Partial { .. }
                            | crate::save::SaveSource::PartialText(_)
                    );
                    let mut next = path.with_file_name(format!(
                        "{stem}-{}{suffix}.md",
                        if partial { "partial-" } else { "" }
                    ));
                    if next.exists() {
                        next = crate::actions::next_export_path(&next);
                    }
                    job.explicit = Some(next);
                }
                self.now_what.retry_save = Some((lifecycle.id, job.clone()));
                self.now_what.saving = true;
                if let Err(error) = self.persist_plan_chains() {
                    self.notice = Some(error);
                }
                self.rebuild_now_what();
                Some((lifecycle.id, job))
            }
            Err(message) => {
                self.now_what.result.as_mut().unwrap().error = Some(message);
                self.rebuild_now_what();
                None
            }
        }
    }
    fn prepare_reply_result(&mut self) -> Option<(ContestId, SaveJob)> {
        let (message, trigger) = self.now_what.pending_reply?;
        let mut work = BTreeMap::new();
        for event in &self.session.snapshot.events {
            if let EnvelopePayload::WorkState(w) = &event.content
                && w.trigger_event_id == trigger
            {
                work.insert(w.work_id, w.status.clone());
            }
        }
        for event in &self.session.snapshot.events {
            if let EnvelopePayload::SystemNotice(notice) = &event.content
                && notice.code.as_str() == "MODEL_FAILOVER"
                && let Some(replaced) = notice.work_id
            {
                work.remove(&replaced);
            }
        }
        if work.is_empty()
            || work
                .values()
                .any(|s| matches!(s, WorkStatus::Queued | WorkStatus::Running))
        {
            return None;
        }
        let (prior, action) = self.now_what.lineage.take()?;
        let text = self
            .session
            .snapshot
            .context
            .records
            .iter()
            .filter(|r| {
                r.in_reply_to_message_id == Some(message) && matches!(r.author, Actor::Member(_))
            })
            .map(|r| r.content.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        self.now_what.pending_reply = None;
        let id: ContestId = message.to_string().parse().expect("same UUID");
        let status = if !work.values().all(|s| *s == WorkStatus::Completed) {
            if work.values().all(|s| *s == WorkStatus::Cancelled) {
                LifecycleStatus::Cancelled
            } else {
                LifecycleStatus::Failed
            }
        } else {
            LifecycleStatus::Complete
        };
        let mut result = prior.clone();
        result.id = id;
        result.saved = None;
        result.action = Some(action);
        if action == Action::Patch {
            result.plan = Some(text.clone());
            if let Some(member) =
                self.session
                    .snapshot
                    .events
                    .iter()
                    .rev()
                    .find_map(|event| match &event.content {
                        EnvelopePayload::WorkState(state) if work.contains_key(&state.work_id) => {
                            match &state.target {
                                Target::Member(nick) => Some(nick.to_string()),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
            {
                result.champion = Some(member);
            }
        }
        result.status = status;
        result.can_save = !text.is_empty();
        self.now_what.result = Some(result);
        if text.is_empty() {
            if let Err(error) = self.persist_plan_chains() {
                self.notice = Some(error);
            }
            self.rebuild_now_what();
            return None;
        }
        let path = prior
            .root
            .as_ref()
            .or_else(|| prior.saved.as_ref().map(|s| &s.path))?;
        let mut next = path.with_file_name(format!(
            "{}-{}.md",
            path.file_stem().unwrap_or_default().to_string_lossy(),
            action.suffix()
        ));
        if next.exists() {
            next = crate::actions::next_export_path(&next);
        }
        let job = SaveJob {
            request_id: EventId::new(),
            source: save::SaveSource::Text(if action == Action::Patch {
                crate::plan_chain::patch_document(&text, prior.chain.as_ref())
            } else {
                text
            }),
            mode: "message".into(),
            kind: None,
            prompt: prior.question,
            cwd: path.parent()?.to_path_buf(),
            explicit: Some(next),
            meta: Default::default(),
        };
        self.now_what.retry_save = Some((id, job.clone()));
        self.now_what.saving = true;
        if let Err(error) = self.persist_plan_chains() {
            self.notice = Some(error);
        }
        self.rebuild_now_what();
        Some((id, job))
    }
    pub fn finish_now_what_save(&mut self, id: ContestId, saved: Result<SavedResult, String>) {
        let nancy_finished = self
            .session
            .contests
            .get(&id)
            .and_then(|view| match &view.state {
                Some(ContestState::NegativeNancy(state)) => state.finished.clone(),
                _ => None,
            });
        let artifacts = self.session.contests.get(&id).map(|v| &v.artifacts);
        let blow_report = artifacts.and_then(|a| {
            a.values().find_map(|a| {
                serde_json::from_value::<blow_it_up::BlowItUpReport>(a.body.clone()?).ok()
            })
        });
        let nancy_report = artifacts
            .and_then(|a| {
                a.values().find_map(|a| {
                    serde_json::from_value::<negative_nancy::NegativeNancyReport>(a.body.clone()?)
                        .ok()
                })
            })
            .filter(|report| {
                nancy_finished.as_ref().is_none_or(|finished| {
                    report.finished.revised_plan == finished.revised_plan
                        && report.finished.surviving_reasons == finished.surviving_reasons
                })
            });
        let visible = self.now_what.menu.is_some();
        let guided_screen = self.guided.screen.clone();
        self.now_what.saving = false;
        if self
            .notice
            .as_deref()
            .is_some_and(|n| n.starts_with("Saving result… wait for the saved files"))
        {
            self.notice = None;
        }
        if let Some(result) = &mut self.now_what.result
            && result.id == id
        {
            match saved {
                Ok(saved) => {
                    self.now_what.retry_save = None;
                    self.now_what.pending_request = None;
                    self.now_what.overrides = None;
                    self.now_what.unavailable_actions.clear();
                    if result.root.is_none() {
                        result.root = Some(saved.path.clone());
                    }
                    let attack_result = (result.kind == ContestKind::BlowItUp
                        || result.kind.as_str() == "negative_nancy")
                        && !matches!(result.action, Some(Action::Ask | Action::Patch));
                    if attack_result {
                        result.findings = None;
                    }
                    if attack_result
                        && (matches!(result.kind, ContestKind::BlowItUp)
                            && self.session.contests.get(&id).is_some_and(|v| {
                                v.artifacts.values().any(|a| {
                                    a.body
                                        .as_ref()
                                        .and_then(|b| {
                                            serde_json::from_value::<blow_it_up::BlowItUpReport>(
                                                b.clone(),
                                            )
                                            .ok()
                                        })
                                        .is_some_and(|r| !r.findings.is_empty())
                                })
                            }))
                    {
                        result.findings = Some(saved.markdown.clone());
                    }
                    if attack_result && let Some(finished) = nancy_finished {
                        result.plan = Some(finished.revised_plan);
                        result.findings = (!finished.surviving_reasons.is_empty()).then(|| {
                            serde_json::to_string_pretty(&finished.surviving_reasons)
                                .expect("serializable Nancy findings")
                        });
                    }
                    self.now_what.saved.insert(id, saved.clone());
                    result.saved = Some(saved);
                    result.error = None;
                    let new_plan = !attack_result && result.action != Some(Action::Ask);
                    if result.plan.is_none() || (new_plan && result.action != Some(Action::Patch)) {
                        result.plan = result.saved.as_ref().map(|s| s.markdown.clone());
                    }
                    if new_plan {
                        result.findings = None;
                    }
                    crate::plan_chain::record(result, blow_report, nancy_report);
                }
                Err(message) => result.error = Some(message),
            }
        }
        self.refresh_chain_references();
        if let Err(message) = self.persist_plan_chains()
            && let Some(result) = &mut self.now_what.result
        {
            result.error = Some(message);
        }
        self.rebuild_now_what();
        if !visible {
            self.now_what.menu = None;
            self.guided.screen = guided_screen;
        }
    }
    /// Restore a persisted menu only after receiving the authoritative room snapshot.
    /// Explicitly opening a historical saved plan still uses rebuild_now_what.
    pub fn restore_now_what(&mut self) {
        self.retire_prd_stage_admissions();
        // A reply result uses its submitted message identity, not the prior contest.
        // Keep save work queued for the normal event loop after restoring its menu.
        if self.now_what.pending_reply.is_some()
            && !self.session.active_contest()
            && self.prepare_reply_result().is_some()
        {
            self.now_what.saving = false;
            self.now_what.retry_save_requested = true;
        }
        if self.now_what.lineage.is_none()
            && !self.session.active_contest()
            && self
                .now_what
                .result
                .as_ref()
                .is_some_and(|result| self.result_matches_latest_user(result.id))
        {
            let result = self.now_what.result.as_ref().expect("restored result");
            self.now_what.resume_reminder = Some((
                result.id,
                format!(
                    "Resumed: {} {}",
                    result.action.map_or("Step", |a| match a {
                        Action::Patch => "Patch",
                        Action::Ask => "Champion reply",
                        _ => "Step",
                    }),
                    if matches!(
                        result.status,
                        LifecycleStatus::Failed | LifecycleStatus::Cancelled
                    ) {
                        "failed; your saved plan is kept."
                    } else {
                        "finished; choose the next step."
                    }
                ),
            ));
            self.rebuild_now_what();
        } else {
            self.now_what.menu = None;
            self.dirty = true;
        }
    }
    /// An unchanged attempt cannot repair configuration failures. Derive this from
    /// committed errors so restored result menus make the same recommendation.
    fn deterministic_result_recovery(&self, result: &ResultPlan) -> Option<(Action, &'static str)> {
        let terminal_reason = self
            .session
            .contests
            .get(&result.id)
            .and_then(|view| view.state.as_ref())
            .and_then(|state| serde_json::to_value(state).ok())
            .and_then(|state| state["state"]["terminalReason"].as_str().map(str::to_owned));
        let errors = self
            .session
            .contest_work_errors(result.id)
            .chain(
                self.session
                    .error_payload
                    .iter()
                    .filter(|error| error.contest_id == Some(result.id)),
            )
            .collect::<Vec<_>>();
        if errors.iter().any(|error| {
            matches!(error.provider_status, Some(401 | 403))
                || error.code == ErrorCode::CREDENTIALS_MISSING
        }) || terminal_reason.as_deref() == Some("CREDENTIALS_MISSING")
        {
            return Some((
                Action::CheckKey,
                "The key was rejected. Check and correct it before retrying.",
            ));
        }
        // A fresh PRD quote can repair stage bounds and choose a checked free
        // judge. Reopening models alone must not become the restored default.
        if result.kind == ContestKind::BassAckwardsPrd {
            return None;
        }
        if terminal_reason.as_deref() == Some("MODEL_UNAVAILABLE")
            || errors
                .iter()
                .any(|error| error.code == ErrorCode::MODEL_UNAVAILABLE)
        {
            return Some((
                Action::Models,
                "No eligible judge/model is available. Choose working models before retrying.",
            ));
        }
        if terminal_reason.as_deref() == Some("CONTEXT_TOO_LARGE")
            || errors
                .iter()
                .any(|error| error.code == ErrorCode::CONTEXT_TOO_LARGE)
        {
            return Some((
                Action::Models,
                "The context does not fit. Choose larger-context models or shorten the material before retrying.",
            ));
        }
        None
    }
    pub fn rebuild_now_what(&mut self) {
        if self.now_what.chain_error.is_some() {
            self.show_chain_recovery();
            return;
        }
        let Some(result) = self.now_what.result.as_ref() else {
            return;
        };
        let saving = self.now_what.saving || self.now_what.retry_save_requested;
        let retained_input = result
            .plan
            .as_ref()
            .is_some_and(|plan| !plan.trim().is_empty())
            || result.repeat.is_some()
            || result
                .chain
                .as_ref()
                .is_some_and(|chain| chain.references.is_some());
        let good = matches!(
            result.status,
            LifecycleStatus::Complete
                | LifecycleStatus::CompleteWithOpenItems
                | LifecycleStatus::Unjudged
        );
        let deterministic = (!good)
            .then(|| self.deterministic_result_recovery(result))
            .flatten();
        let save_failed = !saving
            && result.error.is_some()
            && (self
                .now_what
                .retry_save
                .as_ref()
                .is_some_and(|(id, _)| *id == result.id)
                || result
                    .error
                    .as_deref()
                    .is_some_and(|error| error.starts_with("Chain not saved.")));
        let is_prd = good
            && result.saved.is_some()
            && (result.action == Some(Action::Prd)
                || (result.kind == ContestKind::BassAckwardsPrd
                    && !matches!(result.action, Some(Action::Patch | Action::Ask))));
        let failure_summary = (!good)
            .then(|| self.session.provider_failure_summary(result.id))
            .flatten();
        let headline = if let Some((cause, _)) = &failure_summary {
            cause.clone()
        } else if good && is_prd {
            format!(
                "PRD saved: {}",
                result
                    .saved
                    .as_ref()
                    .and_then(|s| s.path.file_name())
                    .unwrap_or_default()
                    .to_string_lossy()
            )
        } else if good && result.action == Some(Action::Patch) {
            "Champion patched the plan".into()
        } else if good && result.action == Some(Action::Ask) {
            "Champion reply complete".into()
        } else if !good && matches!(result.action, Some(Action::Ask | Action::Patch)) {
            format!(
                "Champion {} · {}",
                if result.action == Some(Action::Ask) {
                    "reply"
                } else {
                    "revision"
                },
                result.status.label()
            )
        } else if good && result.kind == ContestKind::NegativeNancy {
            "Negative Nancy revised and tested the plan".into()
        } else if good && result.kind == ContestKind::BlowItUp {
            "Blow it up tested the plan".into()
        } else {
            match (result.kind, result.champion.as_deref(), good) {
                (ContestKind::Tournament, Some(n), true) => {
                    format!(
                        "🏆 Congratulations! {} is your champion.",
                        display_member(n)
                    )
                }
                (ContestKind::Debate, Some(n), true) => {
                    format!("🏆 Debate complete! {} is your winner.", display_member(n))
                }
                (_, _, _) => format!(
                    "{} · {}",
                    if result.kind == ContestKind::BassAckwardsPrd {
                        "Build spec".into()
                    } else {
                        squad_protocol::human::label(&result.kind)
                    },
                    result.status.label()
                ),
            }
        };
        let save_line = if saving {
            "Saving result".into()
        } else if let Some(saved) = &result.saved {
            format!(
                "Saved to {}",
                saved.path.file_name().unwrap_or_default().to_string_lossy()
            )
        } else if save_failed {
            "Save failed. Choose Save what exists to retry.".into()
        } else if result.can_save {
            "No saved result yet.".into()
        } else {
            "No result produced · retry, change models or leave".into()
        };
        let headline = if let Some((_, reason)) = deterministic {
            reason.into()
        } else {
            headline
        };
        let mut title = vec![headline];
        if let Some((id, reminder)) = &self.now_what.resume_reminder
            && *id == result.id
        {
            title.insert(0, reminder.clone());
        }
        let nancy_counts = (good
            && result.kind == ContestKind::NegativeNancy
            && !matches!(result.action, Some(Action::Patch | Action::Ask)))
        .then(|| {
            result
                .chain
                .as_ref()
                .filter(|chain| !chain.findings.is_empty())
                .zip(result.saved.as_ref())
                .map(|(chain, saved)| chain.nancy_finding_summary(&saved.path))
        })
        .flatten();
        if let Some(summary) = result
            .saved
            .as_ref()
            .and_then(|saved| squad_core::export::result::outcome_summary(&saved.markdown))
        {
            title.push(summary);
        } else if let Some(finished) =
            self.session
                .contests
                .get(&result.id)
                .and_then(|view| match &view.state {
                    Some(ContestState::NegativeNancy(state)) => state.finished.as_ref(),
                    _ => None,
                })
        {
            let remaining = finished.surviving_reasons.len();
            title.push(format!(
                "{remaining} failure {}. {}",
                if remaining == 1 {
                    "reason remains"
                } else {
                    "reasons remain"
                },
                if remaining > 0 {
                    "Review the findings before using the revised plan."
                } else {
                    "The revision addressed every recorded reason."
                }
            ));
        } else if good {
            title.push("Result ready. Read the report for its outcome and evidence.".into());
        } else if result.findings.is_some() {
            title.push("Accepted findings are available. Review the partial result.".into());
        }
        if let Some(summary) = nancy_counts {
            if let Some(stage) = title.last_mut() {
                stage.push_str(" This describes the Nancy stage only.");
            }
            title.push(summary);
        }
        if good
            && result.kind == ContestKind::Tournament
            && result.action.is_none()
            && let Some(caveat) = result.saved.as_ref().and_then(|_| {
                squad_core::export::result::participation_caveat(
                    &self.session.snapshot.events,
                    result.id,
                    &result.members,
                )
            })
        {
            title.insert(1, caveat);
        }
        if !is_prd {
            title.push(save_line);
        }
        if !good
            && let Some(state) = self
                .session
                .contests
                .get(&result.id)
                .and_then(|v| v.state.as_ref())
            && let Some(lines) = crate::widgets::contest_status::terminal_lines(state)
        {
            if let Some((_, recovery)) = &failure_summary {
                title.push(recovery.clone());
            } else {
                title.extend(lines.into_iter().skip(1).take(1).map(|line| {
                    if line.chars().all(|c| !c.is_ascii_lowercase()) {
                        line.replace('_', " ").to_lowercase()
                    } else {
                        line
                    }
                }));
            }
            if !self.input.text().is_empty() {
                let draft = crate::widgets::menu::compact_prose(
                    self.input.text().lines().next().unwrap_or_default(),
                    60,
                );
                title.push(format!("> {draft}"));
            }
        }
        title.push("Now what?".into());
        if let Some(error) = &result.error {
            let first = error.lines().next().unwrap_or(error);
            title.push(format!("Read full error: {ERROR_DETAILS_KEY}."));
            let summary = first.to_owned();
            title.push(
                summary
                    .replace(
                        "no_shared_done",
                        "No shared completion criteria. Enter: Retry; m: models; q: room.",
                    )
                    .replace("bass_ackwards_prd", "build spec")
                    .replace("blow_it_up", "Blow it up")
                    .replace("negative_nancy", "Negative Nancy")
                    .replace(
                        "JUDGE_INVALID_VERDICT",
                        "The judge returned an invalid verdict.",
                    ),
            );
        }
        let mut options = vec![];
        let price = |a| Some(result_price_preview(self, result, a));
        for (key, label, description, action) in [
            (
                'b',
                "Blow it up",
                "Everyone attacks the plan; keep the holes that survive",
                Action::BlowUp,
            ),
            (
                'n',
                "Negative Nancy",
                "Every model lists why it fails; revise, repeat",
                Action::Nancy,
            ),
            (
                'p',
                "Patch the holes",
                "Rewrite the plan against the findings so far",
                Action::Patch,
            ),
            (
                'g',
                "Grill the plan",
                "Cross-examine the current final plan",
                Action::Grill,
            ),
            (
                'f',
                "Forge it",
                "Merge all final accepted entries",
                Action::Forge,
            ),
        ] {
            // A rematch repeats the same attack input; a new attack uses the current plan.
            if action == Action::BlowUp && result.kind == ContestKind::BlowItUp {
                continue;
            }
            options.push(row(key, label, description, price(action), action));
        }
        let retry = if !good {
            result
                .action
                .filter(|a| matches!(a, Action::Ask | Action::Patch))
                .unwrap_or(Action::Rematch)
        } else {
            Action::Rematch
        };
        let retry_label = if !good && retry == Action::Patch {
            self.followup_preview(result, retry)
                .ok()
                .and_then(|(s, _)| s.leader)
                .map(|n| format!("Retry with {}", display_member(n.as_str())))
        } else if !good {
            self.followup_preview(result, retry).ok().map(|(s, _)| {
                format!(
                    "{} with {}",
                    if crate::followup_sources::prd_action(result, retry) {
                        "Write PRD"
                    } else {
                        "Retry"
                    },
                    s.participants
                        .iter()
                        .map(|n| display_member(n.as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
        } else {
            None
        };
        options.push(row(
            'r',
            if let Some(label) = retry_label.as_deref() {
                label
            } else if crate::followup_sources::prd_action(result, retry) {
                "Write PRD again"
            } else if !good {
                "Retry"
            } else if result.kind == ContestKind::BlowItUp {
                "Blow it up again"
            } else {
                "Rematch"
            },
            if retry == Action::Rematch
                && crate::followup_sources::rematch_roster_changed(
                    result,
                    &self.session.snapshot.context,
                )
            {
                "A previous member is gone; using the current room"
            } else if retry_label.is_some() {
                "Run the admitted material with the current room members"
            } else {
                "Same prompt, same models, run it again"
            },
            price(retry),
            retry,
        ));
        if let Some((_, reason)) = deterministic {
            options.last_mut().expect("retry row").compact_label =
                Some(format!("Retry unavailable: {reason}"));
        }
        if deterministic.is_some_and(|(action, _)| action == Action::CheckKey) {
            options.push(row(
                'c',
                "Check the OpenRouter key",
                "Open key repair instructions; your draft is kept",
                None,
                Action::CheckKey,
            ));
        }
        if !good && result.kind == ContestKind::BassAckwardsPrd {
            options.push(row(
                'h',
                "Change the judge",
                "Choose a fresh judge; keep all room members and saved PRD trees",
                None,
                Action::ChangeJudge,
            ));
        }
        if !good {
            options.push(row(
                'm',
                "Change models",
                "Open the model picker",
                None,
                Action::Models,
            ));
        }
        {
            options.push(row(
                'a',
                "Ask the champion",
                "One-on-one chat about the plan",
                price(Action::Ask),
                Action::Ask,
            ));
        }
        if save_failed {
            options.push(row(
                's',
                "Save what exists",
                "Retry saving the result to disk",
                None,
                Action::Save,
            ));
        }
        options.push(row(
            'w',
            if is_prd {
                "Revise the PRD"
            } else if result.kind == ContestKind::BassAckwardsPrd {
                "Write PRD (build spec)"
            } else {
                "Write the PRD (build spec)"
            },
            "Turn everything so far into a build spec and save it",
            price(Action::Prd),
            Action::Prd,
        ));
        if !good {
            options.push(row(
                'i',
                "Edit the plan or question",
                "Change the request before trying again; saved work is kept",
                None,
                Action::EditPlan,
            ));
        }
        options.push(row('q', "Back to the room", "", None, Action::Leave));
        if is_prd {
            let index = options
                .iter()
                .position(|o| o.action == Action::Prd)
                .expect("PRD option");
            let revise = options.remove(index);
            options.insert(options.len().min(2), revise);
        }
        let finish = if is_prd {
            options.len() - 1
        } else {
            options
                .iter()
                .position(|o| o.action == Action::Prd)
                .expect("PRD option")
        };
        let remaining = result
            .chain
            .as_ref()
            .map(|c| c.surviving())
            .unwrap_or(usize::from(result.findings.is_some()));
        let (current, next) = chain_next(result, remaining > 0);
        let patch_reason = if !good && retry == Action::Patch {
            crate::followup_sources::source(result, retry, &self.session.snapshot.context)
                .ok()
                .and_then(|mut source| self.rebind_patch_retry(&mut source).err())
        } else {
            None
        };
        let patch_stop = if !good && retry == Action::Patch {
            crate::followup_sources::source(result, retry, &self.session.snapshot.context)
                .ok()
                .and_then(|source| self.patch_automatic_stop_reason(&source))
        } else {
            None
        };
        let patch_exhausted = patch_reason.is_some() || patch_stop.is_some();
        let recommended = if save_failed {
            Action::Save
        } else if let Some((repair, _)) = deterministic {
            repair
        } else if patch_exhausted {
            Action::Models
        } else if !good {
            retry
        } else if review_first_result(result) {
            Action::Read
        } else {
            next
        };
        // Reading is local and never needs admission or a provider.
        if result.saved.is_some() {
            options.insert(
                options.len() - 1,
                row(
                    'v',
                    if is_prd {
                        "Read the PRD"
                    } else {
                        "Read the result"
                    },
                    "Open the saved report",
                    None,
                    Action::Read,
                ),
            );
        }
        if result.error.is_some() {
            options.insert(
                options.len() - 1,
                row(
                    ERROR_DETAILS_KEY,
                    "Read full error",
                    "Open scrollable error details; Esc returns to these choices.",
                    None,
                    Action::ErrorDetails,
                ),
            );
        }
        let exit = options.len() - 1;
        let finish = if is_prd { exit } else { finish };
        let selected = options
            .iter()
            .position(|o| {
                if !good && recommended == retry {
                    o.key == 'r'
                } else {
                    o.action == recommended
                }
            })
            .unwrap_or(0);
        let mut menu = Menu::new(title, options, exit);
        menu.groups = vec![(0, "Keep going".into()), (finish, "Finish".into())];
        menu.icons = menu
            .options
            .iter()
            .map(|row| (row.key, row.action.icon().to_owned()))
            .collect();
        let tournament_chain = (result.kind == ContestKind::Tournament && result.action.is_none())
            || result
                .chain
                .as_ref()
                .and_then(|chain| chain.references.as_ref())
                .is_some_and(|refs| {
                    self.session.snapshot.events.iter().any(|event| {
                        event.base.id == refs.question
                            && matches!(event.content, EnvelopePayload::TournamentSetup(_))
                    })
                });
        menu.trail = Some(
            ["Tournament", "Blow it up", "Patch", "Negative Nancy", "PRD"]
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    if i == current {
                        format!("[{name}]")
                    } else {
                        (*name).into()
                    }
                })
                .collect::<Vec<_>>()
                .join(" → "),
        );
        if !tournament_chain {
            let completed = match result.action {
                Some(Action::Patch) => "Patch".into(),
                _ => crate::help::topic(crate::help::kind_context(result.kind))
                    .title
                    .to_owned(),
            };
            menu.trail = Some(format!("[{completed}]"));
        }
        if !good {
            menu.trail = Some("Suggested path: Recover → Review result → Write the PRD".into());
        } else if review_first_result(result) {
            menu.trail = Some(format!(
                "[{}] → Read the result",
                squad_protocol::human::label(&result.kind)
            ));
        }
        menu.selected = selected;
        if let Some(reason) = patch_reason {
            for (index, option) in menu.options.iter_mut().enumerate() {
                if option.action == Action::Patch {
                    menu.unavailable.insert(index, reason.clone());
                } else if option.action == Action::Models {
                    option.description="Current Patch authors failed. Change models; your saved plan and findings are kept.".into();
                }
            }
        }
        if let Some(reason) = patch_stop {
            for option in &mut menu.options {
                if option.action == Action::Models {
                    option.description = reason.clone();
                }
            }
        }
        for (index, option) in menu.options.iter().enumerate() {
            if saving && option.action != Action::Leave {
                menu.unavailable.insert(
                    index,
                    "Saving result… wait for the saved files, or leave while saving continues."
                        .into(),
                );
                continue;
            }
            if matches!(
                option.action,
                Action::Leave
                    | Action::ChangeJudge
                    | Action::Models
                    | Action::CheckKey
                    | Action::Save
                    | Action::Read
                    | Action::ErrorDetails
                    | Action::EditPlan
            ) {
                continue;
            }
            if option.key == 'r'
                && let Some((_, reason)) = deterministic
            {
                menu.unavailable
                    .insert(index, format!("Unavailable: {reason}"));
                continue;
            }
            if option.action == Action::Rematch
                && !crate::followup_sources::prd_action(result, option.action)
            {
                if let Err(reason) =
                    followup_request(result, option.action, &self.session.snapshot.context)
                {
                    menu.unavailable.insert(index, reason);
                }
            } else if let Err(reason) = self.followup_preview(result, option.action) {
                menu.unavailable.insert(index, reason);
            }
            if let Some(reason) = self.now_what.unavailable_actions.get(&option.action) {
                menu.unavailable.insert(index, reason.clone());
            }
        }
        if !good
            && result
                .plan
                .as_deref()
                .is_none_or(|plan| plan.trim().is_empty())
        {
            let selected_action = menu.options[menu.selected].action;
            let mut unavailable = std::collections::BTreeMap::new();
            menu.options = menu
                .options
                .into_iter()
                .enumerate()
                .filter_map(|(old, row)| {
                    if row.key != 'r'
                        && matches!(
                            row.action,
                            Action::BlowUp
                                | Action::Nancy
                                | Action::Patch
                                | Action::Grill
                                | Action::Forge
                                | Action::Ask
                                | Action::Prd
                        )
                    {
                        return None;
                    }
                    Some((old, row))
                })
                .enumerate()
                .map(|(new, (old, row))| {
                    if let Some(reason) = menu.unavailable.get(&old) {
                        unavailable.insert(new, reason.clone());
                    }
                    row
                })
                .collect();
            menu.unavailable = unavailable;
            menu.selected = menu
                .options
                .iter()
                .position(|o| o.action == selected_action)
                .unwrap_or(0);
            menu.exit = menu
                .options
                .iter()
                .position(|o| o.action == Action::Leave)
                .unwrap_or(menu.options.len() - 1);
            menu.groups = vec![(0, "Recover".into())];
            menu.trail = None;
        }
        let kept_failure = (!good
            && !save_failed
            && !saving
            && matches!(
                result.kind,
                ContestKind::Tournament
                    | ContestKind::BlowItUp
                    | ContestKind::NegativeNancy
                    | ContestKind::BassAckwardsPrd
            ))
        .then_some(result.id);
        self.apply_stage_failure_progress(&mut menu);
        if let Some(contest) = kept_failure {
            menu.title.push(self.recorded_failure_attempts(contest));
            // Keep the explicit retry beside the safe default in the folded list.
            if let Some(retry) = menu.options.iter().position(|row| row.key == 'r') {
                let row = menu.options.remove(retry);
                menu.options.insert(0, row);
                menu.unavailable = menu
                    .unavailable
                    .into_iter()
                    .map(|(index, reason)| {
                        (
                            if index == retry {
                                0
                            } else if index < retry {
                                index + 1
                            } else {
                                index
                            },
                            reason,
                        )
                    })
                    .collect();
                menu.exit = menu
                    .options
                    .iter()
                    .position(|row| row.action == Action::Leave)
                    .expect("existing exit");
            }
            if let Some(keep) = menu
                .options
                .iter()
                .position(|row| row.action == Action::Leave)
            {
                menu.selected = keep;
                menu.groups = vec![(0, "Ways forward".into())];
                menu.options[keep].label = "Keep what exists and stop (recommended)".into();
                menu.options[keep].compact_label =
                    Some("Keep what exists and stop (recommended)".into());
            }
            for row in &mut menu.options {
                if row.key == 'r' {
                    row.label = row.label.strip_prefix("Retry").map_or_else(
                        || format!("Try again: {}", row.label),
                        |tail| format!("Try again{tail}"),
                    );
                    row.compact_label = Some(row.label.clone());
                }
            }
        }
        // Admitted material keeps its waiting forward row while saving. An
        // empty historical terminal state cannot gain a follow-up from its
        // diagnostic export; its default returns to working room choices.
        if !(saving && retained_input) && menu.unavailable.contains_key(&menu.selected) {
            let fallback: &[Action] = if !retained_input {
                &[Action::Leave]
            } else if good {
                &[Action::Prd, Action::Read, Action::Leave]
            } else {
                &[Action::Models, Action::EditPlan, Action::Leave]
            };
            menu.selected = fallback
                .iter()
                .find_map(|action| {
                    menu.options
                        .iter()
                        .enumerate()
                        .find(|(i, o)| o.action == *action && !menu.unavailable.contains_key(i))
                        .map(|(i, _)| i)
                })
                .unwrap_or(menu.exit);
        }
        menu.folded_primary = Some(menu.selected);
        menu.hint =
            "↓ Enter · Tab more · [q]/Esc · Ctrl+C quit · F1 · $/@ normal prompt; result kept"
                .into();
        if !saving && let Some(recovery) = self.finalization_recovery_menu() {
            menu = recovery;
            menu.folded_primary = Some(menu.selected);
        }
        if !saving && let Some(recovery) = self.chain_limit_menu() {
            self.now_what.confirmation = None;
            self.now_what.quote_pending = false;
            self.now_what.quoted_cost = None;
            self.now_what.quoted_stage = None;
            menu = recovery;
        }
        self.guided.screen = None;
        self.now_what.menu = Some(menu);
        self.dirty = true;
    }
    pub fn now_what_event(&mut self, event: &Event) -> bool {
        if self.now_what.menu.is_none() {
            return false;
        }
        if self.read_only_surface() || self.search_open || self.export_path.is_some() {
            return false;
        }

        let Event::Key(key) = event else {
            if matches!(event, Event::Paste(_)) {
                self.now_what.menu = None;
            }
            return false;
        };
        if key.kind == KeyEventKind::Release {
            return true;
        }
        if crate::help::bindings::matches(key, crate::help::bindings::Action::Focus) {
            self.now_what.menu = None;
            self.now_what.confirmation = None;
            self.now_what.reading = false;
            self.focus_input = true;
            self.dirty = true;
            return false;
        }
        if matches!(key.code, KeyCode::F(_))
            || !(key.modifiers.is_empty()
                || (self.now_what.reading
                    && key.modifiers == crossterm::event::KeyModifiers::SHIFT))
        {
            return false;
        }
        if self.now_what.confirmation.is_some()
            && self
                .now_what
                .quoted_cost
                .as_ref()
                .is_some_and(|cost| cost.estimated_usd > self.confirmation_limit_usd)
            && key.code == KeyCode::Enter
        {
            self.choose_now_what(Action::Back);
            return true;
        }
        if self.now_what.reading {
            if (key.code == crate::help::bindings::RESULT_DETAILS
                && key.modifiers.is_empty()
                && self.now_what.reader_details.is_some())
                || (key.code == KeyCode::Esc && self.now_what.reading_details)
            {
                if self.now_what.reading_details {
                    self.now_what.details_scroll = self.now_what.read_scroll;
                    self.now_what.read_scroll = self.now_what.result_scroll;
                } else {
                    self.now_what.result_scroll = self.now_what.read_scroll;
                    self.now_what.read_scroll = self.now_what.details_scroll;
                }
                self.now_what.reading_details = !self.now_what.reading_details;
                self.dirty = true;
                return true;
            }
            let height = self.now_what.reader_height.max(1);
            let rows = self
                .now_what
                .reader_markdown
                .as_ref()
                .map_or(0, |r| r.reader_row_count());
            let max = rows.saturating_sub(height);
            match key.code {
                KeyCode::Esc | KeyCode::Char('v') => self.now_what.reading = false,
                KeyCode::Enter | KeyCode::Char('q') => {
                    self.now_what.reading = false;
                    self.choose_now_what(Action::Leave);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.now_what.read_scroll = self.now_what.read_scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.now_what.read_scroll = self.now_what.read_scroll.saturating_sub(1)
                }
                KeyCode::PageDown => {
                    self.now_what.read_scroll = self.now_what.read_scroll.saturating_add(height)
                }
                KeyCode::PageUp => {
                    self.now_what.read_scroll = self.now_what.read_scroll.saturating_sub(height)
                }
                KeyCode::Home | KeyCode::Char('g') => self.now_what.read_scroll = 0,
                KeyCode::End | KeyCode::Char('G') => self.now_what.read_scroll = max,
                _ if key.modifiers.is_empty() => {}
                _ => return false,
            }
            self.now_what.read_scroll = self.now_what.read_scroll.min(max);
            self.dirty = true;
            return true;
        }
        if matches!(key.code, KeyCode::Char('$' | '@' | '/')) {
            self.now_what.menu = None;
            self.now_what.confirmation = None;
            self.focus_input = true;
            self.dirty = true;
            return false;
        }
        match self.now_what.menu.as_mut().unwrap().key(*key) {
            Choice::Pending => {
                if let Some(menu) = &self.now_what.menu
                    && let Some(reason) = menu.unavailable.get(&menu.selected)
                {
                    self.notice = Some(reason.clone());
                }
                self.dirty = true;
                true
            }
            Choice::Prompt => {
                self.now_what.menu = None;
                self.focus_input = true;
                false
            }
            Choice::Selected(action) => {
                self.choose_now_what(action);
                true
            }
        }
    }
    pub(crate) fn followup_review_matches(
        &self,
        request_id: EventId,
        plan: &PendingPreflight,
    ) -> bool {
        let Some(
            Request::FollowupStart {
                request_id: pending,
                source,
            }
            | Request::FollowupApprove {
                request_id: pending,
                source,
                ..
            },
        ) = &self.now_what.pending_request
        else {
            return false;
        };
        if *pending != request_id {
            return false;
        }
        let kind = match plan {
            PendingPreflight::Debate(_) => ContestKind::Debate,
            PendingPreflight::Contest(plan) => plan.kind,
        };
        let expected = match source.mode {
            FollowupMode::BlowItUp => Some(ContestKind::BlowItUp),
            FollowupMode::NegativeNancy => Some(ContestKind::NegativeNancy),
            FollowupMode::Grill => Some(ContestKind::Grill),
            FollowupMode::Forge => Some(ContestKind::Forge),
            FollowupMode::Prd => Some(ContestKind::BassAckwardsPrd),
            FollowupMode::TournamentRematch => Some(ContestKind::Tournament),
            FollowupMode::DebateRematch => Some(ContestKind::Debate),
            FollowupMode::RepeatOriginal => self.now_what.result.as_ref().map(|result| result.kind),
            FollowupMode::Patch | FollowupMode::Ask => None,
        };
        expected == Some(kind)
    }

    pub(crate) fn restored_followup_review_matches(&self, plan: &PendingPreflight) -> bool {
        let Some(request) = &self.now_what.pending_request else {
            return false;
        };
        let request_id = squad_core::router::request_id(request);
        if !self.followup_review_matches(request_id, plan) {
            return false;
        }
        let plan_id = match plan {
            PendingPreflight::Debate(plan) => plan.plan_id,
            PendingPreflight::Contest(plan) => plan.plan_id,
        };
        let expected = serde_json::json!(plan_id);
        self.session
            .snapshot
            .events
            .iter()
            .rev()
            .filter(|event| event.base.correlation_id == request_id)
            .any(|event| {
                let Ok(value) = serde_json::to_value(&event.content) else {
                    return false;
                };
                if !value["kind"]
                    .as_str()
                    .is_some_and(|kind| kind.ends_with(".preflight"))
                {
                    return false;
                }
                let body = &value["payload"];
                body.get("planId") == Some(&expected)
                    || body.get("base").and_then(|base| base.get("planId")) == Some(&expected)
            })
    }

    pub(crate) fn choose_now_what(&mut self, mut action: Action) {
        if self.now_what.chain_error.is_some() {
            self.recover_plan_chain(action);
            return;
        }
        if self.choose_chain_limit(action) {
            return;
        }
        if let Err(error) = self.remember_failure_choice(action) {
            self.notice = Some(error);
            self.dirty = true;
            return;
        }
        if action == Action::EditPlan {
            let draft = self
                .now_what
                .result
                .as_ref()
                .map(|result| {
                    let mode = result.repeat.as_ref().map(|source| source.mode).unwrap_or(
                        match result.kind {
                            ContestKind::BlowItUp => FollowupMode::BlowItUp,
                            ContestKind::NegativeNancy => FollowupMode::NegativeNancy,
                            ContestKind::BassAckwardsPrd => FollowupMode::Prd,
                            ContestKind::Tournament => FollowupMode::TournamentRematch,
                            ContestKind::Debate => FollowupMode::DebateRematch,
                            _ => FollowupMode::RepeatOriginal,
                        },
                    );
                    let content = crate::followup_sources::source(
                        result,
                        Action::Rematch,
                        &self.session.snapshot.context,
                    )
                    .ok()
                    .and_then(|source| {
                        resolve_saved_followup(&source, |id| {
                            self.session
                                .snapshot
                                .events
                                .iter()
                                .find(|event| event.base.id == id)
                                .map(|event| event.content.clone())
                        })
                        .ok()
                    });
                    let text = content
                        .map(|content| {
                            if matches!(
                                mode,
                                FollowupMode::TournamentRematch
                                    | FollowupMode::DebateRematch
                                    | FollowupMode::RepeatOriginal
                            ) {
                                content.question
                            } else {
                                content.material(mode, false)
                            }
                        })
                        .unwrap_or_else(|| result.question.clone());
                    format!("{}{text}", mode.editor_prefix())
                })
                .unwrap_or_default();
            self.input.save_for_replacement();
            self.input.restore_submission(&draft);
            self.now_what.blocked_action = None;
            self.now_what.overrides = None;
            self.now_what.confirmation = None;
            self.now_what.quote_pending = false;
            self.now_what.quoted_stage = None;
            if matches!(self.pending, Some(Request::FollowupQuote { .. })) {
                self.pending = None;
            }
            self.now_what.menu = None;
            self.guided.screen = None;
            self.focus_input = true;
            self.notice = Some("Edit the request below · Enter send · Esc choices · Ctrl+C quit. Saved work is kept.".into());
            self.dirty = true;
            return;
        }
        // Palette actions can start a follow-up while the saved report is open.
        self.now_what.reading = false;
        if action == Action::ErrorDetails {
            if let Some(error) = self
                .now_what
                .result
                .as_ref()
                .and_then(|result| result.error.as_deref())
            {
                self.transient = Some(format!(
                    "Full error\n\n{error}\n\nEsc: back to this result · ↑/↓: scroll"
                ));
                self.status_scroll = 0;
                self.dirty = true;
            }
            return;
        }
        if action == Action::Read {
            self.now_what.reading = true;
            self.now_what.reading_details = false;
            self.now_what.result_scroll = 0;
            self.now_what.details_scroll = 0;
            self.now_what.read_scroll = 0;
            self.dirty = true;
            return;
        }

        if matches!(action, Action::Back | Action::Leave) {
            self.now_what.quoted_cost = None;
            self.now_what.quote_pending = false;
            self.now_what.quoted_stage = None;
            if matches!(self.pending, Some(Request::FollowupQuote { .. })) {
                self.pending = None;
            }
        }
        if action == Action::Back {
            let origin = self
                .now_what
                .confirmation
                .filter(|_| self.now_what.blocked_action.is_none());
            self.now_what.blocked_action = None;
            self.now_what.overrides = None;
            self.now_what.confirmation = None;
            self.rebuild_now_what();
            if let Some(origin) = origin
                && let Some(menu) = &mut self.now_what.menu
                && let Some(index) = menu
                    .options
                    .iter()
                    .position(|option| option.action == origin)
                && !menu.unavailable.contains_key(&index)
            {
                menu.selected = index;
                menu.reveal_selection();
            }
            return;
        }
        if action == Action::Leave {
            self.now_what.blocked_action = None;
            self.now_what.overrides = None;
            self.focus_input = true;
            self.now_what.menu = None;
            self.now_what.confirmation = None;
            if self.guided_menus_enabled() {
                self.now_what.return_to_start = true;
                self.open_start_menu();
                if self.guided.screen.is_none() {
                    self.notice = Some(
                        "> Wait: returning to start when the room is idle · $ prompt · Ctrl+C exit"
                            .into(),
                    );
                }
            } else {
                self.focus_input = true;
            }
            self.track_completed_contests();
            self.dirty = true;
            return;
        }
        if self.now_what.saving {
            self.notice = Some(
                "Saving result… wait for the saved files · Esc: back to the room · $ prompt".into(),
            );
            self.dirty = true;
            return;
        }
        if action == Action::CheckKey {
            self.transient = Some("Repair the OpenRouter key\nThe provider rejected the configured key. Your draft and result are kept.\n1. Run squad doctor in another terminal using the same --env-file and environment.\n2. Correct the configured OPENROUTER_API_KEY, then restart Squad with -r to resume.\n3. Check models before retrying.\nEsc: back to this result (selected) · Ctrl+C: cancel work / quit if idle".into());
            self.dirty = true;
            return;
        }
        if self.retained_prd_human_review() && action == Action::Rematch {
            if let Err(error) = self.restore_prd_human_review() {
                self.notice = Some(error);
                self.dirty = true;
            }
            return;
        }
        let mut paid_finalization_choice = false;
        if self.failed_prd_finalization() && action == Action::ChangeJudge {
            let paid_selected = self.now_what.prd_recovery.finalization_paid_quote
                && self
                    .session
                    .snapshot
                    .models
                    .iter()
                    .find(|model| model.nick == Actor::Judge)
                    .is_some_and(|model| !model.free());
            if paid_selected {
                if let Err(error) = self.prepare_finalization_retry(false) {
                    self.notice = Some(error);
                    self.dirty = true;
                    return;
                }
                action = Action::Rematch;
                paid_finalization_choice = true;
            } else {
                if let Err(error) = self.prepare_prd_judge_change() {
                    self.notice = Some(error);
                    self.dirty = true;
                    return;
                }
                self.now_what.prd_recovery.finalization_paid_quote = true;
                if let Some(source) = &mut self.now_what.prd_recovery.source {
                    source.prd_free_roster = false;
                }
                if let Err(error) = self.persist_plan_chains() {
                    self.notice = Some(error);
                    self.dirty = true;
                    return;
                }
                self.recovery_review = true;
                self.picker_requested = true;
                self.quit = true;
                return;
            }
        }
        if self.failed_prd_finalization()
            && action == Action::Rematch
            && !paid_finalization_choice
            && self.now_what.confirmation.is_none()
            && let Err(error) = self.prepare_finalization_retry(true)
        {
            self.notice = Some(error);
            self.dirty = true;
            return;
        }
        if action == Action::ChangeJudge {
            if let Err(error) = self.prepare_prd_judge_change() {
                self.notice = Some(error);
                self.dirty = true;
                return;
            }
            self.recovery_review = true;
            self.picker_requested = true;
            self.quit = true;
            return;
        }
        if action == Action::Models {
            if let Err(error) = self.prepare_prd_model_change() {
                self.notice = Some(error);
                self.dirty = true;
                return;
            }
            self.recovery_review = true;
            self.picker_requested = true;
            self.quit = true;
            return;
        }
        if action == Action::Save {
            if self.now_what.retry_save.is_some() {
                self.now_what.retry_save_requested = true;
                self.dirty = true;
            } else {
                match self.persist_plan_chains() {
                    Ok(()) => {
                        if let Some(result) = &mut self.now_what.result {
                            result.error = None;
                        }
                        self.rebuild_now_what();
                    }
                    Err(error) => self.notice = Some(error),
                }
                self.dirty = true;
            }
            return;
        }
        if self.now_what.retry_save.is_some()
            && self
                .now_what
                .result
                .as_ref()
                .is_some_and(|r| r.saved.is_none())
        {
            self.now_what.result.as_mut().unwrap().error =
                Some("Save this result first: [s] retry saving · [q] back to the room".into());
            self.rebuild_now_what();
            return;
        }
        {
            let result = self.now_what.result.as_ref().unwrap();
            if matches!(action, Action::Rematch | Action::Ask | Action::Patch)
                && !matches!(
                    result.status,
                    LifecycleStatus::Complete
                        | LifecycleStatus::CompleteWithOpenItems
                        | LifecycleStatus::Unjudged
                )
                && let Some((_, reason)) = self.deterministic_result_recovery(result)
            {
                self.notice = Some(reason.into());
                self.dirty = true;
                return;
            }
            let preview = self.followup_preview(result, action);
            if let Some(reason) = self.now_what.unavailable_actions.get(&action).cloned() {
                self.show_followup_recovery(action, reason);
                return;
            }
            if let Err(reason) = preview {
                self.show_followup_recovery(action, reason);
                return;
            }
        }
        if let Some(chain) = self
            .now_what
            .result
            .as_ref()
            .and_then(|result| result.chain.as_ref())
            && let Err(message) = chain.verify_files()
        {
            self.now_what.result.as_mut().unwrap().error = Some(message);
            self.now_what.confirmation = None;
            self.now_what.quote_pending = false;
            self.now_what.quoted_stage = None;
            if matches!(self.pending, Some(Request::FollowupQuote { .. })) {
                self.pending = None;
            }
            self.rebuild_now_what();
            return;
        }
        if self.now_what.quote_pending && self.now_what.confirmation == Some(action) {
            self.notice = Some("Calculating likely and maximum cost. Choose Back to cancel, or wait for the quote.".into());
            self.dirty = true;
            return;
        }
        let prd_action = self
            .now_what
            .result
            .as_ref()
            .is_some_and(|result| crate::followup_sources::prd_action(result, action));
        let shorter_attack = action == Action::Rematch
            && self.now_what.result.as_ref().is_some_and(|result| {
                result.kind == ContestKind::BlowItUp
                    && !matches!(
                        result.status,
                        LifecycleStatus::Complete
                            | LifecycleStatus::CompleteWithOpenItems
                            | LifecycleStatus::Unjudged
                    )
            });
        if (!self.free_room() || action != Action::Rematch || prd_action || shorter_attack)
            && self.now_what.confirmation != Some(action)
        {
            let estimate = self.now_what.result.as_ref().map_or_else(
                || "quote at start".into(),
                |r| result_price_preview(self, r, action),
            );
            self.now_what.quoted_cost = None;
            self.now_what.confirmation = Some(action);
            if (matches!(
                action,
                Action::BlowUp
                    | Action::Patch
                    | Action::Nancy
                    | Action::Prd
                    | Action::Forge
                    | Action::Grill
            ) || prd_action
                || shorter_attack
                || action == Action::Rematch
                    && result_supports_stage_quote(self.now_what.result.as_ref().unwrap()))
                && let Some(result) = &self.now_what.result
                && let Ok((source, _)) = self.followup_preview(result, action)
            {
                self.remember_prd_source(&source);
                if let Err(error) = self.persist_plan_chains() {
                    self.notice = Some(format!(
                        "Source not saved; this price check is read-only. Continue retries saving before any work starts. {error}"
                    ));
                }
                let request_id = EventId::new();
                self.now_what.quoted_stage = Some(QuotedStage {
                    request_id,
                    source: source.clone(),
                    authority: None,
                });
                self.pending = Some(Request::FollowupQuote { request_id, source });
                self.now_what.quote_pending = true;
            }
            self.now_what.menu = Some(Menu::new(
                vec![
                    self.now_what
                        .result
                        .as_ref()
                        .and_then(|r| {
                            self.followup_preview(r, action)
                                .ok()
                                .map(|(source, content)| {
                                    let bounded_prd_summary = source.mode == FollowupMode::Prd && source.summary;
                                    let subject = if bounded_prd_summary {
                                        "a context-sized extractive summary of the saved goal, plan and findings (partial coverage)".into()
                                    } else if content.plan.is_empty() {
                                        "the original question (no final plan yet)".into()
                                    } else if action == Action::Forge {
                                        if source.summary {
                                            format!("extractive summaries of all {} final {}{} (partial coverage)", content.final_entries.len(), if content.final_entries.len() == 1 { "entry" } else { "entries" }, if !content.final_entries.contains(&content.plan) && !content.plan.is_empty() { " and the current best plan" } else { "" })
                                        } else { format!("all {} final {}{}", content.final_entries.len(), if content.final_entries.len()==1 {"entry"} else {"entries"}, if !content.final_entries.contains(&content.plan) && !content.plan.is_empty() {" and the current best plan"} else {""}) }
                                    } else if source.summary {
                                        "an extractive summary (partial coverage)".into()
                                    } else if r.chain.as_ref().is_some_and(|c| c.plan_label == "PRD") {
                                        "the PRD".into()
                                    } else if r.chain.as_ref().is_some_and(|c| c.plan_label == "forged plan") {
                                        "the forged plan".into()
                                    } else if r
                                        .chain
                                        .as_ref()
                                        .is_some_and(|c| c.plan_label == "patched plan")
                                    {
                                        "the patched plan".into()
                                    } else if r
                                        .chain
                                        .as_ref()
                                        .is_some_and(|c| c.plan_label == "revised plan")
                                    {
                                        "the revised plan".into()
                                    } else {
                                        format!(
                                            "{}'s final plan",
                                            display_member(r.champion.as_deref().unwrap_or("the saved author"))
                                        )
                                    };
                                    let subject = if source.mode == FollowupMode::Prd && source.prd_staged {
                                        format!("{subject}, with smaller PRD stages")
                                    } else { subject };
                                    let words = if bounded_prd_summary {
                                        content.question.split_whitespace().count() + content.plan.split_whitespace().count()
                                            + content.findings.iter().map(|finding| finding.split_whitespace().count()).sum::<usize>()
                                    } else if content.plan.is_empty() {
                                        content.question.split_whitespace().count()
                                    } else if action == Action::Forge {
                                        let count=|s:&str|if source.summary {squad_protocol::extractive_summary(s).split_whitespace().count()}else{s.split_whitespace().count()};
                                        content.final_entries.iter().map(|s|count(s.as_str())).sum::<usize>()
                                            + if !content.final_entries.contains(&content.plan) {count(&content.plan)} else {0}
                                    } else if source.summary {
                                        squad_protocol::extractive_summary(&content.plan)
                                            .split_whitespace()
                                            .count()
                                    } else {
                                        content.plan.split_whitespace().count()
                                    };
                                    let ledger = if matches!(action, Action::Prd | Action::Patch) {
                                        r.chain
                                            .as_ref()
                                            .map(|c| {
                                                format!(", {}", c.finding_summary())
                                            })
                                            .unwrap_or_default()
                                    } else {
                                        String::new()
                                    };
                                    let roster_notice = if action == Action::Rematch
                                        && crate::followup_sources::rematch_roster_changed(r, &self.session.snapshot.context)
                                    {
                                        "; a previous member is gone; using the current room"
                                    } else { "" };
                                    if bounded_prd_summary {
                                        format!("Using: {subject}; original source word count: {words}{ledger}{roster_notice}")
                                    } else {
                                        format!("Using: {subject}; word count: {words}{ledger}{roster_notice}")
                                    }
                                })
                        })
                        .unwrap_or_else(|| "Using: the same prompt and models".into()),
                    if self.now_what.quote_pending { "Calculating likely and maximum cost…".into() } else { format!("Follow-up worst case: {estimate}") },
                    "The daily spending limit still applies.".into(),
                ],
                vec![
                    row(
                        'y',
                        "Run this step",
                        "",
                        Some(estimate.clone()),
                        action,
                    ),
                    row('q', "Back to my result", "", None, Action::Back),
                ],
                1,
            ));
            self.now_what.menu.as_mut().unwrap().title.insert(
                0,
                format!(
                    "For: {}",
                    if prd_action {
                        "Write PRD"
                    } else {
                        crate::help::menus::action_label(action)
                    }
                ),
            );
            if !self.now_what.quote_pending {
                let free = estimate == "free";
                let remaining = self.session.snapshot.daily_spend.limit_usd
                    - self.session.snapshot.daily_spend.spent_usd
                    - self.session.snapshot.daily_spend.reserved_usd;
                let menu = self.now_what.menu.as_mut().unwrap();
                menu.options[0].label = if free {
                    "Run this step"
                } else {
                    "Run this step · Enter starts paid work"
                }
                .into();
                menu.options[0].compact_label = Some(menu.options[0].label.clone());
                menu.title
                    .push(format!("Remaining today: ${:.2}.", remaining.max(0.0)));
            }
            self.now_what.menu.as_mut().unwrap().hint =
                "Enter choose · y run · q/Esc result · F1 help · Ctrl+C exit".into();
            self.now_what.menu.as_mut().unwrap().options[0].compact_label =
                Some("Run this step".into());
            if self.now_what.quote_pending {
                let menu = self.now_what.menu.as_mut().unwrap();
                menu.options[0].label = "Calculating price".into();
                menu.options[0].compact_label = Some("Calculating price".into());
                menu.unavailable.insert(
                    0,
                    "Wait for the price quote, or choose Back to keep your result.".into(),
                );
                menu.hint =
                    "Calculating price · q/Esc: back to the result · Ctrl+C: cancel work / quit if idle".into();
            }
            self.dirty = true;
            return;
        }
        let result = self.now_what.result.as_ref().unwrap().clone();
        match self
            .followup_preview(&result, action)
            .map(|(source, _)| Request::FollowupStart {
                request_id: EventId::new(),
                source,
            }) {
            Ok(mut request) => {
                if let Request::FollowupStart { source, .. }
                | Request::FollowupApprove { source, .. } = &mut request
                {
                    self.apply_followup_overrides(action, source);
                    self.remember_prd_source(source);
                }
                if let Request::FollowupStart { request_id, source } = &request
                    && let Some(quoted) = self.now_what.quoted_stage.take()
                    && quoted.source == *source
                    && let Some(authority) = quoted.authority
                    && authority.quote_request_id == quoted.request_id
                {
                    request = Request::FollowupApprove {
                        request_id: *request_id,
                        quote_request_id: authority.quote_request_id,
                        fingerprint: authority.fingerprint,
                        source: source.clone(),
                    };
                }
                if let Request::FreshMessage {
                    input,
                    parsed: ParsedInput::Message { .. },
                } = &request
                {
                    self.now_what.pending_reply = Some((
                        input.message_id,
                        input.message_id.to_string().parse().expect("same UUID"),
                    ));
                }
                if let Request::FollowupStart { request_id, source }
                | Request::FollowupApprove {
                    request_id, source, ..
                } = &request
                    && matches!(source.mode, FollowupMode::Patch | FollowupMode::Ask)
                {
                    self.now_what.pending_reply = Some((
                        request_id.to_string().parse().expect("same UUID"),
                        *request_id,
                    ));
                }
                // The recovery choice is a rematch, but its admitted material is
                // still an attack. Keep saved artifacts and subsequent stages on
                // the canonical attack lineage.
                let lineage_action = if shorter_attack {
                    Action::BlowUp
                } else {
                    action
                };
                self.now_what.lineage = Some((result, lineage_action));
                self.now_what.pending_request = Some(request.clone());
                if let Err(message) = self.persist_plan_chains() {
                    self.now_what.lineage = None;
                    self.now_what.pending_reply = None;
                    self.now_what.pending_request = None;
                    self.now_what.result.as_mut().unwrap().error = Some(message);
                    self.rebuild_now_what();
                    return;
                }
                self.now_what.menu = None;
                self.now_what.confirmation = None;
                self.queue(request);
            }
            Err(message) => {
                self.now_what.result.as_mut().unwrap().error = Some(message);
                self.now_what.confirmation = None;
                self.rebuild_now_what();
            }
        }
    }
}
// Every native script with a direct frozen preflight, plus saved tournament
// replay, can use an authoritative quote. Question-first collection is a new
// stage; Patch/Ask are ordinary replies with no second contest preflight.
fn result_supports_stage_quote(result: &ResultPlan) -> bool {
    matches!(
        result.kind,
        ContestKind::Tune
            | ContestKind::BassAckwardsPrd
            | ContestKind::Forge
            | ContestKind::Forecast
            | ContestKind::Decide
            | ContestKind::Negotiate
            | ContestKind::BlowItUp
            | ContestKind::NegativeNancy
            | ContestKind::Readback
            | ContestKind::Debugging
            | ContestKind::Trace
            | ContestKind::Rank
            | ContestKind::Tournament
            | ContestKind::Grill
    )
}

/// Carry stored identities; the engine loads only the selected parts in fresh context.
pub fn followup_request(
    result: &ResultPlan,
    action: Action,
    context: &parser::ParseContext,
) -> Result<Request, String> {
    let source = crate::followup_sources::source(result, action, context)?;
    Ok(Request::FollowupStart {
        request_id: EventId::new(),
        source,
    })
}

/// Escape explicit user material at the startup composer boundary only.
pub fn literal(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if matches!(c, '\\' | '`' | '@' | '$') {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}

#[cfg(test)]
mod chain_default_tests {
    use super::*;
    #[test]
    fn every_chain_stage_uses_the_next_step_even_with_open_findings() {
        for (kind, action, expected_stage, closed, open) in [
            (
                ContestKind::Tournament,
                None,
                0,
                Action::BlowUp,
                Action::BlowUp,
            ),
            (
                ContestKind::BlowItUp,
                Some(Action::BlowUp),
                1,
                Action::Nancy,
                Action::Patch,
            ),
            (
                ContestKind::Tournament,
                Some(Action::Patch),
                2,
                Action::Nancy,
                Action::Nancy,
            ),
            (
                ContestKind::NegativeNancy,
                Some(Action::Nancy),
                3,
                Action::Prd,
                Action::Prd,
            ),
            (
                ContestKind::BassAckwardsPrd,
                Some(Action::Prd),
                4,
                Action::Read,
                Action::Read,
            ),
        ] {
            for (findings, expected) in [(false, closed), (true, open)] {
                let result = ResultPlan {
                    chain: None,
                    repeat: None,
                    id: ContestId::new(),
                    kind,
                    action,
                    question: String::new(),
                    rematch_prompt: String::new(),
                    rematch_command: None,
                    plan: Some("A bounded service".into()),
                    champion: None,
                    members: vec![],
                    saved: Some(SavedResult {
                        path: "plan.md".into(),
                        markdown: "Plan".into(),
                        acknowledgement: "saved".into(),
                    }),
                    root: None,
                    findings: None,
                    status: LifecycleStatus::Complete,
                    error: None,
                    can_save: true,
                };
                assert_eq!(
                    chain_next(&result, findings),
                    (expected_stage, expected),
                    "{kind:?}/{action:?}/{findings}"
                );
            }
        }
    }
}
