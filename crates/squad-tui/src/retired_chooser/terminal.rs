//! Terminal ownership and pre-open navigation for retirement review.
use super::{Action, Decision, Outcome, RetirementBackend, RetirementChooser};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::widgets::{Block, Paragraph, Widget, Wrap};
use squad_protocol::SquadConfig;
use std::sync::atomic::{AtomicBool, Ordering};

/// Shared startup/room-entry runner. The caller owns input for its whole duration.
/// Returns Cancelled without opening a room; earlier confirmed choices stay saved.
pub async fn review<B: ratatui::backend::Backend>(
    config: &mut SquadConfig,
    backend: &dyn RetirementBackend,
    minimum_seats: usize,
    terminal: &mut ratatui::Terminal<B>,
    input: &mut tokio::sync::mpsc::Receiver<std::io::Result<Event>>,
) -> Result<Outcome, String> {
    run_review(config, backend, minimum_seats, terminal, Input::Room(input)).await
}

pub(crate) async fn review_startup(
    config: &mut SquadConfig,
    backend: &dyn RetirementBackend,
    minimum_seats: usize,
    terminal: &mut crate::startup::StartupTerminal,
    guard: &mut crate::terminal::TerminalGuard,
) -> Result<Outcome, String> {
    run_review(
        config,
        backend,
        minimum_seats,
        terminal,
        Input::Startup(guard),
    )
    .await
}

