//! Immediate startup presentation. This owns input until the room is ready;
//! the regular TUI then takes the same terminal without a blank transition.
use crate::terminal::TerminalGuard;
use crate::theme::Theme;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    Terminal,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
};
use squad_protocol::config::SquadConfig;
use std::{
    future::Future,
    io,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedReceiver;
use unicode_width::UnicodeWidthStr;

pub type StartupTerminal = Terminal<crate::terminal::FrameBackend<crate::terminal::TerminalOutput>>;

#[derive(Clone, Debug)]
pub struct SeatProgress {
    pub nick: String,
    pub free: bool,
    pub result: Result<String, String>,
}

struct StartupSeat {
    nick: String,
    result: Option<Result<String, String>>,
}

/// Where the key was saved, handed from setup to the screens that follow it, once.
static SAVED_TO: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// A path with the home directory written as `~`, so the line stays short and recognisable.
pub fn tidy_path(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() && text.starts_with(&format!("{home}/")) => {
            format!("~{}", &text[home.len()..])
        }
        _ => text,
    }
}

/// Wrap at directory separators; mark oversized components without splitting
/// graphemes or allowing path control characters into terminal output.
pub fn wrap_path(path: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let path = crate::markdown::sanitize(path).replace(['\n', '\t'], " ");
    let mut lines = vec![String::new()];
    for part in path.split_inclusive('/') {
        let part = shorten_middle(part, width);
        if crate::text::display_width(lines.last().unwrap())
            .saturating_add(crate::text::display_width(&part))
            > width
            && !lines.last().unwrap().is_empty()
        {
            lines.push(String::new());
        }
        lines.last_mut().unwrap().push_str(&part);
    }
    lines.join("\n")
}
/// The one line that says the key was saved, where, and who can read it.
pub fn saved_line(path: &std::path::Path) -> String {
    let who = if cfg!(unix) {
        ". Only you can read it"
    } else {
        ""
    };
    format!(
        "Key and members saved to: {} · {}",
        path_line(path, 48),
        who.trim_start_matches(". ")
    )
}

/// Setup calls this once after it writes the file; the next screens show the line once.
pub fn announce_saved(path: &std::path::Path) {
    if let Ok(mut slot) = SAVED_TO.lock() {
        *slot = Some(saved_line(path));
    }
}

/// The pending "saved" line without consuming it; the room takes it later.
pub fn peek_saved_line() -> Option<String> {
    SAVED_TO.lock().ok().and_then(|slot| slot.clone())
}

/// Takes the pending "saved" line, so it appears once.
pub fn take_saved_line() -> Option<String> {
    SAVED_TO.lock().ok().and_then(|mut slot| slot.take())
}

pub struct StartupScreen {
    notice: Option<String>,
    input_refused: bool,
    seats: Vec<StartupSeat>,
    free: Vec<String>,
    catalog_status: Option<String>,
    saved: Option<String>,
    /// Drawn as step 2 of the first-run setup rather than as a room opening.
    setup: bool,
    theme: Theme,
    judge_model: String,
}
impl StartupScreen {
    pub fn help(&self) -> crate::widgets::help::HelpState {
        let mut help =
            crate::widgets::help::HelpState::read_only(crate::help::HelpContext::ModelScan);
        let mut lines = vec![if self.setup {
            "Setup scan: wait for the results, or Ctrl+C to quit. Esc/q outside help also quits setup.".to_owned()
        } else {
            "Opening the room: wait for the checks, or Ctrl+C to quit.".to_owned()
        }];
        if let Some(status) = &self.catalog_status {
            lines.push(crate::markdown::sanitize(status));
        }
        for seat in &self.seats {
            let status = match &seat.result {
                None => "waiting for this check".into(),
                Some(Ok(result)) | Some(Err(result)) => crate::markdown::sanitize(result),
            };
            lines.push(format!("{}: {status}", seat.nick));
        }
        help.notice = Some(lines.join("\n"));
        help
    }

