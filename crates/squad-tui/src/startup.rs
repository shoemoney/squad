//! Immediate startup presentation. This owns input until the room is ready;
//! the regular TUI then takes the same terminal without a blank transition.
use crate::terminal::TerminalGuard;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{Terminal, backend::CrosstermBackend, layout::Rect, text::Line, widgets::Paragraph};
use squad_protocol::config::SquadConfig;
use std::{
    future::Future,
    io,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedReceiver;

pub type StartupTerminal = Terminal<CrosstermBackend<crate::terminal::TerminalOutput>>;

#[derive(Clone, Debug)]
pub struct SeatProgress {
    pub nick: String,
    pub free: bool,
    pub result: Result<String, String>,
}

struct StartupSeat {
    nick: String,
    configured: String,
    result: Option<Result<String, String>>,
}

pub struct StartupScreen {
    notice: Option<String>,
    seats: Vec<StartupSeat>,
    free: Vec<String>,
    catalog_status: Option<String>,
}
impl StartupScreen {
    pub fn new(config: &SquadConfig) -> Self {
        Self {
            notice: None,
            free: Vec::new(),
            catalog_status: None,
            seats: config
                .agents
                .iter()
                .map(|a| StartupSeat {
                    nick: a.nick.to_string(),
                    configured: a.model.clone(),
                    result: None,
                })
                .chain(std::iter::once(StartupSeat {
                    nick: "judge".into(),
                    configured: config.judge.model.clone(),
                    result: None,
                }))
                .collect(),
        }
    }
    /// Integration seam for the independently supplied catalog status.
    pub fn set_catalog_status(&mut self, status: Option<String>) {
        self.catalog_status = status;
    }
    pub fn update(&mut self, progress: SeatProgress) {
        if progress.free && !self.free.contains(&progress.nick) {
            self.free.push(progress.nick.clone());
        }
        if let Some(seat) = self
            .seats
            .iter_mut()
            .find(|seat| seat.nick == progress.nick)
        {
            seat.result = Some(progress.result);
        }
    }
    pub fn render(&self, area: Rect, buffer: &mut ratatui::buffer::Buffer, elapsed: Duration) {
        use ratatui::widgets::Widget;
        if let Some(notice) = &self.notice {
            Paragraph::new(format!("{notice}\nEnter to continue · Ctrl+C to quit"))
                .wrap(ratatui::widgets::Wrap { trim: false })
                .render(area, buffer);
            return;
        }
        let mode = if usize::from(area.height) >= self.seats.len() + 12 {
            squad_core::banner::BannerMode::Compact
        } else {
            squad_core::banner::BannerMode::Off
        };
        let banner = squad_core::banner::render("SQUAD", usize::from(area.width), mode);
        let mut lines: Vec<Line<'_>> = banner.lines.into_iter().map(Line::from).collect();
        lines.extend([
            Line::from(""),
            Line::from(format!(
                " Resolving {} models…  {:.1}s",
                self.seats.len(),
                elapsed.as_secs_f32()
            )),
            Line::from(""),
        ]);
        // Catalog status slot: no row is rendered when no status was supplied.
        if let Some(status) = &self.catalog_status {
            lines.push(Line::from(status.clone()));
        }
        for StartupSeat {
            nick,
            configured,
            result,
        } in &self.seats
        {
            lines.push(Line::from(match result {
                Some(Ok(slug)) if slug.starts_with("waiting") => format!(" ⏳ {nick} → {slug}"),
                Some(Ok(slug)) => format!(" ✓ {nick} → {slug}"),
                Some(Err(reason)) => {
                    // Provider diagnostics contain no response text; keep the
                    // checklist readable even when the full reason is long.
                    let short: String = reason.chars().take(72).collect();
                    format!(" ✗ {nick} → {short}")
                }
                None => format!(" ⏳ {nick} → {configured}"),
            }));
        }
        if !self.free.is_empty() {
            lines.push(Line::from(squad_core::ping::FREE_NOTICE));
        }
        let content = Rect {
            height: area.height.saturating_sub(1),
            ..area
        };
        Paragraph::new(lines).render(content, buffer);
        if area.height > 0 {
            Paragraph::new(" Ctrl+C to quit · ? help")
                .render(Rect::new(area.x, area.bottom() - 1, area.width, 1), buffer);
        }
    }
}

/// Terminal ownership begins synchronously, before the async worker pool and
/// before polling the room-opening future.
pub struct StartupSession {
    guard: TerminalGuard,
    terminal: StartupTerminal,
    screen: StartupScreen,
    started: Instant,
}
impl StartupSession {
    /// Optional catalog status, supplied before handing the session to `wait`.
    pub fn set_catalog_status(&mut self, status: Option<String>) {
        self.screen.set_catalog_status(status);
    }
    /// Keep startup input and signal handling active during discovery as well as room opening.
    pub async fn wait_catalog<T>(
        &mut self,
        load: impl Future<Output = T>,
    ) -> io::Result<Option<T>> {
        tokio::pin!(load);
        let mut signals = crate::event_loop::ExitSignals::install();
        let mut tick = tokio::time::interval(Duration::from_millis(25));
        loop {
            tokio::select! {
                signal = signals.wait() => return Err(io::Error::new(io::ErrorKind::Interrupted, Interrupted(signal))),
                _ = tick.tick() => {
                    if crate::terminal::input_disconnected() {
                        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "terminal input disconnected"));
                    }
                    for _ in 0..32 {
                        if !event::poll(Duration::ZERO)? { break; }
                        for input in self.guard.filter_event(event::read()?) {
                            if let Event::Key(key) = input && key.kind != KeyEventKind::Release {
                                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                                    return Ok(None);
                                }
                                // Enter belongs to the visible upgrade notice even when
                                // discovery has not completed yet.
                                if key.code == KeyCode::Enter && self.screen.notice.is_some() {
                                    self.screen.notice = None;
                                    self.redraw()?;
                                }
                            }
                        }
                    }
                }
                result = &mut load => return Ok(Some(result)),
            }
        }
    }
    pub fn redraw(&mut self) -> io::Result<()> {
        self.terminal.draw(|frame| {
            self.screen
                .render(frame.area(), frame.buffer_mut(), self.started.elapsed())
        })?;
        Ok(())
    }
    pub fn begin(config: &SquadConfig) -> io::Result<Self> {
        Self::begin_with_notice(config, None)
    }
    pub fn begin_with_notice(config: &SquadConfig, notice: Option<String>) -> io::Result<Self> {
        let mut guard = TerminalGuard::enter_startup()?;
        let mut terminal = Terminal::new(CrosstermBackend::new(crate::terminal::TerminalOutput))?;
        let mut screen = StartupScreen::new(config);
        screen.notice = notice;
        let started = Instant::now();
        terminal
            .draw(|frame| screen.render(frame.area(), frame.buffer_mut(), started.elapsed()))?;
        // After the first frame: a silent terminal costs a short wait, not a blank screen.
        guard.detect_background();
        Ok(Self {
            guard,
            terminal,
            screen,
            started,
        })
    }
}