enum Input<'a> {
    Room(&'a mut tokio::sync::mpsc::Receiver<std::io::Result<Event>>),
    Startup(&'a mut crate::terminal::TerminalGuard),
}
impl Input<'_> {
    async fn next(&mut self) -> Result<Event, String> {
        match self {
            Self::Room(input) => input
                .recv()
                .await
                .ok_or("Terminal input disconnected during retirement review.")?
                .map_err(|e| e.to_string()),
            Self::Startup(guard) => loop {
                if crate::terminal::input_disconnected() {
                    return Err("Terminal input disconnected during retirement review.".into());
                }
                if crossterm::event::poll(std::time::Duration::ZERO).map_err(|e| e.to_string())? {
                    let event = crossterm::event::read().map_err(|e| e.to_string())?;
                    for event in guard.filter_event(event) {
                        if let Event::Key(_) = event {
                            return Ok(event);
                        }
                    }
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            },
        }
    }
}
async fn run_review<B: ratatui::backend::Backend>(
    config: &mut SquadConfig,
    backend: &dyn RetirementBackend,
    minimum_seats: usize,
    terminal: &mut ratatui::Terminal<B>,
    mut input: Input<'_>,
) -> Result<Outcome, String> {
    let mut signals = crate::event_loop::ExitSignals::install();
    let inventory = {
        let inspection = backend.inspect(config);
        tokio::pin!(inspection);
        let mut tick = tokio::time::interval(std::time::Duration::from_millis(50));
        loop {
            tokio::select! {
                biased;
                result = &mut inspection => break result?,
                _ = signals.wait() => return Ok(Outcome::Cancelled),
                event = input.next() => {
                    if let Event::Key(key) = event? && key.kind == KeyEventKind::Press && (
                        key.code == KeyCode::Esc ||
                        (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
                    ) { return Ok(Outcome::Cancelled); }
                }
                _ = tick.tick() => {
                    terminal.draw(|frame| {
                        Paragraph::new("Checking saved model bindings and current prices. No model requests sent.\nEsc / Ctrl+C: leave without changing the roster [recommended]")
                            .wrap(Wrap { trim: false })
                            .block(Block::bordered().title("Roster retirement review"))
                            .render(frame.area(), frame.buffer_mut());
                    }).map_err(|e| e.to_string())?;
                }
            }
        }
    };
    let mut chooser = RetirementChooser::new(config, inventory, minimum_seats);
    loop {
        if chooser.complete() {
            return Ok(Outcome::Ready);
        }
        terminal
            .draw(|frame| chooser.render(frame.area(), frame.buffer_mut()))
            .map_err(|e| e.to_string())?;
        let event = tokio::select! {
            _ = signals.wait() => return Ok(Outcome::Cancelled),
            event = input.next() => event?,
        };
        let Event::Key(key) = event else {
            continue;
        };
        match chooser.key(key) {
            Action::None => (),
            Action::Cancel => return Ok(Outcome::Cancelled),
            Action::Confirm(decision) => {
                chooser.notice = Some(if matches!(&decision, Decision::Keep) {
                    "Running the explicitly approved proof within the displayed limit. Esc leaves after accounting settles.".into()
                } else {
                    "Saving the roster choice. No model requests sent.".into()
                });
                terminal
                    .draw(|frame| chooser.render(frame.area(), frame.buffer_mut()))
                    .map_err(|e| e.to_string())?;
                // Continue receiving cancellation while proof/accounting is in flight.
                // Never drop that future: the backend must settle every admitted call.
                let busy = chooser.clone();
                let cancelled = AtomicBool::new(false);
                let result = {
                    let operation = chooser.confirm_cancellable(decision, backend, &cancelled);
                    tokio::pin!(operation);
                    let mut disconnected = false;
                    let mut signalled = false;
                    let mut input_batch = 0usize;
                    let mut redraw = tokio::time::interval(std::time::Duration::from_millis(50));
                    loop {
                        tokio::select! {
                            biased;
                            _ = signals.wait(), if !signalled => { signalled = true; cancelled.store(true, Ordering::Release); }
                            event = input.next(), if !disconnected && input_batch < crate::event_loop::INPUT_BATCH => {
                                input_batch += 1;
                                match event {
                                    Ok(Event::Key(key)) if key.kind == KeyEventKind::Press && (
                                        key.code == KeyCode::Esc ||
                                        (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
                                    ) => cancelled.store(true, Ordering::Release),
                                    Err(_) => { disconnected = true; cancelled.store(true, Ordering::Release); }
                                    _ => (), // Keys entered for the busy screen cannot choose a later model.
                                }
                            }
                            result = &mut operation => break result,
                            _ = redraw.tick() => {
                                input_batch = 0;
                                // Finish the accounted operation even if the terminal disappears.
                                if terminal.draw(|frame| busy.render(frame.area(), frame.buffer_mut())).is_err() {
                                    cancelled.store(true, Ordering::Release);
                                }
                            }
                        }
                    }
                };
                match result {
                    Ok(()) => *config = chooser.config().clone(),
                    Err(error) => {
                        chooser.notice = Some(format!("{error} Retry or Esc to go back."))
                    }
                }
                if cancelled.load(Ordering::Acquire) {
                    return Ok(Outcome::Cancelled);
                }
            }
        }
    }
}

/// Saved-room entry hook. Host implementations opt in before `open` can ping.
pub struct PreparedRetirement {
    pub config: SquadConfig,
    pub backend: std::sync::Arc<dyn RetirementBackend>,
    pub minimum_seats: usize,
}
/// Open only the reviewed destination; cancellation leaves the current room alone.
pub async fn open_session<B: ratatui::backend::Backend>(
    navigation: &dyn crate::session_picker::SessionNavigation,
    id: &str,
    terminal: &mut ratatui::Terminal<B>,
    input: &mut tokio::sync::mpsc::Receiver<std::io::Result<Event>>,
) -> crate::session_picker::OpenSession {
    let Some(mut prepared) = navigation.retirement_review(id).await? else {
        return navigation.open(id).await;
    };
    match review(&mut prepared.config, prepared.backend.as_ref(), prepared.minimum_seats, terminal, input).await? {
        Outcome::Ready => navigation.open_reviewed(id, prepared.config).await,
        Outcome::Cancelled => Err("Retirement review left. Confirmed choices remain saved; unconfirmed bindings are unchanged. Current room and draft stay open.".into()),
    }
}
