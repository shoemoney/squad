//! Human interaction state; durable room facts live in Session.
use crate::help::bindings::{self, Action};
use crate::{
    actions,
    fx::{Clock, FxContext, FxManager, SystemClock, TerminalCaps},
    input_events::InputEvents,
    quotes::Quotes,
    session::Session,
    validation,
    widgets::{
        completion::CompletionState,
        input::{EditorAction, InputState},
    },
};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use squad_protocol::human_money::{Rounding as MoneyRounding, usd as human_usd};
use squad_protocol::*;
use std::time::Duration;

mod prd_retirement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscapeAction {
    Help,
    Debug,
    Export,
    Transient,
    Plan,
    Participants,
    Actions,
    Search,
    Completion,
    History,
    Quotes,
    Notice,
    Stop,
    Arm,
    Outcome,
    Accounting,
    Wait,
}
impl EscapeAction {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Stop => "Esc stop",
            Self::History => "Esc restore draft",
            Self::Arm | Self::Wait => "",
            _ => "Esc close",
        }
    }
}
pub struct App {
    pub confirmation_limit_usd: f64,
    pub(crate) paid_disclosure: Option<crate::paid_disclosure::Receipt>,
    pub(crate) acknowledged_preflight: Option<crate::paid_disclosure::AcknowledgedPreflight>,
    pub readiness_admission: crate::readiness_admission::Admission,
    pub now_what: crate::now_what::NowWhat,

    pub guided: crate::guided::Guidance,
    pub recovery_scroll: u16,
    pub recovery_menu_view: Option<(String, crate::widgets::menu::Menu<usize>)>,
    pub recovery_dispatching: bool,
    pub recovery_entry_tokens: Option<u32>,
    pub recovery_min_context: Option<u64>,
    pub recovery_review: bool,
    prd_admission_request: Option<(EventId, Option<ContestId>)>,
    prd_review_cursor: Option<Cursor>,
    prd_admission_source: Option<SavedFollowup>,
    retired_prd_requests: std::collections::BTreeSet<EventId>,
    pub picker_requested: bool,
    pub debate_repair: Option<crate::recovery::debate::Picker>,
    pub key_repair_requested: bool,
    pub key_repair_available: bool,
    pub prd_free_scan_requested: bool,
    pub prd_judge_repair: Option<Vec<String>>,
    pub guided_chain_review: Option<crate::guided_chain_review::Review>,
    pub guided_chain_price_class: Option<crate::wizard::PaidPriceClass>,
    pub(crate) guided_chain_reviewed: std::collections::BTreeSet<PlanId>,
    pub(crate) terminal_replies: crate::terminal::BackgroundReplies,
    /// True while a palette entry replays a key: nothing it triggers may send
    /// paid work, whatever the key does elsewhere.
    pub(crate) palette_replay: bool,
    pub(crate) palette_edit_tail: Option<String>,
    pub viewport_size: ratatui::layout::Size,
    pub palette: Option<crate::palette::Palette>,
    pub(crate) palette_return_help: Option<crate::widgets::help::HelpState>,
    pub session_picker: Option<crate::session_picker::SessionPicker>,
    pub session_navigation: Option<std::sync::Arc<dyn crate::session_picker::SessionNavigation>>,
    pub switch_session: Option<String>,
    pub session_switching: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub storage_errors: Option<std::sync::Arc<std::sync::Mutex<Option<String>>>>,
    pub help: Option<crate::widgets::help::HelpState>,
    pub session_id: Option<String>,
    pub session_name: Option<String>,
    pub(crate) tournament_archive: Option<crate::tournament_scrollback::LogPage>,
    pub composed: crate::composed::Composed,
    pub session: Session,
    pub input: InputState,
    pub quotes: Quotes,
    pub completion: CompletionState,
    pub completion_open: bool,
    completion_tabbed: bool,
    completion_starters: bool,
    pub tips_enabled: bool,
    /// Where setup just saved the key, shown once in the first guide; `None` on every later start.
    pub saved_notice: Option<String>,
    tip_epoch: u64,
    pub focus_input: bool,
    /// Transcript message focus, selection and the labeled action menu.
    pub msg_focus: Option<EventId>,
    pub msg_selected: Vec<EventId>,
    pub action_menu: bool,
    pub participant_details: bool,
    pub quit: bool,
    pub quit_confirmation: bool,
    quit_return_help: Option<crate::widgets::help::HelpState>,
    interrupt_pending: bool,
    exit_stop: Option<EventId>,
    pub dirty: bool,
    pub redraw: bool,
    pub input_area: ratatui::layout::Rect,
    pub pending: Option<Request>,
    pub(crate) pending_question_refresh: Option<EventId>,
    question_answer_running: Option<(EventId, EventId)>,
    pub export_path: Option<InputState>,
    pub export_error: Option<String>,
    pub export_alternative: Option<String>,
    pub export_scope: Option<(ExportScope, Option<ContestId>)>,
    pub pending_export: Option<actions::ExportJob>,
    pub pending_save: Option<crate::save::SaveJob>,
    export_inflight: bool,
    pub awaiting_ack: bool,
    pub(crate) quota_quote_pending: bool,
    pub pending_updates: Vec<VariableUpdate>,
    pub notice: Option<String>,
    pub status_notices: Vec<String>,
    pub status_scroll: u16,
    accounting_dismissed: Option<(String, u32)>,
    pub stop_confirmation: Option<Duration>,
    stop_was_contest: bool,
    pub transient: Option<String>,
    pub debug_open: bool,
    /// Ctrl+F literal search over the loaded durable transcript.
    pub search: crate::search::SearchState,
    pub search_open: bool,
    /// False when the terminal cannot take OSC 52; copy then says to use /export.
    pub clipboard_available: bool,
    /// Latest copy request; the terminal owner writes `sequence` then clears it.
    pub pending_copy: Option<crate::clipboard::CopyRequest>,
    pub last_recipients: Vec<String>,
    pub fx: FxManager,
    pub clock: SystemClock,
    pub input_events: InputEvents,
    pub preview: Result<validation::ValidatedInput, squad_protocol::parser::ParseError>,
    pub theme: crate::theme::Theme,
    pub theme_picker: Option<crate::theme::picker::Picker>,
    pub theme_manual: bool,
    pub draws: u64,
    pub feed_items: u64,
    pub max_feed_batch: usize,
    pub(crate) submitted_draft: Option<String>,
    tournament_field_change: Option<(String, String, bool, u32)>,
    tournament_field_original: Option<String>,
    pub(crate) tournament_discard_prompt: Option<crate::widgets::menu::Menu<bool>>,
    tournament_parked_draft: Option<crate::widgets::input::InputState>,
    pub(crate) submitted_editor: Option<crate::widgets::input::InputState>,
    submitted_recipients: Vec<String>,
    pub(crate) preflight_cancel_pending: bool,
    pub(crate) preflight_restore_pending: bool,
    /// Status-line label shown from submit until the first visible response.
    pub working: Option<String>,
}
impl App {
    fn add_recovery_help(&self, help: &mut crate::widgets::help::HelpState) {
        if matches!(
            help.display_context(),
            crate::help::HelpContext::Sessions | crate::help::HelpContext::Search
        ) {
            return;
        }
        if help.opened_from() == crate::help::HelpContext::FreeQuota {
            return;
        }
        if let Some(recovery) = crate::recovery::decision(self) {
            let keys = recovery
                .options
                .iter()
                .map(|o| format!("[{}] {}", o.key, o.label))
                .collect::<Vec<_>>()
                .join("\n");
            help.notice = Some(format!(
                "{}\nTab expands or folds More actions. Offered keys work directly:\n{keys}",
                help.notice.take().unwrap_or_default()
            ));
        }
        if help.display_context() != crate::help::HelpContext::FollowupConfirm
            && let Some(menu) = &self.now_what.menu
        {
            let keys = menu
                .options
                .iter()
                .enumerate()
                .map(|(i, option)| format!("{} [{}] {}", i + 1, option.key, option.label))
                .collect::<Vec<_>>()
                .join("\n");
            help.notice = Some(format!(
                "{}\nTab expands or folds More actions. All offered keys work directly:\n{keys}",
                help.notice.take().unwrap_or_default()
            ));
        }
        if let Some(dead_end) = crate::help::dead_end(self)
            && matches!(
                dead_end,
                crate::help::DeadEnd::Stopped
                    | crate::help::DeadEnd::Failed
                    | crate::help::DeadEnd::InvalidOutput
            )
        {
            let message = crate::help::recovery_message(self, dead_end);
            help.notice = Some(match help.notice.take() {
                Some(notice) => format!("{notice}\n{message}"),
                None => message,
            });
        }
    }
    pub fn free_room(&self) -> bool {
        !self.session.snapshot.models.is_empty()
            && self
                .session
                .snapshot
                .models
                .iter()
                .all(squad_protocol::Model::free)
    }
    /// Only active work in this room contributes to the reply counter.
    pub fn replies_in_progress(&self) -> u32 {
        self.session
            .snapshot
            .participants
            .iter()
            .filter(|p| {
                matches!(
                    p.status,
                    squad_protocol::PresenceStatus::Thinking
                        | squad_protocol::PresenceStatus::Streaming
                ) && p.work_id.is_none_or(|id| self.session.work_in_flight(id))
            })
            .count() as u32
    }
    /// Finished calls to zero-priced models whose receipt carries no cost. Their
    /// worst-case charge is $0, so they cannot be a possible charge.
    fn free_unpriced_calls(&self) -> u32 {
        let mut latest = std::collections::BTreeMap::new();
        for event in &self.session.snapshot.events {
            if let squad_protocol::EnvelopePayload::UsageRecord(record) = &event.content {
                latest.insert((record.work_id, record.attempt), record);
            }
        }
        let models = &self.session.snapshot.models;
        let free_slug = |slug: &str| {
            let mut matching = models
                .iter()
                .filter(|m| m.resolved_slug.as_str() == slug || m.requested_slug.as_str() == slug)
                .peekable();
            matching.peek().is_some() && matching.all(squad_protocol::Model::free)
        };
        let count = latest
            .values()
            .filter(|r| {
                r.ended_at.is_some()
                    && r.usage.as_ref().and_then(|u| u.cost_usd).is_none()
                    && r.estimated_cost_usd.is_none_or(|cost| cost == 0.0)
                    && free_slug(r.model.as_str())
            })
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }
    pub fn accounting_visible(&self) -> bool {
        let spend = &self.session.snapshot.daily_spend;
        spend
            .unknown_calls
            .saturating_sub(self.free_unpriced_calls())
            > 0
            && !self
                .accounting_dismissed
                .as_ref()
                .is_some_and(|(day, count)| *day == spend.day && spend.unknown_calls <= *count)
    }
    /// Only a live exact plan owns paid review; stale restored rows do not.
    /// Fresh changed-plan acknowledgements bridge feed lag. Price comparisons
    /// never retire or approve a plan; quoted follow-ups keep their fingerprint.
    pub fn cost_review(&self) -> Option<&PendingPreflight> {
        self.session
            .snapshot
            .preflights
            .iter()
            .find(|plan| self.preflight_is_live(plan))
    }
    pub fn help_context(&self) -> crate::help::HelpContext {
        if crate::free_quota::reset(self).is_some() {
            return crate::help::HelpContext::FreeQuota;
        }
        if self.guided_chain_review.is_some() {
            return crate::help::HelpContext::GuidedMenus;
        }
        if self.viewport_size.width < crate::layout::MIN_WIDTH
            || self.viewport_size.height < crate::layout::MIN_HEIGHT
        {
            return crate::help::HelpContext::TooSmall;
        }
        if self.readiness_admission.pending.is_some() {
            return crate::help::HelpContext::ReadinessGate;
        }
        if self
            .transient
            .as_ref()
            .is_some_and(|s| s.starts_with("Model ping check\n"))
        {
            return crate::help::HelpContext::ModelCheck;
        }
        use crate::help::HelpContext as H;
        if self.session_picker.is_some() {
            return H::Sessions;
        }
        if self.search_open {
            return H::Search;
        }
        if self.guided.screen.is_some() || self.now_what.menu.is_some() {
            return H::GuidedMenus;
        }
        if self.session_picker.is_some() {
            return H::Sessions;
        }
        if self.debug_open {
            return H::Debug;
        }
        if self.export_path.is_some() {
            return H::ExportPath;
        }
        if self.transient.is_some() {
            return H::Settings;
        }
        if self.search_open {
            return H::Search;
        }
        if self.participant_details {
            return H::Participants;
        }
        if self.completion_open {
            return H::Typeahead;
        }
        if self.cost_review().is_some() || self.stop_confirmation.is_some() {
            return H::Confirm;
        }
        if self.action_menu {
            return H::Actions;
        }
        if crate::help::pending_human(self).is_some() {
            return H::HumanStep;
        }
        if self.session.pick.is_some() {
            return H::Pick;
        }
        if crate::help::patch_running(self) && crate::recovery::decision(self).is_none() {
            return H::PatchRunning;
        }
        if !self.focus_input {
            if let Some(id) = self.msg_focus
                && let Some(event) = self
                    .session
                    .snapshot
                    .events
                    .iter()
                    .find(|e| e.base.id == id)
            {
                match &event.content {
                    EnvelopePayload::Verdict(_) => return H::Verdict,
                    EnvelopePayload::CaseOpened(_) | EnvelopePayload::CaseRuling(_) => {
                        return H::Case;
                    }
                    EnvelopePayload::CensusReport(_) => return H::CensusReport,
                    EnvelopePayload::CrosscheckReport(_) => return H::CrosscheckReport,
                    EnvelopePayload::SurveyReport(_) => return H::SurveyReport,
                    EnvelopePayload::ProbeReport(_) => return H::ProbeReport,
                    EnvelopePayload::ContestReport(_) => return H::Reports,
                    _ => {}
                }
            }
            if self.composed.verdict_expanded {
                return H::Detail;
            }
            if let Some(state) = &self.session.snapshot.context.active_contest {
                return crate::help::contest_context(state);
            }
            if let Some(contest) = self.session.contests.values().next_back() {
                if contest.trace.selected_claim.is_some() {
                    return H::TraceClaim;
                }
                if contest.crosscheck.grid.is_some() {
                    return H::Grid;
                }
                if let Some(state) = &contest.state {
                    return crate::help::contest_context(state);
                }
            }
            return H::Transcript;
        }
        if self
            .session
            .snapshot
            .context
            .active_contest
            .as_ref()
            .is_some_and(|state| {
                crate::widgets::contest_status::outcome(state)
                    == crate::widgets::contest_status::RunOutcome::Running
            })
            && !crate::help::accounting_uncertain(self)
            && self.session.error_payload.is_none()
            && !self
                .preview
                .as_ref()
                .err()
                .is_some_and(|error| self.notice.as_deref() == Some(error.message.as_str()))
            && crate::recovery::decision(self).is_none()
        {
            return crate::help::contest_context(
                self.session
                    .snapshot
                    .context
                    .active_contest
                    .as_ref()
                    .unwrap(),
            );
        }
        if self.session.last_error.is_some()
            || self
                .preview
                .as_ref()
                .err()
                .is_some_and(|error| self.notice.as_deref() == Some(error.message.as_str()))
            || self.session.error_payload.is_some()
            || crate::help::accounting_uncertain(self)
        {
            return H::Error;
        }
        H::Composer
    }

