//! Room boundary and deterministic projection. Subscribe before taking a snapshot;
//! queued duplicate events are reconciled by canonical identity after restoration.
use crate::{
    fx::{FeedOrigin, FxCue, FxQueue},
    transcript::Transcript,
};
use squad_protocol::{
    parser::{ParseContext, PendingPick, QuestionFirstMode, RecordSummary},
    *,
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::{broadcast, watch};

mod prd_retirement;
pub(crate) use prd_retirement::PrdStageRetirement;

pub type RoomFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
#[derive(Debug, Clone, PartialEq)]
pub struct RoomError {
    pub code: ErrorCode,
    pub message: String,
}
impl std::fmt::Display for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for RoomError {}
#[derive(Debug, Clone, Default)]
pub struct DailySpendView {
    pub day: String,
    pub spent_usd: f64,
    pub reserved_usd: f64,
    pub limit_usd: f64,
    pub unknown_calls: u32,
}
impl DailySpendView {
    pub fn label(&self) -> String {
        use squad_protocol::human_money::Rounding as MoneyRounding;
        if self.spent_usd == 0.0
            && self.reserved_usd == 0.0
            && self.limit_usd == 0.0
            && self.unknown_calls == 0
        {
            return "Free · Session limit $0.00 · paid requests disabled".into();
        }
        let (parts, limit) = squad_protocol::human_money::sum_usd(
            &[
                (self.spent_usd, MoneyRounding::Nearest),
                (self.reserved_usd, MoneyRounding::Up),
                (
                    (self.limit_usd - self.spent_usd - self.reserved_usd).max(0.),
                    MoneyRounding::Down,
                ),
            ],
            (self.limit_usd, MoneyRounding::Up),
        );
        format!(
            "Session limit: {}{} / {} · pending {} · remaining {}",
            if self.unknown_calls > 0 { "~" } else { "" },
            parts.first().map_or("unavailable", String::as_str),
            limit,
            parts.get(1).map_or("unavailable", String::as_str),
            parts.get(2).map_or("unavailable", String::as_str)
        )
    }
}
/// Temporary RoomState projection until M3 exposes its concrete type. All values
/// here are authoritative snapshot values; the TUI never derives daily totals.
#[derive(Debug, Clone, Default)]
pub struct RoomSnapshot {
    pub cursor: Option<Cursor>,
    pub context: ParseContext,
    pub participants: Vec<Presence>,
    pub models: Vec<Model>,
    pub document_prices: Vec<squad_core::export::advice::WorkPrice>,
    pub preflights: Vec<PendingPreflight>,
    pub cancelled_admissions: BTreeMap<ContestId, UserMessageInput>,
    pub daily_spend: DailySpendView,
    pub trophies: BTreeMap<Nick, u64>,
    pub scoreboard: Vec<Score>,
    pub events: Vec<CommittedEnvelope>,
    pub tournament_entry_changes: BTreeMap<MessageId, bool>,
    /// Latest accepted references for archived Tournament entrants.
    pub archived_tournament_entries: BTreeMap<ContestId, BTreeMap<MemberNick, (Cursor, EventId)>>,
}
/// M3 implements this port for RoomHandle. Receivers report lag explicitly.
/// A subscribe cursor requests committed events strictly after that position;
/// transient deltas are never replayed. Paging is newest-first, exclusive before.
#[derive(Debug, Clone)]
pub struct FeedDelivery {
    pub item: FeedItem,
    pub origin: FeedOrigin,
}
pub struct RoomFeed {
    replay: VecDeque<FeedItem>,
    live: broadcast::Receiver<FeedItem>,
}
impl RoomFeed {
    pub fn new(live: broadcast::Receiver<FeedItem>, replay: Vec<CommittedEnvelope>) -> Self {
        Self {
            replay: replay.into_iter().map(FeedItem::Committed).collect(),
            live,
        }
    }
    pub async fn recv(&mut self) -> Result<FeedDelivery, broadcast::error::RecvError> {
        if let Some(item) = self.replay.pop_front() {
            return Ok(FeedDelivery {
                item,
                origin: FeedOrigin::Replay,
            });
        }
        self.live.recv().await.map(|item| FeedDelivery {
            item,
            origin: FeedOrigin::Live,
        })
    }
    pub fn try_recv(&mut self) -> Result<FeedDelivery, broadcast::error::TryRecvError> {
        if let Some(item) = self.replay.pop_front() {
            return Ok(FeedDelivery {
                item,
                origin: FeedOrigin::Replay,
            });
        }
        self.live.try_recv().map(|item| FeedDelivery {
            item,
            origin: FeedOrigin::Live,
        })
    }
}
/// Request a standalone ruling, or judging for a stopped/completed debate.
pub fn judge_request(debate_id: Option<DebateId>) -> Request {
    Request::Judge {
        request_id: EventId::new(),
        debate_id,
    }
}
/// The user-facing text of a rejection, verbatim from the core.
pub fn rejection_text(result: &RequestResult) -> Option<&str> {
    match result {
        RequestResult::Rejected { error, .. } => Some(error.text.as_str()),
        _ => None,
    }
}
pub trait RoomPort: Send + Sync {
    fn acknowledge_upgrade_notice(&self) -> Result<(), RoomError> {
        Err(RoomError {
            code: ErrorCode::NOT_READY,
            message: "Durable upgrade acknowledgment is unavailable for this room.".into(),
        })
    }
    fn upgrade_notice(&self) -> Result<Option<crate::upgrade_notice::Notice>, RoomError> {
        Ok(None)
    }

    fn storage_errors(&self) -> Option<Arc<Mutex<Option<String>>>> {
        None
    }

    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult>;
    fn refresh_question(&self, _run_id: EventId) -> RoomFuture<'_, RequestResult> {
        Box::pin(async {
            squad_core::router::rejected(
                EventId::new(),
                squad_store::StoreError::Domain(
                    ErrorCode::NOT_READY,
                    "Question quote refresh is unavailable. Press Esc to cancel.",
                ),
            )
        })
    }
    fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError>;
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>>;
    fn state(&self) -> RoomFuture<'_, RoomSnapshot>;
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>>;
    fn document_session_id(&self) -> RoomFuture<'_, Option<String>> {
        Box::pin(async {
            self.export(ExportScope::Room, None)
                .await
                .ok()
                .and_then(|full| squad_core::export::result::managed_session(&full))
        })
    }
    fn saved_room_document(&self) -> RoomFuture<'_, Result<String, RoomError>> {
        self.export(ExportScope::Room, None)
    }
    fn has_active_work(&self) -> RoomFuture<'_, Result<bool, RoomError>> {
        Box::pin(async { Ok(false) })
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>>;
    fn shutdown_interrupted(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        self.shutdown()
    }
}
#[derive(Debug, Clone, Default)]
pub struct ContestView {
    pub tune: crate::widgets::tune::View,
    pub bass_ackwards_prd: crate::widgets::bass_ackwards_prd::View,

    pub forge: crate::widgets::forge::View,
    pub forecast: crate::widgets::forecast::View,
    pub decide: crate::widgets::decide::View,
    pub negotiate: crate::widgets::negotiate::View,
    pub blow_it_up: crate::widgets::blow_it_up::View,
    pub negative_nancy: crate::widgets::negative_nancy::View,
    pub readback: crate::widgets::readback::View,
    pub debugging: crate::widgets::debugging::View,
    pub trace: crate::widgets::trace::View,
    pub rank: crate::widgets::rank::View,

