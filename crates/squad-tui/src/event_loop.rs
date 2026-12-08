//! The one scheduler for input, bounded feed work, acknowledgements and frames.
use crate::{
    app::App,
    clipboard::CopyRequest,
    fx::FrameSample,
    session::{FeedDelivery, RoomError, RoomFeed, RoomPort, RoomSnapshot},
    terminal, ui,
};
use crossterm::event::Event;
use ratatui::{Terminal, backend::Backend};
use std::{future::pending, io, sync::Arc, time::Duration};
use tokio::{
    sync::{broadcast, mpsc},
    time::Instant,
};
pub const FEED_BATCH: usize = 256;
/// Bound input draining as well as feed draining so a ready frame cannot starve.
pub const INPUT_BATCH: usize = 256;
/// How long to wait for the terminal's reply to the background query before saying it is missing.
pub const THEME_HINT_AFTER: Duration = Duration::from_secs(2);
pub const THEME_HINT: &str = "Your terminal did not report its background. For readability, restart with SQUAD_THEME=light or SQUAD_THEME=mono.";
pub const FRAME_PERIOD: Duration = Duration::from_nanos(16_666_667);
/// Earliest dirty/UI/effects deadline, constrained by the previous actual draw.
/// None means no timer at all: an idle room cannot produce idle redraws.
pub fn frame_deadline(
    now: Duration,
    last_draw: Option<Duration>,
    dirty: bool,
    ui: Option<Duration>,
    effects: Option<Duration>,
) -> Option<Duration> {
    let target = [dirty.then_some(now), ui, effects.map(|delay| now + delay)]
        .into_iter()
        .flatten()
        .min()?;
    Some(target.max(last_draw.map_or(Duration::ZERO, |last| last + FRAME_PERIOD)))
}
fn input_deadline(
    now: Duration,
    dirty: bool,
    input_pending: bool,
    paced: Option<Duration>,
) -> Option<Duration> {
    if input_pending && dirty {
        Some(now)
    } else {
        paced
    }
}
async fn wait_frame(deadline: Option<Instant>) {
    match deadline {
        Some(at) if at <= Instant::now() => {}
        Some(at) => tokio::time::sleep_until(at).await,
        None => pending().await,
    }
}

/// The result of a local clipboard tool, ready to be told to the user.
#[derive(Debug)]
pub struct CopyOutcome {
    result: Result<(), String>,
    sequence: String,
    chars: usize,
    tool: &'static str,
}

/// Write a pending copy request (OSC 52) to the terminal. The app only *requests* a copy; until
/// this runs nothing reaches the host clipboard. A failed write says so instead of pretending.
pub fn deliver_copy(app: &mut App, terminal_out: &mut impl io::Write) {
    let _ = deliver_copy_via(app, terminal_out, None);
}

/// Deliver a pending copy: through the local clipboard tool when there is one (run off the UI
/// thread, reported by [`finish_copy`]), otherwise as OSC 52 written to the terminal.
pub fn deliver_copy_via(
    app: &mut App,
    terminal_out: &mut impl io::Write,
    tool: Option<&crate::clipboard::LocalTool>,
) -> Option<tokio::task::JoinHandle<CopyOutcome>> {
    let request = app.take_copy()?;
    app.dirty = true;
    if let Some(tool) = tool.cloned() {
        app.notice = Some(format!("Copying to the clipboard with {}…", tool.name));
        let CopyRequest { sequence, text, .. } = request;
        return Some(tokio::task::spawn_blocking(move || CopyOutcome {
            result: crate::clipboard::copy_with(&tool, &text, crate::clipboard::TOOL_TIMEOUT),
            chars: text.chars().count(),
            sequence,
            tool: tool.name,
        }));
    }
    write_osc52(app, terminal_out, &request.sequence);
    None
}

fn write_osc52(app: &mut App, terminal_out: &mut impl io::Write, sequence: &str) {
    let written = terminal_out
        .write_all(sequence.as_bytes())
        .and_then(|()| terminal_out.flush());
    if written.is_err() {
        app.notice = Some(crate::clipboard::CopyError::Unavailable.feedback().into());
    }
}