/// Carries the conventional exit status back to the CLI so its startup
/// allocation can be dropped before the process exits.
#[derive(Debug)]
pub struct Interrupted(pub i32);
impl std::fmt::Display for Interrupted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "startup interrupted by signal {}", self.0)
    }
}
impl std::error::Error for Interrupted {}

/// Draw before polling `opening`, including its synchronous DB initialization.
/// Dropping the future on interrupt cancels in-flight HTTP requests; admitted
/// attempts remain unknown in the existing durable accounting ledger.
pub async fn wait<T>(
    session: StartupSession,
    opening: impl Future<Output = T>,
    mut progress: UnboundedReceiver<SeatProgress>,
) -> io::Result<Option<(T, TerminalGuard, StartupTerminal)>> {
    let StartupSession {
        mut guard,
        mut terminal,
        mut screen,
        started,
    } = session;
    tokio::pin!(opening);
    let mut tick = tokio::time::interval(Duration::from_millis(30));
    let mut signals = crate::event_loop::ExitSignals::install();
    let mut progress_open = true;
    let mut help: Option<crate::widgets::help::HelpState> = None;
    loop {
        tokio::select! {
            biased;
            _ = tick.tick() => {
                for _ in 0..32 {
                    if crate::terminal::input_disconnected() {
                        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "terminal input disconnected"));
                    }
                    if !event::poll(Duration::ZERO)? { break; }
                    for event in guard.filter_event(event::read()?) {
                    if let Event::Key(key) = event && key.kind != KeyEventKind::Release {
                        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) { return Ok(None); }
                        if screen.notice.is_some() && key.code == KeyCode::Enter { screen.notice = None; }
                        if let Some(state) = &mut help { if state.key(&key) { help = None; } }
                        else if crate::help::bindings::matches(&key, crate::help::bindings::Action::Help) { help = Some(crate::widgets::help::HelpState::new(crate::help::HelpContext::Startup)); }
                    }
                    }
                }
                terminal.draw(|frame| {
                    screen.render(frame.area(), frame.buffer_mut(), started.elapsed());
                    if let Some(help) = &help { crate::widgets::help::render(help, frame.area(), frame.buffer_mut()); }
                })?;
            }
            update = progress.recv(), if progress_open => {
                match update { Some(update) => screen.update(update), None => progress_open = false }
                terminal.draw(|frame| {
                    screen.render(frame.area(), frame.buffer_mut(), started.elapsed());
                    if let Some(help) = &help { crate::widgets::help::render(help, frame.area(), frame.buffer_mut()); }
                })?;
            }
            signal = signals.wait() => { return Err(io::Error::new(io::ErrorKind::Interrupted, Interrupted(signal))); },
            result = &mut opening, if screen.notice.is_none() => {
                while let Ok(update) = progress.try_recv() { screen.update(update); }
                terminal.draw(|frame| screen.render(frame.area(),frame.buffer_mut(),started.elapsed()))?;
                tokio::time::sleep(Duration::from_millis(750)).await;
                return Ok(Some((result, guard, terminal)));
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_checklist() {
        let mut screen = StartupScreen {
            notice: None,
            free: vec![],
            catalog_status: None,
            seats: vec![
                StartupSeat {
                    nick: "claude".into(),
                    configured: "~anthropic/latest".into(),
                    result: None,
                },
                StartupSeat {
                    nick: "openai".into(),
                    configured: "~openai/latest".into(),
                    result: None,
                },
                StartupSeat {
                    nick: "judge".into(),
                    configured: "~fixture/judge".into(),
                    result: None,
                },
            ],
        };
        screen.update(SeatProgress {
            free: false,
            nick: "openai".into(),
            result: Ok("openai/resolved".into()),
        });
        screen.update(SeatProgress {
            free: false,
            nick: "judge".into(),
            result: Err("Probe dispatch refused".into()),
        });
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(90, 18)).unwrap();
        terminal
            .draw(|frame| {
                screen.render(
                    frame.area(),
                    frame.buffer_mut(),
                    Duration::from_millis(1250),
                )
            })
            .unwrap();
        insta::assert_snapshot!(terminal.backend());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    Retry,
    Continue,
    Quit,
}