    pub fn new(mut caps: TerminalCaps) -> Self {
        let clock = SystemClock::default();
        let theme = crate::theme::Theme::with_mode(caps.color, caps.theme);
        let (theme, theme_notice) = if let Some(name) = &caps.theme_name {
            match crate::theme::Theme::named(caps.color, name, &crate::theme::data::config_dir()) {
                Ok(theme) => (theme, None),
                Err(error) => {
                    caps.theme_auto = true;
                    let notice = format!(
                        "{error} · Falling back to {}. /theme chooses another; Esc returns.",
                        theme.name()
                    );
                    (theme, Some(notice))
                }
            }
        } else {
            (theme, None)
        };
        let mut app = Self {
            theme_picker: None,
            theme_manual: !caps.theme_auto,
            guided: Default::default(),
            terminal_replies: Default::default(),
            palette_replay: false,
            palette_edit_tail: None,
            viewport_size: caps.size,
            palette: None,
            palette_return_help: None,
            session_picker: None,
            session_navigation: None,
            switch_session: None,
            session_switching: Default::default(),
            storage_errors: None,
            help: None,
            session: Session::default(),
            session_id: None,
            session_name: None,
            tournament_archive: None,
            composed: crate::composed::Composed::default(),
            input: InputState::new(),
            quotes: Quotes::default(),
            completion: CompletionState::default(),
            completion_open: false,
            completion_tabbed: false,
            completion_starters: false,
            tips_enabled: std::env::var("SQUAD_TIPS").as_deref() != Ok("off"),
            saved_notice: crate::startup::take_saved_line(),
            tip_epoch: 0,
            focus_input: true,
            msg_focus: None,
            msg_selected: Vec::new(),
            action_menu: false,
            participant_details: false,
            quit: false,
            quit_confirmation: false,
            quit_return_help: None,
            interrupt_pending: false,
            exit_stop: None,
            dirty: true,
            redraw: false,
            input_area: Default::default(),
            pending: None,
            pending_question_refresh: None,
            question_answer_running: None,
            export_path: None,
            export_error: None,
            export_alternative: None,
            export_scope: None,
            pending_export: None,
            pending_save: None,
            export_inflight: false,
            awaiting_ack: false,
            quota_quote_pending: false,
            pending_updates: vec![],
            notice: None,
            status_notices: Vec::new(),
            status_scroll: 0,
            accounting_dismissed: None,
            stop_confirmation: None,
            stop_was_contest: false,
            transient: None,
            debug_open: false,
            search: Default::default(),
            search_open: false,
            clipboard_available: true,
            pending_copy: None,
            last_recipients: vec![],
            fx: FxManager::new(clock.clone(), caps),
            clock,
            now_what: Default::default(),
            confirmation_limit_usd: squad_protocol::constants::DEFAULT_DEBATE_CONFIRM_USD,
            paid_disclosure: None,
            acknowledged_preflight: None,
            readiness_admission: Default::default(),
            picker_requested: false,
            debate_repair: None,
            key_repair_requested: false,
            key_repair_available: false,
            prd_free_scan_requested: false,
            prd_judge_repair: None,
            guided_chain_review: None,
            guided_chain_price_class: None,
            guided_chain_reviewed: Default::default(),
            input_events: InputEvents::default(),
            preview: validation::validate("", &Default::default(), &Default::default()),
            theme,
            draws: 0,
            feed_items: 0,
            max_feed_batch: 0,
            submitted_draft: None,
            tournament_field_change: None,
            tournament_field_original: None,
            tournament_discard_prompt: None,
            tournament_parked_draft: None,
            submitted_editor: None,
            preflight_cancel_pending: false,
            preflight_restore_pending: false,
            submitted_recipients: vec![],
            working: None,
            recovery_scroll: 0,
            recovery_menu_view: None,
            recovery_dispatching: false,
            recovery_entry_tokens: None,
            recovery_min_context: None,
            recovery_review: false,
            prd_admission_request: None,
            prd_review_cursor: None,
            prd_admission_source: None,
            retired_prd_requests: Default::default(),
        };
        if theme_notice.is_some() {
            app.notice = theme_notice;
        }
        app
    }
    pub fn now(&self) -> Duration {
        self.clock.now()
    }
    pub fn queue(&mut self, mut request: Request) {
        if self.quit {
            return;
        }
        if Self::replaces_room(&request) && self.cancel_before_room_exit() {
            return;
        }
        self.prepare_guided_chain_request(&mut request);
        if !self.awaiting_ack && !self.palette_replay && self.readiness_intercept(&request) {
            return;
        }
        if let Request::UserMessage {
            parsed: ParsedInput::Tournament { .. },
            input,
            ..
        } = &mut request
        {
            input.tournament_entry_tokens = self
                .recovery_entry_tokens
                .take()
                .or(input.tournament_entry_tokens);
            if squad_protocol::parser::uses_default_tournament_field(input.text.as_str()) {
                input
                    .tournament_entry_tokens
                    .get_or_insert(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
            }
        }
        if self.palette_replay
            && !matches!(
                request,
                Request::Stop { .. }
                    | Request::QuestionCancel { .. }
                    | Request::DebateCancel { .. }
                    | Request::ContestCancel { .. }
                    | Request::ContestStop { .. }
                    | Request::ContestExpire { .. }
            )
        {
            self.refuse_palette_spend();
            return;
        }
        if !self.awaiting_ack {
            self.composed
                .dismiss_outcome(crate::widgets::contest_status::latest_contest(
                    &self.session,
                ));
            self.track_prd_admission(&request);
            self.track_guided_initial_admission(&request);
            self.session.begin_request(&request);
            self.quota_quote_pending = matches!(
                &request,
                Request::FreeQuotaPaid { quote_id: None, .. }
                    | Request::FreeQuotaPaidFor { quote_id: None, .. }
            );
            if let Request::QuestionConfirm {
                request_id, run_id, ..
            }
            | Request::QuestionCancel { request_id, run_id } = &request
            {
                self.question_answer_running = Some((*request_id, *run_id));
            }
            self.pending = Some(request);
            self.awaiting_ack = true;
            self.dirty = true;
        }
    }
    fn refuse_palette_spend(&mut self) {
        self.notice =
            Some("A palette entry never sends paid work · use the original control".into());
        self.dirty = true;
    }
    pub fn submit(&mut self) {
        if self.palette_replay {
            self.refuse_palette_spend();
            return;
        }
        if self.input.text().trim() == "/models" {
            self.request_model_picker();
            return;
        }
        if self.awaiting_ack {
            if self.input.text().trim() == "/clear" {
                self.cancel_before_room_exit();
            }
            return;
        }
        if let Some(query) = crate::help::command_query(self.input.text()) {
            let query = query.to_lowercase();
            self.completion_open = false;
            let context = crate::help::HelpContext::ALL
                .iter()
                .copied()
                .find(|c| {
                    let t = crate::help::topic(*c);
                    t.id == query || t.title.to_lowercase() == query
                })
                .unwrap_or_else(|| self.help_context());
            let mut help = crate::widgets::help::HelpState::from_app(self, context);
            if !query.is_empty() && crate::help::topic(context).id != query {
                help.paste(&query);
            }
            self.add_recovery_help(&mut help);
            self.help = Some(help);
            self.clear_submitted_input();
            self.dirty = true;
            return;
        }
        if self.input.text().trim() == "/theme" {
            self.clear_submitted_input();
            self.open_themes();
            return;
        }
        if self.input.text().trim() == "/sessions" {
            self.clear_submitted_input();
            self.open_sessions();
            return;
        }
        let meta = self.quotes.metadata();
        match validation::validate(self.input.text(), &meta, &self.session.command_context()) {
            Err(e) => {
                let error = squad_core::router::error(e.code, e.message.clone());
                if error.recovery.is_some() {
                    self.session.last_error = Some(e.message.clone());
                    self.session.error_payload = Some(error);
                }
                self.notice = Some(e.message);
            }
            Ok(valid) => {
                let id = EventId::new();
                match Request::from_parsed_with_context(
                    id,
                    valid.parsed,
                    &meta,
                    &self.session.command_context(),
                    false,
                ) {
                    Err(e) => self.notice = Some(e.message),
                    Ok(request) => {
                        self.pending_updates = valid.updates;
                        self.submitted_recipients = valid.recipients;
                        self.submitted_draft = Some(self.input.text().into());
                        if let Request::Save { ref path } = request {
                            self.session.begin_request(&request);
                            match crate::save::plan(
                                &self.session,
                                self.msg_focus,
                                path.clone(),
                                EventId::new(),
                                std::env::current_dir().unwrap_or_default(),
                            ) {
                                Ok(mut job) => {
                                    job.meta.session_id = self.session_id.clone();
                                    self.pending_save = Some(job);
                                    self.export_inflight = true;
                                    self.awaiting_ack = true;
                                    self.clear_submitted_input();
                                    self.working = Some("Saving…".into());
                                }
                                Err(message) => {
                                    self.pending_updates.clear();
                                    self.submitted_recipients.clear();
                                    self.notice = Some(message);
                                    self.submitted_draft = None;
                                    self.clear_submitted_input();
                                }
                            }
                        } else if let Request::Export { scope, id } = request {
                            let id = match actions::resolve_export_target(&self.session, &scope, id)
                            {
                                Ok(id) => id,
                                Err(reason) => {
                                    self.notice = Some(reason);
                                    self.submitted_draft = None;
                                    self.pending_updates.clear();
                                    self.submitted_recipients.clear();
                                    return;
                                }
                            };
                            let mut path = InputState::new();
                            let _ = path.apply(EditorAction::Insert("squad-export.md".into()));
                            let _ = path.apply(EditorAction::SelectAll);
                            self.export_path = Some(path);
                            self.export_scope = Some((scope, id));
                        } else {
                            if self.submitted_editor.is_none() {
                                self.submitted_editor = Some(self.input.clone());
                            }
                            self.queue(request);
                            self.clear_submitted_input();
                            self.working = Some(self.sending_label());
                        }
                    }
                }
            }
        }
        self.dirty = true;
    }
    /// Enter moves the draft into history and empties the box at once, so a
    /// sent message never sits in the input looking unsent.
    fn clear_submitted_input(&mut self) {
        self.input.accept_submission();
        self.completion_open = false;
        self.completion_tabbed = false;
        self.refresh_preview();
    }
    fn sending_label(&self) -> String {
        let roster = self.session.snapshot.context.roster.len();
        let count = if self.submitted_recipients.iter().any(|r| r == "@all") {
            roster
        } else {
            self.submitted_recipients.len()
        };
        match count {
            0 => "Sending…".into(),
            1 => "Sending to 1 member…".into(),
            n => format!("Sending to {n} members…"),
        }
    }
    /// Any reply from someone other than the human ends the working indicator.
    pub fn observe_feed_sender(&mut self, sender: &Actor) {
        if self.working.is_some() && *sender != Actor::Me {
            self.working = None;
            self.dirty = true;
        }
    }
    pub fn acknowledge(&mut self, result: RequestResult) {
        if matches!(&result, RequestResult::Accepted { request_id, .. } | RequestResult::Rejected { request_id, .. } if self.exit_stop == Some(*request_id))
            || matches!(&result, RequestResult::Internal(InternalResult::Text { text })
                if text.starts_with("Nothing is running."))
        {
            self.exit_stop = None;
        }
        if let RequestResult::Internal(InternalResult::FollowupQuote {
            approval: Some(authority),
            ..
        }) = &result
            && !self.now_what.quoted_stage.as_ref().is_some_and(|quoted| {
                self.now_what.quote_pending && quoted.request_id == authority.quote_request_id
            })
        {
            // A late/cancelled quote cannot acknowledge a newer request or
            // resurrect its old price panel, even after PRD completion.
            return;
        }

        if let Some((expected, run_id)) = self.question_answer_running.take()
            && (matches!(&result, RequestResult::Accepted { request_id, .. } if *request_id == expected)
                || matches!(
                    &result,
                    RequestResult::Internal(InternalResult::Text { .. })
                ))
        {
            self.session
                .snapshot
                .preflights
                .retain(|p| !matches!(p, PendingPreflight::Question(q) if q.run_id == run_id));
        }
        if self.retired_prd_result(&result) {
            return;
        }
        let budget_recovery = matches!(&result, RequestResult::Rejected { error, .. } if error.recovery.as_ref().is_some_and(|r|r.details["budget"]==true || r.details["savedFollowup"]==true));
        let followup_error = if let RequestResult::Rejected { error, .. } = &result {
            Some(error.text.to_string())
        } else {
            None
        };
        let guided_initial_review = self.acknowledge_guided_initial_admission(&result);
        self.session.note_result(&result);
        if matches!(&result, RequestResult::Rejected { .. }) {
            self.observe_prd_refusal();
        }
        self.awaiting_ack = false;
        self.quota_quote_pending = false;
        self.finish_guided_chain_change(&result);
        self.pending_updates.clear();
        let accepted = matches!(result, RequestResult::Accepted { .. });
        let cancelled_preflight = std::mem::take(&mut self.preflight_cancel_pending);
        let cancelled_admission = std::mem::take(&mut self.preflight_restore_pending) && accepted;
        if accepted && self.working.is_some() && !self.submitted_recipients.is_empty() {
            self.working = Some("Waiting for the first response…".into());
        } else {
            self.working = None;
        }
        match result {
            RequestResult::Rejected { error, .. } => {
                if let Some(recovery) = &error.recovery
                    && let (Ok(run), Ok(reason)) = (
                        serde_json::from_value::<EventId>(recovery.details["runId"].clone()),
                        serde_json::from_value::<QuestionReviewReason>(
                            recovery.details["reason"].clone(),
                        ),
                    )
                    && let Some(PendingPreflight::Question(q)) = self
                        .session
                        .snapshot
                        .preflights
                        .iter_mut()
                        .find(|p| matches!(p, PendingPreflight::Question(q) if q.run_id == run))
                {
                    q.reason = reason;
                    self.paid_disclosure = None;
                }

                if matches!(&self.now_what.pending_request,
                    Some(Request::FollowupStart { source, .. } | Request::FollowupApprove {source,..}) if source.mode == FollowupMode::Prd)
                {
                    self.recovery_review = false;
                }
                if std::mem::take(&mut self.now_what.quote_pending)
                    && let Some(action) = self.now_what.confirmation
                {
                    if budget_recovery {
                        self.now_what
                            .unavailable_actions
                            .insert(action, error.text.to_string());
                        self.now_what.blocked_action = Some(action);
                        self.now_what.confirmation = None;
                        self.now_what.menu = None;
                    } else {
                        self.show_followup_recovery(action, error.text.to_string());
                    }
                }
                let message = actions::notice_message(error.text.as_str());
                if let Some(path) = &self.export_path {
                    self.export_alternative = None;
                    self.export_error = Some(message.clone());
                    if message
                        == actions::io_error_message(&std::io::ErrorKind::AlreadyExists.into())
                    {
                        let alternative =
                            actions::next_export_path(std::path::Path::new(path.text()));
                        self.export_alternative = Some(alternative.display().to_string());
                        self.export_error = Some(format!(
                            "{message}\nTry: {} · Tab uses this name",
                            crate::startup::path_line(&alternative, 40)
                        ));
                    }
                }
                // Request errors have one owner so budget/feed recovery can retire them.
                self.notice = None;
                // Put the rejected text back unless the user already started
                // typing something new.
                if let Some(draft) = self.submitted_draft.take()
                    && self.input.text().is_empty()
                {
                    self.input.restore_submission(&draft);
                    self.refresh_preview();
                }
            }
            RequestResult::Accepted { .. } => {
                self.recovery_min_context = None;
                self.recovery_review = false;
                if cancelled_admission {
                    let draft = self.submitted_draft.take();
                    self.restore_cancelled_admission(draft.as_deref());
                } else {
                    self.quotes.clear();
                }
                if !self.submitted_recipients.is_empty() {
                    self.last_recipients = std::mem::take(&mut self.submitted_recipients);
                }
                if !cancelled_admission {
                    self.notice = None;
                }
            }
            RequestResult::PendingConfirmation {
                request_id,
                preflight,
                cursor,
            } => {
                self.acknowledge_preflight(&preflight, cursor);
                self.recovery_review =
                    guided_initial_review || self.followup_review_matches(request_id, &preflight);
                self.observe_guided_chain_plan(&preflight);
                self.session.snapshot.preflights = vec![preflight];
                self.paid_disclosure = None;
                let view = crate::widgets::preflight::PreflightView {
                    plan: self.session.snapshot.preflights[0].clone(),
                    pending: false,
                };
                self.notice = Some(if view.enter_runs(self.confirmation_limit_usd) {
                    "Run (recommended): Enter/y runs this exact plan; Esc/n goes back. The selected price class stays unchanged.".into()
                } else {
                    "Back (recommended): Enter/Esc/n goes back; Y explicitly approves this exact plan. The selected price class stays unchanged.".into()
                });
                // The direct request and its draft remain pending until admission.
                self.dirty = true;
                if std::mem::take(&mut self.interrupt_pending) {
                    self.preflight_cancel_pending = true;
                    self.preflight_restore_pending = !matches!(self.session.snapshot.preflights.first(), Some(PendingPreflight::Debate(plan)) if plan.judge_only);
                    self.queue(actions::preflight(
                        &self.session.snapshot.preflights[0],
                        false,
                    ));
                }
                return;
            }
            RequestResult::Internal(InternalResult::FollowupQuote { estimate, approval }) => {
                self.paid_disclosure = None;
                let disclosure = approval
                    .as_ref()
                    .and_then(|authority| authority.disclosure.clone());
                if self.now_what.quote_pending
                    && let Some(quoted) = &mut self.now_what.quoted_stage
                    && let Some(authority) = approval
                    && authority.quote_request_id == quoted.request_id
                {
                    quoted.authority = Some(authority);
                }
                let patch_alternates = self
                    .now_what
                    .quoted_stage
                    .as_ref()
                    .filter(|quote| quote.source.mode == FollowupMode::Patch)
                    .map(|_| {
                        estimate.model_calls
                            / u32::from(constants::attempt_limit(&WorkKind::Reply)).max(1)
                    })
                    .map(|authors| authors.saturating_sub(1));
                let quote_expected = std::mem::take(&mut self.now_what.quote_pending)
                    && self.now_what.confirmation.is_some();
                self.now_what.quoted_cost = quote_expected.then(|| estimate.clone());
                let ceiling = self.followup_ceiling(&estimate);
                let ceiling_usd = ceiling.unwrap_or(estimate.reserved_usd);
                let over_limit = !self.followup_enter_allowed(&estimate);
                let requires_confirmation = self.followup_requires_confirmation();
                let prices = squad_protocol::human_money::quote_usd(
                    estimate.estimated_usd,
                    ceiling_usd,
                    estimate.remaining_usd,
                );
                if quote_expected
                    && let Some(menu) = self.now_what.menu.as_mut()
                    && let Some(line) = menu
                        .title
                        .iter_mut()
                        .find(|line| line.starts_with("Calculating likely"))
                {
                    let capped = disclosure
                        .as_deref()
                        .filter(|text| text.contains("hard remaining-budget cap"));
                    *line = if let Some(capped) = capped {
                        capped.to_owned()
                    } else if ceiling.is_none() {
                        "Tournament ceiling unavailable. Enter goes back.".into()
                    } else if ceiling_usd == 0.0 {
                        format!("Free with free models. Session remaining: {}.", prices[2])
                    } else {
                        format!(
                            "Likely {}; at most {}. Session remaining: {}.{}",
                            prices[0],
                            prices[1],
                            prices[2],
                            if ceiling_usd > estimate.remaining_usd {
                                " This exceeds available session funds; choose a smaller version at admission."
                            } else {
                                ""
                            }
                        )
                    };
                    if let Some(alternates) = patch_alternates {
                        menu.title.push(format!("Maximum covers {alternates} alternate author{} with the existing bounded repair allowance.",if alternates==1 {""} else {"s"}));
                    }
                    if let Some(capped) = capped {
                        if let Some(index) = menu.title.iter().position(|line| line == capped) {
                            menu.title
                                .splice(index..=index, capped.lines().map(str::to_owned));
                        }
                        menu.title
                            .retain(|line| line != "The daily spending limit still applies.");
                    }
                    if capped.is_none()
                        && let Some(disclosure) = disclosure
                        && !menu.title.contains(&disclosure)
                    {
                        menu.title.push(disclosure);
                    }
                    for title in &mut menu.title {
                        *title = crate::widgets::preflight::session_limit_words(title);
                    }
                    menu.title
                        .retain(|title| title != "The session limit still applies.");
                    menu.title.push(format!(
                        "Session limit: {}",
                        crate::widgets::preflight::SESSION_LIMIT_SCOPE
                    ));
                    menu.options[0].label = if ceiling_usd == 0.0 {
                        "Run this step".into()
                    } else {
                        "Run this step · Enter starts paid work".into()
                    };
                    menu.options[0].compact_label = Some(menu.options[0].label.clone());
                    menu.options[0].price = ceiling.map(|_| {
                        if ceiling_usd == 0.0 {
                            "free".into()
                        } else {
                            format!("at most {}", prices[1])
                        }
                    });
                    menu.unavailable.remove(&0);
                    menu.selected = 0;
                    if over_limit {
                        menu.title.push(if !self.confirmation_limit_usd.is_finite() || self.confirmation_limit_usd <= 0. {
                            "No confirmation limit is set. Enter goes back; Y explicitly approves.".into()
                        } else if ceiling_usd > self.confirmation_limit_usd {
                            {
                                let [estimate_display,limit_display]=squad_protocol::human_money::compare_usd((ceiling_usd,MoneyRounding::Up),(self.confirmation_limit_usd,MoneyRounding::Up));
                                if estimate_display != human_usd(ceiling_usd,MoneyRounding::Up) || limit_display != human_usd(self.confirmation_limit_usd,MoneyRounding::Up) {
                                    format!("Approval needs Y: ceiling {estimate_display} is above your {limit_display} contest confirmation limit ({}).", crate::widgets::preflight::CONTEST_LIMIT_ENV)
                                } else { format!("Approval needs Y: above your {limit_display} contest confirmation limit ({}).", crate::widgets::preflight::CONTEST_LIMIT_ENV) }
                            }
                        } else if ceiling_usd > estimate.remaining_usd {
                            "Ceiling exceeds available session funds. Enter goes back; Y explicitly approves.".into()
                        } else if requires_confirmation {
                            "This Tournament requires explicit approval. Enter goes back; Y approves this quote.".into()
                        } else {
                            "Enter goes back to the result.".into()
                        });
                        menu.selected = 1;
                        menu.options[1].label = "Back to the result".into();
                        menu.options[1].compact_label = Some("Back to the result".into());
                        menu.options[0].label = "Run this step".into();
                        menu.options[0].compact_label = Some(menu.options[0].label.clone());
                    }
                    menu.recommended = Some(menu.selected);
                    menu.folded_primary = menu.recommended;
                    menu.hint = if over_limit {
                        "Enter back to result · Y approve · Esc back · F1 help"
                    } else {
                        "Enter run · q/Esc Back · F1 help · Ctrl+C exit"
                    }
                    .into();
                }
            }
            RequestResult::Internal(InternalResult::Text { text }) => {
                if self.export_inflight {
                    self.export_path = None;
                    self.export_scope = None;
                    self.export_error = None;
                    if self.submitted_draft.as_deref() == Some(self.input.text()) {
                        self.input.accept_submission();
                    }
                    self.notice = Some(text);
                } else {
                    self.transient = Some(text);
                }
            }
            _ => {}
        }
        if let Some(message) = followup_error
            && let Some((mut prior, action)) = self.now_what.lineage.take()
        {
            prior.error = Some(message.clone());
            self.now_what.result = Some(prior);
            self.now_what.pending_reply = None;
            self.now_what.pending_request = None;
            self.now_what.confirmation = None;
            self.now_what
                .unavailable_actions
                .insert(action, message.clone());
            if budget_recovery {
                self.now_what.blocked_action = Some(action);
                self.now_what.menu = None;
            } else {
                self.show_followup_recovery(action, message);
            }
            let _ = self.persist_plan_chains();
        }
        self.export_inflight = false;
        self.submitted_draft = None;
        self.submitted_editor = None;
        self.refresh_preview();
        self.dirty = true;
        if let Some((original, draft, all, tokens)) = self.tournament_field_change.take()
            && cancelled_admission
        {
            if !self.input.text().is_empty() && self.input.text() != original {
                self.tournament_parked_draft = Some(std::mem::take(&mut self.input));
            }
            self.input.restore_submission(&draft);
            self.tournament_field_original = (!all).then_some(draft);
            self.recovery_entry_tokens = Some(tokens);
            self.refresh_preview();
            if all {
                self.submit();
                self.restore_tournament_parked_draft();
            } else {
                self.completion_open = true;
                self.notice = Some(if self.tournament_parked_draft.is_some() {
                    "Choose entrants with @ mentions. Enter requotes; Esc lets you return to your other draft."
                } else {
                    "Choose entrants with @ mentions, then Enter to get a fresh quote."
                }.into());
            }
        }
        if std::mem::take(&mut self.interrupt_pending) {
            if cancelled_preflight {
                self.request_quit();
            } else {
                self.cancel_work_for_exit();
            }
        }
    }
    /// Admission did not start work. Return to the editor, retaining attachments.
    pub(crate) fn restore_cancelled_admission(&mut self, draft: Option<&str>) {
        let editor_snapshot = self.submitted_editor.take();
        if let Some((result, _)) = self.now_what.lineage.take() {
            self.now_what.result = Some(result);
            self.now_what.pending_reply = None;
            self.now_what.pending_request = None;
            self.now_what.confirmation = None;
            self.working = None;
            self.rebuild_now_what();
            self.dirty = true;
            return;
        }
        if self.input.text().is_empty()
            && !matches!(
                self.guided.screen,
                Some(crate::guided::Screen::Participants(..))
            )
        {
            if let Some((door, mode, material, recipients)) = self.guided.admission_origin.take() {
                if let Some(editor) = editor_snapshot {
                    self.input = editor;
                } else {
                    self.input.restore_submission(&recipients);
                }
                self.guided.screen =
                    Some(crate::guided::Screen::Participants(door, mode, material));
            } else if let Some(editor) = editor_snapshot {
                self.input = editor;
            } else if let Some(draft) = draft {
                self.input.restore_submission(draft);
            }
        }
        self.focus_input = true;
        self.working = None;
        self.notice = Some("Cost preview cancelled. Your request is kept · Enter reviews it again · Esc keeps editing · Ctrl+C opens quit.".into());
        self.refresh_preview();
        self.dirty = true;
    }
    /// Eligible records followed by live replies, using their stable message identity.
    fn selectable_records(&self) -> Vec<EventId> {
        let mut records: Vec<_> = self
            .session
            .snapshot
            .context
            .records
            .iter()
            .filter(|r| {
                r.eligible
                    && !r.superseded
                    && (r.message_id.is_some()
                        || r.kind.as_str().ends_with(".report")
                        || matches!(r.kind.as_str(), "case.opened" | "case.ruling"))
            })
            .collect();
        records.sort_by_key(|r| r.seq);
        let mut ids: Vec<_> = records.into_iter().map(|r| r.event_id).collect();
        ids.extend(
            self.session
                .transcript
                .cards
                .values()
                .filter(|card| !card.complete && self.session.can_stop(card.id))
                .map(|card| {
                    card.id
                        .to_string()
                        .parse::<EventId>()
                        .expect("UUID message identity")
                }),
        );
        ids
    }
    fn focused_navigation_card(&self) -> bool {
        self.msg_focus
            .and_then(|id| self.session.snapshot.context.record(id))
            .is_some_and(|record| matches!(record.kind.as_str(), "case.opened" | "contest.report"))
    }
    fn reply_action_hints(&self, reasons: bool) -> String {
        let message = self.focused_reply().map(|(id, _, _)| id);
        let work = message
            .and_then(|id| self.session.transcript.cards.get(&id))
            .and_then(|c| c.work_id);
        let mut hints = Vec::new();
        for (action, label, eligible, reason) in [
            (
                Action::Regenerate,
                "Regen",
                message.is_some_and(|id| self.session.can_regenerate(id)),
                "Regenerate — only for completed ordinary replies",
            ),
            (
                Action::Retry,
                "Retry",
                work.is_some_and(|id| self.session.can_retry(id)),
                "Retry — only for failed replies",
            ),
            (
                Action::Stop,
                "Stop",
                message.is_some_and(|id| self.session.can_stop(id)),
                "Stop — only for running replies",
            ),
        ] {
            if eligible {
                hints.push(format!("{} {label}", bindings::key(action)));
            } else if reasons {
                hints.push(reason.into());
            }
        }
        if hints.is_empty() {
            String::new()
        } else {
            format!(" · {}", hints.join(" · "))
        }
    }
    fn message_notice(&mut self) {
        let context = &self.session.snapshot.context;
        let focus = self.msg_focus.and_then(|id| context.record(id));
        self.notice = Some(match (self.action_menu, focus) {
            (true, _) => format!(
                "Actions · Enter {} ({} selected) · Esc Close{}",
                if self
                    .focused_reply()
                    .is_some_and(|(id, _, _)| self.session.can_stop(id))
                {
                    "Stop"
                } else {
                    "Quote"
                },
                self.msg_selected
                    .len()
                    .max(usize::from(self.msg_focus.is_some())),
                self.reply_action_hints(true)
            ),
            (false, Some(r)) if self.focused_navigation_card() => format!(
                "{} · Enter / F1 Help · PgUp/PgDn Page · ↑/↓ Move · F6 Compose",
                if r.kind.as_str() == "case.opened" {
                    "Judge case"
                } else {
                    "Contest report"
                }
            ),
            (false, Some(r)) => format!(
                "{} {}{} · {} · ↑/↓ Move · Space Select · Enter Actions",
                if self.msg_selected.contains(&r.event_id) {
                    "[x]"
                } else {
                    "[ ]"
                },
                r.author,
                self.reply_action_hints(false),
                crate::markdown::sanitize(&r.content)
                    .chars()
                    .take(60)
                    .collect::<String>()
            ),
            (false, None) => self.focused_reply().map_or_else(
                || "No quotable message".into(),
                |(_, nick, _)| {
                    format!(
                        "@{nick} · streaming{} · Enter Actions · ↑/↓ Move · F6 Compose",
                        self.reply_action_hints(false)
                    )
                },
            ),
        });
        self.dirty = true;
    }
    fn navigate_messages(&mut self, delta: isize) {
        self.action_menu = false;
        let ids = self.selectable_records();
        let current = self
            .msg_focus
            .and_then(|id| ids.iter().position(|i| *i == id));
        self.msg_focus = if ids.is_empty() {
            None
        } else {
            let next = current.map_or(if delta < 0 { ids.len() - 1 } else { 0 }, |i| {
                i.saturating_add_signed(delta).min(ids.len() - 1)
            });
            Some(ids[next])
        };
        self.message_notice();
    }
    /// The focused member reply, as (message id, member nick, retryable work id).
    pub(crate) fn focused_reply(&self) -> Option<(MessageId, MemberNick, Option<WorkId>)> {
        let focus = self.msg_focus?;
        let record = self.session.snapshot.context.record(focus);
        let message_id = record.and_then(|r| r.message_id).or_else(|| {
            let id = focus.to_string().parse().ok()?;
            self.session.transcript.cards.get(&id).map(|card| card.id)
        })?;
        let author = record.map(|r| &r.author).or_else(|| {
            self.session
                .transcript
                .cards
                .get(&message_id)
                .map(|card| &card.author)
        })?;
        let Actor::Member(nick) = author else {
            return None;
        };
        let work_id = self
            .session
            .transcript
            .cards
            .get(&message_id)
            .filter(|c| c.work_id.is_some_and(|w| self.session.can_retry(w)))
            .and_then(|c| c.work_id);
        Some((message_id, nick.clone(), work_id))
    }
    /// `r`: regenerate the focused reply, or the latest reply when nothing is focused.
    pub fn regenerate_focused(&mut self) {
        if self.msg_focus.is_none() {
            self.queue(actions::regenerate(None));
        } else if let Some((id, _, _)) = self
            .focused_reply()
            .filter(|(id, _, _)| self.session.can_regenerate(*id))
        {
            self.queue(actions::regenerate(Some(id)));
        } else {
            self.notice = Some("Focus a member reply to regenerate it".into());
        }
        self.dirty = true;
    }
    /// `t`: retry the focused reply's failed ordinary work item only.
    pub fn retry_focused(&mut self) {
        match self.focused_reply() {
            Some((_, _, Some(work_id))) => self.queue(actions::retry(work_id)),
            Some(_) => {
                self.notice = Some("Only an unretried failed ordinary reply can be retried".into())
            }
            None => self.notice = Some("Focus a member reply to retry it".into()),
        }
        self.dirty = true;
    }
    /// `x`: stop only the focused reply's member.
    pub fn stop_focused(&mut self) {
        match self.focused_reply() {
            Some(_) if self.awaiting_ack => {
                self.notice = Some(
                    "Waiting for the previous request; press stop again after acknowledgement."
                        .into(),
                );
            }
            Some((id, nick, _)) if self.session.can_stop(id) => {
                self.notice = Some(format!("Stopping @{nick}…"));
                self.queue(actions::stop_target(Some(nick)));
            }
            _ => self.notice = Some("Stop — only for running replies".into()),
        }
        self.dirty = true;
    }
    fn toggle_message_selection(&mut self) {
        if self.focused_navigation_card() {
            self.message_notice();
            return;
        }
        if self
            .focused_reply()
            .is_some_and(|(id, _, _)| self.session.can_stop(id))
        {
            self.notice =
                Some("Reply is streaming · x Stop · F6 Compose · quote after it finishes".into());
            self.dirty = true;
            return;
        }
        if let Some(id) = self.msg_focus {
            if let Some(i) = self.msg_selected.iter().position(|s| *s == id) {
                self.msg_selected.remove(i);
            } else {
                self.msg_selected.push(id);
            }
        }
        self.message_notice();
    }
    /// Enter opens the labeled menu; Enter again activates its Quote action.
    fn activate_message_action(&mut self) {
        if self.focused_navigation_card() {
            self.help = Some(crate::widgets::help::HelpState::from_app(
                self,
                self.help_context(),
            ));
            self.dirty = true;
            return;
        }
        if self
            .focused_reply()
            .is_some_and(|(id, _, _)| self.session.can_stop(id))
        {
            if self.action_menu {
                self.stop_focused();
            } else {
                self.action_menu = true;
                self.message_notice();
            }
            return;
        }
        if !self.action_menu {
            if self.msg_focus.is_some() || !self.msg_selected.is_empty() {
                self.action_menu = true;
            }
            self.message_notice();
            return;
        }
        let mut ids = if self.msg_selected.is_empty() {
            self.msg_focus.into_iter().collect()
        } else {
            std::mem::take(&mut self.msg_selected)
        };
        let order = self.selectable_records();
        ids.sort_by_key(|id| order.iter().position(|o| o == id));
        for id in ids {
            if !self.quotes.ids.contains(&id) {
                self.quotes.toggle(id);
            }
        }
        self.focus_input = true;
        let _ = self.input.apply(EditorAction::End(false));
        self.action_menu = false;
        self.notice = Some(format!(
            "Quoted {} · type your follow-up",
            self.msg_focus
                .and_then(|id| self.session.snapshot.context.record(id))
                .map(|r| match &r.author {
                    Actor::Member(nick) => format!("@{nick}"),
                    author => author.to_string(),
                })
                .unwrap_or_else(|| "selection".into())
        ));
        self.dirty = true;
    }
    pub fn room_title(&self) -> String {
        let prompt = self
            .session
            .snapshot
            .events
            .iter()
            .find_map(|e| match &e.content {
                squad_protocol::EnvelopePayload::UserMessage(m)
                    if squad_protocol::saved_followup_source(m.input.text.as_str()).is_none() =>
                {
                    Some(m.body.clone())
                }
                squad_protocol::EnvelopePayload::UserMessage(_) => None,
                payload => squad_protocol::stored_question(payload),
            });
        squad_protocol::room_title(self.session_name.as_deref(), prompt.as_deref())
    }
    fn open_error_details(&mut self) -> bool {
        let Some(error) = &self.session.error_payload else {
            return false;
        };
        let error = crate::failure_view::clean(error, error.related_event_id);
        let identity = self
            .session_id
            .as_ref()
            .map(|id| format!("Session: {id}\n"))
            .unwrap_or_default();
        self.status_scroll = 0;
        self.transient = Some(format!(
            "Status details\n{identity}{}\nWork: {}\nEvent: {}\nEsc: close",
            error.text.as_str(),
            error
                .work_id
                .map_or_else(|| "unknown".into(), |id| id.to_string()),
            error
                .related_event_id
                .map_or_else(|| "unknown".into(), |id| id.to_string())
        ));
        self.dirty = true;
        true
    }
    fn open_followup_details(&mut self) -> bool {
        let focused = self
            .msg_focus
            .and_then(|id| self.session.snapshot.context.record(id))
            .and_then(|r| r.message_id);
        let display = if self.msg_focus.is_some() {
            focused.and_then(|id| self.session.followup_cards.get(&id))
        } else {
            self.session.followup_cards.values().next_back()
        };
        let Some(display) = display else {
            return false;
        };
        let session = self
            .session_id
            .as_ref()
            .map(|id| format!("\n\nSession: {id}"))
            .unwrap_or_default();
        self.transient = Some(format!(
            "Saved material\n{}\n\n{}{session}\n\n{}\n\nEsc: return to room · Ctrl+C: cancel / quit",
            display.message,
            display.rows.join("\n"),
            self.session.model_recovery_details()
        ));
        self.status_scroll = 0;
        self.dirty = true;
        true
    }
    pub fn open_search(&mut self) {
        self.search_open = true;
        self.refresh_search();
    }
    pub fn close_search(&mut self) {
        self.search_open = false;
        self.search = crate::search::SearchState {
            index: std::mem::take(&mut self.search.index),
            ..Default::default()
        };
        self.notice = None;
        self.dirty = true;
    }
    /// Rebuilds matches from the loaded durable cards; in-flight text is not searchable.
    pub fn refresh_search(&mut self) {
        let mut documents: Vec<_> = self
            .session
            .transcript
            .cards
            .values()
            .map(|card| crate::search::SearchDocumentRef {
                id: card.id,
                source: card.text.as_str(),
                durable: card.complete,
                collapsed: false,
            })
            .collect();
        // Each exported report source already includes the retained earlier versions.
        // Search it once per contest rather than duplicating every earlier match.
        let mut reports = std::collections::BTreeMap::new();
        for record in &self.session.snapshot.context.records {
            if record.kind.as_str().ends_with(".report")
                && let Some(id) = record.contest_id
            {
                reports.insert(id, record);
            }
        }
        documents.extend(reports.into_iter().map(|(id, record)| {
            crate::search::SearchDocumentRef {
                id: id.to_string().parse().expect("protocol UUID"),
                source: record.content.as_str(),
                durable: true,
                collapsed: true,
            }
        }));
        let before = self.session.snapshot.cursor;
        self.search.refresh_borrowed(&documents, false, before);
        self.reveal_current_match();
        self.dirty = true;
    }
    pub fn search_next(&mut self, backwards: bool) {
        if self.search.navigate(backwards).is_some() {
            self.reveal_current_match();
        }
        self.dirty = true;
    }
    fn reveal_current_match(&mut self) {
        let Some(found) = self.search.current.and_then(|i| self.search.matches.get(i)) else {
            return;
        };
        let mut row = None;
        if found.reveal {
            let id: ContestId = found.id.to_string().parse().expect("protocol UUID");
            self.composed.verdict_expanded = true;
            if let Some(view) = self.session.probes.get_mut(&id) {
                view.matrix_collapsed = false;
            }
            if let Some(contest) = self.session.contests.get_mut(&id) {
                contest.crosscheck.collapsed_cells.clear();
                if let Some(view) = &mut contest.survey {
                    view.collapsed = false;
                }
            }
            self.composed.invalidate_artifacts();
            self.composed.prepare(
                &self.session,
                if self.composed.viewport.width == 0 {
                    80
                } else {
                    self.composed.viewport.width
                },
                &self.theme.palette,
            );
            row = self
                .composed
                .transcript
                .message(found.id)
                .and_then(|message| {
                    message
                        .widget_rows
                        .iter()
                        .position(|line| line.to_string().contains(&self.search.query))
                        .map(|row| row + self.composed.prefix_rows(found.id))
                });
            if let Some(record) =
                self.session
                    .snapshot
                    .context
                    .records
                    .iter()
                    .rev()
                    .find(|record| {
                        record.contest_id == Some(id) && record.kind.as_str().ends_with(".report")
                    })
            {
                self.msg_focus = Some(record.event_id);
            }
        }
        self.composed.anchor = Some(crate::widgets::transcript::TranscriptAnchor {
            id: found.id,
            source_grapheme: found.graphemes.start,
            row_in_header: row,
        });
        self.session.transcript.pause_follow();
    }
    fn search_key(&mut self, key: &crossterm::event::KeyEvent) -> bool {
        match key.code {
            crate::help::bindings::ESCAPE => self.close_search(),
            crate::help::bindings::ENTER if key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.search_next(true)
            }
            crate::help::bindings::ENTER | crate::help::bindings::DOWN => self.search_next(false),
            crate::help::bindings::UP => self.search_next(true),
            KeyCode::Backspace => {
                self.search.query.pop();
                self.refresh_search();
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.search.query.push(c);
                self.refresh_search();
            }
            _ => return false,
        }
        true
    }
    /// Copies the selected messages (or the focused one) as plain, sanitized text.
    pub fn copy_selected(&mut self) {
        let context = &self.session.snapshot.context;
        let ids: Vec<_> = if self.msg_selected.is_empty() {
            self.msg_focus.into_iter().collect()
        } else {
            let order = self.selectable_records();
            let mut ids = self.msg_selected.clone();
            ids.sort_by_key(|id| order.iter().position(|o| o == id));
            ids
        };
        let text = ids
            .iter()
            .filter_map(|id| context.record(*id))
            .map(|r| r.content.to_string())
            .collect::<Vec<_>>()
            .join("\n\n");
        if text.is_empty() {
            self.notice = Some(format!(
                "Nothing selected to copy. Focus a message first ({}, {}/{}).",
                bindings::key(Action::Focus),
                bindings::key(Action::Up),
                bindings::key(Action::Down)
            ));
        } else {
            match crate::clipboard::request_copy(
                &text,
                crate::clipboard::CopyTarget::Message,
                self.clipboard_available,
            ) {
                Ok(request) => {
                    self.notice = Some(request.feedback.into());
                    self.pending_copy = Some(request);
                }
                Err(e) => self.notice = Some(e.feedback().into()),
            }
        }
        self.dirty = true;
    }
    pub fn take_copy(&mut self) -> Option<crate::clipboard::CopyRequest> {
        self.pending_copy.take()
    }
    pub(crate) fn contest_running(&self) -> bool {
        self.session.active_contest()
            || self
                .session
                .contests
                .values()
                .any(|c| c.state.as_ref().is_some_and(crate::session::contest_active))
    }
    pub(crate) fn reply_running(&self) -> bool {
        self.session.execution_in_flight()
    }
    fn review_can_cancel(&self, plan: &PendingPreflight) -> bool {
        match plan {
            PendingPreflight::Question(q) => {
                self.viewport_size.width < crate::layout::MIN_WIDTH
                    || self.viewport_size.height < crate::layout::MIN_HEIGHT
                    || self.question_controls_were_drawn(q).is_some()
            }
            _ => true,
        }
    }
    pub fn escape_action(&self, now: Duration) -> EscapeAction {
        use EscapeAction::*;
        if self.help.is_some() {
            Help
        } else if self.debug_open {
            Debug
        } else if self.export_path.is_some() {
            Export
        } else if self.transient.is_some() {
            Transient
        } else if self
            .cost_review()
            .is_some_and(|plan| self.review_can_cancel(plan))
        {
            if self.awaiting_ack { Wait } else { Plan }
        } else if self.participant_details {
            Participants
        } else if self.action_menu {
            Actions
        } else if self.search_open {
            Search
        } else if self.completion_open {
            Completion
        } else if self.input.history_position().is_some() {
            History
        } else if !self.quotes.ids.is_empty() {
            Quotes
        } else if self.awaiting_ack {
            Wait
        } else if self.stop_confirmation.is_some_and(|until| now < until) {
            Stop
        } else if self.stop_confirmation.is_none()
            && (self.notice.is_some() || self.session.last_error.is_some())
        {
            Notice
        } else if self.reply_running() && !self.contest_running() {
            Stop
        } else if self.contest_running() {
            Arm
        } else if !self.composed.outcome_bar.is_empty() {
            Outcome
        } else if self.accounting_visible() {
            Accounting
        } else {
            Wait
        }
    }
    pub fn escape(&mut self, now: Duration) {
        if self.stop_confirmation.is_some_and(|until| now >= until) {
            self.stop_confirmation = None;
            self.notice = None;
        }
        let action = self.escape_action(now);
        use EscapeAction::*;
        match action {
            Help => self.help = None,
            Debug => self.debug_open = false,
            Export => {
                self.export_path = None;
                self.export_scope = None;
                self.export_error = None;
            }
            Transient => self.transient = None,
            Plan => {
                let plan = self.cost_review().expect("live review selected").clone();
                self.preflight_cancel_pending = true;
                self.preflight_restore_pending =
                    !matches!(&plan, PendingPreflight::Debate(plan) if plan.judge_only);
                self.queue(actions::preflight(&plan, false));
            }
            Participants => self.participant_details = false,
            Actions => {
                self.action_menu = false;
                self.notice = None;
            }
            Search => self.close_search(),
            Completion => self.completion_open = false,
            History => {
                self.input.restore_draft();
                self.completion_open = false;
                self.refresh_preview();
            }
            Quotes => self.quotes.clear(),
            Notice => {
                self.notice = None;
                self.session.dismiss_error();
            }
            Stop => {
                self.stop_confirmation = None;
                self.notice = Some(
                    if self.contest_running() {
                        "Stopping contest…"
                    } else {
                        "Stopping reply…"
                    }
                    .into(),
                );
                self.queue(actions::stop());
            }
            Arm => {
                self.stop_confirmation = Some(now + Duration::from_secs(2));
                self.stop_was_contest = self.contest_running();
                if self.stop_was_contest {
                    self.notice =
                        Some("▶ [Enter: keep running] · Esc again within 2 s: stop contest · Ctrl+C: cancel work".into());
                }
            }
            Outcome => {
                self.composed
                    .dismiss_outcome(crate::widgets::contest_status::latest_contest(
                        &self.session,
                    ))
            }
            Accounting => {
                let spend = &self.session.snapshot.daily_spend;
                self.accounting_dismissed = Some((spend.day.clone(), spend.unknown_calls));
            }
            Wait => return,
        }
        self.refresh_preview();
        self.dirty = true;
    }
    pub fn expire(&mut self, now: Duration) {
        self.ensure_guided_chain_review();
        self.retire_prd_stage_admissions();
        crate::recovery::ensure_decision(self);
        let storage_error = self
            .storage_errors
            .as_ref()
            .and_then(|errors| errors.lock().ok()?.take());
        if let Some(error) = storage_error {
            self.session.last_error = Some(error);
            self.dirty = true;
        }
        for event in self.terminal_replies.expire() {
            self.handle_filtered(event, now);
        }
        if !self.focus_input
            && self.msg_focus.is_some()
            && self.notice.as_deref().is_some_and(|n| {
                n.starts_with("[ ]") || n.starts_with("[x]") || n.starts_with("Actions ·")
            })
        {
            let previous = self.notice.clone();
            let dirty = self.dirty;
            self.message_notice();
            self.dirty = dirty || self.notice != previous;
        }

        // Refresh the live task block without resetting the reader's topic or scroll.
        if let Some(mut help) = self.help.take() {
            let context = self.help_context();
            if help.refresh(self, context) {
                self.dirty = true;
            }
            self.help = Some(help);
        }
        if self.tips_visible() && self.tip_epoch != now.as_secs() / 8 {
            self.tip_epoch = now.as_secs() / 8;
            self.dirty = true;
        }
        if self.stop_confirmation.is_some_and(|until| now >= until)
            || (self.stop_confirmation.is_some()
                && self.stop_was_contest
                && !self.contest_running())
        {
            self.stop_confirmation = None;
            self.notice = None;
            self.dirty = true;
        }
        self.dirty |= self.session.transcript.flush(now);
    }
    pub fn ui_deadline(&self) -> Option<Duration> {
        [
            self.stop_confirmation,
            self.storage_errors
                .as_ref()
                .map(|_| Duration::from_secs(self.now().as_secs() + 1)),
            self.session
                .provider_wait_hint(squad_protocol::DateTime::from(std::time::SystemTime::now()))
                .map(|_| Duration::from_secs(self.now().as_secs() + 1)),
            self.session.transcript.batch_deadline,
            self.tips_visible()
                .then(|| Duration::from_secs((self.tip_epoch + 1) * 8)),
            self.terminal_replies
                .deadline()
                .map(|at| self.now() + at.saturating_duration_since(std::time::Instant::now())),
        ]
        .into_iter()
        .flatten()
        .min()
    }
    /// The rotating tip belongs to the empty transcript's welcome panel. Keep
    /// its eight-second cadence only while that panel can actually show it.
    fn tips_visible(&self) -> bool {
        self.tips_enabled
            && self.guided_menus_enabled()
            && self.viewport_size.width >= crate::layout::MIN_WIDTH
            && self.viewport_size.height >= crate::layout::MIN_HEIGHT
            && self.composed.transcript.is_empty()
            && self.guided.screen.is_none()
            && self.input.text().is_empty()
            && !self.completion_open
            && !self.search_open
    }
    /// Select a source-backed claim marker in the latest Trace projection.
    pub fn select_trace_claim(&mut self, marker: &str) -> bool {
        let id = marker.trim_matches(['[', ']']);
        let Some((_, contest)) = self
            .session
            .contests
            .iter_mut()
            .rev()
            .find(|(_, contest)| contest.trace.claim_ids().iter().any(|claim| claim == id))
        else {
            return false;
        };
        contest.trace.select_claim(marker);
        self.composed.invalidate_artifacts();
        self.notice = Some(format!("Trace [{id}] · F9 next claim"));
        self.dirty = true;
        true
    }
    fn next_trace_claim(&mut self) {
        let next = self.session.contests.values().rev().find_map(|contest| {
            let ids = contest.trace.claim_ids();
            if ids.is_empty() {
                return None;
            }
            let index = contest
                .trace
                .selected_claim
                .as_ref()
                .and_then(|selected| ids.iter().position(|id| id == selected))
                .map_or(0, |index| (index + 1) % ids.len());
            Some(ids[index].clone())
        });
        if let Some(id) = next {
            self.select_trace_claim(&id);
        } else {
            self.notice = Some(format!(
                "{} selects Trace claims · run $trace first",
                bindings::key(Action::Trace)
            ));
            self.dirty = true;
        }
    }
    /// Keys a visible read-only surface lets through. `handle` and the palette
    /// both ask this, so the palette cannot offer a key `handle` swallows.
    pub(crate) fn choose_tournament_field(&mut self, all: bool) -> bool {
        if self.awaiting_ack {
            return false;
        }
        let Some(PendingPreflight::Contest(plan)) = self.session.snapshot.preflights.first() else {
            return false;
        };
        if !plan.settings["defaultField"].is_object() {
            return false;
        }
        let Some(draft) = &self.submitted_draft else {
            return false;
        };
        let draft = if all {
            format!("@all {draft}")
        } else {
            format!("{draft} @")
        };
        let tokens = plan.settings["entryVisibleTokens"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        let cancel = actions::preflight(&PendingPreflight::Contest(plan.clone()), false);
        self.tournament_field_change = Some((
            self.submitted_draft.clone().unwrap_or_default(),
            draft,
            all,
            tokens,
        ));
        self.guided_chain_review = None;
        self.guided.admission_origin = None;
        self.preflight_cancel_pending = true;
        self.preflight_restore_pending = true;
        self.queue(cancel);
        true
    }

    pub(crate) fn read_only_allows(&self, key: &crossterm::event::KeyEvent) -> bool {
        if self.debug_open {
            bindings::matches(key, Action::Debug)
        } else if self.transient.is_some() {
            false
        } else if self.participant_details {
            bindings::matches(key, Action::Participants)
                || matches!(key.code, KeyCode::Up | KeyCode::Down)
        } else if self.cost_review().is_some() {
            bindings::matches(key, Action::Confirm)
                || bindings::matches(key, Action::Cancel)
                || key.code == KeyCode::Enter
                || (key.code == KeyCode::Char('r')
                    && matches!(self.cost_review(), Some(PendingPreflight::Question(q))
                        if crate::widgets::preflight::question_is_stale(q)))
        } else {
            (self.action_menu
                && ((!self.focus_input && bindings::matches(key, Action::Select))
                    || (bindings::matches(key, Action::Copy)
                        && self
                            .msg_selected
                            .iter()
                            .chain(self.msg_focus.iter())
                            .any(|id| {
                                self.session
                                    .snapshot
                                    .context
                                    .record(*id)
                                    .is_some_and(|record| !record.content.is_empty())
                            }))))
                || (!key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && matches!(
                        key.code,
                        bindings::ENTER | bindings::RETRY | bindings::REGENERATE | bindings::STOP
                    ))
        }
    }
    pub fn scrollable_details(&self) -> bool {
        self.transient.as_deref().is_some_and(|text| {
            text.starts_with("Status details\n")
                || text.starts_with("Saved material\n")
                || text.starts_with("Full error\n")
        })
    }
    pub fn read_only_surface(&self) -> bool {
        self.session_picker.is_some()
            || self.readiness_admission.pending.is_some()
            || crate::recovery::decision(self).is_some()
            || self.debug_open
            || self.participant_details
            || self.transient.is_some()
            || self.action_menu
            || self.cost_review().is_some()
    }
    /// The composer is the surface that receives editing keys right now.
    pub fn composer_active(&self) -> bool {
        self.focus_input
            && !self.search_open
            && self.export_path.is_none()
            && self.help.is_none()
            && !self.read_only_surface()
            && self.palette.is_none()
            && self.theme_picker.is_none()
            && self.now_what.menu.is_none()
            && !self.now_what.reading
            && !self.quit_confirmation
            && !matches!(
                self.guided.screen,
                Some(
                    crate::guided::Screen::Start
                        | crate::guided::Screen::Modes(_)
                        | crate::guided::Screen::Offer
                )
            )
    }
    pub fn text_entry_focused(&self) -> bool {
        if let Some(help) = &self.help {
            return help.filtering;
        }
        if self.quit_confirmation || self.theme_picker.is_some() {
            return false;
        }
        self.palette.is_some()
            || self.search_open
            || self.export_path.is_some()
            || self.composer_active()
    }
    /// Paste goes to the top-most focused text field and nowhere else: the help
    /// filter, the export path, the search query, then the composer. Single-line
    /// fields take it literally with newlines turned into spaces.
    fn paste(&mut self, text: &str) {
        if let Some(help) = &mut self.help {
            help.paste(text);
        } else if let Some(editor) = &mut self.export_path {
            if !self.awaiting_ack {
                let _ = editor.apply(EditorAction::Insert(crate::widgets::input::single_line(
                    text,
                )));
            }
        } else if self.search_open {
            self.search
                .query
                .push_str(&crate::widgets::input::single_line(text));
            self.refresh_search();
        } else if self.focus_input
            && !self.read_only_surface()
            && let Some(action) = self.input_events.translate(Event::Paste(text.into()))
        {
            self.edit(action);
            return;
        }
        self.dirty = true;
    }
    pub(crate) fn palette_fits(&self) -> bool {
        self.viewport_size.width >= crate::layout::MIN_WIDTH
            && self.viewport_size.height >= crate::layout::MIN_HEIGHT
    }
    fn restore_tournament_parked_draft(&mut self) {
        if let Some(draft) = self.tournament_parked_draft.take() {
            self.input = draft;
            self.refresh_preview();
        }
    }

    pub fn handle(&mut self, event: Event, now: Duration) {
        if self.quit {
            return;
        }
        if self.tournament_archive_event(&event) {
            return;
        }
        if let Some(menu) = &mut self.tournament_discard_prompt {
            match event {
                Event::Paste(text) => {
                    self.tournament_discard_prompt = None;
                    self.focus_input = true;
                    if let Some(action) = self.input_events.translate(Event::Paste(text)) {
                        self.edit(action);
                    }
                    return;
                }
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if let crate::widgets::menu::Choice::Selected(discard) = menu.key(key) {
                        self.tournament_discard_prompt = None;
                        if discard {
                            if let Some(parked) = self.tournament_parked_draft.take() {
                                self.input = parked;
                            } else if let Some(original) = &self.tournament_field_original {
                                self.input.restore_submission(original);
                            }
                            self.tournament_field_original = None;
                            self.recovery_entry_tokens = None;
                            self.refresh_preview();
                        }
                    }
                    self.dirty = true;
                    return;
                }
                Event::Resize(..) => {}
                _ => return,
            }
        }
        if self.tournament_field_original.is_some()
            && matches!(&event, Event::Key(key) if key.kind == KeyEventKind::Press && key.code == KeyCode::Esc)
        {
            self.completion_open = false;
            if self.tournament_field_original.as_deref() != Some(self.input.text()) {
                use crate::widgets::menu::{Menu, OptionRow};
                let options = [
                    ('e', "Keep editing (recommended)", false),
                    ('d', "Discard changes", true),
                ]
                .into_iter()
                .map(|(key, label, action)| OptionRow {
                    key,
                    label: label.into(),
                    compact_label: None,
                    description: String::new(),
                    price: None,
                    action,
                })
                .collect();
                let mut menu = Menu::new(
                    vec!["Discard changes to Tournament entrants?".into()],
                    options,
                    0,
                );
                menu.hint = "↑/↓ select · Enter choose · Esc keep editing".into();
                self.tournament_discard_prompt = Some(menu);
            } else {
                self.tournament_field_original = None;
                self.recovery_entry_tokens = None;
                self.restore_tournament_parked_draft();
            }
            self.dirty = true;
            return;
        }
        if matches!(&event, Event::Key(key)
            if key.code == KeyCode::Enter && !key.modifiers.is_empty())
        {
            // Follow the renderer's modal priority before any handler mutates
            // a quote, recovery default, editor, or navigation state.
            let global_owner = self.help.is_some() || self.quit_confirmation;
            let quota_owner = crate::free_quota::reset(self).is_some();
            let common_higher = self.palette.is_some()
                || self.transient.is_some()
                || self.theme_picker.is_some()
                || self.readiness_admission.pending.is_some()
                || self.debate_repair.is_some();
            let visible_recovery = crate::recovery::decision(self);
            let recovery_paid_owner = visible_recovery.is_some_and(|recovery| {
                recovery
                    .options
                    .iter()
                    .any(|option| option.action == RecoveryAction::Submit)
            });
            let room_modal =
                self.session_picker.is_some() || self.debug_open || self.export_path.is_some();
            let native_owner = !room_modal
                && visible_recovery.is_none()
                && (self.cost_review().is_some() || self.guided_chain_review.is_some());
            let saved_owner = !room_modal
                && visible_recovery.is_none()
                && !self.participant_details
                && !self.action_menu
                && !self.search_open
                && !self.now_what.reading
                && self.now_what.confirmation.is_some()
                && self.now_what.menu.is_some();
            if !global_owner
                && (quota_owner
                    || (!common_higher && (recovery_paid_owner || native_owner || saved_owner)))
            {
                return;
            }
        }
        if let Event::Resize(width, height) = &event {
            self.viewport_size = (*width, *height).into();
            self.paid_disclosure = None;
            self.dirty = true;
        }
        if crate::free_quota::reset(self).is_some() {
            self.handle_review_inner(event, now);
            return;
        }
        self.ensure_guided_chain_review();
        if self.guided_chain_event(&event) {
            return;
        }
        self.retire_prd_stage_admissions();
        #[cfg(feature = "review-state")]
        let origin = crate::review_state::surface(self);
        self.handle_review_inner(event, now);
        self.retire_prd_stage_admissions();
        #[cfg(feature = "review-state")]
        crate::review_state::observe(self, Some(origin));
    }
    fn handle_review_inner(&mut self, event: Event, now: Duration) {
        crate::recovery::ensure_decision(self);
        let events = self.terminal_replies.push(event);
        let mut caps = self.fx.caps().clone();
        caps.apply_background(self.terminal_replies.background);
        if !self.theme_manual && caps.theme != self.theme.mode() {
            self.theme = crate::theme::Theme::with_mode(caps.color, caps.theme);
            self.dirty = true;
        }
        for event in events {
            self.handle_filtered(event, now);
        }
    }
    /// Interrupt work before considering application exit. Stored results are durable;
    /// only a local draft or an unfinished export needs discard confirmation.
    pub fn interrupt(&mut self) {
        self.guided_chain_review = None;
        self.retire_prd_stage_admissions();
        let quota_held = crate::free_quota::held(self).is_some()
            || crate::free_quota::legacy_held(self)
            || crate::free_quota::rearmed_waiting(self);
        let quota_wait = quota_held || crate::free_quota::reset(self).is_some();
        let quota_running = quota_wait && crate::free_quota::running(self);
        if quota_wait && !quota_running {
            // Waiting out an account quota keeps queued native work resumable.
            // A read-only quote is not paid approval or provider execution.
            self.help = None;
            self.request_quit();
            return;
        }
        if self.now_what.quote_pending
            && !quota_running
            && !self.contest_running()
            && !self.reply_running()
        {
            // A read-only price request is not provider work to stop.
            self.request_quit();
            return;
        }
        if let Some(plan) = self
            .cost_review()
            .filter(|plan| !quota_running && !self.awaiting_ack && self.review_can_cancel(plan))
            .cloned()
        {
            self.preflight_cancel_pending = true;
            self.preflight_restore_pending =
                !matches!(&plan, PendingPreflight::Debate(plan) if plan.judge_only);
            self.queue(actions::preflight(&plan, false));
        } else if quota_running
            || self.contest_running()
            || self.reply_running()
            || self.awaiting_ack
        {
            self.cancel_work_for_exit();
        } else {
            self.request_quit();
        }
    }
    pub(crate) fn cancel_work_for_exit(&mut self) {
        // Let the settled cancellation and its recovery menu own the room.
        if self.theme_picker.is_some() {
            self.theme_event(Event::Key(crossterm::event::KeyEvent::new(
                bindings::ESCAPE,
                KeyModifiers::NONE,
            )));
        }
        self.help = None;
        self.palette = None;
        self.palette_return_help = None;
        self.session_picker = None;
        self.debug_open = false;
        self.participant_details = false;
        self.transient = None;
        self.action_menu = false;
        self.stop_confirmation = None;
        if self.exit_stop.is_none() {
            if self.awaiting_ack {
                self.interrupt_pending = true;
            } else {
                let request_id = EventId::new();
                self.queue(Request::Stop {
                    request_id,
                    target: None,
                });
                self.exit_stop = Some(request_id);
            }
        }
        self.notice = Some(
            "Cancelling work… Started calls may remain billable. Keep this room open for the result.".into(),
        );
        self.dirty = true;
    }