    pub fn new(config: &SquadConfig) -> Self {
        Self {
            notice: None,
            input_refused: false,
            free: Vec::new(),
            catalog_status: None,
            saved: peek_saved_line(),
            setup: false,
            judge_model: config.judge.model.clone(),
            theme: crate::wizard::setup_theme(None),
            seats: config
                .agents
                .iter()
                .map(|a| StartupSeat {
                    nick: a.nick.to_string(),
                    result: None,
                })
                .chain(std::iter::once(StartupSeat {
                    nick: "judge".into(),
                    result: None,
                }))
                .collect(),
        }
    }
    /// Setup's own check of the models, shown as step 2 of 3.
    pub fn for_setup(config: &SquadConfig) -> Self {
        let mut screen = Self::new(config);
        screen.setup = true;
        screen.saved = None;
        screen
    }
    /// The terminal's own answer about its background can change the palette.
    pub fn set_background(&mut self, background: Option<crate::fx::Background>) {
        self.theme = crate::wizard::setup_theme(background);
    }
    /// Integration seam for the independently supplied catalog status.
    pub fn set_catalog_status(&mut self, status: Option<String>) {
        self.catalog_status = status;
    }
    pub fn update(&mut self, progress: SeatProgress) {
        if progress.free {
            if !self.free.contains(&progress.nick) {
                self.free.push(progress.nick.clone());
            }
        } else {
            self.free.retain(|nick| nick != &progress.nick);
        }
        if let Some(seat) = self
            .seats
            .iter_mut()
            .find(|seat| seat.nick == progress.nick)
        {
            seat.result = Some(progress.result);
        }
    }
    fn answered(&self) -> usize {
        self.seats
            .iter()
            .filter(|s| {
                matches!(&s.result, Some(Ok(slug)) if !slug.starts_with("waiting"))
                    || matches!(&s.result, Some(Err(_)))
            })
            .count()
    }
    pub fn render(&self, area: Rect, buffer: &mut ratatui::buffer::Buffer, elapsed: Duration) {
        use ratatui::widgets::Widget;
        if let Some(notice) = &self.notice {
            Paragraph::new(format!("{notice}\nEnter to continue · Ctrl+C to quit"))
                .wrap(ratatui::widgets::Wrap { trim: false })
                .render(area, buffer);
            return;
        }
        let theme = &self.theme;
        let footer: &[(&str, &str)] = if self.setup {
            &[("Esc", "Back"), ("?", "Help")]
        } else {
            &[("Ctrl+C", "Quit"), ("?", "Help")]
        };
        let body = crate::wizard::frame(
            theme,
            area,
            buffer,
            if self.setup {
                "Squad setup · 2 of 3 · Checking which models answer"
            } else {
                "Squad · Opening your room"
            },
            footer,
        );
        let width = usize::from(body.width);
        let status_lines: Vec<Line<'static>> = self
            .saved
            .iter()
            .filter(|_| !self.setup)
            .map(|saved| {
                Line::from(vec![
                    Span::styled("✓ ", theme.success()),
                    Span::raw(saved.clone()),
                ])
            })
            .chain(self.catalog_status.iter().flat_map(|status| {
                let trouble = status.starts_with("Could not")
                    || status.starts_with("The downloaded")
                    || status.starts_with("Model list is too large");
                let style = if trouble {
                    theme.warning()
                } else {
                    theme.quiet_chrome()
                };
                status
                    .lines()
                    .map(|line| Line::styled(line.to_owned(), style))
                    .collect::<Vec<_>>()
            }))
            .collect();
        let status_height: usize = status_lines
            .iter()
            .map(|l| {
                Paragraph::new(l.clone())
                    .wrap(ratatui::widgets::Wrap { trim: false })
                    .line_count(body.width)
                    .max(1)
            })
            .sum();
        let free_line = usize::from(!self.free.is_empty());
        // The frame title is the header throughout setup, regardless of list height.
        let mut lines: Vec<Line<'_>> = Vec::new();
        let done = self.answered();
        lines.push(Line::from(vec![
            Span::styled(
                if self.setup {
                    "Asking each model for a one-word reply…"
                } else {
                    "Checking that each model answers…"
                },
                theme.chrome(),
            ),
            Span::styled(
                format!(
                    "  {done} of {} · {:.1}s",
                    self.seats.len(),
                    elapsed.as_secs_f32()
                ),
                theme.quiet_chrome(),
            ),
        ]));
        if self.input_refused {
            lines.push(Line::styled(
                "Room is still opening. Wait, then press p or b to choose a task.",
                theme.warning(),
            ));
        }
        lines.push(Line::from(""));
        let head = lines.len() as u16;
        Paragraph::new(lines).render(body, buffer);
        let mut y = body.y + head;
        for line in status_lines {
            let h = Paragraph::new(line.clone())
                .wrap(ratatui::widgets::Wrap { trim: false })
                .line_count(body.width)
                .max(1) as u16;
            if y + h > body.bottom() {
                break;
            }
            Paragraph::new(line)
                .wrap(ratatui::widgets::Wrap { trim: false })
                .render(Rect::new(body.x, y, body.width, h), buffer);
            y += h;
        }
        if status_height > 0 {
            y += 1;
        }
        let judge_name = squad_protocol::roster::picker_candidates()
            .iter()
            .find(|c| c.id == self.judge_model)
            .map_or_else(|| "judge".to_owned(), |c| format!("judge ({})", c.nick));
        let nick_width = 14.max(judge_name.width());
        let mut rows = Vec::new();
        for (slot, StartupSeat { nick, result }) in self.seats.iter().enumerate() {
            let free = self.free.contains(nick);
            let room = width.saturating_sub(6 + nick_width + 1 + 4 + 1 + 2);
            let (mark, mark_style, text, text_style) = match result {
                Some(Ok(slug)) if slug.starts_with("waiting") => (
                    "·",
                    theme.quiet_chrome(),
                    "waiting for an answer".to_owned(),
                    theme.quiet_chrome(),
                ),
                Some(Ok(slug)) => {
                    let said = slug.trim_end_matches(" [free]");
                    let said = if said.contains('/') { "answered" } else { said };
                    let said = said
                        .strip_prefix("ok")
                        .map_or_else(|| said.to_owned(), |rest| format!("answered{rest}"));
                    ("✓", theme.success(), said, Style::default())
                }
                Some(Err(reason)) => {
                    // Use the same classifier as the finished report, without displaying raw payloads.
                    let kind = squad_core::ping::FailureKind::from_detail(reason);
                    let said = if kind == squad_core::ping::FailureKind::Other
                        && reason.starts_with("OpenRouter gave no reason")
                    {
                        reason
                            .split(';')
                            .next()
                            .unwrap_or("OpenRouter gave no reason")
                            .to_owned()
                    } else {
                        kind.short().to_owned()
                    };
                    ("✗", theme.error(), said, theme.error())
                }
                None => (
                    "·",
                    theme.quiet_chrome(),
                    "waiting for an answer".to_owned(),
                    theme.quiet_chrome(),
                ),
            };
            let badge = if free || matches!(result, Some(Ok(_))) {
                crate::wizard::free_badge(theme, free)
            } else {
                Span::raw("    ")
            };
            rows.push(Line::from(vec![
                Span::raw("  [ ] "),
                Span::styled(
                    format!(
                        "{:nick_width$} ",
                        fit_nick(
                            &if nick == "judge" {
                                judge_name.clone()
                            } else {
                                nick.clone()
                            },
                            nick_width
                        )
                    ),
                    theme.author(nick, slot),
                ),
                badge,
                Span::raw(" "),
                Span::styled(format!("{mark} "), mark_style),
                Span::styled(clip(&text, room), text_style),
            ]));
        }
        let avail = usize::from(body.bottom().saturating_sub(y)).saturating_sub(free_line);
        for (i, row) in rows.into_iter().take(avail).enumerate() {
            Paragraph::new(row).render(Rect::new(body.x, y + i as u16, body.width, 1), buffer);
        }
        if free_line == 1 {
            let at = (y + self.seats.len() as u16).min(body.bottom().saturating_sub(1));
            Paragraph::new("Free models cost nothing. They may be busy or unavailable.")
                .style(theme.quiet_chrome())
                .render(Rect::new(body.x, at, body.width, 1), buffer);
        }
    }
}