pub fn render_ping_failure(
    report: &squad_core::ping::PingReport,
    area: Rect,
    buffer: &mut ratatui::buffer::Buffer,
) {
    use ratatui::widgets::{Widget, Wrap};
    let mut lines = vec![Line::from(" Model check needs attention"), Line::from("")];
    if let Some(notice) = &report.notice {
        lines.push(Line::from(notice.clone()));
    }
    for model in &report.models {
        let line = format!(" {} {}", if model.ok { "✓" } else { "✗" }, model.line());
        lines.push(Line::from(
            line.chars()
                .take(usize::from(area.width))
                .collect::<String>(),
        ));
    }
    lines.push(Line::from(""));
    if report.can_continue() {
        lines.push(Line::from(
            " c Continue without failed members (rate limits may be temporary)",
        ));
    } else {
        lines.push(Line::from(
            " Need at least 1 working member and 1 working judge. Retry or quit.",
        ));
    }
    lines.push(Line::from(" r Retry check · q Quit · ? Help"));
    lines.push(Line::from(
        " To change models or keys after quitting: squad setup",
    ));
    Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .render(area, buffer);
}

pub fn render_ping_help(area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Clear, Widget};
    Clear.render(area, buffer);
    Paragraph::new(" Retry after waiting for a rate limit; replace retired models in your env file.\n Continue explicitly removes failed members for this session only.\n A working judge and at least one member are required.\n Free models are limited and unreliable; /ping rechecks in the room.\n ? / F1 / Esc Close help · q Quit").wrap(ratatui::widgets::Wrap { trim: false }).render(area,buffer);
}

pub fn render_scan_help(area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Clear, Widget, Wrap};
    Clear.render(area, buffer);
    Paragraph::new(" Model scan help\n\n Models resolve and answer a short check before selection.\n Free checks use provider quota; paid checks require consent.\n Failed checks can be retried in the picker. Nothing is saved yet.\n\n ? / F1 / Esc Close help · q / Ctrl+C Quit setup")
        .wrap(Wrap { trim: false }).render(area, buffer);
}

pub async fn recover(
    report: &squad_core::ping::PingReport,
    mut guard: TerminalGuard,
    mut terminal: StartupTerminal,
    config: &SquadConfig,
) -> io::Result<(Recovery, StartupSession)> {
    let mut help = false;
    loop {
        terminal.draw(|frame| {
            if !help {
                render_ping_failure(report, frame.area(), frame.buffer_mut());
            }
            if help {
                render_ping_help(frame.area(), frame.buffer_mut());
            }
        })?;
        tokio::time::sleep(Duration::from_millis(30)).await;
        if !event::poll(Duration::ZERO)? {
            continue;
        }
        for event in guard.filter_event(event::read()?) {
            if let Event::Key(key) = event
                && key.kind != KeyEventKind::Release
            {
                match key.code {
                    KeyCode::Char('q') => (),
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok((
                            Recovery::Quit,
                            StartupSession {
                                guard,
                                terminal,
                                screen: StartupScreen::new(config),
                                started: Instant::now(),
                            },
                        ));
                    }
                    KeyCode::Esc if help => {
                        help = false;
                        continue;
                    }
                    KeyCode::Char('?') | KeyCode::F(1) => {
                        help = !help;
                        continue;
                    }
                    KeyCode::Char('r') if !help => {
                        return Ok((
                            Recovery::Retry,
                            StartupSession {
                                guard,
                                terminal,
                                screen: StartupScreen::new(config),
                                started: Instant::now(),
                            },
                        ));
                    }
                    KeyCode::Char('c') if !help && report.can_continue() => {
                        return Ok((
                            Recovery::Continue,
                            StartupSession {
                                guard,
                                terminal,
                                screen: StartupScreen::new(config),
                                started: Instant::now(),
                            },
                        ));
                    }
                    _ => continue,
                }
                return Ok((
                    Recovery::Quit,
                    StartupSession {
                        guard,
                        terminal,
                        screen: StartupScreen::new(config),
                        started: Instant::now(),
                    },
                ));
            }
        }
    }
}
