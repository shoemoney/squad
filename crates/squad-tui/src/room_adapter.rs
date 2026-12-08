//! Live core room integration and terminal application entry point.
use crate::session::{
    DailySpendView, RoomError, RoomFeed, RoomFuture, RoomPort, RoomSnapshot, Session,
};
use squad_core::{room::RoomHandle, state::RoomState};
use squad_protocol::*;
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

fn show_full_log(app: &mut crate::app::App, config: &SquadConfig) {
    let path = config.data_dir.join("log.md");
    app.notice = Some(format!("Full log: {}", path.display()));
    app.session.full_log_path = Some(path);
}

pub(crate) const REOPEN_EVENT_PAGE_SIZE: usize = 64;

fn error(e: squad_core::room::RoomError) -> RoomError {
    RoomError {
        code: e.code,
        message: e.message,
    }
}

/// Replay the public history through the same reducer used for live deliveries,
/// then overlay authoritative persisted variables and room projections.
pub fn snapshot(state: &RoomState, events: Vec<CommittedEnvelope>) -> RoomSnapshot {
    let mut session = Session::default();
    let mut cues = crate::fx::FxQueue::new();
    for event in &events {
        session.reduce(
            FeedItem::Committed(event.clone()),
            crate::fx::FeedOrigin::Replay,
            Duration::ZERO,
            &mut cues,
        );
    }
    finish_snapshot(state, session, events)
}

fn finish_snapshot(
    state: &RoomState,
    session: Session,
    events: Vec<CommittedEnvelope>,
) -> RoomSnapshot {
    let entry_changes = session.tournament_entry_changes;
    let mut view = session.snapshot;
    view.tournament_entry_changes = entry_changes;
    view.context.roster = state.participants.iter().map(|p| p.nick.clone()).collect();
    view.context.vars = [
        (VariableName::Rounds, state.vars.rounds),
        (VariableName::GrillRounds, state.vars.grill_rounds),
        (VariableName::CensusPasses, state.vars.census_passes),
        (VariableName::NegotiateRounds, state.vars.negotiate_rounds),
        (VariableName::ReadbackRounds, state.vars.readback_rounds),
        (VariableName::DebugRounds, state.vars.debug_rounds),
        (VariableName::TuneGenerations, state.vars.tune_generations),
        (VariableName::PrdHumanReview, state.vars.prd_human_review),
    ]
    .into();
    view.context.pending_human = parser::restore_pending_human(&events);
    view.context.active_contest = state.active_contest.clone();
    if let Some(ContestState::Selection(s)) = &state.active_contest {
        view.context.pending_pick =
            (s.state == ContestSelectionStatus::AwaitingPick).then(|| parser::PendingPick {
                contest_id: s.contest_id,
                mode: if s.kind == ContestKind::Grill {
                    parser::QuestionFirstMode::Grill
                } else {
                    parser::QuestionFirstMode::Debate
                },
                eligible: s.answers.iter().map(|a| a.nick.clone()).collect(),
            });
    } else {
        view.context.pending_pick = None;
    }
    for event in &events {
        if let EnvelopePayload::MessageSuperseded(s) = &event.content
            && let Some(record) = view
                .context
                .records
                .iter_mut()
                .find(|r| r.event_id == s.superseded_event_id)
        {
            record.superseded = true;
            record.eligible = false;
        }
    }
    view.participants = state.participants.clone();
    view.models = state.models.clone();
    view.preflights = state.pending_preflights.clone();
    view.scoreboard = state.scoreboard.clone();
    view.trophies = state.trophies.clone();
    view.daily_spend = DailySpendView {
        day: state.daily_spend.day.clone(),
        spent_usd: state.daily_spend.spent_usd,
        reserved_usd: state.daily_spend.reserved_usd,
        limit_usd: state.daily_spend.limit_usd,
        unknown_calls: state.daily_spend.unknown_calls.min(u64::from(u32::MAX)) as u32,
    };
    view.events = events;
    view
}

pub async fn history(
    room: &RoomHandle,
) -> Result<Vec<CommittedEnvelope>, squad_core::room::RoomError> {
    let mut events = Vec::new();
    let mut after = None;
    loop {
        let page = room.events_after(after, 500).await?;
        if page.is_empty() {
            return Ok(events);
        }
        after = page.last().map(|e| e.commit.seq);
        events.extend(page);
    }
}
impl RoomPort for RoomHandle {
    fn acknowledge_upgrade_notice(&self) -> Result<(), RoomError> {
        RoomHandle::acknowledge_upgrade_notice(self).map_err(error)
    }