    pub state: Option<ContestState>,
    pub outcome_cache: std::cell::Cell<Option<(u64, crate::widgets::contest_status::RunOutcome)>>,
    pub setup: Option<ContestSetup>,
    pub artifacts: BTreeMap<EventId, ContestArtifact>,
    pub reports: BTreeMap<EventId, ContestReport>,
    pub debate: Option<DebateState>,
    pub crosscheck: crate::widgets::crosscheck::CrosscheckView,
    pub scores: BTreeMap<u32, DebateRoundScore>,
    pub verdict: Option<DebateVerdict>,
    pub survey: Option<crate::widgets::survey::SurveyView>,
    /// Committed script steps by ordinal.
    pub steps: BTreeMap<u32, ContestStep>,
    /// Stable per-work cards in work-id order; a newer attempt replaces in place.
    pub work: BTreeMap<WorkId, crate::widgets::contest_status::WorkCard>,
}
impl ContestView {
    pub fn outcome(&self) -> Option<crate::widgets::contest_status::RunOutcome> {
        let state = self.state.as_ref()?;
        let version = match state {
            ContestState::Generic(s) => s.state_version,
            ContestState::Selection(s) => s.state_version,
            ContestState::Debate(s) => s.state_version,
            ContestState::Tournament(s) => s.state_version,
            ContestState::Census(s) => s.state_version,
            ContestState::Survey(s) => s.state_version,
            ContestState::Probe(s) => s.state_version,
            ContestState::Forge(s) => s.state_version,
            ContestState::Tune(s) => s.state_version,
            ContestState::BassAckwardsPrd(s) => s.state_version,
            ContestState::Forecast(s) => s.state_version,
            ContestState::Decide(s) => s.state_version,
            ContestState::Negotiate(s) => s.state_version,
            ContestState::BlowItUp(s) => s.state_version,
            ContestState::NegativeNancy(s) => s.state_version,
            ContestState::Readback(s) => s.state_version,
            ContestState::Debugging(s) => s.state_version,
            ContestState::Trace(s) => s.state_version,
            ContestState::Rank(s) => s.state_version,
            ContestState::Grill(s) => s.state_version,
        };
        if let Some((cached_version, outcome)) = self.outcome_cache.get()
            && cached_version == version
        {
            return Some(outcome);
        }
        let outcome = crate::widgets::contest_status::outcome(state);
        self.outcome_cache.set(Some((version, outcome)));
        Some(outcome)
    }
    /// Skipped members named by committed reports, in report order.
    pub fn skipped_members(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for id in self.reports.values().flat_map(|r| &r.skipped_work_ids) {
            if let Some(card) = self.work.get(id)
                && !out.contains(&card.target)
            {
                out.push(card.target.clone());
            }
        }
        out
    }
    pub fn report_header(&self) -> String {
        if matches!(self.state.as_ref(), Some(ContestState::Census(s)) if s.status == CensusStatus::WaitingForPlan)
        {
            return "Waiting for your plan · /continue keeps this plan · /continue \"replacement plan\" revises it · /stop cancels".into();
        }
        if self.state.as_ref().is_some_and(crate::pause::is_human_wait) {
            return "Waiting for you · review the pending question · /stop cancels".into();
        }
        crate::widgets::contest_status::report_header(
            self.outcome()
                .unwrap_or(crate::widgets::contest_status::RunOutcome::Running),
            &self.skipped_members(),
        )
    }
}
/// Authoritative presentation state. Terminal committed state wins over stale prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LifecycleStatus {
    Running,
    HumanWaiting,
    Complete,
    CompleteWithOpenItems,
    Unjudged,
    Failed,
    Stopped,
    Cancelled,
    Superseded,
}
impl LifecycleStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::HumanWaiting => "waiting for you",
            Self::Complete => "Complete",
            Self::CompleteWithOpenItems => "Complete with open items",
            Self::Unjudged => "Complete · unjudged",
            Self::Failed => "Failed",
            Self::Stopped => "Stopped",
            Self::Cancelled => "Cancelled",
            Self::Superseded => "Superseded",
        }
    }
    pub fn is_terminal(self) -> bool {
        !matches!(self, Self::Running | Self::HumanWaiting)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContestLifecycle {
    pub id: ContestId,
    pub kind: ContestKind,
    pub status: LifecycleStatus,
    pub next_actions: String,
}
impl ContestLifecycle {
    /// Context help can use this without guessing whether a result is still running.
    pub fn context_line(&self) -> String {
        format!(
            "{}: {} · {}",
            if self.status.is_terminal() {
                "Latest result"
            } else if self.status == LifecycleStatus::HumanWaiting {
                "Waiting for you"
            } else {
                "Now running"
            },
            self.kind.as_str(),
            self.status.label()
        )
    }
}
#[derive(Debug, Clone)]
pub struct PickView {
    pub request: ContestPickRequested,
}
#[derive(Debug, Default)]
pub struct Session {
    /// Initial interactive replay boundary; reopening is not a provider start.
    pub quota_reopen_cursor: Option<Cursor>,
    pub quota_held_back: bool,
    pub quota_discard_confirmation: bool,
    pub quota_held_selection: Option<crate::free_quota::HeldJob>,
    pub quota_discard_target: Option<(WorkId, Cursor)>,
    pub(crate) quota_paid_pending: BTreeMap<EventId, (WorkId, Cursor)>,
    pub(crate) quota_paid_refusals: BTreeMap<(WorkId, Cursor), String>,
    pub(crate) quota_paid_error_row: Option<(WorkId, Cursor)>,
    pub presentation_epoch: u64,
    pub followup_cards: BTreeMap<MessageId, FollowupDisplay>,
    pub snapshot: RoomSnapshot,
    pub transcript: Transcript,
    failed_replies: BTreeMap<WorkId, MessageId>,
    work_states: BTreeMap<WorkId, (EventId, WorkStateEvent)>,
    work_started: BTreeMap<WorkId, DateTime>,
    provider_limits: BTreeMap<WorkId, String>,
    provider_retry: BTreeMap<WorkId, String>,
    /// Replacement identity belongs to the new work, not its logical target.
    replacements: BTreeMap<WorkId, (String, String)>,
    retried: BTreeSet<WorkId>,
    pending_retries: BTreeMap<EventId, WorkId>,
    pending_question_decision: Option<(EventId, EventId, String)>,
    pub contests: BTreeMap<ContestId, ContestView>,
    superseded_prd_refusals: BTreeSet<ContestId>,
    pub pick: Option<PickView>,
    pub seen: BTreeSet<EventId>,
    pub recovery_dismissed: bool,
    pub last_error: Option<String>,
    pub phase_notice: Option<(ContestId, String)>,
    pub error_payload: Option<ErrorPayload>,
    error_request: Option<EventId>,
    error_kind: Option<std::mem::Discriminant<Request>>,
    current_kind: Option<std::mem::Discriminant<Request>>,
    cap_day: String,
    cap_limit: f64,
    cap_needed: Option<f64>,
    pub restored_messages: Option<usize>,
    /// What the human sent in this room, oldest first, rebuilt on restore.
    pub sent_inputs: Vec<String>,
    pub cleared_notice: bool,
    pub probes: BTreeMap<ContestId, crate::widgets::probe::ProbeView>,
    pub debates: BTreeMap<ContestId, crate::widgets::debate::DebateView>,
    pub tournaments: BTreeMap<ContestId, crate::widgets::tournament::TournamentView>,
    pub full_log_path: Option<std::path::PathBuf>,
    pub(crate) archived_tournament_through: Option<Cursor>,
    pub(crate) tournament_entry_changes: BTreeMap<MessageId, bool>,
    tournament_previous_text: BTreeMap<(ContestId, MemberNick), (u32, u64)>,
    tournament_ballots: BTreeMap<(ContestId, u32, u8), BTreeSet<MemberNick>>,
    pub debate_messages: BTreeSet<MessageId>,
    pub debate_streams: BTreeMap<MessageId, Delta>,
    pub cases: BTreeMap<CaseId, crate::widgets::case::CaseView>,
    pub census: BTreeMap<ContestId, crate::widgets::census::CensusView>,
    pub grills: BTreeMap<ContestId, crate::widgets::grill::GrillView>,
    pub stream_started: BTreeMap<MessageId, Duration>,
    pub stream_rates: BTreeMap<Nick, f64>,
}
/// The inputs the human typed and sent, oldest first, for composer recall.
fn sent_inputs(events: &[CommittedEnvelope]) -> Vec<String> {
    events
        .iter()
        .filter(|e| e.base.sender == Actor::Me)
        .filter_map(|e| match &e.content {
            EnvelopePayload::UserMessage(m)
                if saved_followup_source(m.input.text.as_str()).is_none() =>
            {
                Some(m.input.text.as_str().to_owned())
            }
            _ => None,
        })
        .collect()
}
impl Session {
    pub fn probe_participant_status(&self, nick: &MemberNick) -> Option<String> {
        self.probes.values().find_map(|view| {
            let state = view.state.as_ref()?;
            if state.state.is_terminal() {
                return None;
            }
            let setup = view.setup.as_ref()?;
            let role = if setup.sitting_out.as_ref() == Some(nick) {
                "sitting out"
            } else if setup.explainers.contains(nick) {
                "explainer"
            } else if setup.checkers.contains(nick) {
                "checker"
            } else {
                return None;
            };
            Some(format!(
                "probe · {role} · {}",
                squad_protocol::human::label(&state.state)
            ))
        })
    }

    pub fn restore(&mut self, mut snapshot: RoomSnapshot) {
        if self.quota_reopen_cursor.is_none() && self.seen.is_empty() {
            self.quota_reopen_cursor = snapshot
                .cursor
                .or_else(|| snapshot.events.iter().map(|e| e.commit.seq).max());
        }
        self.quota_held_back = false;
        self.quota_discard_confirmation = false;
        self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
        let anchor = self.transcript.anchor;
        let follow = self.transcript.follow;
        let unread = self.transcript.unread_ids();
        let events = std::mem::take(&mut snapshot.events);
        let archived = std::mem::take(&mut snapshot.archived_tournament_entries);
        self.snapshot = snapshot;
        self.phase_notice = None;
        self.seen.clear();
        self.contests.clear();
        self.debates.clear();
        self.tournaments.clear();
        self.tournament_ballots.clear();
        self.archived_tournament_through = None;
        self.tournament_entry_changes.clear();
        self.tournament_previous_text.clear();
        self.grills.clear();
        self.probes.clear();
        self.debate_streams.clear();
        self.debate_messages.clear();
        self.cases.clear();
        self.census.clear();
        self.pick = None;
        self.transcript.clear();
        self.followup_cards.clear();
        self.failed_replies.clear();
        self.work_states.clear();
        let active_work_times = std::mem::take(&mut self.work_started);
        self.provider_limits.clear();
        self.provider_retry.clear();
        self.replacements.clear();
        self.retried.clear();
        self.pending_retries.clear();
        // Reduce history, then restore the newer authoritative room snapshot.
        let authoritative = self.snapshot.clone();
        let mut queue = FxQueue::new();
        let mut events = events;
        events.sort_by_key(|e| e.commit.seq);
        self.sent_inputs = sent_inputs(&events);
        for event in events {
            self.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Replay,
                Duration::ZERO,
                &mut queue,
            );
        }
        self.tournament_entry_changes
            .extend(authoritative.tournament_entry_changes);
        let reports = self
            .snapshot
            .context
            .records
            .iter()
            .filter(|record| {
                record.kind.as_str().ends_with(".report")
                    || matches!(
                        record.kind.as_str(),
                        "work.failed" | "case.opened" | "case.ruling"
                    )
            })
            .cloned()
            .collect::<Vec<_>>();
        self.snapshot.context = authoritative.context;
        for record in reports {
            if let Some(existing) = self
                .snapshot
                .context
                .records
                .iter_mut()
                .find(|existing| existing.event_id == record.event_id)
            {
                existing.content = record.content;
                existing.contest_id = record.contest_id;
                existing.case_id = record.case_id;
            } else {
                self.snapshot.context.records.push(record);
            }
        }
        self.snapshot.cursor = authoritative.cursor;
        self.snapshot.participants = authoritative.participants;
        self.snapshot.preflights = authoritative.preflights;
        self.snapshot.cancelled_admissions = authoritative.cancelled_admissions;
        self.retire_prd_preflights();
        self.snapshot.daily_spend = authoritative.daily_spend;
        self.snapshot.trophies = authoritative.trophies;
        self.snapshot.scoreboard = authoritative.scoreboard;
        if let Some(state) = self.snapshot.context.active_contest.clone() {
            let current = self
                .contests
                .get(&crate::widgets::contest_status::identity(&state).0)
                .and_then(|v| v.state.as_ref())
                .filter(|s| {
                    crate::widgets::contest_status::identity(s).1
                        >= crate::widgets::contest_status::identity(&state).1
                })
                .cloned()
                .unwrap_or(state);
            self.update_mode_state(current);
        }
        if self.snapshot.context.active_contest.is_none()
            && self.snapshot.context.pending_pick.is_none()
        {
            self.pick = None;
        }
        // Replayed timestamps include time while the application was closed.
        // Keep clocks already observed in this process (lag catch-up), and start
        // restored active work at this process's observation time.
        let resumed_at: DateTime = std::time::SystemTime::now().into();
        for (id, started) in &mut self.work_started {
            *started = active_work_times.get(id).copied().unwrap_or(resumed_at);
        }
        for presence in &self.snapshot.participants {
            if matches!(
                presence.status,
                PresenceStatus::Thinking | PresenceStatus::Streaming
            ) && let Some(id) = presence.work_id
            {
                self.work_started
                    .entry(id)
                    .or_insert_with(|| active_work_times.get(&id).copied().unwrap_or(resumed_at));
            }
        }
        self.restored_messages = Some(
            self.snapshot
                .context
                .records
                .iter()
                .filter(|r| r.message_id.is_some())
                .count(),
        );
        for (contest, members) in archived {
            let restored = self
                .snapshot
                .archived_tournament_entries
                .entry(contest)
                .or_default();
            for (member, original) in members {
                let entry = restored.entry(member).or_insert(original);
                *entry = (*entry).max(original);
            }
        }
        self.dismiss_error(); // Historical errors stay beside their failed work, never in the active banner.
        self.transcript.anchor = anchor.filter(|(id, _)| self.transcript.cards.contains_key(id));
        self.transcript.follow = follow;
        if !follow {
            self.transcript.restore_unread(unread);
        }
    }
    /// Keep standings and provenance in the room while the completed exchange
    /// lives in the flushed session log. The current round retains its full text.
    fn archive_tournament_rounds(&mut self, id: ContestId, current: u32, boundary: Cursor) {
        self.archived_tournament_through = Some(boundary);
        let archived_entries = self
            .snapshot
            .archived_tournament_entries
            .entry(id)
            .or_default();
        let mut archived_cases = BTreeSet::new();
        self.snapshot.events.retain_mut(|event| {
            match &mut event.content {
                EnvelopePayload::ContestReport(report) if report.contest_id == id
                    && report.data["tournamentEntryChunk"]["round"].as_u64()
                        .is_some_and(|round| round < u64::from(current)) => return false,
                EnvelopePayload::TournamentEntry(entry) if entry.contest_id == id && entry.round < current => {
                    if matches!(entry.outcome, DebateTurnOutcome::Completed { .. }) {
                        let current = (event.commit.seq, event.base.id);
                        let latest = archived_entries.entry(entry.entrant.clone()).or_insert(current);
                        *latest = (*latest).max(current);
                    }
                    self.transcript.cards.remove(&entry.generation.message_id);
                    self.tournament_entry_changes.remove(&entry.generation.message_id);
                    return false;
                }
                EnvelopePayload::ContestReport(report) if report.contest_id == id
                    && report.data.get("peerBallot").is_some()
                    && report.data["round"].as_u64().is_some_and(|round| round < u64::from(current)) => return false,
                EnvelopePayload::CaseOpened(case) if case.contest_id == Some(id)
                    && matches!(&case.material, CaseMaterial::Tournament { material } if material.round < current) => {
                    archived_cases.insert(case.case_id);
                    return false;
                }
                EnvelopePayload::TournamentRanking(rank) if rank.contest_id == id && rank.round < current => {
                    if let Some(peer) = &mut rank.peer {
                        peer.ballots.clear();
                    }
                    for row in &mut rank.ranking {
                        row.critique = None;
                    }
                }
                EnvelopePayload::TournamentResult(result) if result.contest_id == id && result.round < current => {
                    result.critique = None;
                }
                _ => {}
            }
            true
        });
        self.cases.retain(|id, _| !archived_cases.contains(id));
        if let Some(contest) = self.contests.get_mut(&id) {
            contest.reports.retain(|_, report| {
                report.data.get("peerBallot").is_none()
                    || report.data["round"]
                        .as_u64()
                        .is_none_or(|round| round >= u64::from(current))
            });
        }
        if let Some(view) = self.tournaments.get_mut(&id) {
            for round in view
                .rounds
                .iter_mut()
                .filter(|round| round.number < current)
            {
                round.entries.clear();
                for row in &mut round.ranking {
                    row.critique.clear();
                }
                round.vote_details.clear();
            }
        }
    }

    /// Add an older durable page while preserving newer authoritative state,
    /// reading anchor and the caller-owned pending request/draft.
    pub async fn page_older(&mut self, room: &dyn RoomPort) -> Result<usize, RoomError> {
        let before = self.snapshot.events.iter().map(|e| e.commit.seq).min();
        let page = room.page_events(before, 256).await?;
        let count = page
            .iter()
            .filter(|e| !self.seen.contains(&e.base.id))
            .count();
        let mut snapshot = self.snapshot.clone();
        snapshot.events.extend(page);
        self.restore(snapshot);
        Ok(count)
    }
    // A terminal contest retires its internal placeholder, but an explicit
    // follow-up or accepted ruling still owns a visible judge conversation.
    fn restore_case(&mut self, id: CaseId) {
        if self.cases.contains_key(&id) {
            return;
        }
        if let Some(opened) =
            self.snapshot
                .events
                .iter()
                .rev()
                .find_map(|event| match &event.content {
                    EnvelopePayload::CaseOpened(opened) if opened.case_id == id => {
                        Some(opened.clone())
                    }
                    _ => None,
                })
        {
            self.cases.insert(id, (&opened).into());
        }
    }
    fn restore_contest(&mut self, state: ContestState) {
        let id = match &state {
            ContestState::Generic(s) => s.contest_id,
            ContestState::Census(s) => s.contest_id,
            ContestState::Survey(s) => s.contest_id,
            ContestState::Probe(s) => s.contest_id,
            ContestState::Forge(s) => s.contest_id,
            ContestState::Tune(s) => s.contest_id,
            ContestState::BassAckwardsPrd(s) => s.contest_id,
            ContestState::Forecast(s) => s.contest_id,
            ContestState::Decide(s) => s.contest_id,
            ContestState::Negotiate(s) => s.contest_id,
            ContestState::BlowItUp(s) => s.contest_id,
            ContestState::NegativeNancy(s) => s.contest_id,
            ContestState::Readback(s) => s.contest_id,
            ContestState::Debugging(s) => s.contest_id,
            ContestState::Trace(s) => s.contest_id,
            ContestState::Rank(s) => s.contest_id,

            ContestState::Grill(s) => s.contest_id,
            ContestState::Debate(s) => s.debate_id,
            ContestState::Tournament(s) => s.contest_id,
            ContestState::Selection(s) => {
                if s.state == ContestSelectionStatus::AwaitingPick {
                    let eligible = self
                        .snapshot
                        .context
                        .pending_pick
                        .as_ref()
                        .filter(|p| p.contest_id == s.contest_id)
                        .map(|p| p.eligible.clone())
                        .unwrap_or_else(|| s.answers.iter().map(|a| a.nick.clone()).collect());
                    self.pick = Some(PickView {
                        request: ContestPickRequested {
                            contest_id: s.contest_id,
                            kind: s.kind,
                            question_message_id: s.question_message_id,
                            eligible: eligible.clone(),
                            required_picks: s.required_picks,
                            banner: String::new(),
                        },
                    });
                    self.snapshot.context.pending_pick = Some(PendingPick {
                        contest_id: s.contest_id,
                        mode: if s.kind == ContestKind::Grill {
                            QuestionFirstMode::Grill
                        } else {
                            QuestionFirstMode::Debate
                        },
                        eligible,
                    });
                } else {
                    self.pick = None;
                    self.snapshot.context.pending_pick = None;
                }
                s.contest_id
            }
        };
        if contest_active(&state) {
            self.snapshot.context.active_contest = Some(state.clone());
        } else {
            if self
                .snapshot
                .context
                .active_contest
                .as_ref()
                .is_some_and(|s| crate::widgets::contest_status::identity(s).0 == id)
            {
                self.snapshot.context.active_contest = None;
            }
            if self
                .snapshot
                .context
                .pending_human
                .as_ref()
                .is_some_and(|p| p.contest_id == id)
            {
                self.snapshot.context.pending_human = None;
            }
            if self
                .pick
                .as_ref()
                .is_some_and(|p| p.request.contest_id == id)
            {
                self.pick = None;
                self.snapshot.context.pending_pick = None;
            }
        }
        // A case can precede its owner's first state event, including in history.
        // Reclassify those cards once the owner is known (also on restore).
        if !contest_active(&state)
            || matches!(&state, ContestState::Tune(_) | ContestState::BlowItUp(_))
        {
            let previous = self.cases.len();
            self.cases.retain(|_, case| {
                case.opened.contest_id != Some(id)
                    || !case.entries.is_empty()
                    || case.original_verdict.is_some()
                    || case.failure.is_some()
            });
            if self.cases.len() != previous {
                self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
            }
        }
        let view = self.contests.entry(id).or_default();
        // The room snapshot can be newer than the replayed event page. Keep
        // typed widgets at that authoritative version before rejecting an
        // equal-version event from the live subscription.
        match &state {
            ContestState::Tune(s) => view.tune.state = Some(s.clone()),
            ContestState::BassAckwardsPrd(s) => view.bass_ackwards_prd.state = Some(s.clone()),
            ContestState::Forge(s) => view.forge.state = Some(s.clone()),
            ContestState::Forecast(s) => view.forecast.state = Some(s.clone()),
            ContestState::Decide(s) => view.decide.state = Some(s.clone()),
            ContestState::Negotiate(s) => view.negotiate.state = Some(s.clone()),
            ContestState::BlowItUp(s) => view.blow_it_up.state = Some(s.clone()),
            ContestState::Readback(s) => view.readback.state = Some(s.clone()),
            ContestState::Debugging(s) => view.debugging.state = Some(s.clone()),
            ContestState::Trace(s) => view.trace.state = Some(s.clone()),
            ContestState::Rank(s) => view.rank.state = Some(s.clone()),
            _ => {}
        }
        if let ContestState::Debate(s) = &state {
            view.debate = Some(s.clone());
            self.debates
                .entry(id)
                .and_modify(|v| {
                    v.apply_state(s, &DebateTransition::RoundEntered);
                    v.verdict_entered |=
                        matches!(s.state, DebateStatus::Judging | DebateStatus::Completed);
                })
                .or_insert_with(|| s.into());
        }
        view.state = Some(state.clone());
        if !contest_active(&state)
            && self
                .phase_notice
                .as_ref()
                .is_some_and(|(owner, _)| *owner == id)
        {
            self.phase_notice = None;
        }
        if !matches!(&state, ContestState::BassAckwardsPrd(_))
            && crate::widgets::contest_status::outcome(&state)
                == crate::widgets::contest_status::RunOutcome::Complete
            && self
                .error_payload
                .as_ref()
                .and_then(|error| error.contest_id)
                .and_then(|failed| self.contests.get(&failed))
                .and_then(|failed| failed.state.as_ref())
                .is_some_and(|failed| crate::save::kind_of(failed) == crate::save::kind_of(&state))
        {
            self.dismiss_error();
        }
    }
    /// Register every request, including local save/export jobs, before its result.
    /// Recovery only retires request errors from the same request kind.
    pub fn begin_request(&mut self, request: &Request) {
        if matches!(
            request,
            Request::Retry { .. } | Request::FollowupStart { .. } | Request::FollowupApprove { .. }
        ) {
            self.dismiss_error();
        }
        if let Request::FreeQuotaPaidFor {
            request_id,
            work_id: Some(work),
            ..
        } = request
            && let Some(marker) = crate::free_quota::marker_for(self, *work)
        {
            self.quota_paid_pending.insert(*request_id, (*work, marker));
        }
        self.current_kind = Some(std::mem::discriminant(request));
        if let Request::QuestionConfirm {
            request_id, run_id, ..
        }
        | Request::QuestionCancel { request_id, run_id } = request
        {
            self.pending_question_decision =
                self.snapshot.preflights.iter().find_map(|plan| match plan {
                    PendingPreflight::Question(plan) if plan.run_id == *run_id => {
                        Some((*request_id, *run_id, plan.receipt_id.clone()))
                    }
                    _ => None,
                });
        }

        if let Request::Retry {
            request_id,
            work_id,
        } = request
        {
            self.pending_retries.insert(*request_id, *work_id);
        }
    }
    pub fn dismiss_error(&mut self) {
        self.quota_paid_error_row = None;
        self.recovery_dismissed = true;
        self.last_error = None;
        self.error_payload = None;
        self.error_request = None;
        self.error_kind = None;
    }
    pub(crate) fn failure_phase(&self, error: &ErrorPayload) -> String {
        let work = error
            .work_id
            .and_then(|id| self.work_states.get(&id))
            .map(|(_, w)| w);
        let who = work
            .map(|w| w.target.to_string())
            .unwrap_or_else(|| "Model".into());
        let step = error
            .contest_id
            .and_then(|id| self.contests.get(&id))
            .and_then(|view| {
                view.steps
                    .values()
                    .find(|s| s.assignments.iter().any(|a| a.work_id == error.work_id))
                    .map(|step| (view.state.as_ref(), step))
            });
        let phase = step
            .map(|(state, step)| {
                if matches!(state, Some(ContestState::BassAckwardsPrd(_))) {
                    match step.ordinal {
                        1 => "PRD completion criteria".into(),
                        2 => "PRD shared criteria".into(),
                        3 => "PRD tree".into(),
                        4 => "PRD merge".into(),
                        5 => "PRD review".into(),
                        6 => "PRD revision".into(),
                        7 => "PRD must-haves".into(),
                        8 => "PRD finalization".into(),
                        _ => format!("PRD step {}", step.ordinal),
                    }
                } else {
                    let failed = step
                        .assignments
                        .iter()
                        .filter(|a| {
                            a.work_id.is_some_and(|id| {
                                Some(id) == error.work_id
                                    || self
                                        .work_states
                                        .get(&id)
                                        .is_some_and(|(_, w)| w.status == WorkStatus::Failed)
                            })
                        })
                        .count();
                    format!(
                        "Step {} · {} · {}/{} assignments",
                        step.ordinal,
                        crate::widgets::contest_status::move_label(&step.move_name),
                        failed,
                        step.assignments.len()
                    )
                }
            })
            .unwrap_or_else(|| "contest call".into());
        format!("{who} · {phase}")
    }
    fn set_error(&mut self, error: &ErrorPayload) {
        self.quota_paid_error_row = None;
        self.recovery_dismissed = false;
        self.last_error = Some(if error.contest_id.is_some() {
            format!(
                "{} failed: {}. F7 details.",
                self.failure_phase(error),
                squad_core::contest_failure::reason(error)
            )
        } else {
            crate::actions::notice_message(error.text.as_str())
        });
        self.error_payload = Some(error.clone());
        self.error_request = None;
        self.error_kind = None;
        self.cap_day = self.snapshot.daily_spend.day.clone();
        self.cap_limit = self.snapshot.daily_spend.limit_usd;
        // The wire code identifies cap errors. The optional numeric detail is
        // conservative: absent an estimate, only rollover or success retires it.
        self.cap_needed = if error.code == ErrorCode::DAILY_MAX_REACHED {
            let amounts: Vec<f64> = error
                .text
                .as_str()
                .split('$')
                .skip(1)
                .filter_map(|s| s.split_whitespace().next()?.parse().ok())
                .collect();
            if amounts.len() == 3 {
                Some(amounts[1] + amounts[2])
            } else {
                self.snapshot.preflights.first().map(|p| {
                    let reserved = match p {
                        PendingPreflight::Question(p) => {
                            p.quote.upper_bound_micros as f64 / 1_000_000.0
                        }
                        PendingPreflight::Debate(p) => p.estimate.reserved_usd,
                        PendingPreflight::Contest(p) => p.estimate.reserved_usd,
                    };
                    self.snapshot.daily_spend.spent_usd
                        + self.snapshot.daily_spend.reserved_usd
                        + reserved
                })
            }
        } else {
            None
        };
    }
    pub fn note_result(&mut self, result: &RequestResult) {
        let resolved = match result {
            RequestResult::Accepted { request_id, .. }
            | RequestResult::Rejected { request_id, .. }
            | RequestResult::PendingConfirmation { request_id, .. } => Some(*request_id),
            _ => None,
        };
        if self
            .pending_question_decision
            .as_ref()
            .is_some_and(|(id, _, _)| Some(*id) == resolved)
            && let Some((_, run_id, receipt_id)) = self.pending_question_decision.take()
            && matches!(result, RequestResult::Accepted { .. })
        {
            // An acknowledgement consumes its reviewed receipt, including
            // cancellation with no feed events. A replacement stays visible.
            self.snapshot.preflights.retain(|plan| {
                !matches!(plan, PendingPreflight::Question(plan)
                    if plan.run_id == run_id && plan.receipt_id == receipt_id)
            });
        }

        if let RequestResult::Accepted { request_id, .. } = result
            && let Some(work) = self.pending_retries.get(request_id)
            && let Some(message) = self.failed_replies.get(work)
            && let Some(card) = self.transcript.cards.get_mut(message)
        {
            card.text = "Retrying…".into();
            card.pending_text.clear();
            card.complete = false;
            card.terminal = None;
            self.transcript.finish(*message);
            if self
                .error_payload
                .as_ref()
                .is_some_and(|e| e.work_id == Some(*work))
            {
                self.dismiss_error();
            }
        }
        match result {
            RequestResult::Rejected { error, request_id } => {
                self.pending_retries.remove(request_id);
                self.set_error(error);
                self.error_request = Some(*request_id);
                self.error_kind = self.current_kind;
            }
            RequestResult::Accepted { request_id, .. }
                if self.error_request == Some(*request_id)
                    || (self.error_kind.is_some()
                        && self.error_kind == self.current_kind
                        && self
                            .error_payload
                            .as_ref()
                            .is_some_and(|e| e.work_id.is_none())) =>
            {
                self.dismiss_error()
            }
            RequestResult::Internal(_)
                if self.error_kind.is_some()
                    && self.error_kind == self.current_kind
                    && self
                        .error_payload
                        .as_ref()
                        .is_some_and(|e| e.work_id.is_none()) =>
            {
                self.dismiss_error()
            }
            _ => {}
        }
        let response = match result {
            RequestResult::Accepted { request_id, .. }
            | RequestResult::Rejected { request_id, .. } => Some(*request_id),
            _ => None,
        };
        if let Some(key) = response.and_then(|id| self.quota_paid_pending.remove(&id)) {
            match result {
                RequestResult::Rejected { error, .. } => {
                    self.quota_paid_refusals.insert(key, error.text.to_string());
                    self.quota_paid_error_row = Some(key);
                }
                RequestResult::Accepted { .. } => {
                    self.quota_paid_refusals.remove(&key);
                }
                _ => {}
            }
        }
    }
    /// Resolve pause actions against canonical contest state after a resync. Most
    /// calls borrow the snapshot; only a stale projection requires a copy.
    pub fn command_context(&self) -> std::borrow::Cow<'_, ParseContext> {
        let context = &self.snapshot.context;
        let canonical = context.active_contest.as_ref().and_then(|state| {
            self.contests
                .get(&crate::widgets::contest_status::identity(state).0)
                .and_then(|view| view.state.as_ref())
        });
        let stale_active = canonical.is_some_and(|state| {
            Some(state) != context.active_contest.as_ref()
                || crate::widgets::contest_status::outcome(state)
                    != crate::widgets::contest_status::RunOutcome::Running
        });
        let stale_human = context.pending_human.is_some() && self.pending_human().is_none();
        let stale_pick = context.pending_pick.as_ref().is_some_and(|pick| {
            self.contest_lifecycle(pick.contest_id)
                .is_some_and(|l| l.status.is_terminal())
        });
        if !stale_active && !stale_human && !stale_pick {
            return std::borrow::Cow::Borrowed(context);
        }
        let mut current = context.clone();
        if let Some(state) = canonical {
            current.active_contest = (crate::widgets::contest_status::outcome(state)
                == crate::widgets::contest_status::RunOutcome::Running)
                .then(|| state.clone());
        }
        if stale_human {
            current.pending_human = None;
        }
        if stale_pick {
            current.pending_pick = None;
        }
        std::borrow::Cow::Owned(current)
    }

    /// Terminal committed state fences a stale pending-human projection.
    pub fn pending_human(&self) -> Option<&squad_protocol::parser::PendingHuman> {
        let pending = self.snapshot.context.pending_human.as_ref()?;
        let state = self
            .contests
            .get(&pending.contest_id)
            .and_then(|view| view.state.as_ref())
            .or_else(|| {
                self.snapshot
                    .context
                    .active_contest
                    .as_ref()
                    .filter(|state| {
                        crate::widgets::contest_status::identity(state).0 == pending.contest_id
                    })
            });
        if state.is_some_and(|state| {
            crate::widgets::contest_status::outcome(state)
                != crate::widgets::contest_status::RunOutcome::Running
        }) {
            return None;
        }
        Some(pending)
    }

    pub fn contest_lifecycle(&self, id: ContestId) -> Option<ContestLifecycle> {
        use crate::widgets::contest_status::{self, RunOutcome};
        let view = self.contests.get(&id)?;
        let state = view.state.as_ref()?;
        let kind = contest_status::identity(state).2;
        let mut status = match contest_status::outcome(state) {
            RunOutcome::Running => LifecycleStatus::Running,
            RunOutcome::Complete => LifecycleStatus::Complete,
            RunOutcome::Failed => LifecycleStatus::Failed,
            RunOutcome::Stopped => LifecycleStatus::Stopped,
            RunOutcome::Cancelled => LifecycleStatus::Cancelled,
        };
        let mut next_actions = if status.is_terminal() {
            if matches!(state, ContestState::Debate(s) if s.state == DebateStatus::CompleteUnjudged)
            {
                status = LifecycleStatus::Unjudged;
            } else if status == LifecycleStatus::Complete
                && view.artifacts.values().any(|a| {
                    a.artifact_kind.as_str() == "readback.report"
                        && a.body
                            .as_ref()
                            .and_then(|b| {
                                serde_json::from_value::<squad_protocol::readback::ReadbackReport>(
                                    b.clone(),
                                )
                                .ok()
                            })
                            .is_some_and(|r| {
                                r.rounds
                                    .last()
                                    .and_then(|round| {
                                        round.ledger.as_ref().map(|ledger| (round, ledger))
                                    })
                                    .is_some_and(|(round, ledger)| {
                                        ledger.entries.iter().any(|entry| {
                                            round
                                                .choices
                                                .as_ref()
                                                .and_then(|choices| {
                                                    choices.answers.get(&entry.entry_id)
                                                })
                                                .is_none()
                                        })
                                    })
                            })
                })
            {
                status = LifecycleStatus::CompleteWithOpenItems;
            }
            contest_status::action_row(self, state)
        } else if matches!(state, ContestState::Census(s) if s.status == CensusStatus::WaitingForPlan)
        {
            status = LifecycleStatus::HumanWaiting;
            "/continue keeps this plan · /continue \"replacement plan\" revises it · /stop cancels"
                .into()
        } else if let Some(pending) = self
            .snapshot
            .context
            .pending_human
            .as_ref()
            .filter(|p| p.contest_id == id)
        {
            status = LifecycleStatus::HumanWaiting;
            let answer = contest_status::command("/answer");
            let continue_command = contest_status::command("/continue");
            match pending.kind {
                ContestKind::Debugging => format!(
                    "{answer} {} <what you saw>",
                    pending
                        .outcome_labels
                        .first()
                        .map(String::as_str)
                        .unwrap_or("other")
                ),
                ContestKind::Readback => format!(
                    "{answer} {}: <your reading> · {continue_command} leaves items open",
                    (1..=pending.items.len() as u32)
                        .find(|n| !pending.answers.contains_key(n))
                        .unwrap_or(1)
                ),
                _ => format!("{answer} <your note> · {continue_command}"),
            }
        } else if crate::pause::is_human_wait(state) {
            status = LifecycleStatus::HumanWaiting;
            crate::pause::UNAVAILABLE_ROW.into()
        } else if let Some(pick) = self.pick.as_ref().filter(|p| p.request.contest_id == id) {
            status = LifecycleStatus::HumanWaiting;
            format!(
                "Choose {} @names from the answers above; Enter sends, Esc cancels.",
                pick.request.required_picks
            )
        } else {
            contest_status::command("/stop").into()
        };
        if self.superseded_prd_refusals.contains(&id) {
            status = LifecycleStatus::Superseded;
            next_actions = "Superseded by a later admitted PRD. Read the current result or return to the room.".into();
        }
        Some(ContestLifecycle {
            id,
            kind,
            status,
            next_actions,
        })
    }
    /// Shared help/hint snapshot: read this at render time so completion cannot leave
    /// a stale "Now running" notice. Actions are parser/binding inventory backed.
    pub fn latest_lifecycle(&self) -> Option<ContestLifecycle> {
        self.snapshot
            .context
            .active_contest
            .as_ref()
            .map(|s| crate::widgets::contest_status::identity(s).0)
            .or_else(|| crate::widgets::contest_status::latest_contest(self))
            .and_then(|id| self.contest_lifecycle(id))
    }
    pub fn active_contest(&self) -> bool {
        self.snapshot
            .context
            .active_contest
            .as_ref()
            .is_some_and(|state| {
                self.contest_lifecycle(crate::widgets::contest_status::identity(state).0)
                    .map_or_else(
                        || contest_active(state),
                        |lifecycle| !lifecycle.status.is_terminal(),
                    )
            })
    }
    fn update_mode_state(&mut self, state: ContestState) {
        // Catch-up events still advance their own views, but another running
        // contest can already own the room in the authoritative snapshot.
        let id = mode_identity(&state).map(|(id, _)| id);
        let owner = self
            .snapshot
            .context
            .active_contest
            .clone()
            .filter(|active| {
                contest_active(active)
                    && Some(crate::widgets::contest_status::identity(active).0) != id
            });
        self.restore_contest(state);
        if owner.is_some() {
            self.snapshot.context.active_contest = owner;
        }
    }
    /// Explicit retry is available only for an unsuperseded ordinary failure.
    pub fn can_retry(&self, work: WorkId) -> bool {
        self.work_states.get(&work).is_some_and(|(_, w)| {
            w.status == WorkStatus::Failed
                && w.contest_id.is_none()
                && w.case_id.is_none()
                && !self.retried.contains(&work)
                && !self
                    .pending_retries
                    .values()
                    .any(|pending| *pending == work)
        })
    }
    /// Only completed ordinary replies that remain current can be regenerated.
    pub fn can_regenerate(&self, message: MessageId) -> bool {
        self.transcript.cards.get(&message).is_some_and(|c| {
            c.complete
                && !self.transcript.superseded.contains_key(&message)
                && c.work_id.is_some_and(|id| {
                    self.work_states.get(&id).is_some_and(|(_, w)| {
                        w.status == WorkStatus::Completed
                            && w.contest_id.is_none()
                            && w.case_id.is_none()
                    })
                })
        })
    }
    pub fn can_stop(&self, message: MessageId) -> bool {
        self.transcript.cards.get(&message).is_some_and(|c| {
            c.work_id.is_some_and(|id| self.work_in_flight(id))
                && !self.transcript.superseded.contains_key(&message)
        })
    }
    /// The failed card's diagnostic. A retryable reply always shows the retry
    /// steps exactly once; a reply that is not a contest is never told to
    /// rerun one.
    fn failure_next_step(&self, work: WorkId, error: &ErrorPayload) -> String {
        const RETRY_STEPS: &str = "F6, then ↑/↓ to this reply, then t";
        if !self.can_retry(work) {
            return self.retry_next_action(work).to_string();
        }
        let class = crate::help::classify_error(error);
        let mut next = crate::help::next_action(class).message;
        if next.to_lowercase().contains("contest") {
            next = match class {
                crate::help::DeadEnd::InvalidOutput => "The output was malformed.".into(),
                _ => "Inspect the error details.".into(),
            };
        }
        if !next.contains(RETRY_STEPS) {
            next.push_str(&format!(" To retry: {RETRY_STEPS}."));
        }
        next.replace(RETRY_STEPS, &format!("From Input: {RETRY_STEPS}"))
    }
    pub fn retry_next_action(&self, work: WorkId) -> &'static str {
        if self.can_retry(work) {
            "From Input: F6, then ↑/↓ to this reply, then t"
        } else if self
            .work_states
            .get(&work)
            .is_some_and(|(_, w)| w.contest_id.is_some())
        {
            let contest = self.work_states[&work].1.contest_id.expect("contest work");
            let state = self
                .contests
                .get(&contest)
                .and_then(|view| view.state.as_ref())
                .or_else(|| {
                    self.snapshot
                        .context
                        .active_contest
                        .as_ref()
                        .filter(|state| {
                            crate::widgets::contest_status::identity(state).0 == contest
                        })
                });
            if state.is_some_and(|state| {
                crate::widgets::contest_status::outcome(state)
                    == crate::widgets::contest_status::RunOutcome::Running
            }) {
                "the contest continues; wait, or /stop to end it"
            } else {
                "rerun the contest"
            }
        } else {
            "send again: Up recalls it"
        }
    }
    fn replace_failed_identity(&mut self, work: WorkId, actual: MessageId) {
        let Some(old) = self.failed_replies.remove(&work) else {
            return;
        };
        self.snapshot
            .context
            .records
            .retain(|r| !(r.kind.as_str() == "work.failed" && r.message_id == Some(old)));
        if old != actual {
            self.transcript.cards.remove(&old);
            self.snapshot
                .context
                .records
                .retain(|r| r.message_id != Some(old));
            self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
        }
    }
    /// Keep a work-scoped failure with its reply when the active notice retires.
    fn annotate_error(&mut self, error: &ErrorPayload) {
        let Some(work) = error.work_id else {
            return;
        };
        let next = self.failure_next_step(work, error);
        let message = format!(
            "{}\n{next}",
            if error.contest_id.is_some() {
                squad_core::contest_failure::reason(error)
            } else {
                crate::actions::notice_message(error.text.as_str())
            },
        );
        let mut changed = Vec::new();
        for card in self
            .transcript
            .cards
            .values_mut()
            .filter(|c| c.work_id == Some(work))
        {
            if !card.text.contains(&message) {
                card.text.push_str(&format!("\n\nError: {message}"));
                changed.push(card.id);
            }
        }
        for id in changed {
            self.transcript.finish(id);
        }
    }
    /// Returns whether static content changed immediately. Stream deltas become
    /// visible on their 50 ms batching deadline, independent of feed pressure.
    pub fn reduce(
        &mut self,
        item: FeedItem,
        origin: FeedOrigin,
        now: Duration,
        queue: &mut FxQueue,
    ) -> bool {
        let (base, content, committed) = match &item {
            FeedItem::Committed(e) => (&e.base, &e.content, Some(&e.commit)),
            FeedItem::Delta(e) | FeedItem::Presence(e) => (&e.base, &e.content, None),
        };
        if let Some(commit) = committed {
            if !self.seen.insert(base.id) {
                return false;
            }
            self.snapshot.cursor = Some(
                self.snapshot
                    .cursor
                    .map_or(commit.seq, |c| c.max(commit.seq)),
            );
        }
        if let Some((id, version)) = mode_payload(content).as_ref().and_then(mode_identity)
            && self
                .contests
                .get(&id)
                .and_then(|view| view.state.as_ref())
                .and_then(mode_identity)
                .is_some_and(|(_, current)| current >= version)
        {
            if let FeedItem::Committed(event) = item {
                self.snapshot.events.push(event);
            }
            return false;
        }
        if let EnvelopePayload::SystemNotice(notice) = content
            && notice.code.as_str() == "MODEL_FAILOVER"
            && let Some(failed) = notice.work_id.and_then(|id| self.work_states.get(&id))
        {
            // The router commits failed work, queued replacement, then this
            // notice together. Recover the same association during live/replay.
            let replacement = self.snapshot.events.iter().rev().find_map(|event| {
                let EnvelopePayload::WorkState(work) = &event.content else {
                    return None;
                };
                (work.status == WorkStatus::Queued
                    && work.work_id != failed.1.work_id
                    && work.trigger_event_id == failed.1.trigger_event_id
                    && work.target == failed.1.target
                    && work.contest_id == failed.1.contest_id
                    && work.case_id == failed.1.case_id)
                    .then_some(work.work_id)
            });
            // Keep compatibility with already committed failover notices.
            let member = notice
                .text
                .as_str()
                .split_once(". ")
                .and_then(|(_, tail)| tail.split_once(" is "))
                .map(|(member, _)| member);
            if let (Some(work), Some(member)) = (replacement, member) {
                self.replacements
                    .insert(work, (member.to_owned(), notice.text.to_string()));
                if let Some(contest) = notice.contest_id
                    && let Some(card) = self
                        .contests
                        .get_mut(&contest)
                        .and_then(|view| view.work.get_mut(&work))
                {
                    card.target = format!("{} · {member}", failed.1.target);
                }
            }
        }
        if let EnvelopePayload::SystemNotice(notice) = content
            && notice.code.as_str() == "JUDGE_FALLBACK"
            && let Some(contest) = notice.contest_id
        {
            let member = notice
                .text
                .as_str()
                .split_once("Participant ")
                .and_then(|(_, tail)| tail.split_whitespace().next())
                .unwrap_or("Another model");
            let name = crate::now_what::display_member(member);
            self.dismiss_error();
            self.phase_notice = Some((
                contest,
                format!("{name} is judging instead; its own findings stay unruled"),
            ));
        }
        if let EnvelopePayload::SystemNotice(notice) = content
            && let Some(work) = notice.work_id
        {
            match notice.code.as_str() {
                "PROVIDER_LIMITS" => {
                    if !self.provider_limits.contains_key(&work) {
                        self.work_started.insert(work, base.created_at);
                    }
                    self.provider_limits.insert(work, notice.text.to_string());
                }
                "PROVIDER_RETRY" => {
                    self.provider_retry.insert(work, notice.text.to_string());
                }
                _ => {}
            }
        }
        if committed.is_some()
            && let EnvelopePayload::WorkState(w) = content
        {
            if matches!(w.status, WorkStatus::Queued | WorkStatus::Running) {
                if self
                    .error_payload
                    .as_ref()
                    .is_some_and(|e| e.work_id == Some(w.work_id))
                    && self
                        .work_states
                        .get(&w.work_id)
                        .is_some_and(|(_, old)| w.attempt > old.attempt)
                {
                    self.dismiss_error();
                }
                if self
                    .work_states
                    .get(&w.work_id)
                    .is_none_or(|(_, old)| old.attempt != w.attempt || old.status != w.status)
                {
                    self.work_started.insert(w.work_id, base.created_at);
                    self.provider_limits.remove(&w.work_id);
                }
            } else {
                self.work_started.remove(&w.work_id);
                self.provider_limits.remove(&w.work_id);
                self.provider_retry.remove(&w.work_id);
            }
            self.work_states.insert(w.work_id, (base.id, w.clone()));
        }
        if let EnvelopePayload::WorkState(w) = content
            && let Some(c) = w.contest_id.and_then(|id| self.contests.get_mut(&id))
            && let Some(v) = &mut c.survey
        {
            v.apply(content);
        }
        if let EnvelopePayload::WorkState(w) = content
            && let Some(id) = w.contest_id
        {
            let mut card = crate::widgets::contest_status::WorkCard::from_event(w);
            if self.replacements.contains_key(&w.work_id)
                && let Some(actor) = self.work_actor(w.work_id)
            {
                card.target = actor;
            }
            let view = self.contests.entry(id).or_default();
            match view.work.get(&w.work_id) {
                Some(old) if !old.accepts(&card) => {}
                _ => {
                    view.work.insert(w.work_id, card);
                }
            }
        }
        if let EnvelopePayload::ContestStep(step) = content {
            let prior_step = self
                .error_payload
                .as_ref()
                .filter(|e| e.contest_id == Some(step.contest_id))
                .and_then(|e| e.work_id)
                .and_then(|work| {
                    self.contests.get(&step.contest_id).and_then(|view| {
                        view.steps
                            .values()
                            .find(|s| s.assignments.iter().any(|a| a.work_id == Some(work)))
                    })
                });
            if prior_step.is_some_and(|prior| prior.ordinal < step.ordinal) {
                self.dismiss_error();
            }
            self.contests
                .entry(step.contest_id)
                .or_default()
                .steps
                .insert(step.ordinal, step.clone());
        }
        if committed.is_none()
            && matches!(
                content,
                EnvelopePayload::ProbeSetup(_)
                    | EnvelopePayload::ProbeState(_)
                    | EnvelopePayload::ProbeExplanation(_)
                    | EnvelopePayload::ProbeCheck(_)
                    | EnvelopePayload::ProbePrediction(_)
                    | EnvelopePayload::ProbeReport(_)
            )
        {
            return false;
        }
        if base.sender == Actor::System
            && let Some(commit) = committed
        {
            let epoch = crate::free_quota::current_epoch(self);
            let resolved = self
                .error_payload
                .as_ref()
                .is_some_and(|error| match content {
                    EnvelopePayload::WorkState(work)
                        if matches!(
                            work.status,
                            WorkStatus::Running
                                | WorkStatus::Completed
                                | WorkStatus::Failed
                                | WorkStatus::Cancelled
                        ) =>
                    {
                        crate::free_quota::resolves_hold_error(
                            error,
                            work.work_id,
                            commit.seq,
                            epoch,
                        )
                    }
                    EnvelopePayload::SystemNotice(notice)
                        if notice.code.as_str() == "FREE_QUOTA_REARMED" =>
                    {
                        notice.work_id.is_some_and(|work| {
                            crate::free_quota::resolves_hold_error(error, work, commit.seq, epoch)
                        })
                    }
                    EnvelopePayload::SystemNotice(notice)
                        if notice.code.as_str() == "FREE_QUOTA_PAID_APPROVED"
                            && notice.contest_id.is_some()
                            && notice.contest_id == error.contest_id =>
                    {
                        crate::free_quota::hold_facts(error).is_some_and(|facts| {
                            facts.marker_epoch == epoch && facts.marker_seq < commit.seq
                        })
                    }
                    _ => false,
                });
            if resolved {
                self.dismiss_error();
            }
        }
        if let EnvelopePayload::WorkState(w) = content
            && w.status == WorkStatus::Completed
            && self
                .error_payload
                .as_ref()
                .is_some_and(|e| e.work_id == Some(w.work_id))
        {
            self.dismiss_error();
        }
        let generation = match content {
            EnvelopePayload::MessageFinal(m) | EnvelopePayload::AgentReply(m) => {
                if self
                    .error_payload
                    .as_ref()
                    .is_some_and(|e| e.work_id == Some(m.completed.generation.work_id))
                {
                    self.dismiss_error();
                }
                Some(&m.completed.generation)
            }
            EnvelopePayload::DebateTurn(t) => Some(&t.generation),
            _ => None,
        };
        if generation.is_some_and(|g| {
            self.transcript
                .cards
                .get(&g.message_id)
                .is_some_and(|c| c.complete && c.attempt >= g.attempt)
        }) {
            return false;
        }
        match content {
            EnvelopePayload::TuneState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .tune
                .apply(base.id, content),
            EnvelopePayload::BassAckwardsPrdState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .bass_ackwards_prd
                .apply(base.id, content),
            EnvelopePayload::ForgeState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .forge
                .apply(base.id, content),
            EnvelopePayload::ForecastState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .forecast
                .apply(base.id, content),
            EnvelopePayload::DecideState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .decide
                .apply(base.id, content),
            EnvelopePayload::NegotiateState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .negotiate
                .apply(base.id, content),
            EnvelopePayload::BlowItUpState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .blow_it_up
                .apply(base.id, content),
            EnvelopePayload::NegativeNancyState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .negative_nancy
                .apply(base.id, content),
            EnvelopePayload::ReadbackState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .readback
                .apply(base.id, content),
            EnvelopePayload::DebuggingState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .debugging
                .apply(base.id, content),
            EnvelopePayload::TraceState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .trace
                .apply(base.id, content),
            EnvelopePayload::RankState(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .rank
                .apply(base.id, content),
            EnvelopePayload::ContestArtifact(a) => match a.kind {
                Some(ContestKind::Tune) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .tune
                    .apply(base.id, content),
                Some(ContestKind::BassAckwardsPrd) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .bass_ackwards_prd
                    .apply(base.id, content),
                Some(ContestKind::Forge) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .forge
                    .apply(base.id, content),
                Some(ContestKind::Forecast) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .forecast
                    .apply(base.id, content),
                Some(ContestKind::Decide) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .decide
                    .apply(base.id, content),
                Some(ContestKind::Negotiate) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .negotiate
                    .apply(base.id, content),
                Some(ContestKind::BlowItUp) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .blow_it_up
                    .apply(base.id, content),
                Some(ContestKind::NegativeNancy) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .negative_nancy
                    .apply(base.id, content),
                Some(ContestKind::Readback) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .readback
                    .apply(base.id, content),
                Some(ContestKind::Debugging) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .debugging
                    .apply(base.id, content),
                Some(ContestKind::Trace) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .trace
                    .apply(base.id, content),
                Some(ContestKind::Rank) => self
                    .contests
                    .entry(a.contest_id)
                    .or_default()
                    .rank
                    .apply(base.id, content),
                _ => {}
            },
            _ => {}
        }
        let mut cue = None;
        let mut immediate = true;
        match content {
            EnvelopePayload::GrillSetup(_)
            | EnvelopePayload::GrillState(_)
            | EnvelopePayload::GrillQuestion(_)
            | EnvelopePayload::GrillAnswer(_)
            | EnvelopePayload::GrillPass(_)
            | EnvelopePayload::GrillPlan(_)
            | EnvelopePayload::GrillComplete(_) => {
                if let Some(commit) = committed {
                    let event = CommittedEnvelope {
                        base: base.clone(),
                        commit: commit.clone(),
                        content: content.clone(),
                    };
                    if let EnvelopePayload::GrillState(s) = content {
                        self.restore_contest(ContestState::Grill(s.clone()));
                        if s.state.is_terminal() {
                            self.snapshot.preflights.retain(|p|!matches!(p,PendingPreflight::Contest(p) if p.contest_id==s.contest_id));
                        }
                        self.snapshot.context.active_contest = if s.state.is_terminal() {
                            None
                        } else {
                            Some(ContestState::Grill(s.clone()))
                        };
                    }
                    let id = match content {
                        EnvelopePayload::GrillSetup(v) => v.contest_id,
                        EnvelopePayload::GrillState(v) => v.contest_id,
                        EnvelopePayload::GrillQuestion(v) => v.contest_id,
                        EnvelopePayload::GrillAnswer(v) => v.contest_id,
                        EnvelopePayload::GrillPass(v) => v.contest_id,
                        EnvelopePayload::GrillPlan(v) => v.contest_id,
                        EnvelopePayload::GrillComplete(v) => v.contest_id,
                        _ => unreachable!(),
                    };
                    cue = self
                        .grills
                        .entry(id)
                        .or_insert_with(|| crate::widgets::grill::GrillView::new("", vec![]))
                        .apply_event(&event);
                }
            }
            EnvelopePayload::Delta(d) => {
                self.provider_retry.remove(&d.generation.work_id);
                // A replaced card no longer exists under the original message ID.
                // Its durable terminal event must still fence delayed old tokens.
                if self
                    .work_states
                    .get(&d.generation.work_id)
                    .is_some_and(|(_, w)| {
                        w.attempt >= d.generation.attempt
                            && matches!(
                                w.status,
                                WorkStatus::Failed | WorkStatus::Cancelled | WorkStatus::Completed
                            )
                    })
                {
                    return false;
                }
                let previous = self
                    .transcript
                    .cards
                    .get(&d.generation.message_id)
                    .or_else(|| {
                        self.failed_replies
                            .get(&d.generation.work_id)
                            .and_then(|id| self.transcript.cards.get(id))
                    });
                if previous.is_some_and(|card| {
                    card.attempt > d.generation.attempt
                        || (card.complete && card.attempt == d.generation.attempt)
                }) {
                    return false;
                }
                self.replace_failed_identity(d.generation.work_id, d.generation.message_id);
                use std::collections::btree_map::Entry;
                // Durable terminal outcomes always win over delayed/repeated deltas.
                let inserted = !self.transcript.cards.contains_key(&d.generation.message_id);
                let idx = self.transcript.cards.entry(d.generation.message_id);
                let card = match idx {
                    Entry::Vacant(v) => v.insert(crate::transcript::ReplyCard {
                        id: d.generation.message_id,
                        work_id: Some(d.generation.work_id),
                        terminal: None,
                        author: base.sender.clone(),
                        attempt: d.generation.attempt,
                        text: String::new(),
                        pending_text: String::new(),
                        next_chunk: 0,
                        complete: false,
                    }),
                    Entry::Occupied(v) => v.into_mut(),
                };
                if d.generation.attempt < card.attempt
                    || card.complete && d.generation.attempt == card.attempt
                {
                    return false;
                }
                let replaced = d.generation.attempt > card.attempt;
                if replaced {
                    card.attempt = d.generation.attempt;
                    card.work_id = Some(d.generation.work_id);
                    card.terminal = None;
                    card.text.clear();
                    card.pending_text.clear();
                    card.next_chunk = 0;
                    card.complete = false;
                }
                if d.chunk_index < card.next_chunk {
                    return false;
                }
                if card.text.is_empty()
                    && card.pending_text.is_empty()
                    && let Actor::Member(model) = &base.sender
                {
                    cue = Some(FxCue::BubbleOpened {
                        id: card.id,
                        model: model.clone(),
                    });
                }
                self.stream_started.entry(card.id).or_insert(now);
                if let Actor::Member(nick) = &base.sender {
                    let elapsed = now
                        .saturating_sub(self.stream_started[&card.id])
                        .as_secs_f64();
                    if elapsed > 0.1 {
                        self.stream_rates.insert(
                            nick.clone(),
                            (card.text.len() + card.pending_text.len()) as f64 / 4. / elapsed,
                        );
                    }
                }
                let visibility_changed = if d.debate_id.is_some()
                    || d.contest_id
                        .is_some_and(|id| self.tournaments.contains_key(&id))
                {
                    let changed = self.debate_messages.insert(card.id);
                    self.debate_streams.insert(card.id, d.clone());
                    changed
                } else {
                    false
                };
                card.next_chunk = d.chunk_index + 1;
                card.pending_text.push_str(&d.text);
                self.transcript.pending_delta(
                    d.generation.message_id,
                    inserted,
                    replaced || visibility_changed,
                );
                self.transcript
                    .batch_deadline
                    .get_or_insert(now + Duration::from_millis(50));
                immediate = false;
            }
            EnvelopePayload::UserMessage(m) => {
                cue = Some(FxCue::Catalogue {
                    effect: crate::fx::CatalogueEffect::Dispatch,
                    target: m.input.message_id.to_string(),
                    duration: Duration::from_millis(600),
                });
                let display = followup_display(&m.input, &self.snapshot.events);
                let visible = display
                    .as_ref()
                    .map_or_else(|| m.body.clone(), |d| d.message.clone());
                if let Some(display) = display {
                    self.followup_cards.insert(m.input.message_id, display);
                }
                self.transcript.complete(
                    m.input.message_id,
                    base.sender.clone(),
                    0,
                    visible.clone(),
                );
                self.record(
                    base,
                    committed,
                    "user.message",
                    Some(m.input.message_id),
                    None,
                    visible,
                );
            }
            EnvelopePayload::MessageFinal(m) | EnvelopePayload::AgentReply(m) => {
                self.work_started.remove(&m.completed.generation.work_id);
                self.provider_limits.remove(&m.completed.generation.work_id);
                self.provider_retry.remove(&m.completed.generation.work_id);
                self.replace_failed_identity(
                    m.completed.generation.work_id,
                    m.completed.generation.message_id,
                );
                if self.error_payload.as_ref().is_none_or(|error| {
                    error.work_id.is_some()
                        && (error.work_id == Some(m.completed.generation.work_id)
                            || error.related_event_id
                                != Some(m.completed.generation.trigger_event_id))
                }) {
                    self.dismiss_error();
                }
                self.transcript.complete(
                    m.completed.generation.message_id,
                    base.sender.clone(),
                    m.completed.generation.attempt,
                    m.content.clone(),
                );
                if let Some(card) = self
                    .transcript
                    .cards
                    .get_mut(&m.completed.generation.message_id)
                {
                    card.work_id = Some(m.completed.generation.work_id);
                }
                cue = Some(FxCue::BubbleCompleted {
                    id: m.completed.generation.message_id,
                });
                self.record(
                    base,
                    committed,
                    "message.final",
                    Some(m.completed.generation.message_id),
                    Some(m.in_reply_to_message_id),
                    m.content.clone(),
                );
            }
            EnvelopePayload::WorkState(w)
                if matches!(w.status, WorkStatus::Failed | WorkStatus::Cancelled) =>
            {
                // Work events exist even when the provider never emitted a token.
                if w.contest_id.is_none()
                    && w.case_id.is_none()
                    && let Target::Member(nick) = &w.target
                {
                    let id = self
                        .transcript
                        .cards
                        .values()
                        .find(|c| c.work_id == Some(w.work_id))
                        .map(|c| c.id)
                        .unwrap_or_else(|| {
                            w.work_id.to_string().parse().expect("UUID work identity")
                        });
                    if !self.transcript.cards.contains_key(&id) {
                        self.transcript.complete(
                            id,
                            Actor::Member(nick.clone()),
                            w.attempt,
                            String::new(),
                        );
                        self.transcript.cards.get_mut(&id).unwrap().work_id = Some(w.work_id);
                    }
                    self.failed_replies.insert(w.work_id, id);
                    let mut author = base.clone();
                    author.sender = Actor::Member(nick.clone());
                    self.snapshot.context.records.retain(|r| {
                        !(r.kind.as_str() == "work.failed" && r.message_id == Some(id))
                    });
                    self.record(
                        &author,
                        committed,
                        "work.failed",
                        Some(id),
                        None,
                        "Failed work".into(),
                    );
                }
                if let Some(case) = w.case_id.and_then(|id| self.cases.get_mut(&id)) {
                    case.failure = Some(
                        w.error
                            .as_ref()
                            .map(|e| {
                                if w.contest_id.is_some() {
                                    format!(
                                        "No decision from this call: {}. F7 opens call details.",
                                        squad_core::contest_failure::reason(e)
                                    )
                                } else {
                                    e.text.to_string()
                                }
                            })
                            .unwrap_or_else(|| "Work ended before a ruling".into()),
                    );
                }
                let next_action = self.retry_next_action(w.work_id);
                let mut changed = Vec::new();
                for card in self
                    .transcript
                    .cards
                    .values_mut()
                    .filter(|c| c.work_id == Some(w.work_id) && c.attempt <= w.attempt)
                {
                    if card.attempt < w.attempt {
                        card.text.clear();
                        card.pending_text.clear();
                    }
                    card.attempt = w.attempt;
                    card.text.push_str(&std::mem::take(&mut card.pending_text));
                    if card.text.is_empty() && w.error.is_none() {
                        card.text = format!(
                            "Work {} before output. {}",
                            squad_protocol::human::label(&w.status),
                            next_action
                        );
                    }
                    card.complete = true;
                    card.terminal = Some(w.status.clone());
                    cue = Some(FxCue::BubbleFailed { id: card.id });
                    changed.push(card.id);
                }
                for id in changed {
                    self.transcript.finish(id);
                }
                if let Some(error) = &w.error {
                    self.annotate_error(error);
                    self.set_error(error);
                    if let Target::Member(nick) = &w.target {
                        self.last_error = Some(format!(
                            "@{nick} failed: {}",
                            self.last_error.as_deref().unwrap_or_default()
                        ));
                    }
                }
            }
            EnvelopePayload::Presence(p) => {
                if matches!(
                    p.status,
                    PresenceStatus::Thinking | PresenceStatus::Streaming
                ) {
                    if let Some(work) = p.work_id {
                        self.work_started.entry(work).or_insert(p.observed_at);
                    }
                } else if let Some(work) = self
                    .snapshot
                    .participants
                    .iter()
                    .find(|old| old.nick == p.nick)
                    .and_then(|old| old.work_id)
                {
                    self.work_started.remove(&work);
                    self.provider_limits.remove(&work);
                    self.provider_retry.remove(&work);
                }
                self.snapshot.participants.retain(|old| old.nick != p.nick);
                self.snapshot.participants.push(p.clone());
            }
            EnvelopePayload::VarChange(v) => {
                self.snapshot.context.vars.insert(v.name.clone(), v.value);
            }
            EnvelopePayload::BudgetState(b) => {
                if self
                    .error_payload
                    .as_ref()
                    .is_some_and(|e| e.code == ErrorCode::DAILY_MAX_REACHED)
                    && ((!self.cap_day.is_empty() && b.day != self.cap_day)
                        || (b.limit_usd > self.cap_limit
                            && self.cap_needed.is_some_and(|needed| b.limit_usd > needed)))
                {
                    self.dismiss_error();
                }
                self.snapshot.daily_spend = DailySpendView {
                    day: b.day.clone(),
                    spent_usd: b.spent_usd,
                    reserved_usd: b.reserved_usd,
                    limit_usd: b.limit_usd,
                    unknown_calls: b.unknown_calls,
                };
                cue = Some(FxCue::DailySpendChanged);
            }
            EnvelopePayload::ScoresChanged(s) => {
                self.snapshot.scoreboard = s.scores.clone();
                self.snapshot.trophies = s
                    .scores
                    .iter()
                    .map(|score| (score.nick.clone(), score.trophies))
                    .collect();
            }
            EnvelopePayload::TournamentSetup(s) => {
                self.tournaments
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content);
            }
            EnvelopePayload::TournamentState(s) => {
                self.tournaments
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content);
                if let Some(commit) = committed
                    && s.state == TournamentStatus::Answering
                    && s.round > 1
                    && self.full_log_path.as_deref().is_some_and(|path| {
                        crate::tournament_scrollback::log_covers(path, commit.seq.get())
                            .unwrap_or(false)
                    })
                {
                    self.archive_tournament_rounds(s.contest_id, s.round, commit.seq);
                }
                self.restore_contest(ContestState::Tournament(s.clone()));
                self.snapshot.context.active_contest =
                    (!s.state.is_terminal()).then(|| ContestState::Tournament(s.clone()));
            }
            EnvelopePayload::TournamentEntry(e) => {
                if let DebateTurnOutcome::Completed { content, .. } = &e.outcome {
                    let work = e.generation.work_id.to_string();
                    self.snapshot.events.retain(|event| {
                        !matches!(&event.content, EnvelopePayload::ContestReport(report)
                            if report.data["tournamentEntryChunk"]["workId"].as_str() == Some(&work)
                                && report.data["tournamentEntryChunk"]["attempt"].as_u64()
                                    == Some(u64::from(e.generation.attempt)))
                    });
                    use std::hash::{DefaultHasher, Hash, Hasher};
                    let mut hasher = DefaultHasher::new();
                    content.hash(&mut hasher);
                    let fingerprint = hasher.finish();
                    let key = (e.contest_id, e.entrant.clone());
                    if let Some((previous_round, previous)) = self
                        .tournament_previous_text
                        .insert(key, (e.round, fingerprint))
                        && previous_round.checked_add(1) == Some(e.round)
                    {
                        self.tournament_entry_changes
                            .insert(e.generation.message_id, previous != fingerprint);
                    }
                }
                self.debate_streams.remove(&e.generation.message_id);
                self.debate_messages.insert(e.generation.message_id);
                if let Some(card) = self.transcript.cards.get_mut(&e.generation.message_id) {
                    card.complete = true;
                    self.transcript.finish(e.generation.message_id);
                }
                self.tournaments
                    .entry(e.contest_id)
                    .or_default()
                    .apply_payload(content);
                if matches!(e.outcome, DebateTurnOutcome::Forfeit { .. })
                    && self
                        .error_payload
                        .as_ref()
                        .is_some_and(|error| error.work_id == Some(e.generation.work_id))
                {
                    // The durable entrant card now owns this outcome and its next action.
                    self.dismiss_error();
                }
            }
            EnvelopePayload::TournamentRanking(r) => {
                if let Some(case) = self.cases.get_mut(&r.case_id) {
                    case.tournament_ranking = Some(r.clone());
                    case.failure = None;
                    case.settled = true;
                }
                cue = self
                    .tournaments
                    .entry(r.contest_id)
                    .or_default()
                    .apply_payload(content);
            }
            EnvelopePayload::TournamentResult(r) => {
                cue = self
                    .tournaments
                    .entry(r.contest_id)
                    .or_default()
                    .apply_payload(content);
            }
            EnvelopePayload::TournamentChampion(c) => {
                cue = self
                    .tournaments
                    .entry(c.contest_id)
                    .or_default()
                    .apply_payload(content);
                self.snapshot
                    .trophies
                    .insert(c.champion.clone(), c.trophies);
            }
            EnvelopePayload::CrosscheckSetup(s) => {
                self.contests
                    .entry(s.contest_id)
                    .or_default()
                    .crosscheck
                    .setup = Some(s.clone());
                cue = Some(FxCue::ModeBannerReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                    mode: crate::fx::ReportMode::Crosscheck,
                });
            }
            EnvelopePayload::CrosscheckState(s) => {
                self.record(
                    base,
                    committed,
                    "crosscheck.state",
                    None,
                    None,
                    format!("{{\"status\":\"{}\"}}", s.generic().status),
                );
                let plan=self.snapshot.events.iter().rev().find(|e|matches!(&e.content,EnvelopePayload::CrosscheckSetup(v) if v.contest_id==s.contest_id)).map(|e|e.base.id);
                let grid=self.snapshot.events.iter().rev().find(|e|matches!(&e.content,EnvelopePayload::CrosscheckGrid(v) if v.contest_id==s.contest_id)).map(|e|e.base.id);
                let cells = self
                    .contests
                    .get(&s.contest_id)
                    .map(|v| {
                        v.crosscheck
                            .report
                            .as_ref()
                            .map(|r| {
                                r.ledger
                                    .iter()
                                    .map(|c| c.cell.cell_id)
                                    .chain(
                                        r.residual_risks
                                            .iter()
                                            .filter_map(|r| r.id.as_str().parse::<CellId>().ok()),
                                    )
                                    .collect()
                            })
                            .unwrap_or_else(|| {
                                v.crosscheck
                                    .grid
                                    .as_ref()
                                    .map(|g| g.cells.iter().map(|c| c.cell_id).collect())
                                    .unwrap_or_default()
                            })
                    })
                    .unwrap_or_default();
                if let Some(r) = self.snapshot.context.records.last_mut() {
                    r.contest_id = Some(s.contest_id);
                    r.state_version = Some(s.state_version);
                    r.plan_event_id = plan;
                    r.grid_event_id = grid;
                    r.cell_ids = cells;
                }

                self.restore_contest(ContestState::Generic(s.generic()));
                self.contests
                    .entry(s.contest_id)
                    .or_default()
                    .crosscheck
                    .state = Some(s.clone());
                self.snapshot.context.active_contest =
                    (!s.status.is_terminal()).then(|| ContestState::Generic(s.generic()));
            }
            EnvelopePayload::CrosscheckPreflight(p) => {
                self.contests
                    .entry(p.base.contest_id)
                    .or_default()
                    .crosscheck
                    .preflight = Some(p.clone());
                self.snapshot
                    .preflights
                    .push(PendingPreflight::Contest(p.base.clone()));
            }
            EnvelopePayload::CrosscheckGoal(g) => {
                if let Some(setup) = self
                    .contests
                    .entry(g.contest_id)
                    .or_default()
                    .crosscheck
                    .setup
                    .as_mut()
                {
                    setup.goal = Some(g.goal.clone());
                }
            }
            EnvelopePayload::CrosscheckInventory(i) => {
                self.contests
                    .entry(i.contest_id)
                    .or_default()
                    .crosscheck
                    .inventories
                    .insert(i.member.clone(), i.clone());
            }
            EnvelopePayload::CrosscheckGrid(g) => {
                self.contests
                    .entry(g.contest_id)
                    .or_default()
                    .crosscheck
                    .grid = Some(g.clone());
            }
            EnvelopePayload::CrosscheckReview(r) => {
                let view = &mut self.contests.entry(r.contest_id).or_default().crosscheck;
                view.reviews
                    .extend(r.response.cells.iter().map(|c| (c.cell_id, c.clone())));
                if view.review_work_ids.insert(r.work_id) {
                    cue = Some(FxCue::CrosscheckCellsReady {
                        contest_id: r.contest_id.to_string().parse().expect("UUID"),
                        artifact_id: base.id,
                    });
                }
            }
            EnvelopePayload::CrosscheckAudit(a) => {
                self.contests
                    .entry(a.contest_id)
                    .or_default()
                    .crosscheck
                    .audits
                    .insert(a.auditor.clone(), a.clone());
            }
            EnvelopePayload::CrosscheckRuling(r) => {
                self.contests
                    .entry(r.contest_id)
                    .or_default()
                    .crosscheck
                    .ruling = Some(r.clone());
            }
            EnvelopePayload::CrosscheckReport(r) => {
                self.contests
                    .entry(r.contest_id)
                    .or_default()
                    .crosscheck
                    .report = Some(r.clone());
                cue = Some(FxCue::CrosscheckCellsReady {
                    contest_id: r.contest_id.to_string().parse().expect("UUID"),
                    artifact_id: base.id,
                });
            }
            EnvelopePayload::CrosscheckAcceptance(a) => {
                self.contests
                    .entry(a.contest_id)
                    .or_default()
                    .crosscheck
                    .acceptances
                    .push(a.clone());
            }
            EnvelopePayload::SurveySetup(s) => {
                let contest = self.contests.entry(s.contest_id).or_default();
                let first = contest.survey.as_ref().is_none_or(|v| {
                    !v.artifacts
                        .iter()
                        .any(|p| matches!(p, EnvelopePayload::SurveySetup(_)))
                });
                contest
                    .survey
                    .get_or_insert_with(Default::default)
                    .apply(content);
                if first {
                    cue = Some(FxCue::ModeBannerReady {
                        contest_id: s.contest_id.to_string().parse().expect("UUID"),
                        mode: crate::fx::cue::ReportMode::Survey,
                    });
                }
            }
            EnvelopePayload::SurveyState(s) => {
                self.restore_contest(ContestState::Survey(s.clone()));
                self.snapshot.context.active_contest = if s.state.is_terminal() {
                    None
                } else {
                    Some(ContestState::Survey(s.clone()))
                };
                self.contests
                    .entry(s.contest_id)
                    .or_default()
                    .survey
                    .get_or_insert_with(Default::default)
                    .apply(content);
            }
            EnvelopePayload::SurveyClaims(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .survey
                .get_or_insert_with(Default::default)
                .apply(content),
            EnvelopePayload::SurveyVote(s) | EnvelopePayload::SurveyRevote(s) => self
                .contests
                .entry(s.contest_id)
                .or_default()
                .survey
                .get_or_insert_with(Default::default)
                .apply(content),
            EnvelopePayload::SurveySelection(s) => {
                self.contests
                    .entry(s.contest_id)
                    .or_default()
                    .survey
                    .get_or_insert_with(Default::default)
                    .apply(content);
                cue = Some(FxCue::SurveyTallyReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                    artifact_id: base.id,
                });
            }
            EnvelopePayload::SurveyReport(s) => {
                self.contests
                    .entry(s.contest_id)
                    .or_default()
                    .survey
                    .get_or_insert_with(Default::default)
                    .apply(content);
                cue = Some(FxCue::SurveyTallyReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                    artifact_id: base.id,
                });
            }
            EnvelopePayload::ContestSetup(s) | EnvelopePayload::BassAckwardsPrdSetup(s) => {
                self.contests.entry(s.contest_id).or_default().setup = Some(s.clone())
            }
            EnvelopePayload::ContestState(s) => {
                self.restore_contest(s.clone());
                self.snapshot.context.active_contest = if contest_active(s) {
                    Some(s.clone())
                } else {
                    None
                };
            }
            EnvelopePayload::DebateState(s) => {
                let prior = self
                    .contests
                    .get(&s.debate_id)
                    .and_then(|v| v.debate.as_ref());
                if s.state == DebateStatus::Judging && prior.is_none_or(|p| p.state != s.state) {
                    cue = Some(FxCue::VerdictReady {
                        contest_id: s.debate_id.to_string().parse().expect("UUIDv7"),
                    });
                } else if s.state == DebateStatus::RoundRunning
                    && prior.is_none_or(|p| p.round != s.round || p.state != s.state)
                {
                    cue = Some(FxCue::RoundStarted {
                        contest_id: s.debate_id.to_string().parse().expect("UUIDv7"),
                        n: s.round,
                        final_round: s.round == s.total_rounds,
                    });
                }
                self.restore_contest(ContestState::Debate(s.clone()));
                self.snapshot.context.active_contest =
                    if contest_active(&ContestState::Debate(s.clone())) {
                        Some(ContestState::Debate(s.clone()))
                    } else {
                        None
                    };
            }
            EnvelopePayload::ProbeSetup(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
                cue = Some(FxCue::ModeBannerReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                    mode: crate::fx::ReportMode::Probe,
                });
            }
            EnvelopePayload::ProbeState(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
                self.restore_contest(ContestState::Probe(s.clone()));
                if s.state.is_terminal() {
                    self.snapshot.preflights.retain(
                        |p| !matches!(p,PendingPreflight::Contest(p) if p.contest_id==s.contest_id),
                    );
                }
                self.snapshot.context.active_contest = if s.state.is_terminal() {
                    None
                } else {
                    Some(ContestState::Probe(s.clone()))
                };
            }
            EnvelopePayload::ProbeExplanation(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
            }
            EnvelopePayload::ProbeCheck(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
            }
            EnvelopePayload::ProbePrediction(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
            }
            EnvelopePayload::ProbeReport(s) => {
                self.probes
                    .entry(s.contest_id)
                    .or_default()
                    .apply_payload(content, &base.sender);
                cue = Some(FxCue::ProbeTreeReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                });
            }
            EnvelopePayload::DebateSetup(s) => {
                if let Some(view) = self.debates.get_mut(&s.debate_id) {
                    *view = view.clone().with_setup(s, true);
                }
            }
            EnvelopePayload::CaseOpened(c) => {
                self.record(base, committed, "case.opened", None, None, String::new());
                if let Some(record) = self
                    .snapshot
                    .context
                    .records
                    .iter_mut()
                    .find(|record| record.event_id == base.id)
                {
                    record.case_id = Some(c.case_id);
                    record.contest_id = c.contest_id;
                }
                if let (Some(id), CaseMaterial::Probe(_)) = (c.contest_id, &c.material) {
                    self.probes
                        .entry(id)
                        .or_default()
                        .apply_payload(content, &base.sender);
                } else if !c.contest_id.is_some_and(|id| {
                    matches!(
                        self.contests.get(&id).and_then(|view| view.state.as_ref()),
                        Some(ContestState::Tune(_) | ContestState::BlowItUp(_))
                    ) || self
                        .contests
                        .get(&id)
                        .and_then(|v| v.state.as_ref())
                        .is_some_and(|s| !contest_active(s))
                }) {
                    // These cases scope internal judge work. Their accepted output
                    // is a contest artifact, not a standalone case.ruling.
                    // Tune currently uses Standalone material for these jobs, so
                    // classify by the owning contest rather than case material.
                    let mut view = crate::widgets::case::CaseView::from(c);
                    if let Some(tournament) = c
                        .contest_id
                        .and_then(|id| self.tournaments.get(&id))
                        .filter(|t| t.judge_model == "peers")
                    {
                        view.tournament_honorary_judge = Some(tournament.honorary_judge.clone());
                    }
                    self.cases.insert(c.case_id, view);
                }
            }
            EnvelopePayload::CaseRuling(r) => {
                self.record(
                    base,
                    committed,
                    "case.ruling",
                    None,
                    None,
                    r.content.to_string(),
                );
                if let Some(record) = self
                    .snapshot
                    .context
                    .records
                    .iter_mut()
                    .find(|record| record.event_id == base.id)
                {
                    record.case_id = Some(r.case_id);
                }
                self.restore_case(r.case_id);
                if let Some(c) = self.cases.get_mut(&r.case_id) {
                    c.add_ruling(r);
                }
            }
            EnvelopePayload::CaseFollowup(f) => {
                self.restore_case(f.case_id);
                let text = self
                    .snapshot
                    .context
                    .record(f.user_event_id)
                    .map(|r| r.content.clone())
                    .unwrap_or_default();
                if let Some(c) = self.cases.get_mut(&f.case_id) {
                    c.add_followup(f, &text);
                }
            }
            EnvelopePayload::DebateTurn(t) => {
                self.debate_messages.insert(t.generation.message_id);
                if let Some(view) = self.debates.get_mut(&t.debate_id) {
                    view.apply_turn(t);
                }
                let text = match &t.outcome {
                    DebateTurnOutcome::Completed { content, .. } => content.clone(),
                    DebateTurnOutcome::Forfeit { text, .. } => text.to_string(),
                };
                self.transcript.complete(
                    t.generation.message_id,
                    Actor::Member(t.speaker.clone()),
                    t.generation.attempt,
                    text,
                );
                cue = Some(FxCue::BubbleCompleted {
                    id: t.generation.message_id,
                });
            }
            EnvelopePayload::DebateRoundScore(s) => {
                if let Some(view) = self.debates.get_mut(&s.debate_id) {
                    view.apply_score(s);
                }
                self.contests
                    .entry(s.debate_id)
                    .or_default()
                    .scores
                    .insert(s.round, s.clone());
                cue = Some(FxCue::ScorePosted {
                    contest_id: s.debate_id.to_string().parse().expect("UUIDv7"),
                    round: s.round,
                });
            }
            EnvelopePayload::Verdict(v) => {
                self.restore_case(v.case_id);
                if let Some(case) = self.cases.get_mut(&v.case_id) {
                    case.original_verdict = Some(base.id);
                }
                self.contests.entry(v.debate_id).or_default().verdict = Some(v.clone());
                self.record(
                    base,
                    committed,
                    "debate.verdict",
                    Some(v.completed.generation.message_id),
                    None,
                    v.verdict.verdict.reasoning.clone(),
                );
                cue = Some(FxCue::Catalogue {
                    effect: crate::fx::CatalogueEffect::Verdict,
                    target: v.debate_id.to_string(),
                    duration: Duration::from_secs(6),
                });
            }
            EnvelopePayload::TuneState(s) => {
                self.update_mode_state(ContestState::Tune(s.clone()));
            }
            EnvelopePayload::BassAckwardsPrdState(s) => {
                // Historical logs may lack a preflight result on admission refusal.
                // Only this contest's admission modal expires when its state advances.
                if s.state != BassAckwardsPrdStatus::Preflight {
                    self.snapshot.preflights.retain(
                        |p| !matches!(p, PendingPreflight::Contest(p) if p.contest_id == s.contest_id),
                    );
                }
                self.update_mode_state(ContestState::BassAckwardsPrd(s.clone()));
            }
            EnvelopePayload::ForgeState(s) => {
                self.update_mode_state(ContestState::Forge(s.clone()));
            }
            EnvelopePayload::ForecastState(s) => {
                self.update_mode_state(ContestState::Forecast(s.clone()));
            }
            EnvelopePayload::DecideState(s) => {
                self.update_mode_state(ContestState::Decide(s.clone()));
            }
            EnvelopePayload::NegotiateState(s) => {
                self.update_mode_state(ContestState::Negotiate(s.clone()));
            }
            EnvelopePayload::BlowItUpState(s) => {
                self.update_mode_state(ContestState::BlowItUp(s.clone()));
            }
            EnvelopePayload::NegativeNancyState(s) => {
                let state = ContestState::NegativeNancy(s.clone());
                self.snapshot.context.active_contest =
                    contest_active(&state).then(|| state.clone());
                self.restore_contest(state);
            }
            EnvelopePayload::ReadbackState(s) => {
                self.update_mode_state(ContestState::Readback(s.clone()));
            }
            EnvelopePayload::DebuggingState(s) => {
                self.update_mode_state(ContestState::Debugging(s.clone()));
            }
            EnvelopePayload::TraceState(s) => {
                self.update_mode_state(ContestState::Trace(s.clone()));
            }
            EnvelopePayload::RankState(s) => {
                self.update_mode_state(ContestState::Rank(s.clone()));
            }
            EnvelopePayload::ContestHumanRequested(v) => {
                self.snapshot.context.pending_human = Some(v.pending.clone());
            }
            EnvelopePayload::ContestHumanAnswered(v) => {
                if v.complete {
                    self.snapshot.context.pending_human = None;
                } else {
                    let mut events = self.snapshot.events.clone();
                    if let Some(commit) = committed {
                        events.push(CommittedEnvelope {
                            base: base.clone(),
                            content: content.clone(),
                            commit: commit.clone(),
                        });
                    }
                    self.snapshot.context.pending_human = parser::restore_pending_human(&events);
                }
            }
            EnvelopePayload::ContestArtifact(a) => {
                if a.artifact_kind.as_str() == "crosscheck.cell"
                    && let Some(work_id) = a.work_id
                    && let Ok(response) = validation::decode::<CrosscheckReviewResponse>(&a.data)
                {
                    let view = &mut self.contests.entry(a.contest_id).or_default().crosscheck;
                    view.reviews
                        .extend(response.cells.into_iter().map(|c| (c.cell_id, c)));
                    if view.review_work_ids.insert(work_id) {
                        cue = Some(FxCue::CrosscheckCellsReady {
                            contest_id: a.contest_id.to_string().parse().expect("UUID"),
                            artifact_id: base.id,
                        });
                    }
                }
                self.contests
                    .entry(a.contest_id)
                    .or_default()
                    .artifacts
                    .insert(base.id, a.clone());
            }
            EnvelopePayload::ContestReport(r) if r.is_entry_checkpoint() => {}
            EnvelopePayload::ContestReport(r) => {
                if let Some(round) = r.data["round"].as_u64().and_then(|n| u32::try_from(n).ok())
                    && let Some(voter) = r.data["peerBallot"]["voter"]
                        .as_str()
                        .and_then(|nick| nick.parse().ok())
                {
                    let replay = r.data["replay"]
                        .as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .unwrap_or(0);
                    self.tournament_ballots
                        .entry((r.contest_id, round, replay))
                        .or_default()
                        .insert(voter);
                }
                self.record(base, committed, "contest.report", None, None, String::new());
                if let Some(record) = self
                    .snapshot
                    .context
                    .records
                    .iter_mut()
                    .find(|record| record.event_id == base.id)
                {
                    record.contest_id = Some(r.contest_id);
                }
                self.contests
                    .entry(r.contest_id)
                    .or_default()
                    .reports
                    .insert(base.id, r.clone());
            }
            EnvelopePayload::ContestCollecting(c) => {
                self.snapshot.context.active_contest =
                    Some(ContestState::Selection(ContestSelectionState {
                        contest_id: c.contest_id,
                        kind: c.kind,
                        state: ContestSelectionStatus::CollectingAnswers,
                        state_version: 1,
                        question_message_id: c.question_message_id,
                        addressed: c.addressed.clone(),
                        answers: vec![],
                        required_picks: if c.kind == ContestKind::Grill { 1 } else { 2 },
                    }));
            }
            EnvelopePayload::ContestPicked(_) => {
                self.pick = None;
                self.snapshot.context.pending_pick = None;
            }
            EnvelopePayload::ContestPickRequested(p) => {
                if let Some(ContestState::Selection(state)) =
                    &mut self.snapshot.context.active_contest
                    && state.contest_id == p.contest_id
                {
                    state.state = ContestSelectionStatus::AwaitingPick;
                }
                cue = Some(FxCue::PickRequested {
                    contest_id: p.contest_id.to_string().parse().expect("UUIDv7"),
                });
                self.pick = Some(PickView { request: p.clone() });
                self.snapshot.context.pending_pick = Some(PendingPick {
                    contest_id: p.contest_id,
                    mode: if p.kind == ContestKind::Grill {
                        QuestionFirstMode::Grill
                    } else {
                        QuestionFirstMode::Debate
                    },
                    eligible: p.eligible.clone(),
                });
            }
            EnvelopePayload::TournamentPreflight(p) => self
                .snapshot
                .preflights
                .push(PendingPreflight::Contest(p.base.clone())),
            EnvelopePayload::CensusSetup(s) => {
                self.census.entry(s.contest_id).or_default().setup = Some(s.clone());
                cue = Some(FxCue::ModeBannerReady {
                    contest_id: s.contest_id.to_string().parse().expect("UUID"),
                    mode: crate::fx::ReportMode::Census,
                });
            }
            EnvelopePayload::CensusHunt(h) => {
                self.census
                    .entry(h.contest_id)
                    .or_default()
                    .hunts
                    .push(h.clone());
            }
            EnvelopePayload::CensusPlan(p) => {
                self.census
                    .entry(p.contest_id)
                    .or_default()
                    .plans
                    .push(p.clone());
                self.record(
                    base,
                    committed,
                    "census.plan",
                    None,
                    None,
                    p.text.to_string(),
                );
            }
            EnvelopePayload::CensusState(s) => {
                self.census.entry(s.contest_id).or_default().state = Some(s.clone());
                self.restore_contest(ContestState::Census(s.clone()));
                self.snapshot.context.active_contest =
                    (!s.status.is_terminal()).then(|| ContestState::Census(s.clone()));
            }
            EnvelopePayload::CensusReport(r) => {
                self.census
                    .entry(r.contest_id)
                    .or_default()
                    .reports
                    .push(r.clone());
                // The report widget owns the accepted estimate; no overlay is needed.
            }
            EnvelopePayload::DebatePreflight(p) => self
                .snapshot
                .preflights
                .push(PendingPreflight::Debate(p.clone())),
            EnvelopePayload::ContestPreflight(p) => self
                .snapshot
                .preflights
                .push(PendingPreflight::Contest(p.clone())),
            EnvelopePayload::DebatePreflightResult(p) => self.snapshot.preflights.retain(
                |old| !matches!(old, PendingPreflight::Debate(x) if x.plan_id == p.plan_id),
            ),
            EnvelopePayload::ContestPreflightResult(p) => self.snapshot.preflights.retain(
                |old| !matches!(old, PendingPreflight::Contest(x) if x.plan_id == p.plan_id),
            ),
            EnvelopePayload::MessageSuperseded(s) => {
                let source_work = self.work_states.iter().find_map(|(work, (event, _))| {
                    (*event == s.superseded_event_id).then_some(*work)
                });
                if let Some(work) = source_work {
                    self.retried.insert(work);
                    self.pending_retries.retain(|_, pending| *pending != work);
                }
                let old = source_work.and_then(|work| {
                    self.failed_replies
                        .get(&work)
                        .map(|message| (work, *message))
                });
                if let Some((work, message)) = old {
                    self.failed_replies.remove(&work);
                    self.failed_replies
                        .insert(s.replacement_work_id, s.replacement_message_id);
                    if let Some(mut card) = self.transcript.cards.remove(&message) {
                        card.id = s.replacement_message_id;
                        card.work_id = Some(s.replacement_work_id);
                        card.attempt = 0;
                        card.terminal = None;
                        card.complete = false;
                        card.text = "Retrying…".into();
                        card.pending_text.clear();
                        card.next_chunk = 0;
                        self.transcript.cards.insert(card.id, card);
                        for record in &mut self.snapshot.context.records {
                            if record.message_id == Some(message) {
                                record.message_id = Some(s.replacement_message_id);
                            }
                        }
                        self.transcript.finish(s.replacement_message_id);
                        self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
                    }
                    self.dismiss_error();
                } else {
                    self.transcript
                        .supersede(s.superseded_message_id, s.replacement_message_id);
                }
            }
            EnvelopePayload::SystemNotice(notice)
                if matches!(
                    notice.code.as_str(),
                    "FREE_QUOTA_AUTOMATIC_LIMIT"
                        | "FREE_QUOTA_REARMED"
                        | "FREE_QUOTA_HELD_CANCELLED"
                        | "FREE_QUOTA_PAID_APPROVED"
                ) && base.sender == Actor::System
                    && committed.is_some_and(|commit| {
                        self.snapshot.events.iter().all(|event| {
                            !matches!(event.content, EnvelopePayload::RoomCleared(_))
                                || event.commit.seq < commit.seq
                        })
                    }) =>
            {
                if notice.code.as_str() == "FREE_QUOTA_AUTOMATIC_LIMIT" {
                    self.quota_held_back = false;
                }
                self.quota_discard_confirmation = false;
                if let Ok(message) = base.id.to_string().parse::<MessageId>() {
                    self.record(
                        base,
                        committed,
                        "quota.report",
                        Some(message),
                        None,
                        notice.text.to_string(),
                    );
                    self.transcript
                        .complete(message, Actor::System, 1, notice.text.to_string());
                }
            }
            EnvelopePayload::Error(e) => {
                let facts = crate::free_quota::hold_facts(e);
                if facts.as_ref().is_some_and(|facts| {
                    facts.state == squad_protocol::free_quota::FreeQuotaHoldState::Rearmed
                }) && committed.is_some_and(|commit| {
                    facts
                        .as_ref()
                        .is_some_and(|facts| facts.marker_seq < commit.seq)
                }) && base.sender == Actor::System
                    && facts.as_ref().is_some_and(|facts| {
                        facts.marker_epoch == crate::free_quota::current_epoch(self)
                    })
                    && self
                        .error_payload
                        .as_ref()
                        .and_then(crate::free_quota::hold_facts)
                        .is_some_and(|old| {
                            facts.as_ref().is_some_and(|new| {
                                old.work_id == new.work_id && old.marker_seq == new.marker_seq
                            })
                        })
                {
                    self.dismiss_error();
                }
                if facts.is_none()
                    || (committed.is_some()
                        && base.sender == Actor::System
                        && crate::free_quota::is_current_hold_error(self, e))
                {
                    self.annotate_error(e);
                    self.set_error(e)
                }
            }
            EnvelopePayload::RoomCleared(_) => {
                self.cleared_notice = true;
                self.phase_notice = None;
                self.dismiss_error();
                self.presentation_epoch = self.presentation_epoch.wrapping_add(1);
                self.transcript.clear();
                self.followup_cards.clear();
                self.failed_replies.clear();
                self.work_states.clear();
                self.work_started.clear();
                self.provider_limits.clear();
                self.provider_retry.clear();
                self.replacements.clear();
                self.retried.clear();
                self.pending_retries.clear();
                self.contests.clear();
                self.debates.clear();
                self.tournaments.clear();
                self.tournament_ballots.clear();
                self.archived_tournament_through = None;
                self.snapshot.archived_tournament_entries.clear();
                self.tournament_entry_changes.clear();
                self.tournament_previous_text.clear();
                self.grills.clear();
                self.probes.clear();
                self.debate_streams.clear();
                self.debate_messages.clear();
                self.cases.clear();
                self.census.clear();
                self.pick = None;
                self.snapshot.context.records.clear();
                self.snapshot.context.active_contest = None;
                self.snapshot.context.pending_pick = None;
                self.snapshot.preflights.clear();
                self.snapshot.cancelled_admissions.clear();
                self.snapshot.trophies.clear();
                self.snapshot.scoreboard.clear();
            }
            _ => {}
        }
        if let Some(cue) = cue {
            queue.from_feed(
                origin,
                base.id,
                base.created_at,
                std::time::SystemTime::now().into(),
                now,
                cue,
            );
        }
        if let FeedItem::Committed(e) = item {
            let report = match &e.content {
                EnvelopePayload::CensusReport(r) => {
                    Some((r.contest_id, ExportScope::Census, "census.report"))
                }
                EnvelopePayload::CrosscheckReport(r) => {
                    Some((r.contest_id, ExportScope::Crosscheck, "crosscheck.report"))
                }
                EnvelopePayload::SurveyReport(r) => {
                    Some((r.contest_id, ExportScope::Survey, "survey.report"))
                }
                EnvelopePayload::ProbeReport(r) => {
                    Some((r.contest_id, ExportScope::Probe, "probe.report"))
                }
                _ => None,
            };
            let report =
                report.map(|(id, scope, kind)| (id, scope, kind, e.base.clone(), e.commit.clone()));
            self.snapshot.events.push(e);
            self.retire_prd_preflights();
            let scope = self.prd_stage_retirement();
            if self.prd_error_retired(&scope) {
                self.dismiss_error();
            }

            if let Some((id, scope, kind, base, commit)) = report {
                let source = squad_core::export::ExportSnapshot {
                    events: self.snapshot.events.clone(),
                    ..Default::default()
                };
                if let Ok(text) = squad_core::export::render(&source, scope, Some(id)) {
                    self.record(&base, Some(&commit), kind, None, None, text);
                    if let Some(record) = self.snapshot.context.records.last_mut() {
                        record.contest_id = Some(id);
                    }
                }
            }
        }
        immediate
    }
    fn record(
        &mut self,
        base: &EnvelopeBase,
        committed: Option<&CommitFields>,
        kind: &str,
        message_id: Option<MessageId>,
        reply: Option<MessageId>,
        content: String,
    ) {
        let Some(c) = committed else {
            return;
        };
        self.snapshot
            .context
            .records
            .retain(|r| r.event_id != base.id);
        self.snapshot.context.records.push(RecordSummary {
            event_id: base.id,
            message_id,
            seq: c.seq,
            kind: Text::new(kind).expect("constant"),
            author: base.sender.clone(),
            recipients: base.recipients.clone(),
            content,
            in_reply_to_message_id: reply,
            contest_id: None,
            case_id: None,
            plan_event_id: None,
            grid_event_id: None,
            cell_ids: vec![],
            state_version: None,
            superseded: false,
            eligible: true,
        });
    }
}
fn mode_payload(payload: &EnvelopePayload) -> Option<ContestState> {
    match payload {
        EnvelopePayload::ContestState(state) if mode_identity(state).is_some() => {
            Some(state.clone())
        }
        EnvelopePayload::TuneState(s) => Some(ContestState::Tune(s.clone())),
        EnvelopePayload::BassAckwardsPrdState(s) => Some(ContestState::BassAckwardsPrd(s.clone())),
        EnvelopePayload::ForgeState(s) => Some(ContestState::Forge(s.clone())),
        EnvelopePayload::ForecastState(s) => Some(ContestState::Forecast(s.clone())),
        EnvelopePayload::DecideState(s) => Some(ContestState::Decide(s.clone())),
        EnvelopePayload::NegotiateState(s) => Some(ContestState::Negotiate(s.clone())),
        EnvelopePayload::BlowItUpState(s) => Some(ContestState::BlowItUp(s.clone())),
        EnvelopePayload::ReadbackState(s) => Some(ContestState::Readback(s.clone())),
        EnvelopePayload::DebuggingState(s) => Some(ContestState::Debugging(s.clone())),
        EnvelopePayload::TraceState(s) => Some(ContestState::Trace(s.clone())),
        EnvelopePayload::RankState(s) => Some(ContestState::Rank(s.clone())),
        _ => None,
    }
}
fn mode_identity(state: &ContestState) -> Option<(ContestId, u64)> {
    match state {
        ContestState::Tune(s) => Some((s.contest_id, s.state_version)),
        ContestState::BassAckwardsPrd(s) => Some((s.contest_id, s.state_version)),
        ContestState::Forge(s) => Some((s.contest_id, s.state_version)),
        ContestState::Forecast(s) => Some((s.contest_id, s.state_version)),
        ContestState::Decide(s) => Some((s.contest_id, s.state_version)),
        ContestState::Negotiate(s) => Some((s.contest_id, s.state_version)),
        ContestState::BlowItUp(s) => Some((s.contest_id, s.state_version)),
        ContestState::Readback(s) => Some((s.contest_id, s.state_version)),
        ContestState::Debugging(s) => Some((s.contest_id, s.state_version)),
        ContestState::Trace(s) => Some((s.contest_id, s.state_version)),
        ContestState::Rank(s) => Some((s.contest_id, s.state_version)),
        _ => None,
    }
}
pub fn contest_active(s: &ContestState) -> bool {
    match s {
        ContestState::Tournament(s) => !s.state.is_terminal(),
        ContestState::Census(s) => !s.status.is_terminal(),
        ContestState::Survey(s) => !s.state.is_terminal(),
        ContestState::Probe(p) => !p.state.is_terminal(),
        ContestState::Forge(s) => !s.state.is_terminal(),
        ContestState::Tune(s) => !s.state.is_terminal(),
        ContestState::BassAckwardsPrd(s) => !s.state.is_terminal(),
        ContestState::Forecast(s) => !s.state.is_terminal(),
        ContestState::Decide(s) => !s.state.is_terminal(),
        ContestState::Negotiate(s) => !s.state.is_terminal(),
        ContestState::BlowItUp(s) => !s.state.is_terminal(),
        ContestState::NegativeNancy(s) => !s.state.is_terminal(),
        ContestState::Readback(s) => !s.state.is_terminal(),
        ContestState::Debugging(s) => !s.state.is_terminal(),
        ContestState::Trace(s) => !s.state.is_terminal(),
        ContestState::Rank(s) => !s.state.is_terminal(),

        ContestState::Grill(p) => !p.state.is_terminal(),
        ContestState::Debate(d) => matches!(
            d.state,
            DebateStatus::Preparing
                | DebateStatus::AwaitingConfirmation
                | DebateStatus::WaitingForDebaters
                | DebateStatus::RoundRunning
                | DebateStatus::RoundCommitting
                | DebateStatus::Judging
                | DebateStatus::Stopping
        ),
        ContestState::Selection(s) => matches!(
            s.state,
            ContestSelectionStatus::CollectingAnswers | ContestSelectionStatus::AwaitingPick
        ),
        ContestState::Generic(s) => !matches!(
            s.status.as_str(),
            "COMPLETE" | "COMPLETED" | "STOPPED" | "FAILED" | "REJECTED" | "CANCELLED" | "EXPIRED"
        ),
    }
}