    pub(crate) fn exit_cancellation_pending(&self) -> bool {
        self.interrupt_pending || self.exit_stop.is_some()
    }

    /// All user-initiated room exits and replacements use this guard. Cancel
    /// first and let a new action choose the destination after work settles.
    pub(crate) fn cancel_before_room_exit(&mut self) -> bool {
        if self.session.provider_execution_in_flight()
            || (self.awaiting_ack && !self.quota_quote_pending && !self.now_what.quote_pending)
        {
            self.quit_confirmation = false;
            self.cancel_work_for_exit();
            true
        } else {
            false
        }
    }

    pub(crate) fn return_to_room_after_exit_refusal(&mut self) {
        self.quit = false;
        self.picker_requested = false;
        self.switch_session = None;
        self.session_switching
            .store(false, std::sync::atomic::Ordering::Release);
        self.dirty = true;
    }

    pub(crate) fn replaces_room(request: &Request) -> bool {
        matches!(
            request,
            Request::Clear { .. }
                | Request::UserMessage {
                    parsed: ParsedInput::Slash {
                        action: squad_protocol::parser::SlashAction::Clear,
                        ..
                    },
                    ..
                }
        )
    }

    pub(crate) fn finish_room_exit(&mut self) -> bool {
        if self.cancel_before_room_exit() {
            return false;
        }
        self.quit = true;
        true
    }