    fn upgrade_notice(&self) -> Result<Option<crate::upgrade_notice::Notice>, RoomError> {
        RoomHandle::pending_upgrade_notice(self)
            .map(|n| {
                n.map(|n| crate::upgrade_notice::Notice {
                    text: n.text,
                    recovery_copy: n.recovery_copy.unwrap_or_default(),
                })
            })
            .map_err(error)
    }

    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        self.storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        Box::pin(self.submit(request))
    }
    fn refresh_question(&self, run_id: EventId) -> RoomFuture<'_, RequestResult> {
        Box::pin(RoomHandle::refresh_question(self, run_id))
    }
    fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        // Register live delivery first, then replay whole durable commit groups.
        // Core's reader performs synchronous store calls behind an async gate.
        // Poll once: an occupied lifecycle gate is reported as NOT_READY rather
        // than blocking a Tokio executor waiting for a competing operation.
        let live = self.subscribe();
        let mut replay = Vec::new();
        if let Some(mut cursor) = after {
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            loop {
                let future = self.events_after(Some(cursor), 500);
                let mut future = std::pin::pin!(future);
                let page = match std::future::Future::poll(future.as_mut(), &mut context) {
                    std::task::Poll::Ready(page) => page.map_err(error)?,
                    std::task::Poll::Pending => {
                        return Err(RoomError {
                            code: ErrorCode::NOT_READY,
                            message: "Room lifecycle operation in progress; retry subscription."
                                .into(),
                        });
                    }
                };
                if page.is_empty() {
                    break;
                }
                cursor = page.last().expect("nonempty page").commit.seq;
                replay.extend(page);
            }
        }
        Ok(RoomFeed::new(live, replay))
    }
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        Box::pin(async move {
            let mut events = self.page_events(before, limit).await.map_err(error)?;
            events.reverse();
            Ok(events)
        })
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        Box::pin(async move {
            let path = self.full_log_path();
            let mut replay = Session::default();
            if path.is_file() {
                replay.full_log_path = Some(path);
            }
            let mut cues = crate::fx::FxQueue::new();
            let mut after = None;
            loop {
                let page = match self.events_after(after, REOPEN_EVENT_PAGE_SIZE).await {
                    Ok(page) => page,
                    Err(_) => return snapshot(&self.state().await, Vec::new()),
                };
                if page.is_empty() {
                    break;
                }
                after = page.last().map(|event| event.commit.seq);
                for event in page {
                    replay.reduce(
                        FeedItem::Committed(event),
                        crate::fx::FeedOrigin::Replay,
                        Duration::ZERO,
                        &mut cues,
                    );
                }
            }
            let events = std::mem::take(&mut replay.snapshot.events);
            let mut view = finish_snapshot(&self.state().await, replay, events);
            view.cancelled_admissions = self.cancelled_admission_inputs().await.unwrap_or_default();
            view.document_prices = self.document_prices().await.unwrap_or_default();
            view
        })
    }
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        Box::pin(async move { self.export(scope, id).await.map_err(error) })
    }
    fn document_session_id(&self) -> RoomFuture<'_, Option<String>> {
        Box::pin(async { RoomHandle::document_session_id(self).await.ok().flatten() })
    }
    fn saved_room_document(&self) -> RoomFuture<'_, Result<String, RoomError>> {
        Box::pin(async move { self.saved_room_document().await.map_err(error) })
    }
    fn has_active_work(&self) -> RoomFuture<'_, Result<bool, RoomError>> {
        Box::pin(async move { RoomHandle::has_active_work(self).await.map_err(error) })
    }
    fn shutdown_interrupted(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        Box::pin(async move { RoomHandle::shutdown_interrupted(self).await.map_err(error) })
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        Box::pin(async move { self.shutdown().await.map_err(error) })
    }
}
impl<T: RoomPort + ?Sized> RoomPort for Arc<T> {
    fn acknowledge_upgrade_notice(&self) -> Result<(), RoomError> {
        (**self).acknowledge_upgrade_notice()
    }
    fn upgrade_notice(&self) -> Result<Option<crate::upgrade_notice::Notice>, RoomError> {
        (**self).upgrade_notice()
    }

    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        (**self).storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        (**self).submit(request)
    }
    fn refresh_question(&self, run_id: EventId) -> RoomFuture<'_, RequestResult> {
        (**self).refresh_question(run_id)
    }
    fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        (**self).subscribe(after)
    }
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        (**self).page_events(before, limit)
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        (**self).state()
    }
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        (**self).export(scope, id)
    }
    fn saved_room_document(&self) -> RoomFuture<'_, Result<String, RoomError>> {
        (**self).saved_room_document()
    }
    fn has_active_work(&self) -> RoomFuture<'_, Result<bool, RoomError>> {
        (**self).has_active_work()
    }
    fn shutdown_interrupted(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        (**self).shutdown_interrupted()
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        (**self).shutdown()
    }
}