/// In-memory room with deterministic scripted protocol events and real streaming
/// cadence. No provider, filesystem, credentials or network are involved.
#[derive(Clone)]
pub struct FakeRoom {
    inner: Arc<Mutex<Session>>,
    feed: broadcast::Sender<FeedItem>,
    stop: watch::Sender<bool>,
    stopped_nicks: Arc<Mutex<BTreeSet<Nick>>>,
    #[cfg(test)]
    pub(crate) work_without_feed: bool,
}
impl Default for FakeRoom {
    fn default() -> Self {
        Self::new()
    }
}
impl FakeRoom {
    pub fn new() -> Self {
        let (feed, _) = broadcast::channel(4096);
        let (stop, _) = watch::channel(false);
        let mut session = Session::default();
        session.snapshot.context.roster = squad_protocol::config::DEFAULT_MODELS
            .iter()
            .map(|(suffix, _)| Nick::new(&suffix.to_lowercase()).expect("demo nick"))
            .collect();
        let slugs = squad_protocol::config::DEFAULT_MODELS.map(|(_, model)| model);
        session.snapshot.models = session
            .snapshot
            .context
            .roster
            .iter()
            .enumerate()
            .map(|(i, nick)| Model {
                nick: Actor::Member(nick.clone()),
                roster_order: Some(i as u32),
                requested_slug: Text::new(slugs[i]).unwrap(),
                resolved_slug: Text::new(slugs[i]).unwrap(),
                context_length: 128000,
                pricing: Default::default(),
                resolved_at: "2026-11-24T00:00:00Z".parse().unwrap(),
            })
            .collect();
        session.snapshot.daily_spend.limit_usd = 25.;
        session.snapshot.daily_spend.day = "2026-11-24".into();
        Self {
            inner: Arc::new(Mutex::new(session)),
            feed,
            stop,
            stopped_nicks: Arc::default(),
            #[cfg(test)]
            work_without_feed: false,
        }
    }
    fn reject(message: &str) -> RequestResult {
        RequestResult::Rejected {
            request_id: EventId::new(),
            error: ErrorPayload {
                code: ErrorCode::INVALID_COMMAND,
                text: Text::new(message).expect("nonempty"),
                retryable: false,
                related_event_id: None,
                work_id: None,
                debate_id: None,
                case_id: None,
                earliest_cursor: None,
                retry_action: None,
                contest_id: None,
                provider_status: None,
                recovery: None,
                provider_message: None,
            },
        }
    }
    fn respawn_reply(&self, nick: Nick, question: MessageId) {
        let room = self.clone();
        tokio::spawn(async move {
            room.stream(nick, question, "Regenerated local demo reply.", None)
                .await;
        });
    }
    pub fn emit(&self, item: FeedItem) {
        let mut state = self.inner.lock().expect("fake room mutex");
        state.reduce(
            item.clone(),
            FeedOrigin::Replay,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        let _ = self.feed.send(item);
    }
    pub fn commit(&self, sender: Actor, content: EnvelopePayload) -> EventId {
        let mut state = self.inner.lock().expect("fake room mutex");
        let seq =
            Cursor::new(state.snapshot.cursor.map_or(1, |c| c.get() + 1)).expect("positive cursor");
        let mut base = demo_base(sender);
        if let EnvelopePayload::UserMessage(message) = &content {
            base.id = message
                .input
                .message_id
                .to_string()
                .parse()
                .expect("UUIDv7");
            let meta = squad_protocol::parser::SubmissionMeta {
                quote: message.input.quote.clone().unwrap_or_default(),
                reply_to: message.input.reply_to.clone().unwrap_or_default(),
            };
            if let Ok(valid) = crate::validation::validate(
                message.input.text.as_str(),
                &meta,
                &state.snapshot.context,
            ) {
                let recipients = valid
                    .recipients
                    .iter()
                    .filter_map(|name| {
                        if name == "@judge" {
                            Some(Recipient::Judge)
                        } else {
                            Nick::new(name.trim_start_matches('@'))
                                .ok()
                                .map(Recipient::Member)
                        }
                    })
                    .collect::<Vec<_>>();
                if !recipients.is_empty() {
                    base.recipients = recipients;
                }
            }
        }
        let id = base.id;
        let event = CommittedEnvelope {
            commit: CommitFields {
                seq,
                accepted_at: base.created_at,
                commit_index: 0,
                commit_size: 1,
            },
            base,
            content,
        };
        state.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Replay,
            Duration::ZERO,
            &mut FxQueue::new(),
        );
        let _ = self.feed.send(FeedItem::Committed(event));
        id
    }
    pub fn start_demo(&self) -> tokio::task::JoinHandle<()> {
        let room = self.clone();
        tokio::spawn(async move {
            let mut stopped = room.stop.subscribe();
            tokio::select! { _ = stopped.changed() => {}, _ = room.demo_script() => {} }
        })
    }
    async fn demo_script(&self) {
        let roster = self
            .inner
            .lock()
            .expect("fake room mutex")
            .snapshot
            .context
            .roster
            .clone();
        tokio::time::sleep(Duration::from_millis(1400)).await;
        self.commit(
            Actor::System,
            EnvelopePayload::BudgetState(BudgetStateEvent {
                day: "2026-11-24".into(),
                spent_usd: 0.42,
                reserved_usd: 0.16,
                limit_usd: 2.,
                estimated_usd: 0.,
                unresolved_attempts: 0,
                unknown_calls: 0,
            }),
        );
        let question = MessageId::new();
        self.commit(
            Actor::Me,
            EnvelopePayload::UserMessage(UserMessage {
                input: UserMessageInput {
                    tournament_entry_tokens: None,
                    message_id: question,
                    text: Text::new("@all How should we build a reliable agent room?").unwrap(),
                    quote: None,
                    reply_to: None,
                },
                body: "How should we build a reliable agent room?".into(),
                resolved_quotes: vec![],
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        );
        let replies = [
            "**Trust starts with a receipt.** Give one writer ownership of the durable log. A token is a preview; a committed answer is a promise.\n\n```rust\ncommit(outcome).await?;\nacknowledge(receipt);\n```\n\nRecovery should replay facts, never repeat side effects.",
            "I picture a quiet control room: the coloured rails, one clear draft, and room to think. Let the models disagree without making the person fight the interface. **Motion should explain a change**, then get out of the way.",
            "Make the contract executable. Typed requests enter one validated parser; a bounded scheduler prioritizes keyboard input. Keep provisional tokens separate from final outcomes.\n\n- Preserve rejected drafts\n- Deduplicate by message and attempt\n- Measure latency during twelve simultaneous streams",
            "The interesting failure is a restart between commit and acknowledgement. Give each operation an identity and return its original receipt on retry. Then test the same history at every interruption point. A reliable room makes recovery boring, even when its models are surprising.",
            "Twelve models talking at once? Excellent way to discover your supposedly asynchronous UI is a slideshow. Set a frame budget, bound the queues, and inject a slow judge. **If typing stutters, the benchmark fails.** Pretty pixels do not get an exemption.",
            "Ship a rehearsal before asking for credentials. Let someone watch an idea grow, survive a challenge, and become a better plan. The first minute should show the whole journey: question, disagreement, evidence, and a verdict that keeps the best part of both answers.",
            "Check time-sensitive claims against primary sources. Keep source URLs beside the answer so the reader can inspect the evidence and its date.",
        ];
        let jobs = roster
            .iter()
            .zip(replies)
            .map(|(nick, text)| {
                let room = self.clone();
                let nick = nick.clone();
                tokio::spawn(async move {
                    room.stream(nick, question, text, None).await;
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            let _ = job.await;
        }
        let id = ContestId::new();
        let case = CaseId::new();
        let mut state = DebateState {
            debate_id: id,
            state: DebateStatus::RoundRunning,
            debaters: [roster[0].clone(), roster[2].clone()],
            round: 0,
            total_rounds: 3,
            judge_model: "demo/judge".into(),
            judge_requested: true,
            state_version: 1,
            terminal_reason: None,
            case_id: Some(case),
            case_ids: vec![case],
        };
        tokio::time::sleep(Duration::from_secs(2)).await;
        self.commit(Actor::System, EnvelopePayload::DebateState(state.clone()));
        self.commit(
            Actor::System,
            EnvelopePayload::DebateOpening(DebateOpening {
                debate_id: id,
                debaters: state.debaters.clone(),
                topic_message_id: question,
                topic_text: Text::new("How should we build a reliable agent room?").unwrap(),
                instruction: String::new(),
                rounds: state.total_rounds,
                round: 0,
            }),
        );
        tokio::time::sleep(Duration::from_millis(1700)).await;
        self.stream(roster[0].clone(),question,"I defend **durability**: one writer, stable identities, and receipts that survive every restart.",Some((id,0))).await;
        self.stream(roster[2].clone(),question,"I defend **responsiveness**: bounded queues, cached presentation, and a keyboard that never waits for models.",Some((id,0))).await;
        let arguments = [
            [
                "**Opening: make promises durable.** A single writer commits the answer before the room acknowledges it. If the process dies between those steps, the client retries with the same identity and receives the original receipt. No answer is lost or charged twice.",
                "**Opening: protect the human loop.** A durable answer is useful only if the person can still type while all models stream. Drain a bounded feed batch, paint the newest prepared rows, and service input first. Put a measurable latency target in the contract.",
            ],
            [
                "Your scheduling contract is necessary, but what does it preserve after a crash? Keep transient deltas outside the authoritative log. The reducer must replace previews with committed outcomes by message and attempt, so a reconnect cannot turn one answer into three copies.",
                "Agreed on identities. Now test the hostile path: a long code fence, a resize, and a delayed verdict while twelve replies arrive. Cache Markdown blocks, virtualize visible rows, and reserve a frame deadline. Correct recovery and responsive presentation should share one test harness.",
            ],
            [
                "**Closing: start with one source of truth.** Commit receipts, usage, and final outcomes atomically. Replay reconstructs the room without replaying celebrations. I accept the input-first scheduler as part of the delivery contract: durability is the foundation, and latency is how people experience it.",
                "**Closing: make both promises observable.** Track commit receipts and p99 draw time in the same rehearsal. Fail the release if either regresses. Keep the writer small, keep input immediate, and let a deterministic demo prove the product before a real provider is connected.",
            ],
        ];
        for round in 1..=3 {
            state.round = round;
            state.state_version += 1;
            self.commit(Actor::System, EnvelopePayload::DebateState(state.clone()));
            tokio::time::sleep(Duration::from_millis(1700)).await;
            self.stream(
                roster[0].clone(),
                question,
                arguments[(round - 1) as usize][0],
                Some((id, round)),
            )
            .await;
            self.stream(
                roster[2].clone(),
                question,
                arguments[(round - 1) as usize][1],
                Some((id, round)),
            )
            .await;
            self.commit(
                Actor::Judge,
                EnvelopePayload::DebateRoundScore(DebateRoundScore {
                    debate_id: id,
                    case_id: case,
                    round,
                    scores: Some(
                        [
                            (
                                roster[0].clone(),
                                RoundScore {
                                    score: 8,
                                    reason: "Clear durability contract".into(),
                                },
                            ),
                            (
                                roster[2].clone(),
                                RoundScore {
                                    score: 7,
                                    reason: "Strong responsiveness argument".into(),
                                },
                            ),
                        ]
                        .into(),
                    ),
                    tally: [
                        (roster[0].clone(), 8 * round),
                        (roster[2].clone(), 7 * round),
                    ]
                    .into(),
                    reason: None,
                }),
            );
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        tokio::time::sleep(Duration::from_millis(1400)).await;
        state.state = DebateStatus::Judging;
        state.state_version += 1;
        self.commit(Actor::System, EnvelopePayload::DebateState(state.clone()));
        tokio::time::sleep(Duration::from_millis(1800)).await;
        let generation = GenerationIdentity {
            message_id: MessageId::new(),
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        };
        let verdict = squad_protocol::verdict::assemble_verdict(JudgeVerdict {
            winner: roster[0].clone(),
            scores: [(&roster[0], 8), (&roster[2], 7)].into_iter().map(|(nick, score)| JudgeScore {
                nick: nick.clone(), criteria: [CriterionId::Fit, CriterionId::Feasibility, CriterionId::Originality, CriterionId::SurvivedAttacks].into_iter().map(|criterion_id| CriterionScore { criterion_id, score, reasoning: "A concrete, testable proposal supported by the discussion.".into() }).collect()
            }).collect(),
            reasoning: "Durability wins the foundation; take bounded, input-first scheduling from the other proposal. Together they make a responsive room that survives restarts.".into(),
            what_to_steal_from_loser: vec!["Bounded input-first scheduling".into()], tally_override_reason: None,
        }, &state.debaters, &[(roster[0].clone(), 24), (roster[2].clone(), 21)].into()).expect("valid demo verdict");
        let verdict_event = self.commit(
            Actor::Judge,
            EnvelopePayload::Verdict(DebateVerdict {
                completed: CompletedGeneration {
                    generation,
                    model: Text::new("demo/judge").unwrap(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                },
                debate_id: id,
                case_id: state.case_id.expect("demo case"),
                judge_invocation_id: EventId::new(),
                rubric_version: Text::new("demo").unwrap(),
                verdict,
            }),
        );
        state.state = DebateStatus::Completed;
        state.state_version += 1;
        self.commit(Actor::System, EnvelopePayload::DebateState(state));
        self.commit(
            Actor::System,
            EnvelopePayload::ScoresChanged(ScoresChanged {
                verdict_event_id: verdict_event,
                scores: vec![
                    Score {
                        nick: roster[0].clone(),
                        wins: 1,
                        losses: 0,
                        trophies: 0,
                    },
                    Score {
                        nick: roster[2].clone(),
                        wins: 0,
                        losses: 1,
                        trophies: 0,
                    },
                ],
            }),
        );
        self.commit(
            Actor::System,
            EnvelopePayload::BudgetState(BudgetStateEvent {
                day: "2026-11-24".into(),
                spent_usd: 1.57,
                reserved_usd: 0.1,
                limit_usd: 2.,
                estimated_usd: 0.,
                unresolved_attempts: 0,
                unknown_calls: 0,
            }),
        );
        tokio::time::sleep(Duration::from_secs(8)).await;
        // M1 has a typed question-first grill collection, but no typed grill
        // exchanges yet. Showcase that supported boundary without inventing M5 JSON.
        let grill = ContestId::new();
        self.commit(
            Actor::System,
            EnvelopePayload::ContestCollecting(ContestCollecting {
                contest_id: grill,
                kind: ContestKind::Grill,
                question_message_id: question,
                question: "Stress-test the rollout plan".into(),
                addressed: roster.clone(),
            }),
        );
        self.stream(roster[4].clone(),question,"**Grill me on this plan:** ship one writer, one reducer, and a twelve-stream release gate. Ask what happens when the writer stalls; my answer is bounded backpressure and visible pending receipts, never a frozen keyboard.",None).await;
        self.commit(
            Actor::System,
            EnvelopePayload::ContestPickRequested(ContestPickRequested {
                contest_id: grill,
                kind: ContestKind::Grill,
                question_message_id: question,
                eligible: vec![roster[4].clone()],
                required_picks: 1,
                banner: "Stress-test the rollout plan".into(),
            }),
        );
    }
    async fn stream(
        &self,
        nick: Nick,
        question: MessageId,
        text: &str,
        debate: Option<(ContestId, u32)>,
    ) {
        let generation = GenerationIdentity {
            message_id: MessageId::new(),
            work_id: WorkId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        };
        self.emit(FeedItem::Presence(ProducerEnvelope {
            base: demo_base(Actor::Member(nick.clone())),
            content: EnvelopePayload::Presence(Presence {
                nick: nick.clone(),
                status: PresenceStatus::Streaming,
                work_id: Some(generation.work_id),
                queue_depth: 0,
                error_code: None,
                observed_at: std::time::SystemTime::now().into(),
            }),
        }));
        let speed = match nick.as_str() {
            "claude" => 130,
            "openai" => 110,
            "gemini" => 85,
            "grok" => 65,
            "fable" => 110,
            _ => 125,
        };
        let cancelled = self.stop.subscribe();
        self.stopped_nicks.lock().unwrap().remove(&nick);
        for (chunk, word) in text.split_inclusive(' ').enumerate() {
            if cancelled.has_changed().unwrap_or(true)
                || self.stopped_nicks.lock().unwrap().contains(&nick)
            {
                return;
            }
            self.emit(FeedItem::Delta(ProducerEnvelope {
                base: demo_base(Actor::Member(nick.clone())),
                content: EnvelopePayload::Delta(Delta {
                    generation: generation.clone(),
                    chunk_index: chunk as u64,
                    text: word.into(),
                    debate_id: debate.map(|d| d.0),
                    round: debate.map(|d| d.1),
                    case_id: None,
                    contest_id: None,
                    step_id: None,
                }),
            }));
            tokio::time::sleep(Duration::from_millis(speed)).await;
        }
        let model = self
            .inner
            .lock()
            .expect("fake room mutex")
            .snapshot
            .models
            .iter()
            .find(|m| m.nick == Actor::Member(nick.clone()))
            .map(|m| m.resolved_slug.clone())
            .unwrap_or_else(|| Text::new("demo/model").unwrap());
        let content = if let Some((debate_id, round)) = debate {
            EnvelopePayload::DebateTurn(DebateTurn {
                generation,
                debate_id,
                round,
                speaker: nick.clone(),
                outcome: DebateTurnOutcome::Completed {
                    content: text.into(),
                    model: model.clone(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                },
            })
        } else {
            EnvelopePayload::MessageFinal(Completion {
                completed: CompletedGeneration {
                    generation,
                    model: model.clone(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                },
                in_reply_to_message_id: question,
                content: text.into(),
            })
        };
        self.commit(Actor::Member(nick.clone()), content);
        self.emit(FeedItem::Presence(ProducerEnvelope {
            base: demo_base(Actor::Member(nick.clone())),
            content: EnvelopePayload::Presence(Presence {
                nick,
                status: PresenceStatus::Idle,
                work_id: None,
                queue_depth: 0,
                error_code: None,
                observed_at: std::time::SystemTime::now().into(),
            }),
        }));
    }
}
fn demo_base(sender: Actor) -> EnvelopeBase {
    EnvelopeBase {
        version: 1,
        id: EventId::new(),
        room_id: MainRoom::Main,
        correlation_id: EventId::new(),
        causation_id: None,
        sender,
        recipients: vec![Recipient::Me],
        created_at: std::time::SystemTime::now().into(),
    }
}
impl RoomPort for FakeRoom {
    #[cfg(test)]
    fn has_active_work(&self) -> RoomFuture<'_, Result<bool, RoomError>> {
        Box::pin(async { Ok(self.work_without_feed && !*self.stop.borrow()) })
    }

    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        Box::pin(async move {
            let mut accepted_events = Vec::new();
            let request_id = match request {
                Request::UserMessage { input, parsed, .. } => {
                    let id = input.message_id.to_string().parse().expect("UUIDv7");
                    let meta = squad_protocol::parser::SubmissionMeta {
                        quote: input.quote.clone().unwrap_or_default(),
                        reply_to: input.reply_to.clone().unwrap_or_default(),
                    };
                    let context = self.inner.lock().unwrap().snapshot.context.clone();
                    let resolved_quotes = meta
                        .quote
                        .iter()
                        .filter_map(|id| {
                            context.record(*id).map(|r| ResolvedQuote {
                                event_id: *id,
                                author: r.author.clone(),
                                text: r.content.clone(),
                            })
                        })
                        .collect();
                    let recipients = crate::validation::validate(parsed.raw(), &meta, &context)
                        .map(|v| v.recipients)
                        .unwrap_or_default();
                    let body = match &parsed {
                        ParsedInput::Message { body, .. } => body.clone(),
                        _ => parsed.raw().into(),
                    };
                    accepted_events.push(self.commit(
                        Actor::Me,
                        EnvelopePayload::UserMessage(UserMessage {
                            input: input.clone(),
                            body,
                            resolved_quotes,
                            debate_id: None,
                            case_id: None,
                            contest_id: None,
                        }),
                    ));
                    for name in recipients {
                        if let Ok(nick) = Nick::new(name.trim_start_matches('@')) {
                            let room = self.clone();
                            let question = input.message_id;
                            tokio::spawn(async move {
                                room.stream(nick, question, "This is a local demo reply. The same request boundary will connect to the live room when M3 is available.", None).await;
                            });
                        }
                    }
                    id
                }
                Request::SetVars {
                    request_id,
                    updates,
                } => {
                    for v in updates {
                        let previous_value = self
                            .inner
                            .lock()
                            .unwrap()
                            .snapshot
                            .context
                            .vars
                            .get(&v.name)
                            .copied()
                            .unwrap_or(2);
                        accepted_events.push(self.commit(
                            Actor::System,
                            EnvelopePayload::VarChange(VariableChange {
                                name: v.name,
                                value: v.value,
                                previous_value,
                            }),
                        ));
                    }
                    request_id
                }
                Request::Clear { request_id } => {
                    accepted_events.push(self.commit(
                        Actor::System,
                        EnvelopePayload::RoomCleared(RoomCleared {
                            epoch: 1,
                            previous_through: None,
                        }),
                    ));
                    request_id
                }
                Request::Stop { request_id, target } => {
                    match &target {
                        None => {
                            self.stop.send_replace(true);
                        }
                        Some(nick) => {
                            self.stopped_nicks.lock().unwrap().insert(nick.clone());
                        }
                    }
                    let (cards, contest) = {
                        let state = self.inner.lock().unwrap();
                        (
                            state
                                .transcript
                                .cards
                                .values()
                                .filter(|c| !c.complete)
                                .filter(|c| {
                                    target
                                        .as_ref()
                                        .is_none_or(|t| c.author == Actor::Member(t.clone()))
                                })
                                .cloned()
                                .collect::<Vec<_>>(),
                            state.snapshot.context.active_contest.clone(),
                        )
                    };
                    for card in cards {
                        if let (Some(work_id), Actor::Member(nick)) = (card.work_id, card.author) {
                            accepted_events.push(self.commit(
                                Actor::System,
                                EnvelopePayload::WorkState(WorkStateEvent {
                                    work_id,
                                    trigger_event_id: request_id,
                                    target: Target::Member(nick.clone()),
                                    context_id: ContextId(nick.to_string()),
                                    attempt: card.attempt,
                                    status: WorkStatus::Cancelled,
                                    error: None,
                                    debate_id: None,
                                    case_id: None,
                                    contest_id: None,
                                }),
                            ));
                        }
                    }
                    if target.is_none()
                        && let Some(ContestState::Debate(mut state)) = contest
                    {
                        state.state = DebateStatus::Stopped;
                        state.state_version += 1;
                        accepted_events
                            .push(self.commit(Actor::System, EnvelopePayload::DebateState(state)));
                    }
                    request_id
                }
                Request::Retry {
                    request_id,
                    work_id,
                } => {
                    let card = self
                        .inner
                        .lock()
                        .unwrap()
                        .transcript
                        .cards
                        .values()
                        .find(|c| c.work_id == Some(work_id))
                        .cloned();
                    match card {
                        Some(crate::transcript::ReplyCard {
                            author: Actor::Member(nick),
                            id,
                            ..
                        }) => {
                            self.respawn_reply(nick, id);
                            request_id
                        }
                        _ => return Self::reject("Unknown or non-retryable work."),
                    }
                }
                Request::Regen {
                    request_id,
                    message_id,
                } => {
                    let card = {
                        let state = self.inner.lock().unwrap();
                        state
                            .transcript
                            .cards
                            .values()
                            .rev()
                            .find(|c| {
                                matches!(c.author, Actor::Member(_))
                                    && message_id.is_none_or(|id| c.id == id)
                            })
                            .cloned()
                    };
                    match card {
                        Some(crate::transcript::ReplyCard {
                            author: Actor::Member(nick),
                            id,
                            ..
                        }) => {
                            self.respawn_reply(nick, id);
                            request_id
                        }
                        _ => return Self::reject("Nothing to regenerate."),
                    }
                }
                Request::Help => {
                    return RequestResult::Internal(InternalResult::Text {
                        text: squad_protocol::parser::HELP_EXAMPLES.join("\n"),
                    });
                }
                Request::Who => {
                    return RequestResult::Internal(InternalResult::Text {
                        text: self
                            .inner
                            .lock()
                            .unwrap()
                            .snapshot
                            .context
                            .roster
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", "),
                    });
                }
                _ => {
                    return RequestResult::Rejected {
                        request_id: EventId::new(),
                        error: ErrorPayload {
                            code: ErrorCode::INVALID_COMMAND,
                            text: Text::new("This control is not implemented by FakeRoom.")
                                .unwrap(),
                            retryable: false,
                            related_event_id: None,
                            work_id: None,
                            debate_id: None,
                            case_id: None,
                            earliest_cursor: None,
                            retry_action: None,
                            contest_id: None,
                            provider_status: None,
                            recovery: None,
                            provider_message: None,
                        },
                    };
                }
            };
            RequestResult::Accepted {
                request_id,
                event_ids: accepted_events,
                cursor: self.inner.lock().unwrap().snapshot.cursor,
            }
        })
    }
    fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        let state = self.inner.lock().unwrap();
        if after.is_some_and(|c| state.snapshot.cursor.is_none_or(|last| c > last)) {
            return Err(RoomError {
                code: ErrorCode::CURSOR_INVALID,
                message: "Invalid feed cursor.".into(),
            });
        }
        // Snapshot restoration supplies durable catchup. The receiver is registered
        // under the same lock as commit so state+subscription has no lost window.
        let live = self.feed.subscribe();
        let replay = after
            .map(|cursor| {
                state
                    .snapshot
                    .events
                    .iter()
                    .filter(|e| e.commit.seq > cursor)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        Ok(RoomFeed::new(live, replay))
    }
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        Box::pin(async move {
            Ok(self
                .inner
                .lock()
                .unwrap()
                .snapshot
                .events
                .iter()
                .rev()
                .filter(|e| before.is_none_or(|c| e.commit.seq < c))
                .take(limit.min(256))
                .cloned()
                .collect())
        })
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        Box::pin(async move { self.inner.lock().unwrap().snapshot.clone() })
    }
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        Box::pin(async move {
            if scope != ExportScope::Room || id.is_some() {
                return Err(RoomError {
                    code: ErrorCode::INVALID_COMMAND,
                    message: "Scoped exports are not implemented by FakeRoom.".into(),
                });
            }
            Ok(self
                .inner
                .lock()
                .unwrap()
                .transcript
                .cards
                .values()
                .map(|c| format!("{}\n\n{}\n", c.author, c.text))
                .collect::<Vec<_>>()
                .join("\n"))
        })
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        Box::pin(async move {
            self.stop.send_replace(true);
            Ok(())
        })
    }
}

impl Session {
    fn work_contest_id(&self, work: &WorkStateEvent) -> Option<ContestId> {
        work.contest_id.or(work.debate_id).or_else(|| {
            work.case_id
                .and_then(|id| self.cases.get(&id))
                .and_then(|case| case.opened.contest_id)
        })
    }
    /// Billing can settle after execution ends; it must never imply running work.
    pub fn work_in_flight(&self, id: WorkId) -> bool {
        if let Some((_, work)) = self.work_states.get(&id) {
            if !matches!(work.status, WorkStatus::Queued | WorkStatus::Running) {
                return false;
            }
            if let Some(contest) = self.work_contest_id(work)
                && let Some(ContestState::Tournament(state)) =
                    self.contests.get(&contest).and_then(|v| v.state.as_ref())
            {
                if matches!(work.target, Target::Judge) && state.state != TournamentStatus::Judging
                {
                    return false;
                }
                if let Some(case) = work.case_id.and_then(|id| self.cases.get(&id))
                    && let CaseMaterial::Tournament { material } = &case.opened.material
                    && (material.round != state.round || case.settled)
                {
                    return false;
                }
            }
            if let Some(contest) = self.work_contest_id(work)
                && self
                    .contest_lifecycle(contest)
                    .is_some_and(|s| s.status.is_terminal())
            {
                return false;
            }
        }
        (self.work_states.contains_key(&id) && self.work_started.contains_key(&id))
            || (!self.work_states.contains_key(&id)
                && self.snapshot.participants.iter().any(|p| {
                    p.work_id == Some(id)
                        && matches!(
                            p.status,
                            PresenceStatus::Thinking | PresenceStatus::Streaming
                        )
                }))
    }
    pub fn execution_in_flight(&self) -> bool {
        self.execution_active(true)
    }
    /// Provider calls already dispatched; a quota-blocked queue stays resumable.
    pub(crate) fn provider_execution_in_flight(&self) -> bool {
        self.execution_active(false)
    }
    pub(crate) fn cancelled_charge_notice(&self) -> Option<&'static str> {
        if self.snapshot.daily_spend.unknown_calls == 0 {
            return None;
        }
        let usage = self
            .snapshot
            .events
            .iter()
            .rev()
            .find_map(|event| match &event.content {
                EnvelopePayload::UsageRecord(usage) => Some(usage),
                _ => None,
            })?;
        (usage.outcome == UsageOutcome::Cancelled
            && usage
                .provider_metadata
                .get("resultUnknown")
                .and_then(serde_json::Value::as_bool)
                == Some(true))
        .then_some("Work cancelled. Cost unknown: started calls may remain billable.")
    }
    fn execution_active(&self, include_queued: bool) -> bool {
        self.work_started
            .keys()
            .copied()
            .chain(
                self.snapshot
                    .participants
                    .iter()
                    .filter_map(|presence| presence.work_id),
            )
            .any(|id| {
                self.work_in_flight(id)
                    && (include_queued
                        || self.provider_limits.contains_key(&id)
                        || self
                            .work_states
                            .get(&id)
                            .is_none_or(|(_, work)| work.status == WorkStatus::Running))
            })
    }
    pub(crate) fn contest_work_errors(&self, id: ContestId) -> impl Iterator<Item = &ErrorPayload> {
        self.work_states
            .values()
            .filter(move |(_, work)| self.work_contest_id(work) == Some(id))
            .filter_map(|(_, work)| work.error.as_ref())
    }
    fn work_actor(&self, id: WorkId) -> Option<String> {
        let (_, work) = self.work_states.get(&id)?;
        let role = work.target.to_string();
        Some(match self.replacements.get(&id) {
            Some((member, _)) => format!("{role} · {member}"),
            None => role,
        })
    }
    pub fn active_replacement_notice(&self) -> Option<String> {
        self.replacements
            .iter()
            .rfind(|(id, _)| self.work_in_flight(**id))
            .map(|(_, (_, notice))| notice.clone())
            .or_else(|| {
                self.provider_retry
                    .iter()
                    .rfind(|(id, _)| self.work_in_flight(**id))
                    .map(|(_, notice)| notice.clone())
            })
    }
    pub(crate) fn contest_result_unknown(&self, id: ContestId) -> bool {
        self.contest_work_errors(id).any(|error| {
            error
                .recovery
                .as_ref()
                .is_some_and(|decision| decision.details["resultUnknown"].as_bool() == Some(true))
        })
    }

    pub fn provider_failure_summary(&self, id: ContestId) -> Option<(String, String)> {
        if self.contest_result_unknown(id) {
            return Some((
                "Provider outcome unknown".into(),
                "A provider call started and may still be billable. The request will not be resent automatically.".into(),
            ));
        }
        let errors: Vec<_> = self
            .work_states
            .values()
            .filter(|(_, w)| self.work_contest_id(w) == Some(id))
            .filter_map(|(_, w)| w.error.as_ref())
            .collect();
        if self.contests.get(&id).and_then(|view| view.state.as_ref()).is_some_and(|state| {
            matches!(state, ContestState::BlowItUp(s) if s.terminal_reason.as_ref().map(Text::as_str) == Some("insufficient_attacks"))
        }) {
            let causes = self.work_states.iter()
                .filter(|(_, (_, work))| self.work_contest_id(work) == Some(id))
                .filter_map(|(work_id, (_, work))| work.error.as_ref().map(|error| {
                    format!("{}: {}.", self.work_actor(*work_id).unwrap_or_else(|| work.target.to_string()), squad_core::contest_failure::reason(error))
                }))
                .collect::<Vec<_>>().join("\n");
            return Some(("Not enough usable attack responses".into(), format!("{causes}\nReview the retained partial findings, then retry or change models; your material is kept.")));
        }
        if errors.iter().any(|e| {
            matches!(e.provider_status, Some(401 | 403)) || e.code == ErrorCode::CREDENTIALS_MISSING
        }) {
            return Some(("OpenRouter rejected the key (401)".into(), "Check the OpenRouter key with squad doctor; correct the key before starting again. Your draft is kept.".into()));
        }
        if errors
            .iter()
            .any(|e| e.provider_status == Some(429) || e.code == ErrorCode::RATE_LIMITED)
        {
            return Some(("Rate limited (429)".into(), "Wait for the provider's retry-after time, then retry or choose another model; your draft is kept.".into()));
        }
        if errors
            .iter()
            .any(|e| e.provider_status == Some(504) || e.code == ErrorCode::PROVIDER_TIMEOUT)
        {
            return Some(("The model timed out (504)".into(), "The provider did not finish in time. Try again later or choose another model; your draft is kept.".into()));
        }
        if errors
            .iter()
            .any(|e| e.code == ErrorCode::PROVIDER_NETWORK_ERROR)
        {
            return Some((
                "The connection dropped".into(),
                "Check the connection, then try again; your draft is kept.".into(),
            ));
        }
        None
    }
    pub fn provider_wait_hint(&self, now: DateTime) -> Option<String> {
        let (work, since) = self
            .work_started
            .iter()
            .chain(self.snapshot.participants.iter().filter_map(|presence| {
                let id = presence.work_id.as_ref()?;
                (!self.work_started.contains_key(id)
                    && matches!(
                        presence.status,
                        PresenceStatus::Thinking | PresenceStatus::Streaming
                    ))
                .then_some((id, &presence.observed_at))
            }))
            .filter(|(id, _)| self.work_in_flight(**id))
            .min_by_key(|(_, since)| *since)?;
        let elapsed = now.signed_duration_since(*since).num_seconds().max(0);
        let who = self
            .work_states
            .get(work)
            .and_then(|_| self.work_actor(*work))
            .or_else(|| {
                self.snapshot
                    .participants
                    .iter()
                    .find(|p| p.work_id == Some(*work))
                    .map(|p| p.nick.to_string())
            })
            .unwrap_or_else(|| "Worker".into());
        let limit = self
            .provider_limits
            .get(work)
            .and_then(|s| {
                s.lines()
                    .find_map(|line| line.strip_prefix("Execution cutoff: "))
                    .or_else(|| {
                        s.lines()
                            .find_map(|line| line.strip_prefix("each model has up to "))
                    })
            })
            .map(|s| format!(" / {s}"))
            .unwrap_or_default();
        if let Some(id) = self
            .work_states
            .get(work)
            .and_then(|(_, w)| self.work_contest_id(w))
            && let Some(view) = self.tournaments.get(&id)
        {
            if view.state == "ANSWERING"
                && let Some(round) = view.rounds.last()
            {
                let phase = if round.number == 1 {
                    "Writing entries"
                } else {
                    "Revising"
                };
                let count = round
                    .entries
                    .iter()
                    .filter(|entry| {
                        !matches!(entry.status.as_str(), "waiting" | "running" | "streaming")
                    })
                    .count();
                return Some(format!(
                    "{phase} · {count} of {} in · {}:{:02}{limit} · /stop cancels",
                    round.remaining,
                    elapsed / 60,
                    elapsed % 60
                ));
            }
            if view.state == "JUDGING" && view.judge_model == "peers" {
                let replay = self
                    .contests
                    .get(&id)
                    .and_then(|contest| match &contest.state {
                        Some(ContestState::Tournament(state)) => Some(state.replay),
                        _ => None,
                    })
                    .unwrap_or_default();
                let count = self
                    .tournament_ballots
                    .get(&(id, view.current_round, replay))
                    .map_or(0, BTreeSet::len);
                return Some(format!(
                    "Voting: {count} of {} in · this vote {}:{:02}{limit} · /stop cancels",
                    view.entrants.len(),
                    elapsed / 60,
                    elapsed % 60
                ));
            }
        }
        let patching = self.work_states.get(work).is_some_and(|(_, w)| self.snapshot.events.iter().any(|e| e.base.id == w.trigger_event_id && matches!(&e.content, EnvelopePayload::UserMessage(m) if saved_followup_source(m.input.text.as_str()).is_some_and(|s| s.mode == FollowupMode::Patch))));
        let actor = if self.provider_retry.contains_key(work) {
            format!("Retrying {who}")
        } else if patching {
            format!("{who} is patching")
        } else {
            who
        };
        Some(format!(
            "{actor}: this attempt {}:{:02}{limit} · ▶ Wait · /stop cancels",
            elapsed / 60,
            elapsed % 60
        ))
    }
}

impl Session {
    pub(crate) fn provider_execution_cutoffs(&self) -> String {
        let cutoffs = self.provider_limits.iter().filter_map(|(id, text)| {
            if !self.work_in_flight(*id) {
                return None;
            }
            let bound = text
                .lines()
                .find_map(|line| line.strip_prefix("Execution cutoff: "))?;
            let actor = self.work_actor(*id).unwrap_or_else(|| "Model".into());
            Some(format!(
                "{actor} has an earlier execution cutoff of {bound}. "
            ))
        });
        cutoffs.collect()
    }

    pub fn provider_limit_details(&self) -> String {
        self.provider_limits
            .iter()
            .filter(|(id, _)| self.work_in_flight(**id))
            .map(|(id, text)| {
                let who = self
                    .work_states
                    .get(id)
                    .and_then(|_| self.work_actor(*id))
                    .unwrap_or_else(|| "Model".into());
                format!("{who}: {text}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    /// Durable replacements, including ordinary Patch work without a contest id.
    pub fn model_recovery_details(&self) -> String {
        self.snapshot
            .events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::SystemNotice(notice)
                    if notice.code.as_str() == "MODEL_FAILOVER" =>
                {
                    Some(notice.text.as_str())
                }
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn contest_call_details(&self) -> String {
        let mut recorded_limits = BTreeMap::new();
        for event in &self.snapshot.events {
            if let EnvelopePayload::SystemNotice(n) = &event.content
                && n.code.as_str() == "PROVIDER_LIMITS"
                && let Some(work) = n.work_id
            {
                recorded_limits.insert(
                    work,
                    n.text
                        .as_str()
                        .lines()
                        .enumerate()
                        .filter_map(|(index, line)| {
                            (index > 0 || line.starts_with("Execution cutoff: ")).then_some(line)
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
        }
        let mut lines: Vec<String> = recorded_limits
            .into_iter()
            .filter(|(_, text)| !text.is_empty())
            .map(|(work, text)| {
                let who = self
                    .work_states
                    .get(&work)
                    .and_then(|_| self.work_actor(work))
                    .unwrap_or_else(|| "Model".into());
                format!("{who} · recorded call limits: {text}")
            })
            .collect();
        for event in &self.snapshot.events {
            if let EnvelopePayload::WorkState(w) = &event.content
                && w.contest_id.is_some()
                && let Some(error) = &w.error
            {
                let public = crate::failure_view::clean(error, Some(event.base.id));
                lines.push(format!(
                    "{} · attempt {} · code {:?}{}: {}",
                    w.target,
                    w.attempt,
                    error.code,
                    error
                        .provider_status
                        .map(|s| format!(" (HTTP {s})"))
                        .unwrap_or_default(),
                    public.text
                ));
            }
        }
        std::iter::once(self.model_recovery_details())
            .chain(lines)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