    pub(crate) fn request_model_picker(&mut self) -> bool {
        if !self.finish_room_exit() {
            return false;
        }
        self.picker_requested = true;
        true
    }

    pub fn request_quit(&mut self) {
        if self.cancel_before_room_exit() {
            return;
        }
        if !self.input.text().is_empty()
            || self.export_path.is_some()
            || matches!(&self.guided.screen, Some(crate::guided::Screen::Participants(_, _, material)) if !material.is_empty())
        {
            self.quit_confirmation = true;
            self.notice = None;
            self.dirty = true;
        } else {
            self.finish_room_exit();
        }
    }
    fn handle_filtered(&mut self, event: Event, now: Duration) {
        if self.quit_confirmation
            && self.help.is_none()
            && !matches!(&event, Event::Key(_) | Event::Resize(..))
        {
            return;
        }
        if let Event::Key(key) = &event
            && key.kind != KeyEventKind::Release
        {
            if self.quit_confirmation {
                if let Some(help) = &mut self.help
                    && help.opened_from() == crate::help::HelpContext::QuitConfirm
                {
                    if help.key(key) {
                        self.help = self.quit_return_help.take();
                    }
                    self.dirty = true;
                    return;
                }
                if key.kind == KeyEventKind::Press && bindings::matches(key, Action::Help) {
                    self.quit_return_help = self.help.take();
                    self.help = Some(crate::widgets::help::HelpState::from_app(
                        self,
                        crate::help::HelpContext::QuitConfirm,
                    ));
                    self.dirty = true;
                    return;
                }
                if key.kind == KeyEventKind::Press {
                    if bindings::matches(key, Action::Confirm) && !self.finish_room_exit() {
                        return;
                    }
                    self.quit_confirmation = false;
                    self.notice = None;
                    self.dirty = true;
                }
                return;
            }
            if bindings::matches(key, Action::Quit) {
                if key.kind == KeyEventKind::Press {
                    self.interrupt();
                }
                // A held key cannot fall through to a modal's legacy quit path.
                return;
            }
        }
        if self.help.is_none()
            && let Event::Key(key) = &event
            && key.kind == KeyEventKind::Press
            && bindings::matches(key, Action::Help)
            && (key.code == bindings::HELP_FUNCTION
                || crate::free_quota::reset(self).is_some()
                || !self.text_entry_focused())
        {
            let mut help = crate::widgets::help::HelpState::from_app(self, self.help_context());
            self.add_recovery_help(&mut help);
            self.help = Some(help);
            self.dirty = true;
            return;
        }
        // Quota pauses use the same help reader and global interrupt/quit guard.
        // Keep underlying menus and editors paused while the quota surface owns input.
        if crate::free_quota::reset(self).is_some() {
            if let Some(help) = &mut self.help {
                match &event {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        if help.key(key) {
                            self.help = None;
                        }
                    }
                    Event::Resize(width, height) => {
                        self.viewport_size = (*width, *height).into();
                    }
                    _ => {}
                }
                self.dirty = true;
                return;
            }
            if crate::free_quota::handle(self, &event) {
                self.dirty = true;
                return;
            }
        }
        if self.help.is_none() && self.palette.is_none() && self.readiness_event(&event) {
            return;
        }
        if self.theme_picker.is_some() && self.help.is_none() && self.palette.is_none() {
            self.theme_event(event);
            return;
        }
        if matches!(&event, Event::Paste(_))
            || matches!(&event, Event::Key(key) if key.kind == KeyEventKind::Press)
        {
            self.now_what.return_to_start = false;
            if self
                .notice
                .as_deref()
                .is_some_and(|n| n.starts_with("> Wait: returning to start"))
            {
                self.notice = None;
            }
        }
        if let Event::Key(key) = &event
            && key.kind == KeyEventKind::Press
            && bindings::matches(key, Action::Guidance)
        {
            self.toggle_guidance();
            return;
        }
        // Menu escape handling changes the help context. Capture discovery first
        // so the palette contains the same scoped entries the menu advertised.
        let menu_palette = if matches!(&event, Event::Key(key) if key.kind == KeyEventKind::Press && bindings::matches(key, Action::Palette))
            && self.palette.is_none()
            && self.palette_fits()
        {
            Some(crate::palette::Palette::from_app(self))
        } else {
            None
        };
        if self.help.is_none() && self.palette.is_none() && self.guided_event(&event) {
            self.dirty = true;
            return;
        }
        if self.help.is_none()
            && self.palette.is_none()
            && (self.paid_followup_event(&event) || self.now_what_event(&event))
        {
            return;
        }
        if let Event::Resize(width, height) = event {
            self.viewport_size = (width, height).into();
            if !self.palette_fits() {
                self.palette = None;
            }
        }
        if self.session_picker.is_some() && self.help.is_none() && self.palette.is_none() {
            self.session_picker_event(event);
            return;
        }
        if self.palette.is_some() && self.help.is_none() {
            if let Event::Key(key) = &event
                && key.kind == KeyEventKind::Press
                && key.code == KeyCode::F(1)
            {
                self.help = Some(crate::widgets::help::HelpState::from_app(
                    self,
                    self.help_context(),
                ));
                self.dirty = true;
                return;
            }
            self.palette_event(event, now);
            return;
        }
        if let Event::Key(key) = &event
            && key.kind == KeyEventKind::Press
            && bindings::matches(key, Action::Palette)
            && self.palette_fits()
        {
            if self.palette.is_some() {
                self.help = None;
                self.dirty = true;
                return;
            }
            let palette = menu_palette.unwrap_or_else(|| crate::palette::Palette::from_app(self));
            self.palette_return_help = self.help.take();
            self.palette = Some(palette);
            self.dirty = true;
            return;
        }
        if !self.palette_replay && matches!(event, Event::Key(_) | Event::Paste(_)) {
            self.palette_edit_tail = None;
        }
        self.input.seed_history(&self.session.sent_inputs);
        if let Event::Paste(text) = &event {
            self.paste(text);
            return;
        }
        if self.help.is_some() && !matches!(event, Event::Key(_) | Event::Resize(..)) {
            return;
        }
        if let Event::Resize(_, _) = event {
            self.fx.settle();
            self.dirty = true;
            return;
        }
        if let Event::Mouse(mouse) = &event {
            if mouse.kind
                == crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left)
                && !self.read_only_surface()
                && self.export_path.is_none()
                && !self.search_open
            {
                let point = (mouse.column, mouse.row).into();
                if self.input_area.contains(point) {
                    self.focus_input = true;
                } else if self.composed.viewport.contains(point) {
                    self.focus_input = false;
                    let row = self.composed.top + usize::from(mouse.row - self.composed.viewport.y);
                    self.msg_focus = self.composed.transcript.anchor_at(row).and_then(|anchor| {
                        self.session
                            .snapshot
                            .context
                            .records
                            .iter()
                            .find(|r| {
                                r.message_id == Some(anchor.id) && r.eligible && !r.superseded
                            })
                            .map(|r| r.event_id)
                    });
                    self.message_notice();
                }
                self.dirty = true;
                return;
            }
            let delta = match mouse.kind {
                crossterm::event::MouseEventKind::ScrollUp => -3,
                crossterm::event::MouseEventKind::ScrollDown => 3,
                _ => 0,
            };
            if self.read_only_surface() || self.export_path.is_some() || self.search_open {
                return;
            }
            if delta != 0 {
                self.fx.settle();
                if self
                    .composed
                    .roster_area
                    .contains((mouse.column, mouse.row).into())
                {
                    self.composed.participants.scroll = self
                        .composed
                        .participants
                        .scroll
                        .saturating_add_signed(delta)
                        .min(
                            self.composed
                                .roster_rows
                                .saturating_sub(usize::from(self.composed.roster_area.height)),
                        );
                } else {
                    self.scroll_transcript(delta);
                }
                self.dirty = true;
                return;
            }
        }
        if let Event::Key(key) = &event {
            if key.kind == KeyEventKind::Release {
                return;
            }
            if self.help.is_none() && crate::recovery::key(self, key) {
                return;
            }
            if self.help.is_none() && key.code == KeyCode::F(7) && self.open_error_details() {
                return;
            }
            if self.help.is_none()
                && key.code == KeyCode::Esc
                && self
                    .transient
                    .as_ref()
                    .is_some_and(|t| t.starts_with("Status details\n"))
            {
                self.transient = None;
                self.dirty = true;
                return;
            }
            if bindings::matches(key, Action::Redraw) {
                self.redraw = true;
                self.dirty = true;
                return;
            }
            if bindings::matches(key, Action::Suspend) {
                self.notice = Some(crate::terminal::SUSPEND_NOTICE.into());
                self.dirty = true;
                return;
            }
            crate::widgets::help::HelpState::sync_prompt(self);
            if let Some(help) = &self.help
                && !help.filtering
                && !help.index_open
                && !help.globals
                && bindings::matches(key, Action::Enter)
                && let Some(example) = help.example()
            {
                if let Some(notice) = self.input.save_for_replacement().notice() {
                    self.notice = Some(notice.into());
                }
                let _ = self.input.apply(EditorAction::Insert(example.into()));
                self.help = None;
                self.focus_input = true;
                self.refresh_preview();
                self.dirty = true;
                return;
            }
            if let Some(help) = &mut self.help {
                if crate::help::bindings::matches(key, crate::help::bindings::Action::Quit) {
                    self.finish_room_exit();
                } else if help.key(key) {
                    self.help = None;
                }
                self.dirty = true;
                return;
            }
            if crate::help::bindings::matches(key, crate::help::bindings::Action::Help)
                && (key.code == KeyCode::F(1) || !self.text_entry_focused())
            {
                let mut help = crate::widgets::help::HelpState::from_app(self, self.help_context());
                self.add_recovery_help(&mut help);
                self.help = Some(help);
                self.dirty = true;
                return;
            }
            if key.code != KeyCode::Esc && self.stop_confirmation.take().is_some() {
                self.notice = None;
                if key.code == KeyCode::Enter {
                    self.dirty = true;
                    return;
                }
            }
            // Settle animation without consuming the key. Input always proceeds.
            self.fx.settle();
            if crate::help::bindings::matches(key, crate::help::bindings::Action::Quit) {
                self.finish_room_exit();
                return;
            }
            if key.kind == KeyEventKind::Press && bindings::matches(key, Action::Escape) {
                self.escape(now);
                return;
            }
            if bindings::matches(key, Action::Detail) && self.scrollable_details() {
                self.transient = None;
                self.dirty = true;
                return;
            }
            if self.scrollable_details()
                && matches!(
                    key.code,
                    KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::PageUp
                        | KeyCode::PageDown
                        | KeyCode::Home
                        | KeyCode::End
                )
            {
                self.status_scroll = match key.code {
                    KeyCode::Home => 0,
                    KeyCode::End => u16::MAX,
                    KeyCode::Up => self.status_scroll.saturating_sub(1),
                    KeyCode::PageUp => self.status_scroll.saturating_sub(10),
                    KeyCode::PageDown => self.status_scroll.saturating_add(10),
                    _ => self.status_scroll.saturating_add(1),
                };
                self.dirty = true;
                return;
            }
            // Visible read-only surfaces own all keys, including otherwise-global actions.
            if self.export_path.is_none() && self.read_only_surface() {
                if key.code == KeyCode::Char('q') && key.modifiers.is_empty() {
                    self.escape(now);
                    return;
                }
                let allowed = self.read_only_allows(key);
                if !allowed {
                    return;
                }
            }
            if key.kind == KeyEventKind::Press && self.export_path.is_none() {
                if crate::help::bindings::matches(key, crate::help::bindings::Action::Search) {
                    if self.search_open {
                        self.close_search();
                    } else {
                        self.open_search();
                    }
                    return;
                }
                if crate::help::bindings::matches(key, crate::help::bindings::Action::Copy) {
                    self.copy_selected();
                    return;
                }
                if self.search_open {
                    self.search_key(key);
                    return;
                }
            }
            if self.export_path.is_some()
                && key.code == crate::help::bindings::ESCAPE
                && key.kind == KeyEventKind::Press
            {
                self.escape(now);
                return;
            }
            if self.focus_input
                && !self.participant_details
                && !self.search_open
                && self.export_path.is_none()
            {
                let plain = !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
                if plain
                    && self.completion_open
                    && !key.modifiers.contains(KeyModifiers::SHIFT)
                    && matches!(
                        key.code,
                        crate::help::bindings::UP | crate::help::bindings::DOWN
                    )
                {
                    self.completion
                        .move_selection(key.code == crate::help::bindings::DOWN);
                    self.completion_tabbed = true;
                    self.dirty = true;
                    return;
                }
                if plain && key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::BackTab | crate::help::bindings::COMPLETE
                            if key.code == KeyCode::BackTab
                                || key.modifiers.contains(KeyModifiers::SHIFT) =>
                        {
                            if !self.completion_open {
                                self.refresh_completion_with_starters(true);
                                self.completion_open = !self.completion.items.is_empty();
                            }
                            self.completion.move_selection(false);
                            self.completion_tabbed = true;
                            self.dirty = true;
                            return;
                        }
                        crate::help::bindings::COMPLETE => {
                            if self.completion_open && self.completion_tabbed {
                                self.accept_completion();
                            } else {
                                self.refresh_completion_with_starters(true);
                                self.completion_open = !self.completion.items.is_empty();
                                self.completion_tabbed = true;
                            }
                            self.dirty = true;
                            return;
                        }
                        crate::help::bindings::ENTER
                            if self.completion_open
                                && !key.modifiers.contains(KeyModifiers::SHIFT) =>
                        {
                            if self.enter_accepts_completion() {
                                self.accept_completion();
                                return;
                            }
                            self.completion_open = false;
                            self.completion_tabbed = false;
                            self.submit();
                            return;
                        }
                        _ => {}
                    }
                }
                if key.code == crate::help::bindings::COMPLETE && key.kind == KeyEventKind::Repeat {
                    return;
                }
            }
            if self.export_path.is_none() && key.kind == KeyEventKind::Press {
                match key.code {
                    crate::help::bindings::ESCAPE => {
                        self.escape(now);
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Trace,
                    ) =>
                    {
                        self.next_trace_claim();
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Participants,
                    ) =>
                    {
                        self.participant_details = !self.participant_details;
                        self.dirty = true;
                        return;
                    }
                    crate::help::bindings::UP | crate::help::bindings::DOWN
                        if self.participant_details =>
                    {
                        let max = self.session.snapshot.context.roster.len().saturating_sub(1);
                        self.composed.participants.focused = self
                            .composed
                            .participants
                            .focused
                            .saturating_add_signed(if key.code == crate::help::bindings::UP {
                                -1
                            } else {
                                1
                            })
                            .min(max);
                        self.dirty = true;
                        return;
                    }
                    crate::help::bindings::UP | crate::help::bindings::DOWN
                        if !self.focus_input && !self.participant_details =>
                    {
                        self.navigate_messages(if key.code == crate::help::bindings::UP {
                            -1
                        } else {
                            1
                        });
                        return;
                    }
                    crate::help::bindings::SELECT
                        if !self.focus_input && !self.participant_details =>
                    {
                        self.toggle_message_selection();
                        return;
                    }
                    crate::help::bindings::ENTER
                        if !self.focus_input && !self.participant_details =>
                    {
                        if self.open_followup_details() {
                            return;
                        }
                        self.activate_message_action();
                        return;
                    }
                    crate::help::bindings::REGENERATE
                        if !self.focus_input
                            && !self.participant_details
                            && !key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        self.regenerate_focused();
                        return;
                    }
                    crate::help::bindings::RETRY
                        if !self.focus_input
                            && !self.participant_details
                            && !key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        self.retry_focused();
                        return;
                    }
                    crate::help::bindings::STOP
                        if !self.focus_input
                            && !self.participant_details
                            && !key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        self.stop_focused();
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Grid,
                    ) =>
                    {
                        if let Some((_, contest)) = self
                            .session
                            .contests
                            .iter_mut()
                            .rev()
                            .find(|(_, v)| v.crosscheck.grid.is_some())
                        {
                            if contest.outcome().is_some_and(|o| {
                                o != crate::widgets::contest_status::RunOutcome::Running
                            }) {
                                contest.crosscheck.report_collapsed =
                                    !contest.crosscheck.report_collapsed;
                                self.composed.invalidate_artifacts();
                                self.dirty = true;
                                return;
                            }
                            let view = &mut contest.crosscheck;
                            if view.collapsed_cells.is_empty() {
                                if let Some(grid) = &view.grid {
                                    view.collapsed_cells
                                        .extend(grid.cells.iter().map(|c| c.cell_id));
                                }
                            } else {
                                view.collapsed_cells.clear();
                            }
                            self.composed.invalidate_artifacts();
                            self.dirty = true;
                        } else {
                            self.notice = Some(format!(
                                "{} opens the Crosscheck grid · run $crosscheck first",
                                bindings::key(Action::Grid)
                            ));
                            self.dirty = true;
                        }
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Detail,
                    ) =>
                    {
                        if self.open_error_details() {
                            return;
                        }
                        if self
                            .session
                            .latest_lifecycle()
                            .is_some_and(|lifecycle| lifecycle.kind == ContestKind::Tournament)
                        {
                            self.composed.toggle_verdict();
                            self.dirty = true;
                            return;
                        }
                        if self.open_followup_details() {
                            return;
                        }
                        if !self.status_notices.is_empty() {
                            self.status_scroll = 0;
                            let identity = self
                                .session_id
                                .as_ref()
                                .map(|id| format!("Session: {id}\n"))
                                .unwrap_or_default();
                            self.transient = Some(format!(
                                "Status details\n{identity}{}\n{}\nEsc: close · Ctrl+C: cancel / quit",
                                self.status_notices.join("\n\n"),
                                self.session.contest_call_details()
                            ));
                            self.dirty = true;
                            return;
                        }
                        if !crate::widgets::contest_status::any_details(&self.session) {
                            if let Some(id) = &self.session_id {
                                self.transient = Some(format!(
                                    "{}\nSession: {id}\nEsc: return to room · Ctrl+C: cancel / quit",
                                    self.room_title()
                                ));
                                self.dirty = true;
                                return;
                            }
                            self.notice = Some(format!(
                                "{} expands scores and reports · no expandable evidence is available yet",
                                bindings::key(Action::Detail)
                            ));
                            self.dirty = true;
                            return;
                        }
                        self.composed.toggle_verdict();
                        self.session.transcript.pause_follow();
                        for view in self.session.probes.values_mut() {
                            view.toggle_matrix();
                        }
                        for contest in self.session.contests.values_mut() {
                            if matches!(contest.state, Some(ContestState::Decide(_))) {
                                contest.decide.toggle();
                            }
                            if let Some(view) = &mut contest.survey {
                                view.collapsed = !view.collapsed;
                            }
                        }
                        self.dirty = true;
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Debug,
                    ) =>
                    {
                        self.debug_open = !self.debug_open;
                        self.dirty = true;
                        return;
                    }
                    crate::help::bindings::PAGE_UP | crate::help::bindings::PAGE_DOWN => {
                        self.page(key.code == crate::help::bindings::PAGE_UP);
                        return;
                    }
                    crate::help::bindings::END
                        if !self.focus_input || !key.modifiers.contains(KeyModifiers::SHIFT) =>
                    {
                        self.resume_live();
                        return;
                    }
                    _ if crate::help::bindings::matches(
                        key,
                        crate::help::bindings::Action::Focus,
                    ) =>
                    {
                        self.focus_input = !self.focus_input;
                        self.dirty = true;
                        return;
                    }
                    bindings::TRANSCRIPT_QUIT if !self.focus_input => {
                        self.request_quit();
                        return;
                    }
                    crate::help::bindings::REGENERATE
                        if key.modifiers.contains(KeyModifiers::CONTROL) =>
                    {
                        let text = format!("{} ", self.last_recipients.join(" "));
                        self.focus_input = true;
                        self.edit(EditorAction::Insert(text));
                        return;
                    }
                    _ if matches!(self.cost_review(), Some(PendingPreflight::Question(_)))
                        && key.kind == KeyEventKind::Press
                        && key.modifiers.is_empty()
                        && key.code == KeyCode::Char('r')
                        && !self.awaiting_ack =>
                    {
                        let plan = self.cost_review().expect("question review");
                        let PendingPreflight::Question(q) = plan else {
                            unreachable!()
                        };
                        if self.question_controls_were_drawn(q) == Some(true) {
                            self.pending_question_refresh = Some(q.run_id);
                            self.awaiting_ack = true;
                            self.dirty = true;
                            return;
                        }
                    }
                    KeyCode::Char(choice @ ('2' | '3'))
                        if key.kind == KeyEventKind::Press
                            && key.modifiers.is_empty()
                            && self.choose_tournament_field(choice == '2') =>
                    {
                        return;
                    }
                    _ if (bindings::matches(key, Action::Confirm)
                        || bindings::matches(key, Action::Cancel)
                        || (key.code == KeyCode::Char('q') && key.modifiers.is_empty())
                        || (key.code == KeyCode::Enter && key.modifiers.is_empty()))
                        && self.cost_review().is_some()
                        && !self.awaiting_ack =>
                    {
                        let plan = self.cost_review().expect("live review selected").clone();
                        let view = crate::widgets::preflight::PreflightView {
                            plan: plan.clone(),
                            pending: self.awaiting_ack,
                        };
                        let wants_confirm = bindings::matches(key, Action::Confirm)
                            || (key.code == KeyCode::Enter
                                && view.enter_runs(self.confirmation_limit_usd));
                        let drawn = self.price_was_drawn(view.disclosure_id());
                        if wants_confirm && !drawn && key.code != KeyCode::Enter {
                            self.notice=Some("Read the complete price before approving. Resize if prompted; Enter/Esc/n Back · F1 Help.".into());
                            self.dirty = true;
                            return;
                        }
                        if let PendingPreflight::Question(q) = &plan {
                            let small = self.viewport_size.width < crate::layout::MIN_WIDTH
                                || self.viewport_size.height < crate::layout::MIN_HEIGHT;
                            let painted_stale = self.question_controls_were_drawn(q);
                            if painted_stale.is_none() && !small {
                                return;
                            }
                            if painted_stale == Some(true) && key.code == KeyCode::Enter {
                                self.pending_question_refresh = Some(q.run_id);
                                self.awaiting_ack = true;
                                self.dirty = true;
                                return;
                            }
                            if wants_confirm
                                && (painted_stale != Some(false)
                                    || crate::widgets::preflight::question_is_stale(q))
                            {
                                return;
                            }
                        }
                        let confirm = wants_confirm && drawn;
                        self.recovery_min_context = None;
                        self.recovery_review = false;
                        if !confirm {
                            self.preflight_cancel_pending = true;
                            self.preflight_restore_pending =
                                !matches!(&plan, PendingPreflight::Debate(plan) if plan.judge_only);
                        }
                        self.queue(actions::preflight(&plan, confirm));
                        return;
                    }
                    _ => {}
                }
            }
        }
        if let Some(editor) = &mut self.export_path {
            if self.awaiting_ack {
                return;
            }
            if matches!(&event, Event::Key(k) if k.code == KeyCode::Tab) {
                if let Some(next) = self.export_alternative.take() {
                    let path = &mut *editor;
                    let _ = path.apply(EditorAction::SelectAll);
                    let _ = path.apply(EditorAction::Insert(next));
                    self.export_error = None;
                }
                self.dirty = true;
                return;
            }
            if let Some(action) = self.input_events.translate(event) {
                if action == EditorAction::Submit {
                    let path = editor.text().trim().to_owned();
                    if !path.is_empty()
                        && let Some((scope, id)) = self.export_scope.clone()
                    {
                        self.session.begin_request(&Request::Export {
                            scope: scope.clone(),
                            id,
                        });
                        self.pending_export = Some(actions::ExportJob {
                            request_id: EventId::new(),
                            scope,
                            id,
                            path: path.into(),
                        });
                        self.export_inflight = true;
                        self.awaiting_ack = true;
                    }
                } else {
                    let _ = editor.apply(action);
                }
                self.dirty = true;
            }
            return;
        }
        if self.focus_input
            && matches!(&event, Event::Key(key) if bindings::matches(key, Action::ClearLine))
        {
            self.edit(EditorAction::ClearToStart);
            return;
        }
        if self.focus_input
            && let Some(action) = self.input_events.translate(event)
        {
            if action == EditorAction::Submit {
                if self.input.text().trim().is_empty()
                    && crate::pause::continuation(&self.session.command_context()).is_none()
                    && (self.session.execution_in_flight() || self.open_followup_details())
                {
                    return;
                }
                self.submit();
                if self.awaiting_ack {
                    self.tournament_field_original = None;
                    self.restore_tournament_parked_draft();
                }
            } else {
                self.edit(action);
            }
        }
    }
    fn open_tournament_archive(&mut self, next_end: Option<usize>, bottom: bool) {
        let (Some(path), Some(through)) = (
            &self.session.full_log_path,
            self.session.archived_tournament_through,
        ) else {
            return;
        };
        match crate::tournament_scrollback::LogPage::open(
            path,
            through.get(),
            next_end,
            self.tournament_archive.as_ref(),
            self.composed.viewport.width,
        ) {
            Ok(mut page) if !page.rows.is_empty() => {
                if bottom {
                    page.top = page.rows.len().saturating_sub(usize::from(
                        self.composed.viewport.height.saturating_sub(3),
                    ));
                }
                self.tournament_archive = Some(page);
            }
            result => {
                let reason = match result {
                    Ok(_) => "no archived evidence was found",
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        "the file is missing"
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
                        "a saved record is damaged"
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                        "permission to read the file was denied"
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::IsADirectory => {
                        "the log path is a directory"
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
                        "the saved record ends unexpectedly"
                    }
                    Err(_) => "the file could not be read",
                };
                self.notice = Some(format!(
                    "Earlier Tournament text at {}: {reason}. Use /export tournament to recover saved evidence, or continue in the live view.",
                    crate::startup::path_line(path, 80)
                ));
                self.tournament_archive = None;
            }
        }
        self.dirty = true;
    }

    fn tournament_archive_event(&mut self, event: &Event) -> bool {
        let Some(page) = &mut self.tournament_archive else {
            return false;
        };
        if matches!(event, Event::Resize(..)) {
            return false;
        }
        if matches!(event, Event::Paste(_)) {
            self.tournament_archive = None;
            self.focus_input = true;
            return false;
        }
        let Event::Key(key) = event else {
            return true;
        };
        if key.kind == KeyEventKind::Release {
            return true;
        }
        let height = usize::from(self.composed.viewport.height.saturating_sub(3)).max(1);
        let page_size = crate::tournament_scrollback::TOURNAMENT_SCROLLBACK_LINES;
        match key.code {
            KeyCode::Esc | KeyCode::End => self.tournament_archive = None,
            KeyCode::Up | KeyCode::PageUp => {
                if page.top > 0 {
                    page.top =
                        page.top
                            .saturating_sub(if key.code == KeyCode::Up { 1 } else { height });
                } else if page.first > 0 {
                    let end = page.first;
                    self.open_tournament_archive(Some(end), true);
                }
            }
            KeyCode::Down | KeyCode::PageDown => {
                let bottom = page.rows.len().saturating_sub(height);
                if page.top < bottom {
                    page.top =
                        (page.top + if key.code == KeyCode::Down { 1 } else { height }).min(bottom);
                } else if page.end < page.total {
                    let end = page.end.saturating_add(page_size).min(page.total);
                    let overlap = page_size.saturating_sub(end.saturating_sub(page.end));
                    self.open_tournament_archive(Some(end), false);
                    if let Some(page) = &mut self.tournament_archive {
                        page.top = page
                            .line_starts
                            .get(overlap)
                            .copied()
                            .unwrap_or(0)
                            .min(page.rows.len().saturating_sub(height));
                    }
                } else {
                    self.tournament_archive = None;
                }
            }
            _ if bindings::matches(key, Action::Quit) => {
                self.tournament_archive = None;
                return false;
            }
            KeyCode::Char(_)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.tournament_archive = None;
                self.focus_input = true;
                return false;
            }
            _ => {}
        }
        self.dirty = true;
        true
    }

    /// Scrolls by rows, anchored to source; reaching the bottom resumes live following.
    pub fn scroll_transcript(&mut self, delta: isize) {
        if self.session.transcript.follow {
            // Leave the live edge from where the bottom currently is.
            self.composed.top = self
                .composed
                .transcript
                .total_rows()
                .saturating_sub(usize::from(self.composed.viewport.height));
        }
        if delta < 0 && self.composed.top == 0 && self.session.archived_tournament_through.is_some()
        {
            self.open_tournament_archive(None, true);
            return;
        }
        if self.composed.scroll(delta) && delta > 0 {
            self.resume_live();
            return;
        }
        self.session.transcript.pause_follow();
        self.dirty = true;
    }
    /// One viewport page up or down (one row of overlap kept for orientation).
    pub fn page(&mut self, up: bool) {
        let rows =
            isize::try_from(self.composed.viewport.height.saturating_sub(1).max(1)).unwrap_or(1);
        self.scroll_transcript(if up { -rows } else { rows });
    }
    /// End key or paging back to the bottom: follow again and clear the new-activity count.
    pub fn resume_live(&mut self) {
        self.session.transcript.resume_follow();
        self.composed.anchor = None;
        self.dirty = true;
    }
    pub fn refresh_preview(&mut self) {
        let raw = self.input.text();
        let source = if crate::help::command_query(raw).is_some()
            || matches!(raw.trim(), "/sessions" | "/theme")
        {
            "/help"
        } else {
            raw
        };
        self.preview = validation::validate(
            source,
            &self.quotes.metadata(),
            &self.session.command_context(),
        );
    }
    fn edit(&mut self, action: EditorAction) {
        let pasted = matches!(action, EditorAction::Paste(_));
        if let Err(e) = self.input.apply(action) {
            self.notice = Some(if pasted {
                format!(
                    "Paste refused: the draft would be {} bytes and the limit is {}. Nothing was inserted.",
                    e.bytes, e.max_bytes
                )
            } else {
                format!("Input is {} bytes; maximum is {}.", e.bytes, e.max_bytes)
            });
        }
        if self.input.text().is_empty() && self.input.history_position().is_some() {
            // Clearing a recall starts a fresh draft and retains its stashed draft in history.
            self.input.save_for_replacement();
        }
        self.refresh_preview();
        let starters = self.completion_open && self.completion_starters;
        self.refresh_completion_with_starters(starters);
        self.completion_open = !self.completion.items.is_empty();
        self.completion_tabbed = false;
        self.dirty = true;
    }
    fn refresh_completion_with_starters(&mut self, starters: bool) {
        self.completion_starters = starters;
        self.completion = CompletionState::with_starters(
            self.input.text(),
            self.input.cursor(),
            &self.session.snapshot.context,
            &self.quotes.metadata(),
            starters,
        );
        self.completion.descriptions = self
            .completion
            .items
            .iter()
            .map(|token| crate::typeahead::describe(token, &self.session.snapshot.models))
            .collect();
    }
    /// Enter takes the selection only when the user engaged the list
    /// (Tab/arrows) or the token under the cursor is a prefix the selection
    /// would change. A fully typed command submits instead.
    fn enter_accepts_completion(&self) -> bool {
        if self.completion_tabbed {
            return true;
        }
        let Some(value) = self.completion.replacement() else {
            return false;
        };
        let range = self.completion.replace.clone();
        let text = self.input.text();
        let Some(current) = text.get(range) else {
            return false;
        };
        current != value.trim_end()
    }
    fn accept_completion(&mut self) {
        if let Some(value) = self.completion.replacement() {
            let range = self.completion.replace.clone();
            // Existing editor owns every grapheme operation. Select exactly the
            // token span, then replace; byte spans are never terminal columns.
            while self.input.cursor() < range.end {
                let _ = self.input.apply(EditorAction::Right(false));
            }
            while self.input.cursor() > range.start {
                let _ = self.input.apply(EditorAction::Left(true));
            }
            self.edit(EditorAction::Insert(value));
        }
        self.completion_open = false;
        self.dirty = true;
    }
    pub fn fx_context(&self, protected: Vec<ratatui::layout::Rect>) -> FxContext {
        FxContext {
            protected,
            // The transcript's streaming caret and comet tail are static
            // between deltas (Bubble::apply's Streaming branch ignores time).
            // Feed/batch changes already dirty the app; a held stream must not
            // arm a continuous animation timer. Finite cue effects still do.
            pending_pick: self.session.pick.is_some(),
            ..FxContext::default()
        }
    }
}