/// Run a room in the terminal, restoring terminal modes on every return path.
pub async fn run(
    config: SquadConfig,
    room: impl RoomPort + 'static,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut guard = crate::terminal::TerminalGuard::enter()?;
    guard.detect_background();
    let terminal = ratatui::Terminal::new(crate::terminal::FrameBackend::new(
        crate::terminal::TerminalOutput::default(),
    ))?;
    run_started(config, room, guard, terminal, None).await
}

/// Continue in the terminal already owned by the startup screen.
pub async fn run_started(
    config: SquadConfig,
    room: impl RoomPort + 'static,
    guard: crate::terminal::TerminalGuard,
    terminal: crate::startup::StartupTerminal,
    session_id: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_started_navigable(
        config,
        Arc::new(room),
        guard,
        terminal,
        session_id,
        None,
        None,
    )
    .await
    .map(|_| ())
}

/// Transient editor state carried through a model-picker restart.
#[derive(Default)]
pub struct RoomDraft {
    pub input: crate::widgets::input::InputState,
    pub quotes: crate::quotes::Quotes,
    pub entry_tokens: Option<u32>,
    pub prd_free_scan: bool,
    pub prd_judge_repair: Option<Vec<String>>,
    pub accepted_explicit_prd_judge: bool,
    pub paid_price_class: Option<crate::wizard::PaidPriceClass>,
    /// Legacy field name retained for Patch compatibility; carries shared failed-member bindings.
    pub exhausted_patch_models: Vec<String>,
    pub member_recovery_task: Option<String>,
    pub minimum_model_context: Option<u64>,
    pub recovery_review: bool,
    pub repair_brief: Option<String>,
    pub editing_repair: bool,
    pub guided_origin: Option<(crate::guided::Door, String, String, String)>,
}
impl RoomDraft {
    pub fn capture(app: &crate::app::App) -> Self {
        let mut input = app.input.clone();
        if input.text().trim() == "/models" {
            input.save_for_replacement();
        }
        Self {
            input,
            quotes: app.quotes.clone(),
            entry_tokens: app.recovery_entry_tokens,
            prd_free_scan: app.prd_free_scan_requested,
            prd_judge_repair: app.prd_judge_repair.clone(),
            accepted_explicit_prd_judge: false,
            paid_price_class: app.guided_chain_price_class,
            exhausted_patch_models: if app.recovery_review
                && app.now_what.result.as_ref().is_some_and(|result| {
                    result.kind == ContestKind::BlowItUp
                        && result.status == crate::session::LifecycleStatus::Failed
                        && matches!(
                            result.action,
                            None | Some(
                                crate::now_what::Action::BlowUp | crate::now_what::Action::Rematch
                            )
                        )
                }) {
                app.now_what
                    .result
                    .as_ref()
                    .map(|result| app.failed_attack_bindings(result.id).into_iter().collect())
                    .unwrap_or_default()
            } else {
                app.now_what
                    .result
                    .as_ref()
                    .filter(|result| {
                        app.recovery_review && result.action == Some(crate::now_what::Action::Patch)
                    })
                    .and_then(|result| {
                        crate::followup_sources::source(
                            result,
                            crate::now_what::Action::Patch,
                            &app.session.snapshot.context,
                        )
                        .ok()
                    })
                    .map(|source| app.failed_patch_bindings(&source).into_iter().collect())
                    .unwrap_or_default()
            },
            member_recovery_task: (app.recovery_review
                && app.now_what.result.as_ref().is_some_and(|result| {
                    result.kind == ContestKind::BlowItUp
                        && result.status == crate::session::LifecycleStatus::Failed
                        && matches!(
                            result.action,
                            None | Some(
                                crate::now_what::Action::BlowUp | crate::now_what::Action::Rematch
                            )
                        )
                }))
            .then(|| "attack".to_owned()),
            minimum_model_context: app.recovery_min_context,
            recovery_review: app.recovery_review,
            editing_repair: false,
            repair_brief: app
                .now_what
                .result
                .as_ref()
                .filter(|result| {
                    app.recovery_review
                        && (app.now_what.blocked_action.is_some()
                            || result.error.is_some()
                            || result.status != crate::session::LifecycleStatus::Complete)
                })
                .map(|result| {
                    let full = format!(
                        "@all {}\n\nCurrent saved plan:\n{}\n\nFindings:\n{}",
                        result.question,
                        result.plan.as_deref().unwrap_or(""),
                        result.findings.as_deref().unwrap_or("")
                    );
                    if crate::widgets::input::validate_input(&full).is_ok() {
                        full
                    } else {
                        let question = format!("@all {}", result.question);
                        if crate::widgets::input::validate_input(&question).is_ok() {
                            question
                        } else {
                            "@all ".into()
                        }
                    }
                }),
            guided_origin: app.guided.admission_origin.clone(),
        }
    }
    pub fn edit_after_cancelled_model_repair(&mut self) {
        if self.guided_origin.is_none()
            && let Some(brief) = self.repair_brief.take()
        {
            self.input.save_for_replacement();
            self.input.restore_submission(&brief);
            self.quotes.clear();
            self.entry_tokens = None;
            self.minimum_model_context = None;
            self.recovery_review = false;
            self.editing_repair = true;
        }
    }
    pub fn restore(self, app: &mut crate::app::App) {
        if self.accepted_explicit_prd_judge {
            // The old free-roster overlay chooses its own judge. An explicit
            // accepted judge must survive into the next checked quote instead.
            if let Some(source) = &mut app.now_what.prd_recovery.source {
                source.prd_free_roster = false;
            }
            if let Err(error) = app.persist_plan_chains() {
                app.now_what.chain_error = Some(error);
            }
        }
        app.input = self.input;
        app.quotes = self.quotes;
        app.recovery_entry_tokens = self.entry_tokens;
        app.recovery_min_context = self.minimum_model_context;
        app.recovery_review = self.recovery_review;
        app.guided.admission_origin = self.guided_origin;
        if self.editing_repair {
            app.now_what.menu = None;
            app.now_what.lineage = None;
            app.now_what.pending_request = None;
            app.now_what.pending_reply = None;
            app.now_what.overrides = None;
        }
        if app.guided.admission_origin.is_some() {
            app.return_to_guided_admission(true);
            return;
        }
        if !app.input.text().is_empty() {
            app.notice = Some("Draft restored after model selection. Enter reviews its estimate; Esc keeps editing.".into());
        }
    }
}