/// Say what happened to a local-tool copy. "Copied" only when the tool exited 0; on any failure the
/// request goes to the terminal as OSC 52 instead, and the notice says so.
pub fn finish_copy(app: &mut App, terminal_out: &mut impl io::Write, outcome: CopyOutcome) {
    app.dirty = true;
    match outcome.result {
        Ok(()) => {
            app.notice = Some(format!(
                "Copied {} characters to the clipboard ({}).",
                outcome.chars, outcome.tool
            ));
        }
        Err(error) => {
            write_osc52(app, terminal_out, &outcome.sequence);
            if app.notice.is_none()
                || app
                    .notice
                    .as_deref()
                    .is_some_and(|n| n.starts_with("Copying"))
            {
                app.notice = Some(format!(
                    "{error}; copy requested through the terminal instead, delivery not confirmed. Use /export if blocked."
                ));
            }
        }
    }
}

/// SIGTERM, SIGHUP, SIGQUIT and SIGINT, registered up front so none can arrive unhandled.
/// A terminal window closing sends SIGHUP; `pkill` and service managers send SIGTERM. Without a
/// handler the process dies with the screen, mouse tracking and raw mode still switched on.
pub struct ExitSignals {
    #[cfg(unix)]
    streams: Vec<(i32, tokio::signal::unix::Signal)>,
}
impl ExitSignals {
    /// Must be called inside a tokio runtime. A signal that cannot be registered is skipped.
    pub fn install() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            let streams = [
                (1, SignalKind::hangup()),
                (2, SignalKind::interrupt()),
                (3, SignalKind::quit()),
                (15, SignalKind::terminate()),
            ]
            .into_iter()
            .filter_map(|(number, kind)| signal(kind).ok().map(|stream| (number, stream)))
            .collect();
            Self { streams }
        }
        #[cfg(not(unix))]
        Self {}
    }
    /// Resolves with the number of the first signal to arrive; pending forever where there are none.
    pub async fn wait(&mut self) -> i32 {
        if let Some(number) = terminal::pending_exit_signal() {
            return number;
        }
        #[cfg(unix)]
        {
            let waits = self.streams.iter_mut().map(|(number, stream)| {
                Box::pin(async move {
                    stream.recv().await;
                    *number
                })
            });
            let mut waits: Vec<_> = waits.collect();
            let os_signal = std::future::poll_fn(move |cx| {
                for wait in &mut waits {
                    if let std::task::Poll::Ready(number) = wait.as_mut().poll(cx) {
                        return std::task::Poll::Ready(number);
                    }
                }
                std::task::Poll::Pending
            });
            tokio::pin!(os_signal);
            let mut tick = tokio::time::interval(Duration::from_millis(100));
            loop {
                tokio::select! {
                    number = &mut os_signal => return number,
                    _ = tick.tick() => {
                        if let Some(number) = terminal::pending_exit_signal() {
                            return number;
                        }
                    }
                }
            }
        }
        #[cfg(not(unix))]
        pending().await
    }
}

/// Tracks the event loop's signal ownership; the independent deadline watcher remains active.
pub static LOOP_OWNS_SIGNALS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub async fn run<B: Backend>(
    app: &mut App,
    room: Arc<dyn RoomPort>,
    terminal: &mut Terminal<B>,
    input: &mut mpsc::Receiver<io::Result<Event>>,
) -> Result<(), Box<dyn std::error::Error>>
where
    B::Error: std::error::Error + 'static,
{
    let tool =
        crate::clipboard::select_local_tool(&|key| std::env::var(key).ok(), std::env::consts::OS);
    let mut signals = ExitSignals::install();
    LOOP_OWNS_SIGNALS.store(true, std::sync::atomic::Ordering::SeqCst);
    let signalled = run_with(
        app,
        room,
        terminal,
        input,
        &mut io::stdout(),
        tool.as_ref(),
        signals.wait(),
    )
    .await;
    LOOP_OWNS_SIGNALS.store(false, std::sync::atomic::Ordering::SeqCst);
    // A broken terminal is the same involuntary departure as SIGHUP. Exit
    // here before the CLI adapter can perform its user-quit cancellation.
    let signalled = match signalled {
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(terminal::disconnection_error) =>
        {
            Some(1)
        }
        result => result?,
    };
    if let Some(signal) = signalled {
        // Put the terminal back and leave with the conventional status for a process ended by
        // that signal.
        let _ = terminal::restore_now();
        std::process::exit(128 + signal);
    }
    Ok(())
}

