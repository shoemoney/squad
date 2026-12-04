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
    let mut view = session.snapshot;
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
    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        self.storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        Box::pin(self.submit(request))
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
            let events = match history(self).await {
                Ok(events) => events,
                Err(_) => return snapshot(&self.state().await, Vec::new()),
            };
            let mut view = snapshot(&self.state().await, events);
            view.cancelled_admissions = self.cancelled_admission_inputs().await.unwrap_or_default();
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
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        Box::pin(async move { self.shutdown().await.map_err(error) })
    }
}
impl<T: RoomPort + ?Sized> RoomPort for Arc<T> {
    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        (**self).storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        (**self).submit(request)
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
        match open_session_with_input(
            navigation.as_ref(),
            &target,
            &mut terminal,
            &mut input,
            &app.theme,
        )
        .await?
        {
            Ok((next_config, next_room)) => {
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
                app.session_picker = None;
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

/// Keep consuming terminal input while a navigation request waits for its locks.
/// Esc/Ctrl+C cancel only this switch; the source room and its draft stay alive.
async fn open_session_with_input<B: ratatui::backend::Backend>(
    navigation: &dyn crate::session_picker::SessionNavigation,
    target: &str,
    terminal: &mut ratatui::Terminal<B>,
    input: &mut tokio::sync::mpsc::Receiver<io::Result<crossterm::event::Event>>,
    theme: &crate::theme::Theme,
) -> Result<crate::session_picker::OpenSession, Box<dyn std::error::Error>>
where
    B::Error: std::error::Error + 'static,
{
    use crate::session_picker::{SessionOpenRequest, render_switch_wait};
    use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
    let request = SessionOpenRequest::default();
    let mut status = request.status();
    let opening = navigation.open_cancellable(target, request.clone());
    tokio::pin!(opening);
    let mut signals = tokio::time::interval(Duration::from_millis(50));
    let mut dirty = true;
    loop {
        if dirty {
            let message = *status.borrow_and_update();
            terminal.draw(|frame| {
                render_switch_wait(message, frame.area(), frame.buffer_mut(), theme);
            })?;
            dirty = false;
        }
        tokio::select! {
            biased;
            event = input.recv() => {
                match event {
                    Some(Ok(Event::Key(key))) if key.kind == KeyEventKind::Press
                        && (matches!(key.code, KeyCode::Esc | KeyCode::Char('q'))
                            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))) => {
                        request.cancel();
                    }
                    Some(Ok(Event::Resize(_, _))) => { dirty = true; }
                    Some(Err(error)) => { request.cancel(); return Err(error.into()); }
                    None => { request.cancel(); return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "terminal input disconnected during session switch").into()); }
                    _ => {}
                }
            }
            result = &mut opening => return Ok(result),
            _ = status.changed() => { dirty = true; }
            _ = signals.tick() => {
                if crate::terminal::pending_exit_signal().is_some() {
                    request.cancel();
                }
            }
        }
    }
}

/// Keep the current room alive on a navigation exit until the destination opens.
/// Ordinary quit still uses the event loop's normal shutdown path.
struct SwitchableRoom {
    inner: Arc<dyn RoomPort>,
    switching: Arc<AtomicBool>,
}
impl RoomPort for SwitchableRoom {
    fn storage_errors(&self) -> Option<Arc<std::sync::Mutex<Option<String>>>> {
        self.inner.storage_errors()
    }
    fn submit(&self, request: Request) -> RoomFuture<'_, RequestResult> {
        self.inner.submit(request)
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
    fn shutdown(&self) -> RoomFuture<'_, Result<(), RoomError>> {
        if self.switching.load(Ordering::Acquire) {
            Box::pin(async { Ok(()) })
        } else {
            self.inner.shutdown()
        }
    }
}

#[cfg(test)]
mod navigation_wait_tests {
    use super::*;
    use crate::session_picker::{OpenSession, SessionEntry, SessionNavigation};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use std::sync::Mutex;

    #[test]
    fn switch_cancel_key_stays_visible_when_wait_text_wraps() {
        for (width, height) in [(80, 24), (40, 4), (80, 5)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            crate::session_picker::render_switch_wait(
                &"Waiting for session index ".repeat(20),
                area,
                &mut buffer,
                &crate::theme::Theme::new(crate::fx::ColorTier::NoColor),
            );
            let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
            assert!(
                screen.contains("Esc / Ctrl+C / q cancel switch"),
                "{width}x{height}: {screen}"
            );
        }
    }

    struct PendingNavigation {
        ready: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
        withdrawn: Arc<AtomicBool>,
    }
    impl SessionNavigation for PendingNavigation {
        fn list(&self) -> Result<Vec<SessionEntry>, String> {
            Ok(Vec::new())
        }
        fn open(&self, _: &str) -> RoomFuture<'_, OpenSession> {
            Box::pin(async move {
                struct Withdraw(Arc<AtomicBool>);
                impl Drop for Withdraw {
                    fn drop(&mut self) {
                        self.0.store(true, Ordering::Release);
                    }
                }
                let _withdraw = Withdraw(self.withdrawn.clone());
                self.ready.lock().unwrap().take().unwrap().send(()).unwrap();
                std::future::pending().await
            })
        }
    }

    #[tokio::test]
    async fn pending_navigation_keeps_escape_ctrl_c_and_q_live() {
        for key in [
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        ] {
            let (ready, begun) = tokio::sync::oneshot::channel();
            let withdrawn = Arc::new(AtomicBool::new(false));
            let nav = PendingNavigation {
                ready: Mutex::new(Some(ready)),
                withdrawn: withdrawn.clone(),
            };
            let (tx, mut input) = tokio::sync::mpsc::channel(4);
            let sender = tx.clone();
            let key_task = tokio::spawn(async move {
                begun.await.unwrap();
                sender.send(Ok(Event::Key(key))).await.unwrap();
            });
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
            let theme = crate::theme::Theme::new(crate::fx::ColorTier::NoColor);
            let result = tokio::time::timeout(
                Duration::from_secs(1),
                open_session_with_input(&nav, "other", &mut terminal, &mut input, &theme),
            )
            .await
            .unwrap()
            .unwrap();
            assert!(result.err().unwrap().contains("Session switch cancelled"));
            assert!(withdrawn.load(Ordering::Acquire));
            let screen: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(
                screen.contains("Esc / Ctrl+C / q cancel switch"),
                "{screen}"
            );
            assert!(!tx.is_closed());
            key_task.await.unwrap();
        }
    }

    #[tokio::test(start_paused = true)]
    async fn pending_navigation_stops_at_one_total_thirty_second_budget() {
        let (ready, _begun) = tokio::sync::oneshot::channel();
        let withdrawn = Arc::new(AtomicBool::new(false));
        let nav = PendingNavigation {
            ready: Mutex::new(Some(ready)),
            withdrawn: withdrawn.clone(),
        };
        let (_tx, mut input) = tokio::sync::mpsc::channel(4);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        let theme = crate::theme::Theme::new(crate::fx::ColorTier::NoColor);
        let started = tokio::time::Instant::now();
        let result = open_session_with_input(&nav, "other", &mut terminal, &mut input, &theme)
            .await
            .unwrap();
        assert!(result.err().unwrap().contains("stopped after 30 seconds"));
        assert_eq!(
            tokio::time::Instant::now() - started,
            Duration::from_secs(30)
        );
        assert!(withdrawn.load(Ordering::Acquire));
    }
}