pub async fn run_started_navigable(
    mut config: SquadConfig,
    mut room: Arc<dyn RoomPort>,
    mut guard: crate::terminal::TerminalGuard,
    mut terminal: crate::startup::StartupTerminal,
    session_id: Option<String>,
    navigation: Option<Arc<dyn crate::session_picker::SessionNavigation>>,
    draft: Option<RoomDraft>,
) -> Result<(bool, Option<String>, SquadConfig, RoomDraft), Box<dyn std::error::Error>> {
    if !crate::upgrade_notice::show(
        room.upgrade_notice()?
            .map(crate::upgrade_notice::Screen::new),
        room.as_ref(),
        &mut terminal,
        crate::upgrade_notice::Input::Startup(&mut guard),
    )
    .await?
    {
        room.shutdown().await?;
        return Ok((false, session_id, config, draft.unwrap_or_default()));
    }
    guard.detect_background();
    guard.negotiate_keyboard()?;
    let mut caps = crate::fx::TerminalCaps::detect(guard.capabilities().synchronized_output)?;
    caps.apply_background(guard.capabilities().background);
    if config.fx_explicit {
        caps.level = match config.fx {
            config::EffectsMode::Full => crate::fx::FxLevel::Full,
            config::EffectsMode::Lite => crate::fx::FxLevel::Lite,
            config::EffectsMode::Off => crate::fx::FxLevel::Off,
        };
    }
    caps.debug = config.fx_debug;
    if config.no_color {
        caps.color = crate::fx::ColorTier::NoColor;
        caps.available_color = crate::fx::ColorTier::NoColor;
        caps.theme = crate::fx::ThemeMode::Mono;
    }
    let mut app = crate::app::App::new(caps.clone());
    app.confirmation_limit_usd = config.budget.debate_confirm_usd;
    app.configure_readiness(&config);
    app.session_navigation = navigation.clone();
    app.terminal_replies = guard.take_replies();
    app.session_name = navigation
        .as_ref()
        .zip(session_id.as_deref())
        .and_then(|(n, id)| n.title(id));
    app.session_id = session_id;
    show_full_log(&mut app, &config);
    app.tips_enabled = config.tips;
    app.configure_guidance(&config.data_dir, config.guided_menus);
    if let Some(draft) = draft {
        draft.restore(&mut app);
    }
    app.input_events = crate::input_events::InputEvents {
        kitty: guard.capabilities().keyboard_enhancement,
    };
    let (tx, mut input) = tokio::sync::mpsc::channel(128);
    struct InputOwner(Arc<AtomicBool>);
    impl Drop for InputOwner {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let stop = Arc::new(AtomicBool::new(false));
    let _input_owner = InputOwner(stop.clone());
    let reader_stop = stop.clone();
    let (reader_done_tx, reader_done_rx) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        while !reader_stop.load(Ordering::Relaxed) {
            if crate::terminal::input_disconnected() {
                crate::terminal::request_exit_signal(1);
                let _ = tx.blocking_send(Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "terminal input disconnected",
                )));
                break;
            }
            // Poll returns immediately for input; the timeout only bounds idle
            // shutdown detection. Stay below the 500ms reader handoff budget.
            match crossterm::event::poll(Duration::from_millis(250)) {
                Ok(true) => {
                    if reader_stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let event = crossterm::event::read();
                    let failed = event.is_err();
                    if event
                        .as_ref()
                        .is_err_and(crate::terminal::disconnection_error)
                        && !reader_stop.load(Ordering::Relaxed)
                    {
                        crate::terminal::request_exit_signal(1);
                    }
                    if tx.blocking_send(event).is_err() || failed {
                        break;
                    }
                }
                Ok(false) => (),
                Err(e) => {
                    if crate::terminal::disconnection_error(&e)
                        && !reader_stop.load(Ordering::Relaxed)
                    {
                        crate::terminal::request_exit_signal(1);
                    }
                    let _ = tx.blocking_send(Err(e));
                    break;
                }
            }
        }
        let _ = reader_done_tx.send(());
    });
    let mut saved = std::collections::BTreeMap::new();
    let result = loop {
        app.storage_errors = room.storage_errors();
        let port = Arc::new(SwitchableRoom {
            inner: room.clone(),
            switching: app.session_switching.clone(),
        });
        if let Err(error) = crate::event_loop::run(&mut app, port, &mut terminal, &mut input).await
        {
            break Err(error);
        }
        let Some(target) = app.switch_session.take() else {
            break Ok(app.session_id.clone());
        };
        let Some(navigation) = &navigation else {
            break Ok(app.session_id.clone());
        };
        let current = app.session_id.clone().unwrap_or_default();
        match navigation.open(&target).await {
            Ok((next_config, next_room)) => {
                if !crate::upgrade_notice::show(
                    next_room
                        .upgrade_notice()?
                        .map(crate::upgrade_notice::Screen::new),
                    next_room.as_ref(),
                    &mut terminal,
                    crate::upgrade_notice::Input::Room(&mut input),
                )
                .await?
                {
                    next_room.shutdown().await?;
                    app.session_switching.store(false, Ordering::Release);
                    app.quit = false;
                    app.session_picker = None;
                    continue;
                }
                config = next_config;
                let shutdown_error = room.shutdown().await.err();
                app.session_switching.store(false, Ordering::Release);
                room = next_room;
                app.quit = false;
                let mut next = crate::app::App::new(caps.clone());
                next.confirmation_limit_usd = config.budget.debate_confirm_usd;
                next.configure_readiness(&config);
                next.theme = app.theme.clone();
                next.theme_manual = app.theme_manual;
                if let Some((input, quotes)) = saved.remove(&target) {
                    next.input = input;
                    next.quotes = quotes;
                }
                next.session_name = navigation.title(&target);
                next.session_id = Some(target);
                next.session_navigation = Some(navigation.clone());
                next.session_picker = None;
                show_full_log(&mut next, &config);
                if let Some(error) = shutdown_error {
                    next.notice = Some(format!(
                        "Previous session could not finish closing: {error}. Its draft is kept; repair storage before reopening it."
                    ));
                }
                next.quit = false;
                next.dirty = true;
                next.tips_enabled = config.tips;
                next.configure_guidance(&config.data_dir, config.guided_menus);
                next.input_events = app.input_events;
                saved.insert(
                    current,
                    (
                        std::mem::take(&mut app.input),
                        std::mem::take(&mut app.quotes),
                    ),
                );
                app = next;
            }
            Err(message) => {
                // The old room stays open until the new one opens successfully.
                app.session_switching.store(false, Ordering::Release);
                app.quit = false;
                if navigation.reserved_member(&target).is_some() {
                    app.open_sessions();
                    if let Some(picker) = &mut app.session_picker {
                        if let Some(index) =
                            picker.entries.iter().position(|entry| entry.id == target)
                        {
                            picker.selected = index;
                        }
                        picker.notice = Some(
                            "This session has a reserved nickname. Press m to rename the member."
                                .into(),
                        );
                    }
                } else {
                    app.session_picker = None;
                }
                app.notice = Some(format!(
                    "Could not switch sessions: {message}. Current room and draft kept. /sessions tries another; Esc closes."
                ));
                app.dirty = true;
            }
        }
        // The next frame diffs against this terminal's previous buffer. Avoid
        // clear(): it queries cursor position while the input reader owns replies.
    };
    stop.store(true, Ordering::Relaxed);
    drop(input);
    // Hand input ownership back before another UI can open. EOF still cannot
    // make us join an unbounded Crossterm poll; its independent watcher remains active.
    let reader_stopped = reader_done_rx
        .recv_timeout(Duration::from_millis(500))
        .is_ok();
    // Crossterm can remain inside poll after EOF. Closing the receiver releases
    // a blocked sender; detaching avoids making process exit depend on input.
    drop(reader);
    drop(terminal);
    guard.restore()?;
    if app.picker_requested && !reader_stopped {
        return Err(io::Error::other(
            "Terminal input reader did not stop before reopening the model picker.",
        )
        .into());
    }
    result.map(|id| (app.picker_requested, id, config, RoomDraft::capture(&app)))
}