/// `run`, with the writer that carries copy requests to the terminal made explicit. Copies always
/// go out as OSC 52 here, and no signal ends the loop.
pub async fn run_with_clipboard<B: Backend, W: io::Write>(
    app: &mut App,
    room: Arc<dyn RoomPort>,
    terminal: &mut Terminal<B>,
    input: &mut mpsc::Receiver<io::Result<Event>>,
    clipboard: &mut W,
) -> Result<(), Box<dyn std::error::Error>>
where
    B::Error: std::error::Error + 'static,
{
    run_with(
        app,
        room,
        terminal,
        input,
        clipboard,
        None,
        pending::<i32>(),
    )
    .await
    .map(|_| ())
}

/// The whole loop. A lost terminal stops admitted work before closing the
/// room. A handled OS signal is returned to the terminal owner.
pub async fn run_with<B: Backend, W: io::Write>(
    app: &mut App,
    room: Arc<dyn RoomPort>,
    terminal: &mut Terminal<B>,
    input: &mut mpsc::Receiver<io::Result<Event>>,
    clipboard: &mut W,
    tool: Option<&crate::clipboard::LocalTool>,
    exit_signal: impl std::future::Future<Output = i32>,
) -> Result<Option<i32>, Box<dyn std::error::Error>>
where
    B::Error: std::error::Error + 'static,
{
    tokio::pin!(exit_signal);
    let mut signalled: Option<i32> = None;
    let mut input_closed = false;
    let mut copy_job: Option<tokio::task::JoinHandle<CopyOutcome>> = None;
    // Subscribe first. Events committed during state() queue in the receiver;
    // canonical identity reconciliation removes duplicates after restoration.
    let mut feed = match room.subscribe(None) {
        Ok(feed) => feed,
        Err(error) => {
            let _deadline = terminal::exit_deadline(None);
            let _ = tokio::time::timeout(Duration::from_secs(2), room.shutdown_interrupted()).await;
            return Err(Box::new(error));
        }
    };
    app.session.restore(room.state().await);
    app.restore_plan_chain_intent();
    app.refresh_chain_references();
    if app.input.text().is_empty() && app.guided.screen.is_none() {
        app.restore_now_what();
    }
    app.open_start_menu();
    app.track_completed_contests();
    app.refresh_preview();
    let epoch = Instant::now() - app.now();
    let mut last_draw = None;
    // Input bypasses stream/effect pacing, while queued input still coalesces before drawing.
    let mut input_pending = false;
    let mut input_batch = 0;
    let mut effect_at: Option<Duration> = None;
    let mut feed_open = true;
    // A terminal that never answers the background query leaves the dark theme in place, which
    // is unreadable on a white terminal. Say so once, after a grace period, with the way out.
    let mut theme_hint = app.fx.caps().wants_background_query()
        && app.terminal_replies.probed
        && app.terminal_replies.background.is_none()
        && std::env::var_os("COLORFGBG").is_none();
    let theme_hint_at = Instant::now() + THEME_HINT_AFTER;
    let mut ack: Option<tokio::task::JoinHandle<crate::save::SaveAcknowledgement>> = None;
    let mut question_refresh = None;
    let mut question_reconcile = None;
    let mut restoration: Option<tokio::task::JoinHandle<RoomSnapshot>> = None;
    let mut result_save: Option<tokio::task::JoinHandle<crate::save::GuidedSave>> = None;
    let result = async {
        loop {
            if app.quit {
                if signalled.is_some() || input_closed {
                    break;
                }
                match room.has_active_work().await {
                    Ok(false) if ack.is_none() || app.quota_quote_pending || app.now_what.quote_pending => break,
                    Ok(_) => {
                        app.return_to_room_after_exit_refusal();
                        app.cancel_work_for_exit();
                    }
                    Err(error) => {
                        app.return_to_room_after_exit_refusal();
                        app.notice = Some(format!("Cannot leave until work status is confirmed. {error}"));
                    }
                }
            }
            #[cfg(feature = "review-state")]
            crate::review_state::observe(app, None);
            let now = app.now(); app.expire(now);
            if result_save.is_none() && ack.is_none() && let Some((id,job))=app.prepare_now_what() {
                let room=room.clone();
                result_save=Some(tokio::spawn(async move { (id,crate::save::save_once(&*room,job).await) }));
            }
            if let Some(run_id) = app.pending_question_refresh.take() {
                let room = room.clone();
                question_refresh = Some(tokio::spawn(async move {
                    (run_id, room.refresh_question(run_id).await)
                }));
            }
            if let Some(request) = app.pending.take() {
                if App::replaces_room(&request) {
                    match room.has_active_work().await {
                        Ok(false) => {}
                        result => {
                            // This replacement was never sent, so no ack can
                            // arrive for it. Cancel admitted work instead.
                            app.awaiting_ack = false;
                            match result {
                                Ok(true) => app.cancel_work_for_exit(),
                                Err(error) => {
                                    app.notice = Some(format!("Cannot clear until work status is confirmed. {error}"));
                                    app.dirty = true;
                                }
                                Ok(false) => unreachable!(),
                            }
                            continue;
                        }
                    }
                }
                let room = room.clone(); ack = Some(tokio::spawn(async move { (room.submit(request).await,None) }));
            }
            if let Some(job) = app.pending_save.take() {
                let room = room.clone(); ack = Some(tokio::spawn(async move { crate::save::save_file_recorded(&*room, job).await }));
            }
            if let Some(job) = app.pending_export.take() {
                let room = room.clone(); ack = Some(tokio::spawn(async move { (crate::actions::export_file(&*room, job).await,None) }));
            }
            // Keep an absolute animation deadline across maintenance wakeups;
            // recomputing now + delay on every wake can postpone an effect.
            effect_at = app.fx.next_wake().map(|delay| {
                let next = now + delay;
                effect_at.map_or(next, |at| at.min(next))
            });
            if !app.dirty { input_batch = 0; }
            let deadline = input_deadline(
                now, app.dirty, input_pending,
                frame_deadline(now, last_draw, app.dirty, app.ui_deadline(), effect_at.map(|at| at.saturating_sub(now))),
            ).map(|at| epoch + at);
            let clock_second = now.as_secs();
            tokio::select! {
                biased;
                event = input.recv(), if input_batch < INPUT_BATCH => match event { Some(Ok(event)) => { input_batch += 1; app.handle(event, app.now()); input_pending |= app.dirty; if let Some(job) = deliver_copy_via(app, clipboard, tool) { copy_job = Some(job); } }, Some(Err(e)) if terminal::disconnection_error(&e) => { signalled = Some(1); app.quit = true; }, Some(Err(e)) => return Err(Box::new(e) as Box<dyn std::error::Error>), None => { input_closed = true; if terminal::terminal_owned() { signalled = Some(1); } app.quit = true; } },
                _ = wait_frame(deadline) => {
                    let started = std::time::Instant::now();
                    let now = app.now(); app.expire(now);
                    app.dirty |= effect_at.is_some_and(|at| at <= now);
                    // Provider wait labels contain a visible clock. Storage
                    // mailbox polls and terminal reply expiry do not imply a
                    // visual change: expire() marks actual changes dirty.
                    app.dirty |= now.as_secs() != clock_second && app.session.provider_wait_hint(
                        squad_protocol::DateTime::from(std::time::SystemTime::now())
                    ).is_some();
                    if !app.dirty && !app.redraw { continue; }
                    // Draw must happen ahead of another ready feed batch. A
                    // sustained burst cannot starve a frame once its deadline is due.
                    if std::mem::take(&mut app.redraw) {
                        // Input belongs to the event reader. Terminal::clear queries
                        // cursor position synchronously and competes for its replies.
                        terminal.backend_mut().clear()?;
                        terminal.swap_buffers();
                        terminal.swap_buffers();
                    }
                    terminal.draw(|frame| ui::render(app, frame, now))?;
                    app.draws += 1; app.dirty = false; input_pending = false; input_batch = 0; effect_at = None; last_draw = Some(app.now());
                    crate::review_state::frame(app, app.draws, started.elapsed());
                    app.fx.observe_frame(FrameSample { draw_and_flush: started.elapsed(), bytes_per_second: 0, input_wait: Duration::ZERO });
                },
                signal = &mut exit_signal, if signalled.is_none() => { signalled = Some(signal); app.quit = true; },
                done = async { match copy_job.as_mut() { Some(job) => job.await, None => pending().await } } => {
                    copy_job = None;
                    match done {
                        Ok(outcome) => finish_copy(app, clipboard, outcome),
                        Err(_) => app.notice = Some(crate::clipboard::CopyError::Unavailable.feedback().into()),
                    }
                    app.dirty = true;
                },
                _ = async { if theme_hint { tokio::time::sleep_until(theme_hint_at).await } else { pending().await } } => {
                    theme_hint = false;
                    if app.terminal_replies.background.is_none() && app.notice.is_none() && !app.theme_manual {
                        app.notice = Some(THEME_HINT.into());
                        app.dirty = true;
                    }
                },
                saved = async { match result_save.as_mut() { Some(task)=>task.await, None=>pending().await } } => {
                    result_save=None;
                    let (id,saved)=saved?; app.finish_now_what_save(id,saved);
                },
                response = async { match ack.as_mut() { Some(task) => task.await, None => pending().await } } => {
                    ack = None;
                    let (response,saved)=response?;
                    if let Some((id,saved))=saved {app.now_what.saved.insert(id,saved);}
                    app.acknowledge(response);
                },
                refreshed = async { match question_refresh.as_mut() { Some(task) => task.await, None => pending().await } } => {
                    question_refresh = None;
                    let (run_id, response) = refreshed?;
                    if matches!(&response, squad_protocol::RequestResult::Rejected { .. }) {
                        let room = room.clone();
                        question_reconcile = Some(tokio::spawn(async move {
                            let current = room.state().await.preflights.into_iter().find(|plan| matches!(plan,
                                squad_protocol::PendingPreflight::Question(q) if q.run_id == run_id));
                            (run_id, response, current)
                        }));
                    } else {
                        app.acknowledge(response);
                    }
                },
                reconciled = async { match question_reconcile.as_mut() { Some(task) => task.await, None => pending().await } } => {
                    question_reconcile = None;
                    let (run_id, response, current) = reconciled?;
                    app.acknowledge(response);
                    if let Some(index) = app.session.snapshot.preflights.iter().position(|plan| matches!(plan,
                        squad_protocol::PendingPreflight::Question(q) if q.run_id == run_id))
                    {
                        if let Some(current) = current {
                            app.session.snapshot.preflights[index] = current;
                        } else {
                            app.session.snapshot.preflights.remove(index);
                        }
                        app.paid_disclosure = None;
                    }
                },
                snapshot = async { match restoration.as_mut() { Some(task) => task.await, None => pending().await } } => {
                    restoration = None;
                    app.session.restore(snapshot?); app.refresh_preview();
                    app.notice = Some("Room feed restored.".into()); app.dirty = true;
                },
                item = feed.recv(), if feed_open && restoration.is_none() => {
                    match item {
                        Ok(item) => {
                            reduce(app, item);
                            let mut processed = 1;
                            for _ in 1..FEED_BATCH {
                                match feed.try_recv() {
                                    Ok(item) => { reduce(app, item); processed += 1; },
                                    Err(broadcast::error::TryRecvError::Empty) => break,
                                    Err(broadcast::error::TryRecvError::Closed) => { feed_open = false; break; }
                                    Err(broadcast::error::TryRecvError::Lagged(_)) => { restoration = Some(recover(app, room.clone(), &mut feed)?); break; }
                                }
                            }
                            app.max_feed_batch = app.max_feed_batch.max(processed);
                            app.refresh_preview();
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => restoration = Some(recover(app, room.clone(), &mut feed)?),
                        Err(broadcast::error::RecvError::Closed) => feed_open = false,
                    }
                }
            }
        }
        Ok(())
    }.await;
    let interrupted = input_closed || signalled.is_some() || result.is_err();
    let resume_hint = (!interrupted).then(|| {
        let id = app
            .session_id
            .as_ref()
            .map(|id| format!(" {id}"))
            .unwrap_or_default();
        format!("Resume with: squad --resume{id}")
    });
    let _exit_deadline = terminal::exit_deadline(resume_hint);
    // Let a submitted request finish its admission before shutdown checks
    // the durable queue. If it stalls, the room gate still orders shutdown
    // against any commit already in progress.
    if let Some(mut task) = ack
        && tokio::time::timeout(Duration::from_millis(250), &mut task)
            .await
            .is_err()
    {
        task.abort();
        let _ = task.await;
    }
    // A quote refresh already submitted to the room has the same brief
    // opportunity to commit as other admitted work before shutdown.
    if let Some(mut task) = question_refresh
        && tokio::time::timeout(Duration::from_millis(250), &mut task)
            .await
            .is_err()
    {
        task.abort();
    }
    let shutdown = if interrupted {
        Some(tokio::time::timeout(Duration::from_secs(2), room.shutdown_interrupted()).await)
    } else {
        None
    };
    if let Some(task) = question_reconcile {
        task.abort();
    }
    let mut result_save_error = None;
    if let Some(task) = result_save {
        if interrupted {
            task.abort();
        } else {
            match task.await {
                Ok((id, saved)) => app.finish_now_what_save(id, saved),
                Err(error) => result_save_error = Some(error),
            }
        }
    }
    if let Some(task) = restoration {
        task.abort();
    }
    if let Some(job) = copy_job {
        // A copy still running when the room closes is let go; the tool finishes on its own.
        drop(job);
    }
    if let Some(shutdown) = shutdown {
        match shutdown {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("Interrupted room shutdown failed: {error}"),
            Err(error) => eprintln!("Interrupted room shutdown timed out: {error}"),
        }
    } else {
        tokio::time::timeout(Duration::from_secs(2), room.shutdown())
            .await
            .unwrap_or(Ok(()))?;
    }
    result?;
    if let Some(signal) = signalled {
        return Ok(Some(signal));
    }
    if let Some(error) = result_save_error {
        return Err(Box::new(error));
    }
    Ok(None)
}
fn reduce(app: &mut App, delivery: FeedDelivery) {
    let now = app.now();
    // Workers refresh presence every five seconds, including while idle.
    // Keep the fresh timestamp in the reducer, but it is not displayed: only
    // a changed status/queue/work/error (or visible diagnostics) needs paint.
    let heartbeat = !app.debug_open
        && app.fx.debug_tag().is_none()
        && matches!(&delivery.item, squad_protocol::FeedItem::Presence(event)
            if matches!(&event.content, squad_protocol::EnvelopePayload::Presence(next)
                if app.session.snapshot.participants.iter().any(|old|
                    old.nick == next.nick && old.status == next.status
                    && old.work_id == next.work_id && old.queue_depth == next.queue_depth
                    && old.error_code == next.error_code)));
    let old_pick = app.session.pick.as_ref().map(|p| p.request.contest_id);
    let was_active = app.session.active_contest();
    // Successful completion is the result reveal's trigger, not a cancellation.
    let sender = match &delivery.item {
        squad_protocol::FeedItem::Committed(e) => &e.base.sender,
        squad_protocol::FeedItem::Delta(e) | squad_protocol::FeedItem::Presence(e) => {
            &e.base.sender
        }
    };
    app.observe_feed_sender(sender);
    let completed = matches!(&delivery.item, squad_protocol::FeedItem::Committed(event)
        if matches!(&event.content, squad_protocol::EnvelopePayload::DebateState(state)
            if state.state == squad_protocol::DebateStatus::Completed));
    app.dirty |= app
        .session
        .reduce(delivery.item, delivery.origin, now, app.fx.queue_mut())
        && !heartbeat;
    if let Some(id) = old_pick
        && app
            .session
            .pick
            .as_ref()
            .is_none_or(|p| p.request.contest_id != id)
    {
        app.fx.settle_contest(&id.to_string());
    }
    if was_active && !app.session.active_contest() && !completed {
        app.fx.settle();
    }
    app.track_completed_contests();
    app.feed_items += 1;
}
fn recover(
    app: &mut App,
    room: Arc<dyn RoomPort>,
    feed: &mut RoomFeed,
) -> Result<tokio::task::JoinHandle<RoomSnapshot>, RoomError> {
    *feed = room.subscribe(None)?;
    app.fx.settle();
    app.notice = Some("Restoring room feed…".into());
    app.dirty = true;
    Ok(tokio::spawn(async move { room.state().await }))
}
/// The terminal guard owns cleanup; this wrapper lets callers use the existing
/// synchronized-output contract with a concrete terminal writer.
pub fn synchronized_draw<T>(
    writer: &mut impl io::Write,
    supported: bool,
    draw: impl FnOnce() -> io::Result<T>,
) -> io::Result<T> {
    terminal::synchronized_output(writer, supported, |_| draw())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fx::{CatalogueEffect, FeedOrigin, FxCue, TerminalCaps},
        session::{FakeRoom, RoomPort},
    };
    use ratatui::Terminal;
    use squad_protocol::{DebateStatus, EnvelopePayload, FeedItem};
    use tokio::sync::mpsc;

    #[test]
    fn input_bypasses_pacing_but_idle_input_cannot_arm_a_frame() {
        let now = Duration::from_millis(1);
        let paced = frame_deadline(now, Some(Duration::ZERO), true, None, None);
        assert_eq!(paced, Some(FRAME_PERIOD));
        assert_eq!(input_deadline(now, true, true, paced), Some(now));
        assert_eq!(input_deadline(now, true, false, paced), paced);
        assert_eq!(input_deadline(now, false, true, None), None);
    }

    #[tokio::test(start_paused = true)]
    async fn quit_checks_committed_work_when_the_feed_has_not_caught_up() {
        let mut room = FakeRoom::new();
        room.work_without_feed = true;
        let room = Arc::new(room);
        let mut app = quiet_app();
        assert!(!app.awaiting_ack);
        assert!(!app.session.provider_execution_in_flight());
        app.request_quit();
        assert!(app.quit, "the projection has not seen the submitted work");

        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        let (_tx, mut rx) = mpsc::channel(8);
        // Keep input open and stop the driver once it has had time to dispatch
        // Stop. EOF would be allowed to close the room even with active work.
        let run = run(&mut app, room.clone(), &mut terminal, &mut rx);
        assert!(
            tokio::time::timeout(Duration::from_millis(200), run)
                .await
                .is_err()
        );
        assert!(
            !room.has_active_work().await.unwrap(),
            "Stop reached the room"
        );
        assert!(!app.quit);
    }

    #[test]
    fn clear_during_submission_cancels_then_idle_stop_allows_a_fresh_stop() {
        use squad_protocol::{EventId, InternalResult, Request, RequestResult};
        let mut app = quiet_app();
        let first = EventId::new();
        let second = EventId::new();
        let accepted = |request_id| RequestResult::Accepted {
            request_id,
            event_ids: vec![],
            cursor: None,
        };
        app.awaiting_ack = true;
        app.input.restore_submission("/clear");
        app.focus_input = true;
        app.handle(
            Event::Key(crossterm::event::KeyCode::Enter.into()),
            Duration::ZERO,
        );
        assert!(app.exit_cancellation_pending());
        assert!(app.pending.is_none(), "Clear must not replace the room");
        app.acknowledge(accepted(first));
        let Some(Request::Stop {
            request_id: first_stop,
            ..
        }) = app.pending.take()
        else {
            panic!("Clear did not cancel the pending submission");
        };
        app.acknowledge(RequestResult::Internal(InternalResult::Text {
            text: "Nothing is running.\nTry: @all <question>".into(),
        }));
        assert!(!app.exit_cancellation_pending());

        app.handle(
            Event::Key(crossterm::event::KeyCode::Esc.into()),
            Duration::ZERO,
        );
        app.input.accept_submission();
        app.focus_input = false;
        app.awaiting_ack = true;
        app.handle(
            Event::Key(crossterm::event::KeyCode::Char('q').into()),
            Duration::ZERO,
        );
        app.acknowledge(accepted(second));
        let Some(Request::Stop {
            request_id: second_stop,
            ..
        }) = app.pending.take()
        else {
            panic!("q did not cancel the new submission");
        };
        assert_ne!(first_stop, second_stop);
        assert!(!app.quit);
    }

    #[tokio::test(start_paused = true)]
    async fn ready_frame_does_not_wait_for_timer_resolution() {
        let now = Instant::now();
        wait_frame(Some(now)).await;
        assert_eq!(Instant::now(), now);
        wait_frame(Some(now - Duration::from_millis(1))).await;
        assert_eq!(Instant::now(), now);
    }

    #[tokio::test(start_paused = true)]
    async fn completed_debate_preserves_queued_result_reveal() {
        let room = FakeRoom::new();
        room.start_demo().await.unwrap();
        let mut snapshot = room.state().await;
        let start = snapshot
            .events
            .iter()
            .position(|e| matches!(e.content, EnvelopePayload::Verdict(_)))
            .unwrap();
        let events = snapshot.events.split_off(start);
        snapshot.context.active_contest = None;
        snapshot.context.pending_pick = None;
        let mut app = App::new(TerminalCaps::resolve(|_| None, true, (80, 24).into()).unwrap());
        app.session.restore(snapshot);
        for event in events {
            let completed = matches!(&event.content, EnvelopePayload::DebateState(s) if s.state == DebateStatus::Completed);
            reduce(
                &mut app,
                FeedDelivery {
                    item: FeedItem::Committed(event),
                    origin: FeedOrigin::Live,
                },
            );
            if completed {
                break;
            }
        }
        let mut reveal = false;
        while let Some(cue) = app.fx.queue_mut().pop_front() {
            reveal |= matches!(
                cue.cue,
                FxCue::Catalogue {
                    effect: CatalogueEffect::Verdict,
                    ..
                }
            );
        }
        assert!(
            reveal,
            "completion discarded the verdict animation before the next frame"
        );
    }

    /// A terminal that never answers OSC 11 left a white terminal with the dark palette and no
    /// word about it (silent-light screenshot: yellow and cyan text on white). After a grace
    /// period the room says why and how to fix it, once; a terminal that did answer, or was
    /// never asked, hears nothing.
    async fn run_for(app: &mut App, seconds: u64) {
        let (tx, mut rx) = mpsc::channel(8);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(seconds)).await;
            drop(tx);
        });
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        run(app, Arc::new(FakeRoom::new()), &mut terminal, &mut rx)
            .await
            .unwrap();
    }
    fn quiet_app() -> App {
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
        app.composed.started = true;
        app
    }
    #[tokio::test(start_paused = true)]
    async fn a_silent_terminal_gets_a_theme_hint_once_the_grace_period_passes() {
        let mut early = quiet_app();
        early.terminal_replies.probed = true;
        run_for(&mut early, 1).await;
        assert!(early.notice.is_none(), "no hint inside the grace period");
        let mut app = quiet_app();
        app.terminal_replies.probed = true;
        run_for(&mut app, 4).await;
        let notice = app.notice.clone().expect("hint after the grace period");
        assert!(notice.contains("SQUAD_THEME=light"), "{notice}");
    }
    #[tokio::test(start_paused = true)]
    async fn no_hint_when_the_terminal_answered_or_was_never_asked() {
        let mut asked = quiet_app();
        asked.terminal_replies.probed = true;
        asked.terminal_replies.background = Some(crate::fx::Background::Light);
        run_for(&mut asked, 4).await;
        assert!(asked.notice.is_none());
        let mut never = quiet_app();
        run_for(&mut never, 4).await;
        assert!(never.notice.is_none());
    }
}