/// Cut to `width` columns with an ellipsis; only ever used on identifiers.
fn clip(text: &str, width: usize) -> String {
    crate::text::help_prefix(text, width)
}

fn fit_nick(nick: &str, width: usize) -> String {
    crate::text::help_prefix(nick, width)
}

/// Terminal ownership begins synchronously, before the async worker pool and
/// before polling the room-opening future.
static HANDOFF: std::sync::Mutex<Option<(TerminalGuard, StartupTerminal)>> =
    std::sync::Mutex::new(None);

/// Move setup's live terminal into startup without leaving the alternate screen.
pub fn handoff(guard: TerminalGuard, terminal: StartupTerminal) {
    *HANDOFF.lock().unwrap_or_else(|e| e.into_inner()) = Some((guard, terminal));
}

/// Restore setup ownership if configuration or room allocation fails before startup.
pub fn discard_handoff() {
    let pending = HANDOFF.lock().unwrap_or_else(|e| e.into_inner()).take();
    drop(pending);
}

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
        let pending = HANDOFF.lock().unwrap_or_else(|e| e.into_inner()).take();
        let (mut guard, mut terminal) = match pending {
            Some(session) => session,
            None => (
                TerminalGuard::enter_startup()?,
                Terminal::new(crate::terminal::FrameBackend::new(
                    crate::terminal::TerminalOutput::default(),
                ))?,
            ),
        };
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
    let mut background = None;
    let mut completed = None;
    loop {
        if help.is_none()
            && !event::poll(Duration::ZERO)?
            && let Some(result) = completed.take()
        {
            return Ok(Some((result, guard, terminal)));
        }
        if guard.capabilities().background != background {
            background = guard.capabilities().background;
            screen.set_background(background);
        }
        tokio::select! {
            biased;
            _ = tick.tick() => {
                for _ in 0..32 {
                    if crate::terminal::input_disconnected() {
                        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "terminal input disconnected"));
                    }
                    if !event::poll(Duration::ZERO)? { break; }
                    for event in guard.filter_event(event::read()?) {
                    if let Event::Paste(text) = &event {
                        if let Some(help) = &mut help { help.paste(text); }
                        else if !screen.setup && screen.notice.is_none() { screen.input_refused = true; }
                        continue;
                    }
                    if let Event::Key(key) = event && key.kind != KeyEventKind::Release {
                        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) { return Ok(None); }
                        if help.is_none() && screen.notice.is_some() && key.code == KeyCode::Enter { screen.notice = None; continue; }
                        if let Some(state) = &mut help { if state.key(&key) { help = None; } }
                        else if crate::help::bindings::matches(&key, crate::help::bindings::Action::Help) { help = Some(screen.help()); }
                        else if !screen.setup && screen.notice.is_none() && matches!(key.code, KeyCode::Char(_) | KeyCode::Enter | KeyCode::Backspace) { screen.input_refused = true; }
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
            result = &mut opening, if screen.notice.is_none() && completed.is_none() => {
                while let Ok(update) = progress.try_recv() { screen.update(update); }
                if let Some(help) = &mut help {
                    help.set_origin_notice("Startup checks finished. Close help to return to the room or its recovery options.".into());
                    completed = Some(result);
                } else {
                    terminal.draw(|frame| screen.render(frame.area(),frame.buffer_mut(),started.elapsed()))?;
                    // Drain already queued startup input before handing the terminal
                    // to the task composer; early text must never spill into it.
                    completed = Some(result);
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_under_home_retains_the_complete_saved_filename() {
        let temp = std::path::Path::new(if cfg!(windows) {
            r"C:\Users\fixture\very-long-temporary-root"
        } else {
            "/home/fixture/very-long-temporary-root"
        });
        let path = temp.join("private-run/write-a-launch-plan-partial-1.md");
        let tidy = "~/very-long-temporary-root/private-run/write-a-launch-plan-partial-1.md";
        assert_eq!(
            path_line_with_temp(&path, 40, tidy, temp),
            "write-a-launch-plan-partial-1.md"
        );
    }

    #[test]
    fn free_slug_has_no_tier_until_resolved_and_request_fee_is_paid() {
        let root = tempfile::tempdir().unwrap();
        let options = squad_protocol::config::LoadOptions {
            env_file: Some("/dev/null".into()),
            working_dir: root.path().into(),
            config_dir: None,
            data_dir: Some(root.path().into()),
            default_data_dir: root.path().into(),
        };
        let mut config = SquadConfig::load_with_env(
            &options,
            &std::collections::BTreeMap::from([("OPENROUTER_API_KEY".into(), "synthetic".into())]),
        )
        .unwrap();
        config.agents.truncate(1);
        config.agents[0].model = "vendor/model:free".into();
        let nick = config.agents[0].nick.to_string();
        let mut screen = StartupScreen::new(&config);
        let mut buffer = ratatui::buffer::Buffer::empty(Rect::new(0, 0, 80, 24));
        screen.render(buffer.area, &mut buffer, Duration::ZERO);
        let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(!text.contains("FREE") && !text.contains("PAID"), "{text}");
        let free = squad_protocol::pricing_is_free(
            &serde_json::json!({"prompt":"0", "completion":"0", "request":"0.01"}),
        );
        assert!(!free);
        screen.update(SeatProgress {
            nick,
            free,
            result: Ok("answered".into()),
        });
        buffer.reset();
        screen.render(buffer.area, &mut buffer, Duration::ZERO);
        let text: String = buffer.content.iter().map(|c| c.symbol()).collect();
        assert!(text.contains("PAID") && !text.contains("FREE"), "{text}");
    }

    #[test]
    fn startup_checklist() {
        let mut screen = StartupScreen {
            notice: None,
            input_refused: false,
            free: vec![],
            catalog_status: None,
            saved: None,
            setup: false,
            judge_model: String::new(),
            theme: crate::wizard::setup_theme(None),
            seats: vec![
                StartupSeat {
                    nick: "claude".into(),
                    result: None,
                },
                StartupSeat {
                    nick: "openai".into(),
                    result: None,
                },
                StartupSeat {
                    nick: "judge".into(),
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

    #[test]
    fn startup_screen_draws_in_any_size_and_marks_free_and_failed_seats() {
        let mut screen = StartupScreen {
            notice: None,
            input_refused: false,
            free: vec![],
            catalog_status: Some(
                "Cannot fetch model list; using shipped list. Models may have changed.".into(),
            ),
            saved: Some(
                "Key and members saved to ~/.config/squad/.env. Only you can read it.".into(),
            ),
            setup: true,
            judge_model: String::new(),
            theme: crate::wizard::setup_theme(None),
            seats: ["ernie", "super", "judge"]
                .into_iter()
                .map(|nick| StartupSeat {
                    nick: nick.into(),
                    result: None,
                })
                .collect(),
        };
        screen.update(SeatProgress {
            free: true,
            nick: "ernie".into(),
            result: Ok("ok (12 ms) [free]".into()),
        });
        screen.update(SeatProgress {
            free: true,
            nick: "super".into(),
            result: Err("not found; OpenRouter has no model with this name".into()),
        });
        for (width, height) in [(1, 1), (12, 4), (30, 10), (80, 24), (140, 42)] {
            let mut terminal =
                Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| {
                    screen.render(frame.area(), frame.buffer_mut(), Duration::from_millis(300))
                })
                .unwrap();
        }
        let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| screen.render(frame.area(), frame.buffer_mut(), Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        for needle in [
            "2 of 3",
            "ernie",
            "FREE ✓ answered (12 ms)",
            "answered (12 ms)",
            "super",
            "FREE ✗ not found",
            "not found",
            "waiting",
            "Cannot fetch model list",
        ] {
            assert!(text.contains(needle), "{needle}: {text}");
        }
        // Setup's own screen never claims a save that has not happened yet.
        assert!(!text.contains("saved to"));
        // Resolved prices replace a free hint, including a later paid result.
        screen.update(SeatProgress {
            free: false,
            nick: "ernie".into(),
            result: Ok("ok (12 ms)".into()),
        });
        terminal
            .draw(|frame| screen.render(frame.area(), frame.buffer_mut(), Duration::ZERO))
            .unwrap();
        let row = terminal
            .backend()
            .buffer()
            .content
            .chunks(80)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .find(|row| row.contains("ernie"))
            .unwrap();
        assert!(row.contains("PAID ✓ answered"), "{row}");
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    Retry,
    Continue,
    ChooseModels,
    Quit,
    Interrupted,
}

pub fn render_ping_failure(
    report: &squad_core::ping::PingReport,
    area: Rect,
    buffer: &mut ratatui::buffer::Buffer,
) {
    render_ping_failure_themed(&crate::wizard::setup_theme(None), report, area, buffer);
}

/// Which models answered and which did not, each failure in its own true words, and only the
/// next steps that can help with what actually happened.
pub fn render_ping_failure_themed(
    theme: &Theme,
    report: &squad_core::ping::PingReport,
    area: Rect,
    buffer: &mut ratatui::buffer::Buffer,
) {
    use ratatui::widgets::{Widget, Wrap};
    use squad_core::ping::FailureKind;
    let can_continue = report.can_continue();
    let credits = report
        .models
        .iter()
        .any(|m| m.failure() == Some(FailureKind::NeedsCredits));
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Model check needs attention",
        &[
            ("r", "New check; paid approval required"),
            ("m", "Choose different models"),
            ("Enter/q/Esc", "Leave"),
            ("?", "Help"),
        ],
    );
    let charge = report.charge_message();
    let brief = charge
        .split_once(" Check the accompanying")
        .map_or(charge, |(brief, _)| brief);
    let mut tail = vec![
        Line::raw(brief),
        Line::raw("Check charges later: https://openrouter.ai/activity"),
    ];
    tail.push(Line::raw(""));
    tail.push(Line::styled(
        "Enter/q/Esc: Recommended — leave; inspect settings before another call",
        theme.chrome(),
    ));
    tail.push(Line::raw("r: New check; paid checks require approval"));
    tail.push(Line::raw("  m        Choose different models"));
    if can_continue {
        tail.push(Line::raw("  c        Continue without the failed ones"));
    }
    if credits {
        tail.push(Line::raw("  a        Add credits (show link)"));
    }
    let tail_rows = Paragraph::new(tail.clone())
        .wrap(Wrap { trim: false })
        .line_count(body.width);
    let main_height = body
        .height
        .saturating_sub(u16::try_from(tail_rows).unwrap_or(u16::MAX));
    let answered = report.models.iter().filter(|m| m.ok).count();
    let mut lines = vec![
        Line::raw(format!(
            "{answered} models answered; {} did not.",
            report.models.len() - answered
        )),
        Line::raw(""),
    ];
    let mut groups = Vec::new();
    for model in report.models.iter().filter(|m| !m.ok) {
        if let Some(kind) = model.failure() {
            let group = (kind, model.explanation());
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
    }
    let explanation_rows: usize = groups
        .iter()
        .map(|(kind, explanation)| {
            Paragraph::new(format!("{}: {explanation}", kind.short()))
                .wrap(Wrap { trim: false })
                .line_count(body.width)
                + 1
        })
        .sum();
    let compact = explanation_rows + 2 > usize::from(main_height);
    for (kind, explanation) in groups {
        let mut names: Vec<_> = report
            .models
            .iter()
            .filter(|m| m.failure() == Some(kind) && m.explanation() == explanation)
            .map(|m| {
                if m.nick == "judge" {
                    format!(
                        "the judge ({})",
                        report
                            .models
                            .iter()
                            .find(|c| c.nick != "judge" && c.model == m.model)
                            .map_or("separate model", |c| c.nick.as_str())
                    )
                } else {
                    m.nick.clone()
                }
            })
            .collect();
        names.sort_by_key(|name| !name.starts_with("the judge ("));
        if !compact {
            lines.push(Line::from(vec![
                Span::styled(format!("{}: ", kind.short()), theme.error()),
                Span::raw(explanation.clone()),
            ]));
        }
        let mut shown = names.len();
        let summary = loop {
            let extra = if shown < names.len() {
                format!(" and {} more", names.len() - shown)
            } else {
                String::new()
            };
            let prefix = if compact {
                format!(
                    "{} ({}): ",
                    if kind == FailureKind::Other {
                        explanation
                            .split(". Retry")
                            .next()
                            .unwrap_or("OpenRouter gave no reason")
                            .to_owned()
                    } else {
                        kind.short().to_owned()
                    },
                    if kind == FailureKind::Other {
                        "retry"
                    } else if kind == FailureKind::CheckBlocked {
                        "run squad doctor"
                    } else if kind == FailureKind::PriceUnavailable {
                        "refresh prices"
                    } else if kind == FailureKind::Connection {
                        "check connection"
                    } else if kind.temporary() {
                        "wait, retry"
                    } else if kind == FailureKind::NeedsCredits {
                        "add credits"
                    } else {
                        "change model"
                    }
                )
            } else {
                "  ".into()
            };
            let text = format!("{prefix}{}{extra}", names[..shown].join(", "));
            if text.width() <= usize::from(body.width) || shown == 0 {
                break text;
            }
            shown -= 1;
        };
        lines.push(Line::styled(summary, theme.quiet_chrome()));
    }
    Paragraph::new(lines).wrap(Wrap { trim: false }).render(
        Rect {
            height: main_height,
            ..body
        },
        buffer,
    );
    Paragraph::new(tail).wrap(Wrap { trim: false }).render(
        Rect {
            y: body.y + main_height,
            height: body.height - main_height,
            ..body
        },
        buffer,
    );
}

pub fn render_ping_help(area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    render_ping_help_themed(&crate::wizard::setup_theme(None), area, buffer);
}

pub fn render_ping_help_themed(theme: &Theme, area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Clear, Widget};
    Clear.render(area, buffer);
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Model check help",
        &[
            ("?", "Close help"),
            ("Esc", "Close help"),
            ("q", "Close help"),
        ],
    );
    Paragraph::new("Retry after waiting for a rate limit. If OpenRouter no longer has a model, press m to choose different models here.\n\nContinue leaves failed members out of this session only; nothing is changed on disk.\n\nA working judge and at least one working member are required.\n\nFree models are limited and unreliable; /ping rechecks them inside the room.")
        .wrap(ratatui::widgets::Wrap { trim: false })
        .render(body, buffer);
}

pub fn render_scan_help(area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    render_scan_help_themed(&crate::wizard::setup_theme(None), area, buffer);
}

pub fn render_scan_help_themed(theme: &Theme, area: Rect, buffer: &mut ratatui::buffer::Buffer) {
    use ratatui::widgets::{Clear, Widget, Wrap};
    Clear.render(area, buffer);
    let body = crate::wizard::frame(
        theme,
        area,
        buffer,
        "Model scan help",
        &[
            ("?", "Close help"),
            ("Esc", "Close help"),
            ("q", "Quit setup"),
        ],
    );
    Paragraph::new("Each model is asked for a short reply so you only choose from ones that work.\n\nFree checks use your provider quota; paid checks need your approval first.\n\nA model that fails can be checked again in the picker. Nothing is saved yet.")
        .wrap(Wrap { trim: false })
        .render(body, buffer);
}

pub fn recovery_help(report: &squad_core::ping::PingReport) -> crate::widgets::help::HelpState {
    let mut help = crate::widgets::help::HelpState::read_only(crate::help::HelpContext::Startup);
    let mut lines = vec![
        format!(
            "Model checks need attention: {} answered; {} failed.",
            report.models.iter().filter(|m| m.ok).count(),
            report.models.iter().filter(|m| !m.ok).count()
        ),
        "Enter/q/Esc: Recommended — keep settings and leave; inspect models with squad catalog before another check. m: change models. r: request a new check; paid checks need approval.".into(),
    ];
    if report.can_continue() {
        lines.push("c: Continue without failed members for this session only.".into());
    }
    if report
        .models
        .iter()
        .any(|m| m.failure() == Some(squad_core::ping::FailureKind::NeedsCredits))
    {
        lines.push("a: Show the account credits link.".into());
    }
    lines.extend(
        report
            .models
            .iter()
            .filter(|m| !m.ok)
            .map(|model| format!("{}: {}", model.nick, model.explanation())),
    );
    lines.push(report.charge_message().into());
    help.notice = Some(lines.join("\n"));
    help
}

fn recovery_shortcut(key: KeyCode) -> Option<Recovery> {
    match key {
        KeyCode::Enter | KeyCode::Esc | KeyCode::Char('q') => Some(Recovery::Quit),
        KeyCode::Char('r') => Some(Recovery::Retry),
        _ => None,
    }
}

pub async fn recover(
    report: &squad_core::ping::PingReport,
    mut guard: TerminalGuard,
    mut terminal: StartupTerminal,
    config: &SquadConfig,
) -> io::Result<(Recovery, StartupSession)> {
    let mut help: Option<crate::widgets::help::HelpState> = None;
    let mut credits_link = false;
    loop {
        let theme = crate::wizard::setup_theme(guard.capabilities().background);
        terminal.draw(|frame| {
            if help.is_none() && !credits_link {
                render_ping_failure_themed(&theme, report, frame.area(), frame.buffer_mut());
            }
            if credits_link {
                let body = crate::wizard::frame(
                    &theme,
                    frame.area(),
                    frame.buffer_mut(),
                    "Add OpenRouter credits",
                    &[("Enter/Esc/q", "Back to options"), ("F1/?", "Help")],
                );
                use ratatui::widgets::Widget;
                Paragraph::new(
                    "Add credits: https://openrouter.ai/credits\nThen return and retry the check.",
                )
                .render(body, frame.buffer_mut());
            }
            if let Some(help) = &help {
                crate::widgets::help::render_themed(help, frame.area(), frame.buffer_mut(), &theme);
            }
        })?;
        tokio::time::sleep(Duration::from_millis(30)).await;
        if !event::poll(Duration::ZERO)? {
            continue;
        }
        for event in guard.filter_event(event::read()?) {
            if let Event::Paste(text) = &event
                && let Some(help) = &mut help
            {
                help.paste(text);
                continue;
            }
            if let Event::Key(key) = event
                && key.kind != KeyEventKind::Release
            {
                if let Some(open) = &mut help
                    && !(key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL))
                {
                    if open.key(&key) {
                        help = None;
                    }
                    continue;
                }
                if !credits_link && let Some(action) = recovery_shortcut(key.code) {
                    return Ok((
                        action,
                        StartupSession {
                            guard,
                            terminal,
                            screen: StartupScreen::new(config),
                            started: Instant::now(),
                        },
                    ));
                }
                match key.code {
                    KeyCode::Enter | KeyCode::Esc if credits_link => {
                        credits_link = false;
                        continue;
                    }
                    KeyCode::Char('a')
                        if help.is_none()
                            && report.models.iter().any(|m| {
                                m.failure() == Some(squad_core::ping::FailureKind::NeedsCredits)
                            }) =>
                    {
                        credits_link = true;
                        continue;
                    }
                    KeyCode::Char('m') if help.is_none() && !credits_link => {
                        return Ok((
                            Recovery::ChooseModels,
                            StartupSession {
                                guard,
                                terminal,
                                screen: StartupScreen::new(config),
                                started: Instant::now(),
                            },
                        ));
                    }
                    KeyCode::Char('q') if credits_link => {
                        credits_link = false;
                        continue;
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok((
                            Recovery::Interrupted,
                            StartupSession {
                                guard,
                                terminal,
                                screen: StartupScreen::new(config),
                                started: Instant::now(),
                            },
                        ));
                    }
                    KeyCode::Char('?') | KeyCode::F(1) => {
                        help = Some(if credits_link {
                            crate::widgets::help::HelpState::read_only(
                                crate::help::HelpContext::CreditsLink,
                            )
                        } else {
                            recovery_help(report)
                        });
                        continue;
                    }
                    KeyCode::Char('c')
                        if help.is_none() && !credits_link && report.can_continue() =>
                    {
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
            }
        }
    }
}

/// Fit one locator line, retaining both ends (especially the filename suffix).
pub fn shorten_middle(text: &str, width: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if width == 0 {
        return String::new();
    }
    let clean = crate::text::single_line(text);
    let text = clean.as_ref();
    if crate::text::display_width(text) <= width {
        return text.into();
    }
    let left = (width - 1) / 2;
    let right = width - 1 - left;
    let mut used = 0usize;
    let mut prefix_end = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        used = used.saturating_add(crate::text::grapheme_width(grapheme));
        if used > left {
            break;
        }
        prefix_end = offset + grapheme.len();
    }
    let mut used = 0usize;
    let mut suffix_start = text.len();
    for (offset, grapheme) in text.grapheme_indices(true).rev() {
        used = used.saturating_add(crate::text::grapheme_width(grapheme));
        if used > right {
            break;
        }
        suffix_start = offset;
    }
    let prefix = &text[..prefix_end];
    let suffix = &text[suffix_start..];
    format!("{prefix}…{suffix}")
}

/// Human locator: cache and temporary roots are implementation details.
pub fn path_line(path: &std::path::Path, width: usize) -> String {
    path_line_with_temp(path, width, &tidy_path(path), &std::env::temp_dir())
}

fn path_line_with_temp(
    path: &std::path::Path,
    width: usize,
    tidy: &str,
    temp: &std::path::Path,
) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let label = if tidy.starts_with("~/")
        && !path.starts_with(temp)
        && !tidy.contains("/Caches/")
        && !tidy.contains("/cache/")
        && !tidy.contains("/.cache/")
        && !tidy.contains("/sessions/")
    {
        tidy.to_owned()
    } else if path.is_absolute() {
        let internal = path.starts_with(temp)
            || [
                "/tmp/",
                "/private/tmp/",
                "/var/folders/",
                "/private/var/folders/",
            ]
            .iter()
            .any(|root| tidy.starts_with(root))
            || path.components().any(|part| {
                matches!(
                    part.as_os_str().to_str(),
                    Some("Caches" | "cache" | ".cache" | "sessions")
                )
            });
        if internal {
            format!("{name} · in this session's folder")
        } else {
            name.to_string()
        }
    } else {
        path.display().to_string()
    };
    if path.is_absolute() && !label.starts_with("~/") && label.width() > width {
        return shorten_middle(&name, width);
    }
    shorten_middle(&label.replace(['\n', '\r'], " "), width)
}

#[cfg(test)]
mod public_recovery_tests {
    #[test]
    fn enter_and_escape_leave_without_a_new_check() {
        use crossterm::event::KeyCode;
        for key in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('q')] {
            assert!(matches!(
                super::recovery_shortcut(key),
                Some(super::Recovery::Quit)
            ));
        }
        assert!(matches!(
            super::recovery_shortcut(KeyCode::Char('r')),
            Some(super::Recovery::Retry)
        ));
    }

    #[test]
    fn visible_startup_recovery_recommends_no_new_call() {
        let report = squad_core::ping::PingReport {
            models: vec![],
            notice: None,
        };
        let mut buffer = ratatui::buffer::Buffer::empty(ratatui::layout::Rect::new(0, 0, 140, 45));
        super::render_ping_failure(&report, buffer.area, &mut buffer);
        let text = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(text.contains("Enter/q/Esc: Recommended"), "{text}");
        assert!(text.contains("paid checks require approval"));
        assert!(
            super::recovery_help(&report)
                .notice
                .unwrap()
                .contains("Enter/q/Esc: Recommended")
        );
    }
}