#[cfg(test)]
mod cancelled_editor_tests {
    #[test]
    fn tournament_field_choice_keeps_edits_made_while_cancel_was_in_flight() {
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
        use squad_protocol::{EventId, RequestResult};
        let mut app = super::App::new(
            crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
        );
        app.tournament_field_change = Some((
            "$tournament First brief".into(),
            "$tournament First brief @".into(),
            false,
            1024,
        ));
        app.preflight_restore_pending = true;
        app.awaiting_ack = true;
        app.input.restore_submission("Newer draft");
        app.acknowledge(RequestResult::Accepted {
            request_id: EventId::new(),
            event_ids: vec![],
            cursor: None,
        });
        assert_eq!(app.input.text(), "$tournament First brief @");
        app.input
            .restore_submission("$tournament Updated brief @alpha");
        for key in [KeyCode::Esc, KeyCode::Enter] {
            app.handle(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            assert_eq!(app.input.text(), "$tournament Updated brief @alpha");
            assert_eq!(app.tournament_discard_prompt.is_some(), key == KeyCode::Esc);
        }
        for key in [KeyCode::Esc, KeyCode::Down, KeyCode::Esc, KeyCode::Esc] {
            app.handle(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
            match key {
                KeyCode::Down => {
                    assert_eq!(app.tournament_discard_prompt.as_ref().unwrap().selected, 1)
                }
                KeyCode::Esc if app.tournament_discard_prompt.is_some() => {
                    let menu = app.tournament_discard_prompt.as_ref().unwrap();
                    assert_eq!(menu.selected, 0);
                    let area = ratatui::layout::Rect::new(0, 0, 80, 12);
                    let mut buffer = ratatui::buffer::Buffer::empty(area);
                    menu.render(area, &mut buffer, &app.theme, false);
                    let screen: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
                    assert!(
                        screen.contains("> 1. [e] Keep editing (recommended)"),
                        "{screen}"
                    );
                    assert_eq!(screen.matches("(recommended)").count(), 1);
                }
                _ => {}
            }
        }
        app.handle(
            Event::Paste(" Unique pasted correction".into()),
            std::time::Duration::ZERO,
        );
        assert!(app.input.text().contains("Unique pasted correction"));
        assert!(app.tournament_discard_prompt.is_none());
        for key in [KeyCode::Esc, KeyCode::Char('d')] {
            app.handle(
                Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                std::time::Duration::ZERO,
            );
        }
        assert_eq!(app.input.text(), "Newer draft");
    }

    #[test]
    fn repeated_feed_recovery_keeps_the_empty_everyone_participant_field() {
        let mut app = super::App::new(
            crate::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
        );
        app.guided.screen = Some(crate::guided::Screen::Participants(
            crate::guided::Door::Build,
            "$tournament".into(),
            "Original plan".into(),
        ));
        app.restore_cancelled_admission(Some("@all $tournament Original plan"));
        assert!(app.input.text().is_empty());
        assert_eq!(app.input.cursor(), 0);
        assert!(matches!(
            app.guided.screen,
            Some(crate::guided::Screen::Participants(..))
        ));
        assert!(app.now_what.menu.is_none());
    }
}