/// Keep the current room alive on a navigation exit until the destination opens.
/// Ordinary quit still uses the event loop's normal shutdown path.
struct SwitchableRoom {
    inner: Arc<dyn RoomPort>,
    switching: Arc<AtomicBool>,
}
impl RoomPort for SwitchableRoom {
    fn acknowledge_upgrade_notice(&self) -> Result<(), RoomError> {
        self.inner.acknowledge_upgrade_notice()
    }

    fn upgrade_notice(&self) -> Result<Option<crate::upgrade_notice::Notice>, RoomError> {
        self.inner.upgrade_notice()
    }

    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        self.inner.storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        self.inner.submit(request)
    }
    fn refresh_question(&self, run_id: EventId) -> RoomFuture<'_, RequestResult> {
        self.inner.refresh_question(run_id)
    }
    fn subscribe(&self, after: Option<Cursor>) -> Result<RoomFeed, RoomError> {
        self.inner.subscribe(after)
    }
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> RoomFuture<'_, Result<Vec<CommittedEnvelope>, RoomError>> {
        self.inner.page_events(before, limit)
    }
    fn state(&self) -> RoomFuture<'_, RoomSnapshot> {
        self.inner.state()
    }
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> RoomFuture<'_, Result<String, RoomError>> {
        self.inner.export(scope, id)
    }
    fn document_session_id(&self) -> RoomFuture<'_, Option<String>> {
        self.inner.document_session_id()
    }
    fn saved_room_document(&self) -> RoomFuture<'_, Result<String, RoomError>> {
        self.inner.saved_room_document()
    }
    fn has_active_work(&self) -> RoomFuture<'_, Result<bool, RoomError>> {
        self.inner.has_active_work()
    }
    fn shutdown_interrupted(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        self.inner.shutdown_interrupted()
    }
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        if self.switching.load(Ordering::Acquire) {
            Box::pin(async { Ok(()) })
        } else {
            self.inner.shutdown()
        }
    }
}
