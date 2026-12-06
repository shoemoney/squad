//! The screens and their keys: idea, price check, results tabs, full-screen reader.
//!
//! `App` is a plain state machine: messages in, a redraw flag out, `render` into a
//! buffer. It owns no terminal and starts no work; it sends [`Cmd`]s to the engine.
use crate::{
    config::Member,
    engine::{Cmd, CombineEv, Ev, Kind, MemberEv},
    money::{Cost, Micros, Quote, fmt_usd},
    stream::{self, Progress, Transcript, ViewState, ViewStyles},
};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};
use squad_ui::{
    figlet::{self, BannerMode},
    frame::{self, frame},
    fx::{ColorTier, FxLevel, TerminalCaps, ThemeMode, chrome::Chrome, status::StatusStyle},
    markdown::MarkdownRenderer,
    text,
    theme::Theme,
};
use std::{path::PathBuf, time::Duration};
use tokio::sync::mpsc::UnboundedSender;

pub const QUESTION: &str = "What do you want to build?";

/// How the screens look: theme and motion level, resolved once from the terminal.
#[derive(Clone)]
pub struct Look {
    pub theme: Theme,
    pub level: FxLevel,
    pub no_color: bool,
    pub ansi16: bool,
}
impl Look {
    pub fn detect() -> Self {
        // No terminal probing: motion is full unless the session is remote (SQUAD_FX overrides).
        match TerminalCaps::detect(true) {
            Ok(caps) => {
                let theme = frame::setup_theme(None);
                Self {
                    no_color: caps.color == ColorTier::NoColor,
                    ansi16: caps.color == ColorTier::Ansi16,
                    level: caps.level,
                    theme,
                }
            }
            Err(_) => Self::plain(),
        }
    }
    /// Mono and motionless: used for tests and fallbacks.
    pub fn plain() -> Self {
        Self {
            theme: Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono),
            level: FxLevel::Off,
            no_color: true,
            ansi16: false,
        }
    }
    fn status(&self, hue: ratatui::style::Color) -> StatusStyle {
        StatusStyle {
            level: self.level,
            no_color: self.no_color,
            ansi16: self.ansi16,
            hue,
        }
    }
}

/// A price shown for approval: what it covers, the lines, and members that cannot be priced.
pub type PendingQuote = (Kind, Quote, Vec<(String, String)>);

#[derive(Debug)]
pub enum Msg {
    Key(KeyEvent),
    Paste(String),
    Tick,
    Engine(Ev),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Idea,
    /// Fetching prices; nothing is spent yet.
    Pricing(Kind),
    /// The worst-case price is on screen and nothing is sent until the user agrees.
    Consent(Kind),
    Results,
    Reader,
}

#[derive(Clone, Debug)]
pub enum State {
    Waiting,
    Running {
        since: Duration,
        progress: Progress,
    },
    Repairing,
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
        path: Option<PathBuf>,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

/// What one model's screen shows: everything sent and received, and where the reader is in it.
#[derive(Clone, Debug, Default)]
pub struct Pane {
    pub transcript: Transcript,
    pub view: ViewState,
    /// "rate limited by the provider, retrying in 5 s": shown until the call moves on.
    pub retry: Option<String>,
}

#[derive(Clone, Debug)]
pub struct MemberView {
    pub member: Member,
    /// The fallback model that is writing this PRD after the member's own model failed.
    pub via: Option<String>,
    pub state: State,
    pub pane: Pane,
}

#[derive(Clone, Debug)]
pub enum CombineState {
    Idle,
    Pricing,
    Running {
        since: Duration,
        progress: Progress,
    },
    Done {
        text: String,
        warning: Option<String>,
        cost: Cost,
        path: PathBuf,
    },
    Failed {
        reason: String,
        cost: Cost,
    },
}

struct Reader {
    tab: usize,
    scroll: usize,
    renderer: MarkdownRenderer,
    width: usize,
    height: usize,
    rows: usize,
}

pub struct App {
    look: Look,
    cmd: UnboundedSender<Cmd>,
    pub screen: Screen,
    pub idea: String,
    cursor: usize,
    pub submitted: String,
    pub members: Vec<MemberView>,
    pub combine: CombineState,
    pub combine_pane: Pane,
    pub tab: usize,
    pub folder: Option<PathBuf>,
    pub quote: Option<PendingQuote>,
    pub notice: Option<String>,
    /// Sent prompts are folded to one line until `p` opens them; shared by every transcript.
    pub show_prompt: bool,
    reader: Option<Reader>,
    clock: Duration,
    pub quit: bool,
}

impl App {
    pub fn new(look: Look, members: Vec<Member>, cmd: UnboundedSender<Cmd>) -> Self {
        Self {
            look,
            cmd,
            screen: Screen::Idea,
            idea: String::new(),
            cursor: 0,
            submitted: String::new(),
            members: members
                .into_iter()
                .map(|member| MemberView {
                    member,
                    via: None,
                    state: State::Waiting,
                    pane: Pane::default(),
                })
                .collect(),
            combine: CombineState::Idle,
            combine_pane: Pane::default(),
            tab: 0,
            folder: None,
            quote: None,
            notice: None,
            show_prompt: false,
            reader: None,
            clock: Duration::ZERO,
            quit: false,
        }
    }

    /// Index of the "★ Combine" tab.
    pub fn combine_tab(&self) -> usize {
        self.members.len()
    }

    /// Every member finished or failed, and at least two PRDs exist.
    pub fn combine_unlocked(&self) -> bool {
        let settled = self
            .members
            .iter()
            .all(|m| matches!(m.state, State::Done { .. } | State::Failed { .. }));
        let done = self
            .members
            .iter()
            .filter(|m| matches!(m.state, State::Done { .. }))
            .count();
        settled && done >= 2
    }

    fn busy(&self) -> bool {
        self.members
            .iter()
            .any(|m| matches!(m.state, State::Running { .. } | State::Repairing))
            || matches!(
                self.combine,
                CombineState::Pricing | CombineState::Running { .. }
            )
    }

    /// Money counted for this run so far.
    pub fn spent(&self) -> Micros {
        let members: Micros = self
            .members
            .iter()
            .map(|m| match &m.state {
                State::Done { cost, .. } | State::Failed { cost, .. } => cost.micros,
                _ => 0,
            })
            .sum();
        members
            + match &self.combine {
                CombineState::Done { cost, .. } | CombineState::Failed { cost, .. } => cost.micros,
                _ => 0,
            }
    }

    pub fn animating(&self) -> bool {
        self.look.level != FxLevel::Off
            && (self.busy()
                || matches!(self.screen, Screen::Pricing(_))
                || (self.screen == Screen::Idea && self.clock < Duration::from_millis(1400)))
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Tick => {}
            Msg::Paste(text) => {
                if self.screen == Screen::Idea {
                    let clean: String = text
                        .replace("\r\n", "\n")
                        .chars()
                        .filter(|c| *c == '\n' || !c.is_control())
                        .collect();
                    self.idea.insert_str(self.cursor, &clean);
                    self.cursor += clean.len();
                }
            }
            Msg::Key(key) => self.key(key),
            Msg::Engine(ev) => self.engine(ev),
        }
    }

    /// Advance the animation clock; `now` is time since the app started.
    pub fn set_clock(&mut self, now: Duration) {
        self.clock = now;
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.cmd.send(cmd);
    }

    // ---- engine events ----

    fn engine(&mut self, ev: Ev) {
        match ev {
            Ev::Pricing(kind) => match kind {
                Kind::Combine => self.combine = CombineState::Pricing,
                Kind::Retry(_) => self.notice = Some("Looking up the price of the retry…".into()),
                Kind::Members => self.screen = Screen::Pricing(kind),
            },
            Ev::Quote {
                kind,
                quote,
                skipped,
            } => {
                self.quote = Some((kind, quote, skipped));
                self.screen = Screen::Consent(kind);
            }
            Ev::Failed { kind, message } => match kind {
                Kind::Members => {
                    self.notice = Some(message);
                    self.screen = Screen::Idea;
                    self.reset_members();
                }
                Kind::Combine => {
                    self.combine = CombineState::Failed {
                        reason: message,
                        cost: Cost::default(),
                    };
                    self.screen = Screen::Results;
                    self.tab = self.combine_tab();
                }
                Kind::Retry(_) => {
                    self.notice = Some(message);
                    self.screen = Screen::Results;
                }
            },
            Ev::Started { folder } => {
                self.folder = Some(folder);
                self.screen = Screen::Results;
                self.tab = 0;
                self.notice = None;
            }
            Ev::Saved { index, path } => {
                if let Some(MemberView {
                    state: State::Done { path: p, .. },
                    ..
                }) = self.members.get_mut(index)
                {
                    *p = Some(path);
                }
            }
            Ev::Member(index, ev) => {
                let now = self.clock;
                let Some(view) = self.members.get_mut(index) else {
                    return;
                };
                view.state = match ev {
                    MemberEv::Running => State::Running {
                        since: now,
                        progress: Progress::default(),
                    },
                    MemberEv::Prompt {
                        label,
                        model,
                        system,
                        user,
                    } => {
                        view.pane
                            .transcript
                            .begin(&label, &model, system.as_deref(), &user);
                        return;
                    }
                    MemberEv::Fallback(model) => {
                        view.via = Some(model);
                        return;
                    }
                    MemberEv::Retrying(note) => {
                        view.pane.transcript.note(false, &note);
                        view.pane.retry = Some(note);
                        return;
                    }
                    MemberEv::Text(text) => {
                        view.pane.retry = None;
                        view.pane.transcript.answer(&text);
                        bump_member(&view.state, now, |p| p.chars += text.chars().count())
                    }
                    MemberEv::Think(text) => {
                        view.pane.transcript.thinking(&text);
                        bump_member(&view.state, now, |p| p.thinking_chars += text.len())
                    }
                    MemberEv::Repairing => State::Repairing,
                    MemberEv::Done {
                        text,
                        warning,
                        cost,
                    } => {
                        view.pane.retry = None;
                        if let Some(w) = &warning {
                            view.pane.transcript.note(false, w);
                        }
                        State::Done {
                            text,
                            warning,
                            cost,
                            path: None,
                        }
                    }
                    MemberEv::Failed { reason, cost } => {
                        view.pane.retry = None;
                        if !view.pane.transcript.is_empty() {
                            view.pane.transcript.note(true, &reason);
                        }
                        State::Failed { reason, cost }
                    }
                };
            }
            Ev::Combine(ev) => {
                let now = self.clock;
                let was_waiting = self.screen == Screen::Results && self.tab == self.combine_tab();
                let pane = &mut self.combine_pane;
                self.combine = match ev {
                    CombineEv::Running => CombineState::Running {
                        since: now,
                        progress: Progress::default(),
                    },
                    CombineEv::Prompt {
                        label,
                        model,
                        system,
                        user,
                    } => {
                        pane.transcript
                            .begin(&label, &model, system.as_deref(), &user);
                        return;
                    }
                    CombineEv::Retrying(note) => {
                        pane.transcript.note(false, &note);
                        pane.retry = Some(note);
                        return;
                    }
                    CombineEv::Text(text) => {
                        pane.retry = None;
                        pane.transcript.answer(&text);
                        bump_combine(&self.combine, now, |p| p.chars += text.chars().count())
                    }
                    CombineEv::Think(text) => {
                        pane.transcript.thinking(&text);
                        bump_combine(&self.combine, now, |p| p.thinking_chars += text.len())
                    }
                    CombineEv::Done {
                        text,
                        warning,
                        cost,
                        path,
                    } => {
                        pane.retry = None;
                        if let Some(w) = &warning {
                            pane.transcript.note(false, w);
                        }
                        CombineState::Done {
                            text,
                            warning,
                            cost,
                            path,
                        }
                    }
                    CombineEv::Failed { reason, cost } => {
                        pane.retry = None;
                        if !pane.transcript.is_empty() {
                            pane.transcript.note(true, &reason);
                        }
                        CombineState::Failed { reason, cost }
                    }
                };
                // The Ultimate PRD opens in the reader the moment it lands, if you are waiting on it.
                if was_waiting && matches!(self.combine, CombineState::Done { .. }) {
                    self.open_reader();
                }
            }
        }
    }

    fn reset_members(&mut self) {
        for member in &mut self.members {
            member.state = State::Waiting;
            member.via = None;
            member.pane = Pane::default();
        }
        self.combine = CombineState::Idle;
        self.combine_pane = Pane::default();
        self.folder = None;
    }

    // ---- keys ----

    fn key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c' | 'd'))
        {
            self.quit = true;
            return;
        }
        match self.screen.clone() {
            Screen::Idea => self.key_idea(key),
            Screen::Pricing(_) => {
                if key.code == KeyCode::Esc {
                    self.send(Cmd::Decline);
                    self.screen = Screen::Idea;
                }
            }
            Screen::Consent(kind) => match key.code {
                KeyCode::Enter | KeyCode::Char('y' | 'a') => {
                    self.send(Cmd::Approve);
                    // Members: results appear as soon as the engine confirms the folder.
                    if kind != Kind::Members {
                        self.screen = Screen::Results;
                    }
                    self.notice = None;
                    self.quote = None;
                }
                KeyCode::Esc | KeyCode::Char('n' | 'q') => {
                    self.send(Cmd::Decline);
                    self.quote = None;
                    match kind {
                        Kind::Members => self.screen = Screen::Idea,
                        Kind::Combine => {
                            self.combine = CombineState::Idle;
                            self.screen = Screen::Results;
                        }
                        Kind::Retry(_) => {
                            self.notice = Some("Cancelled. Nothing was sent.".into());
                            self.screen = Screen::Results;
                        }
                    }
                }
                _ => {}
            },
            Screen::Results => self.key_results(key),
            Screen::Reader => self.key_reader(key),
        }
    }

    fn key_idea(&mut self, key: KeyEvent) {
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Enter if shift || key.modifiers.contains(KeyModifiers::ALT) => {
                self.idea.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Char('j') if ctrl => {
                self.idea.insert(self.cursor, '\n');
                self.cursor += 1;
            }
            KeyCode::Enter => {
                let idea = self.idea.trim().to_owned();
                if idea.is_empty() {
                    return;
                }
                self.notice = None;
                self.submitted = idea.clone();
                self.send(Cmd::Submit(idea));
                self.screen = Screen::Pricing(Kind::Members);
            }
            KeyCode::Char('u') if ctrl => {
                self.idea.clear();
                self.cursor = 0;
            }
            KeyCode::Char(c) if !ctrl => {
                self.idea.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            KeyCode::Backspace => {
                if let Some(prev) = self.idea[..self.cursor].char_indices().next_back() {
                    self.idea.remove(prev.0);
                    self.cursor = prev.0;
                }
            }
            KeyCode::Delete => {
                if self.cursor < self.idea.len() {
                    self.idea.remove(self.cursor);
                }
            }
            KeyCode::Left => {
                if let Some(prev) = self.idea[..self.cursor].char_indices().next_back() {
                    self.cursor = prev.0;
                }
            }
            KeyCode::Right => {
                if let Some(c) = self.idea[self.cursor..].chars().next() {
                    self.cursor += c.len_utf8();
                }
            }
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.idea.len(),
            KeyCode::Esc => {
                if self.idea.is_empty() {
                    self.quit = true;
                } else {
                    self.idea.clear();
                    self.cursor = 0;
                }
            }
            _ => {}
        }
    }

    fn tab_count(&self) -> usize {
        self.members.len() + 1
    }

    fn key_results(&mut self, key: KeyEvent) {
        let count = self.tab_count();
        match key.code {
            KeyCode::Tab if !key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.tab = (self.tab + 1) % count;
            }
            KeyCode::Right => self.tab = (self.tab + 1) % count,
            KeyCode::BackTab | KeyCode::Tab => self.tab = (self.tab + count - 1) % count,
            KeyCode::Left => self.tab = (self.tab + count - 1) % count,
            KeyCode::Enter => self.enter_tab(),
            KeyCode::Up => self.pane_mut().view.up(1),
            KeyCode::Down => self.pane_mut().view.down(1),
            KeyCode::PageUp => {
                let page = self.pane_mut().view.page();
                self.pane_mut().view.up(page);
            }
            KeyCode::PageDown => {
                let page = self.pane_mut().view.page();
                self.pane_mut().view.down(page);
            }
            KeyCode::Home => self.pane_mut().view.home(),
            KeyCode::End => self.pane_mut().view.end(),
            KeyCode::Char('r')
                if matches!(
                    self.members.get(self.tab).map(|m| &m.state),
                    Some(State::Failed { .. })
                ) =>
            {
                self.send(Cmd::PrepareRetry(self.tab));
            }
            KeyCode::Char('p') => self.show_prompt = !self.show_prompt,
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Char('n') if !self.busy() => {
                self.reset_members();
                self.idea.clear();
                self.cursor = 0;
                self.screen = Screen::Idea;
            }
            _ => {}
        }
    }

    /// The live pane of the focused tab.
    fn pane_mut(&mut self) -> &mut Pane {
        if self.tab == self.combine_tab() {
            &mut self.combine_pane
        } else {
            &mut self.members[self.tab].pane
        }
    }

    fn enter_tab(&mut self) {
        if self.tab == self.combine_tab() {
            match &self.combine {
                CombineState::Done { .. } => self.open_reader(),
                CombineState::Idle | CombineState::Failed { .. } => {
                    if self.combine_unlocked() {
                        self.send(Cmd::PrepareCombine);
                    }
                }
                CombineState::Pricing | CombineState::Running { .. } => {}
            }
        } else if matches!(
            self.members.get(self.tab).map(|m| &m.state),
            Some(State::Done { .. })
        ) {
            self.open_reader();
        }
    }

    fn open_reader(&mut self) {
        self.reader = Some(Reader {
            tab: self.tab,
            scroll: 0,
            renderer: MarkdownRenderer::new(),
            width: 0,
            height: 0,
            rows: 0,
        });
        self.screen = Screen::Reader;
    }

    fn reader_text(&self, tab: usize) -> String {
        if tab == self.combine_tab() {
            if let CombineState::Done { text, .. } = &self.combine {
                return text.clone();
            }
        } else if let Some(State::Done { text, .. }) = self.members.get(tab).map(|m| &m.state) {
            return text.clone();
        }
        String::new()
    }

    fn key_reader(&mut self, key: KeyEvent) {
        let Some(reader) = &mut self.reader else {
            self.screen = Screen::Results;
            return;
        };
        let page = reader.height.saturating_sub(2).max(1);
        let max = reader.rows.saturating_sub(reader.height.max(1));
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.screen = Screen::Results;
                self.reader = None;
            }
            KeyCode::Down | KeyCode::Char('j') => reader.scroll = (reader.scroll + 1).min(max),
            KeyCode::Up | KeyCode::Char('k') => reader.scroll = reader.scroll.saturating_sub(1),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                reader.scroll = (reader.scroll + page).min(max)
            }
            KeyCode::PageUp | KeyCode::Char('b') => {
                reader.scroll = reader.scroll.saturating_sub(page)
            }
            KeyCode::Home | KeyCode::Char('g') => reader.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => reader.scroll = max,
            _ => {}
        }
    }

    // ---- drawing ----

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        buf.set_style(area, self.look.theme.body());
        match self.screen.clone() {
            Screen::Idea => self.draw_idea(area, buf),
            Screen::Pricing(kind) => self.draw_pricing(area, buf, kind),
            Screen::Consent(_) => self.draw_consent(area, buf),
            Screen::Results => self.draw_results(area, buf),
            Screen::Reader => self.draw_reader(area, buf),
        }
        squad_ui::markdown::sanitize_buffer(buf);
    }

    fn chrome(&self) -> Chrome {
        let palette = &self.look.theme.palette;
        Chrome {
            level: self.look.level,
            no_color: self.look.no_color,
            ansi16: self.look.ansi16,
            gold: palette.chrome(),
            rainbow: palette.signatures().to_vec(),
            seed: 7,
        }
    }

    fn draw_idea(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let body = frame(
            &theme,
            area,
            buf,
            "Squad",
            &[
                ("Enter", "Send idea"),
                ("Shift+Enter", "New line"),
                ("Esc", "Clear / quit"),
            ],
        );
        if body.height < 4 {
            Paragraph::new(QUESTION).render(body, buf);
            return;
        }
        // Logo: the FIGlet word, centred, with the entrance sweep while it plays.
        let mode = if self.look.level == FxLevel::Off {
            BannerMode::Compact
        } else {
            BannerMode::On
        };
        let logo = figlet::render("SQUAD", usize::from(body.width), mode);
        let logo_rows = if logo.style == figlet::BannerStyle::Default
            || logo.style == figlet::BannerStyle::Compact
        {
            logo.lines.len() as u16
        } else {
            1
        };
        let logo_height = if body.height >= logo_rows + 9 {
            logo_rows
        } else {
            1
        };
        let logo_area = Rect::new(body.x, body.y + 1, body.width, logo_height);
        if logo_height == logo_rows {
            for (i, line) in logo.lines.iter().enumerate() {
                buf.set_stringn(
                    logo_area.x,
                    logo_area.y + i as u16,
                    line,
                    usize::from(logo_area.width),
                    theme.chrome(),
                );
            }
        } else {
            let label = Line::styled("SQUAD", theme.chrome()).centered();
            Paragraph::new(label).render(logo_area, buf);
        }
        self.chrome().logo(buf, logo_area, self.clock, &[]);
        let mut y = logo_area.bottom() + 1;
        let tagline = Line::styled(
            "Six models write a PRD. The Squad Leader combines them.",
            theme.quiet_chrome(),
        )
        .centered();
        Paragraph::new(tagline).render(Rect::new(body.x, y, body.width, 1), buf);
        y += 2;
        Paragraph::new(Line::styled(QUESTION, theme.chrome()).centered())
            .render(Rect::new(body.x, y, body.width, 1), buf);
        y += 2;
        // The input box.
        let width = body.width.saturating_sub(4).clamp(10, 100);
        let x = body.x + (body.width - width) / 2;
        let available = body.bottom().saturating_sub(y + 3);
        let inner_width = usize::from(width.saturating_sub(4));
        let rows = text::wrap(&self.idea, inner_width.max(1));
        let shown = (rows.len() as u16).clamp(1, available.clamp(1, 8));
        let input = Rect::new(x, y, width, shown + 2);
        let block = theme.panel_focused("Your idea");
        let inner = block.inner(input);
        block.render(input, buf);
        // Keep the caret's row in view.
        let (cursor_row, cursor_col) = text::cursor_position(&rows, self.cursor);
        let first = (cursor_row + 1).saturating_sub(usize::from(inner.height));
        let shown_text: Vec<Line> = rows
            .iter()
            .skip(first)
            .take(usize::from(inner.height))
            .map(|row| {
                Line::raw(
                    row.cells
                        .iter()
                        .map(|c| c.display.as_str())
                        .collect::<String>(),
                )
            })
            .collect();
        if self.idea.is_empty() {
            Paragraph::new(Line::styled(
                "Describe it in a sentence or a page…",
                theme.quiet_chrome(),
            ))
            .render(inner, buf);
        } else {
            Paragraph::new(shown_text).render(inner, buf);
        }
        // The caret: a reversed cell.
        let cx = inner.x + cursor_col.min(usize::from(inner.width.saturating_sub(1))) as u16;
        let cy = inner.y
            + cursor_row
                .saturating_sub(first)
                .min(usize::from(inner.height.saturating_sub(1))) as u16;
        if cx < inner.right() && cy < inner.bottom() {
            let cell = &mut buf[(cx, cy)];
            cell.modifier.insert(Modifier::REVERSED);
        }
        self.chrome().breath(buf, input, self.clock, &[]);
        if let Some(notice) = &self.notice {
            let ny = input.bottom() + 1;
            if ny < body.bottom() {
                Paragraph::new(Line::styled(notice.clone(), theme.warning()))
                    .wrap(Wrap { trim: false })
                    .render(Rect::new(x, ny, width, body.bottom() - ny), buf);
            }
        }
    }

    fn draw_pricing(&mut self, area: Rect, buf: &mut Buffer, kind: Kind) {
        let theme = self.look.theme.clone();
        let body = frame(
            &theme,
            area,
            buf,
            "Squad · Checking prices",
            &[("Esc", "Cancel")],
        );
        let spinner = self
            .look
            .status(theme.palette.chrome())
            .thinking(self.clock);
        let what = match kind {
            Kind::Members => "Looking up what each model costs…",
            Kind::Combine => "Pricing the combine…",
            Kind::Retry(_) => "Pricing the retry…",
        };
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(what, theme.chrome()),
                Span::raw("  "),
                Span::styled(spinner.text, spinner.style),
            ]),
            Line::styled(
                "Nothing has been sent and nothing is spent yet.",
                theme.quiet_chrome(),
            ),
        ])
        .render(body, buf);
    }

    fn draw_consent(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some((kind, quote, skipped)) = self.quote.clone() else {
            return;
        };
        let title = match kind {
            Kind::Members => "Squad · Before anything is spent",
            Kind::Combine => "Squad · Before the combine is spent",
            Kind::Retry(_) => "Squad · Before the retry is spent",
        };
        let body = frame(
            &theme,
            area,
            buf,
            title,
            &[
                ("Enter", "Approve and start"),
                ("Esc", "Cancel; nothing is sent"),
            ],
        );
        let mut lines: Vec<Line> = vec![
            Line::styled(quote.title.clone(), theme.chrome()),
            Line::styled(
                "Worst case: every allowed output token billed at the listed price. You are usually charged far less.",
                theme.quiet_chrome(),
            ),
            Line::raw(""),
        ];
        let name_width = quote
            .lines
            .iter()
            .map(|l| l.label.len())
            .max()
            .unwrap_or(0)
            .max(8);
        for line in &quote.lines {
            lines.push(Line::from(vec![
                Span::styled(format!("{:<name_width$}  ", line.label), theme.accent()),
                Span::raw(format!("{:>9}  ", money_or_free(line.micros))),
                Span::styled(line.model.clone(), theme.quiet_chrome()),
            ]));
        }
        if !quote.contingent.is_empty() {
            let repair: Micros = quote.contingent.iter().map(|l| l.micros).sum();
            lines.push(Line::from(vec![
                Span::styled(format!("{:<name_width$}  ", "repairs"), theme.accent()),
                Span::raw(format!("{:>9}  ", money_or_free(repair))),
                Span::styled(
                    "only if a PRD is missing sections; one cheap-model repair each",
                    theme.quiet_chrome(),
                ),
            ]));
        }
        if let Some(extra) = &quote.extra {
            lines.push(Line::from(vec![
                Span::styled(extra.label.clone(), theme.accent()),
                Span::raw(format!(
                    " — {} extra, approved now",
                    money_or_free(extra.micros)
                )),
            ]));
            lines.push(Line::styled(
                "Each extra try is held against your daily cap as it happens; Squad stops if the cap would be passed.",
                theme.quiet_chrome(),
            ));
        }
        for (nick, reason) in &skipped {
            lines.push(Line::from(vec![
                Span::styled(format!("{nick:<name_width$}  "), theme.warning()),
                Span::raw(format!("skipped: {reason}")),
            ]));
        }
        lines.push(Line::raw(""));
        let total = quote.total();
        lines.push(Line::from(vec![
            Span::styled("Worst-case total  ", theme.chrome()),
            Span::styled(money_or_free(total), theme.chrome()),
        ]));
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("> [Enter] ", theme.chrome()),
            Span::raw(match (kind, total == 0) {
                (Kind::Retry(_), true) => "Call it again (free) (recommended)",
                (Kind::Retry(_), false) => "Approve this price and call it again (recommended)",
                (_, true) => "Start (free) (recommended)",
                (_, false) => "Approve this price and start (recommended)",
            }),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  [Esc]   ", theme.chrome()),
            Span::raw("Cancel; nothing is sent"),
        ]));
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .render(body, buf);
    }

    fn tab_label(&self, index: usize) -> (String, Style) {
        let theme = &self.look.theme;
        if index == self.combine_tab() {
            let (glyph, style) = match &self.combine {
                CombineState::Done { .. } => ("✓", theme.success()),
                CombineState::Failed { .. } => ("×", theme.error()),
                CombineState::Running { .. } | CombineState::Pricing => ("…", theme.accent()),
                CombineState::Idle if self.combine_unlocked() => ("★", theme.chrome()),
                CombineState::Idle => ("🔒", theme.quiet_chrome()),
            };
            let glyph = if glyph == "🔒" && self.look.no_color {
                "-"
            } else {
                glyph
            };
            return (format!("{glyph} Combine → Ultimate PRD"), style);
        }
        let view = &self.members[index];
        let (glyph, style) = match &view.state {
            State::Waiting => ("·", theme.quiet_chrome()),
            State::Running { .. } | State::Repairing => ("…", theme.accent()),
            State::Done { .. } => ("✓", theme.success()),
            State::Failed { .. } => ("×", theme.error()),
        };
        let name = match &view.via {
            Some(via) => format!("{} → {via}", view.member.nick),
            None => view.member.nick.clone(),
        };
        (format!("{glyph} {name}"), style)
    }

    fn draw_results(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let footer: Vec<(&str, &str)> = vec![
            ("Tab/←/→", "Choose model"),
            ("Enter", "Open PRD"),
            ("↑/↓ PgUp/PgDn Home", "Scroll"),
            ("End", "Follow live"),
            ("p", "Show/hide prompt"),
            ("r", "Retry failed"),
            ("n", "New idea"),
            ("q", "Quit"),
        ];
        let title = format!("Squad · {}", short(&self.submitted, 48));
        let body = frame(&theme, area, buf, &title, &footer);
        if body.height < 3 {
            return;
        }
        let ready = self.ready_chips();
        let rows = flow(
            &ready
                .iter()
                .map(|(_, label, _)| text::display_width(label) + 3)
                .collect::<Vec<_>>(),
            usize::from(body.width.saturating_sub(2)),
        );
        let extra = u16::from(ready.iter().all(|(i, _, _)| *i == self.combine_tab()));
        let wanted = 3 + rows.len() as u16 + extra;
        let panel_h = if body.height >= 14 {
            wanted.min(body.height / 3).max(4)
        } else {
            0
        };
        let [panel, tabs, head, live, foot] = Layout::vertical([
            Constraint::Length(panel_h),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(body);
        if panel_h > 0 {
            self.draw_ready_panel(panel, buf, &ready, &rows, extra > 0);
        }
        self.draw_tabs(tabs, buf);
        self.draw_live(head, live, buf);
        // Footer line: folder and cost.
        let mut line = Vec::new();
        if let Some(folder) = &self.folder {
            line.push(Span::styled("Saved in ", theme.quiet_chrome()));
            line.push(Span::styled(display_path(folder), theme.accent()));
        }
        let spent = self.spent();
        if spent > 0 {
            line.push(Span::styled("   Spent this run ", theme.quiet_chrome()));
            line.push(Span::raw(fmt_usd(spent)));
        }
        Paragraph::new(Line::from(line)).render(foot, buf);
    }

    /// What goes in the "Ready to read" panel: finished and failed members, then Combine.
    fn ready_chips(&self) -> Vec<(usize, String, Style)> {
        let mut chips = Vec::new();
        for (i, view) in self.members.iter().enumerate() {
            if matches!(view.state, State::Done { .. } | State::Failed { .. }) {
                let (mut label, style) = self.tab_label(i);
                if matches!(view.state, State::Failed { .. }) {
                    label.push_str(" (failed)");
                }
                chips.push((i, label, style));
            }
        }
        let c = self.combine_tab();
        let (mut label, style) = self.tab_label(c);
        if matches!(self.combine, CombineState::Idle) && !self.combine_unlocked() {
            label.push_str(" (locked until ready)");
        }
        chips.push((c, label, style));
        chips
    }

    fn draw_ready_panel(
        &self,
        area: Rect,
        buf: &mut Buffer,
        chips: &[(usize, String, Style)],
        rows: &[Vec<usize>],
        none_yet: bool,
    ) {
        let theme = &self.look.theme;
        // The surface colour makes this a distinct band in every theme.
        let block = theme.panel("Ready to read");
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.height == 0 {
            return;
        }
        Paragraph::new(Line::from(vec![
            Span::styled(
                "Select a model's PRD to read while the others come in",
                theme.chrome(),
            ),
            Span::styled(
                "   (Tab or ←/→ to select, Enter to open, Esc to come back)",
                theme.quiet_chrome(),
            ),
        ]))
        .render(Rect::new(inner.x, inner.y, inner.width, 1), buf);
        let mut y = inner.y + 1;
        if none_yet && y < inner.bottom() {
            Paragraph::new(Line::styled(
                "No PRD has finished yet. The first one to land appears here.",
                theme.quiet_chrome(),
            ))
            .render(Rect::new(inner.x, y, inner.width, 1), buf);
            y += 1;
        }
        for row in rows {
            if y >= inner.bottom() {
                break;
            }
            let mut spans = Vec::new();
            for &n in row {
                let (tab, label, style) = &chips[n];
                let chip = format!(" {label} ");
                spans.push(if *tab == self.tab {
                    Span::styled(chip, theme.selected())
                } else {
                    Span::styled(chip, *style)
                });
                spans.push(Span::raw(" "));
            }
            Paragraph::new(Line::from(spans)).render(Rect::new(inner.x, y, inner.width, 1), buf);
            y += 1;
        }
    }

    /// Every model, finished or not, in one line: this is what Tab walks along.
    fn draw_tabs(&self, area: Rect, buf: &mut Buffer) {
        let theme = &self.look.theme;
        let prefix = "Watching: ";
        let labels: Vec<(String, Style)> =
            (0..self.tab_count()).map(|i| self.tab_label(i)).collect();
        let widths: Vec<usize> = labels
            .iter()
            .map(|(l, _)| text::display_width(l) + 3)
            .collect();
        let avail = usize::from(area.width).saturating_sub(prefix.len());
        let total: usize = widths.iter().sum();
        let mut start = 0;
        let mut end = labels.len();
        if total > avail {
            // Grow a window outward from the selected tab.
            let (mut lo, mut hi) = (self.tab, self.tab + 1);
            let mut used = widths[self.tab];
            loop {
                let mut grew = false;
                if hi < labels.len() && used + widths[hi] + 4 <= avail {
                    used += widths[hi];
                    hi += 1;
                    grew = true;
                }
                if lo > 0 && used + widths[lo - 1] + 4 <= avail {
                    lo -= 1;
                    used += widths[lo];
                    grew = true;
                }
                if !grew {
                    break;
                }
            }
            start = lo;
            end = hi;
        }
        let mut spans: Vec<Span> = vec![Span::styled(prefix, theme.quiet_chrome())];
        if start > 0 {
            spans.push(Span::styled("‹ ", theme.quiet_chrome()));
        }
        for (i, (label, style)) in labels.iter().enumerate().take(end).skip(start) {
            let chip = format!(" {label} ");
            spans.push(if i == self.tab {
                Span::styled(chip, theme.selected())
            } else {
                Span::styled(chip, *style)
            });
            spans.push(Span::raw(" "));
        }
        if end < labels.len() {
            spans.push(Span::styled("›", theme.quiet_chrome()));
        }
        Paragraph::new(Line::from(spans)).render(area, buf);
    }

    /// The focused model: a short header (state and what Enter does), then everything it
    /// was sent and everything it has said, live.
    fn draw_live(&mut self, head: Rect, live: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let tab = self.tab;
        let combine = tab == self.combine_tab();
        let has_stream = if combine {
            !self.combine_pane.transcript.is_empty()
        } else {
            !self.members[tab].pane.transcript.is_empty()
        };
        if !has_stream {
            let whole = Rect::new(head.x, head.y, head.width, head.height + live.height);
            Paragraph::new(self.detail_lines())
                .wrap(Wrap { trim: false })
                .render(whole, buf);
            return;
        }
        Paragraph::new(self.focus_header()).render(head, buf);
        if live.height < 3 {
            return;
        }
        let writing = if combine {
            matches!(self.combine, CombineState::Running { .. })
        } else {
            matches!(
                self.members[tab].state,
                State::Running { .. } | State::Repairing
            )
        };
        let block = theme.panel_focused(if writing { "Live" } else { "Transcript" });
        let inner = block.inner(live);
        block.render(live, buf);
        if inner.height < 2 || inner.width < 4 {
            return;
        }
        let styles = ViewStyles {
            label: theme.chrome(),
            text: theme.body(),
            thinking: theme.quiet_chrome(),
            error: theme.error(),
            warning: theme.warning(),
            prompt: theme.quiet_chrome(),
            show_prompt: self.show_prompt,
        };
        let text_h = usize::from(inner.height - 1);
        let width = usize::from(inner.width);
        let pane = if combine {
            &mut self.combine_pane
        } else {
            &mut self.members[tab].pane
        };
        let lines = stream::view(
            &mut pane.transcript,
            &mut pane.view,
            width,
            text_h,
            writing,
            &styles,
        );
        Paragraph::new(lines).render(
            Rect::new(inner.x, inner.y, inner.width, inner.height - 1),
            buf,
        );
        let v = &pane.view;
        let status = if v.follow {
            Line::styled(
                format!(
                    "following the newest text · {} rows · ↑ to scroll back",
                    v.total
                ),
                theme.success(),
            )
        } else {
            Line::styled(
                format!(
                    "paused at row {} of {} · End jumps to the newest text",
                    v.top + 1,
                    v.total
                ),
                theme.warning(),
            )
        };
        Paragraph::new(status).render(Rect::new(inner.x, inner.bottom() - 1, inner.width, 1), buf);
    }

    /// Three lines above the live view: who and how it is going, what Enter will do, and
    /// the latest notice or warning.
    fn focus_header(&self) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let elapsed = |since: Duration| fmt_elapsed(self.clock.saturating_sub(since));
        let mut lines = Vec::new();
        let mut last: Option<Line<'static>> = None;
        if self.tab == self.combine_tab() {
            let (status, hint) = match &self.combine {
                CombineState::Idle | CombineState::Pricing => (
                    Line::raw("The Squad Leader has not started."),
                    "Nothing to open yet.",
                ),
                CombineState::Running { since, progress } => {
                    let spinner = self
                        .look
                        .status(theme.palette.chrome())
                        .thinking(self.clock);
                    (
                        Line::from(vec![
                            Span::styled(spinner.text, spinner.style),
                            Span::raw(format!(
                                " The Squad Leader is writing · {} · {}",
                                elapsed(*since),
                                short_progress(progress)
                            )),
                        ]),
                        "Still writing. Enter opens the Ultimate PRD when it lands.",
                    )
                }
                CombineState::Done {
                    warning,
                    cost,
                    path,
                    ..
                } => {
                    if let Some(w) = warning {
                        last = Some(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    (
                        Line::from(vec![
                            Span::styled("✓ Ultimate PRD written", theme.success()),
                            Span::raw(format!(
                                " · cost {} · saved {}",
                                cost.label(),
                                display_path(path)
                            )),
                        ]),
                        "Enter: open the Ultimate PRD in the reader (Esc comes back here).",
                    )
                }
                CombineState::Failed { cost, .. } => (
                    Line::from(vec![
                        Span::styled("× The combine failed", theme.error()),
                        Span::raw(if cost.micros > 0 {
                            format!(" · counted cost {}", cost.label())
                        } else {
                            String::new()
                        }),
                    ]),
                    "Enter: price a new attempt (it was already tried 3 times).",
                ),
            };
            lines.push(status);
            lines.push(Line::styled(hint, theme.chrome()));
        } else {
            let view = &self.members[self.tab];
            let who = |text: Line<'static>| {
                let mut spans = vec![
                    Span::styled(view.member.nick.clone(), theme.chrome()),
                    Span::styled(format!("  {}  ", view.member.model), theme.quiet_chrome()),
                ];
                spans.extend(text.spans);
                Line::from(spans)
            };
            let spinner = self
                .look
                .status(theme.palette.member(&view.member.nick, self.tab))
                .thinking(self.clock);
            let (status, hint) = match &view.state {
                State::Waiting => (Line::raw("waiting to start…"), "Nothing to open yet."),
                State::Running { since, progress } => (
                    Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " writing its PRD · {} · {}",
                            elapsed(*since),
                            short_progress(progress)
                        )),
                    ]),
                    "Still writing: Tab to look at another model. Enter opens this one when it lands.",
                ),
                State::Repairing => (
                    Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(" repairing the format with a cheap model…"),
                    ]),
                    "Still working. Enter opens the PRD when the repair lands.",
                ),
                State::Done {
                    text,
                    warning,
                    cost,
                    path,
                } => {
                    if let Some(w) = warning {
                        last = Some(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    let saved = path
                        .as_ref()
                        .map(|p| format!(" · saved {}", display_path(p)))
                        .unwrap_or_default();
                    (
                        Line::from(vec![
                            Span::styled("✓ PRD ready", theme.success()),
                            Span::raw(format!(
                                " · {} words · cost {}{saved}",
                                crate::prompts::word_count(text),
                                cost.label()
                            )),
                        ]),
                        "Enter: open this PRD in the reader (Esc comes back here).",
                    )
                }
                State::Failed { cost, .. } => (
                    Line::from(vec![
                        Span::styled("× failed", theme.error()),
                        Span::raw(if cost.micros > 0 {
                            format!(" · counted cost {}", cost.label())
                        } else {
                            String::new()
                        }),
                    ]),
                    "r: retry this model (price shown first; nothing is sent until you approve).",
                ),
            };
            lines.push(who(status));
            lines.push(Line::styled(hint, theme.chrome()));
        }
        let pane = if self.tab == self.combine_tab() {
            &self.combine_pane
        } else {
            &self.members[self.tab].pane
        };
        if let Some(retry) = &pane.retry {
            last = Some(Line::styled(retry.clone(), theme.warning()));
        }
        if let Some(notice) = &self.notice {
            last = Some(Line::styled(notice.clone(), theme.warning()));
        }
        lines.push(last.unwrap_or_default());
        lines
    }

    fn detail_lines(&self) -> Vec<Line<'static>> {
        let theme = &self.look.theme;
        let mut lines = Vec::new();
        let elapsed = |since: Duration| fmt_elapsed(self.clock.saturating_sub(since));
        if self.tab == self.combine_tab() {
            lines.push(Line::styled("★ Combine → Ultimate PRD", theme.chrome()));
            lines.push(Line::raw(""));
            match &self.combine {
                CombineState::Idle => {
                    if self.combine_unlocked() {
                        lines.push(Line::raw("Ready. The Squad Leader reads every finished PRD (labelled Plan A, Plan B, ... in random order, no model names) and writes one Ultimate PRD."));
                        lines.push(Line::raw(""));
                        lines.push(Line::from(vec![
                            Span::styled("> [Enter] ", theme.chrome()),
                            Span::raw("Price it and combine (recommended)"),
                        ]));
                    } else {
                        let waiting = self
                            .members
                            .iter()
                            .filter(|m| {
                                !matches!(m.state, State::Done { .. } | State::Failed { .. })
                            })
                            .count();
                        let done = self
                            .members
                            .iter()
                            .filter(|m| matches!(m.state, State::Done { .. }))
                            .count();
                        lines.push(Line::styled("Locked.", theme.warning()));
                        lines.push(Line::raw(if waiting > 0 {
                            format!("It unlocks when every member has finished or failed and at least 2 PRDs exist. Still waiting on {waiting}; {done} PRD(s) so far.")
                        } else {
                            format!("Only {done} PRD(s) finished; it needs at least 2.")
                        }));
                    }
                }
                CombineState::Pricing => lines.push(Line::raw("Pricing the combine…")),
                CombineState::Running { since, progress } => {
                    let spinner = self
                        .look
                        .status(theme.palette.chrome())
                        .thinking(self.clock);
                    lines.push(Line::from(vec![
                        Span::styled(spinner.text, spinner.style),
                        Span::raw(format!(
                            " The Squad Leader is writing · {}",
                            elapsed(*since)
                        )),
                    ]));
                    lines.push(Line::styled(progress_text(progress), theme.quiet_chrome()));
                }
                CombineState::Done {
                    warning,
                    cost,
                    path,
                    ..
                } => {
                    lines.push(Line::styled("✓ Ultimate PRD written", theme.success()));
                    lines.push(Line::raw(format!("Cost: {}", cost.label())));
                    lines.push(Line::raw(format!("Saved: {}", display_path(path))));
                    if let Some(w) = warning {
                        lines.push(Line::styled(format!("Warning: {w}"), theme.warning()));
                    }
                    lines.push(Line::raw(""));
                    lines.push(Line::from(vec![
                        Span::styled("> [Enter] ", theme.chrome()),
                        Span::raw("Open it (recommended)"),
                    ]));
                }
                CombineState::Failed { reason, cost } => {
                    lines.push(Line::styled("× The combine failed", theme.error()));
                    lines.extend(reason.lines().map(|l| Line::raw(l.to_owned())));
                    if cost.micros > 0 {
                        lines.push(Line::raw(format!("Counted cost: {}", cost.label())));
                    }
                    lines.push(Line::raw(""));
                    lines.push(Line::raw(
                        "It was already tried 3 times. Press Enter to price a new attempt.",
                    ));
                }
            }
            return lines;
        }
        let view = &self.members[self.tab];
        lines.push(Line::from(vec![
            Span::styled(view.member.nick.clone(), theme.chrome()),
            Span::styled(format!("  {}", view.member.model), theme.quiet_chrome()),
        ]));
        lines.push(Line::raw(""));
        match &view.state {
            State::Waiting => lines.push(Line::raw("Waiting to start…")),
            State::Running { since, progress } => {
                let spinner = self
                    .look
                    .status(theme.palette.member(&view.member.nick, self.tab))
                    .thinking(self.clock);
                lines.push(Line::from(vec![
                    Span::styled(spinner.text, spinner.style),
                    Span::raw(format!(" writing its PRD · {}", elapsed(*since))),
                ]));
                lines.push(Line::styled(progress_text(progress), theme.quiet_chrome()));
            }
            State::Repairing => lines.push(Line::raw(
                "Repairing the format: a cheap model is reorganising missing sections…",
            )),
            State::Done {
                text,
                warning,
                cost,
                path,
            } => {
                lines.push(Line::styled("✓ PRD ready", theme.success()));
                lines.push(Line::raw(format!(
                    "{} words · cost {}",
                    crate::prompts::word_count(text),
                    cost.label()
                )));
                if let Some(path) = path {
                    lines.push(Line::raw(format!("Saved: {}", display_path(path))));
                }
                if let Some(w) = warning {
                    lines.push(Line::styled(format!("Warning: {w}"), theme.warning()));
                }
                lines.push(Line::raw(""));
                lines.push(Line::from(vec![
                    Span::styled("> [Enter] ", theme.chrome()),
                    Span::raw("Open it (recommended)"),
                ]));
            }
            State::Failed { reason, cost } => {
                lines.push(Line::styled("× This member failed", theme.error()));
                lines.extend(reason.lines().map(|l| Line::raw(l.to_owned())));
                if cost.micros > 0 {
                    lines.push(Line::raw(format!("Counted cost: {}", cost.label())));
                }
                lines.push(Line::raw(
                    "The others are not affected. Every attempt and fallback was tried first.",
                ));
                lines.push(Line::styled(
                    "r: retry this model. Its worst-case price is shown first and nothing is sent until you approve.",
                    theme.chrome(),
                ));
            }
        }
        lines
    }

    fn draw_reader(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.look.theme.clone();
        let Some(tab) = self.reader.as_ref().map(|r| r.tab) else {
            return;
        };
        let name = if tab == self.combine_tab() {
            "Ultimate PRD".to_owned()
        } else {
            format!("{} PRD", self.members[tab].member.nick)
        };
        let source = self.reader_text(tab);
        let body = frame(
            &theme,
            area,
            buf,
            &format!("Squad · {name}"),
            &[
                ("↑/↓ j/k", "Scroll"),
                ("PgUp/PgDn", "Page"),
                ("Home/End", "Top/bottom"),
                ("Esc", "Back"),
            ],
        );
        let Some(reader) = &mut self.reader else {
            return;
        };
        let width = usize::from(body.width.saturating_sub(1)).max(10);
        if reader.width != width {
            reader
                .renderer
                .update(&format!("reader-{tab}"), &source, true, width);
            reader.width = width;
        }
        reader.height = usize::from(body.height.saturating_sub(1));
        reader.rows = reader.renderer.reader_row_count();
        let max = reader.rows.saturating_sub(reader.height.max(1));
        reader.scroll = reader.scroll.min(max);
        let end = (reader.scroll + reader.height).min(reader.rows);
        let text = reader
            .renderer
            .visible_rows_themed(reader.scroll..end, &theme.palette);
        let text_area = Rect::new(body.x, body.y, body.width, body.height.saturating_sub(1));
        Paragraph::new(text).render(text_area, buf);
        let percent = (reader.scroll * 100).checked_div(max).unwrap_or(100);
        let status = format!(
            "lines {}-{} of {} · {percent}%",
            reader.scroll + 1,
            end.max(reader.scroll + 1),
            reader.rows
        );
        Paragraph::new(Line::styled(status, theme.quiet_chrome())).render(
            Rect::new(body.x, body.bottom().saturating_sub(1), body.width, 1),
            buf,
        );
    }
}

/// A running member after more text arrived (a repair stays a repair).
fn bump_member(state: &State, now: Duration, change: impl FnOnce(&mut Progress)) -> State {
    match state {
        State::Repairing => State::Repairing,
        State::Running { since, progress } => {
            let mut progress = *progress;
            change(&mut progress);
            State::Running {
                since: *since,
                progress,
            }
        }
        _ => {
            let mut progress = Progress::default();
            change(&mut progress);
            State::Running {
                since: now,
                progress,
            }
        }
    }
}
fn bump_combine(
    state: &CombineState,
    now: Duration,
    change: impl FnOnce(&mut Progress),
) -> CombineState {
    let (since, mut progress) = match state {
        CombineState::Running { since, progress } => (*since, *progress),
        _ => (now, Progress::default()),
    };
    change(&mut progress);
    CombineState::Running { since, progress }
}

/// Lay chips of these widths out in rows no wider than `width`: indexes per row.
fn flow(widths: &[usize], width: usize) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0;
    for (i, w) in widths.iter().enumerate() {
        if used > 0 && used + w > width {
            rows.push(Vec::new());
            used = 0;
        }
        if let Some(row) = rows.last_mut() {
            row.push(i);
        }
        used += w;
    }
    rows
}

fn money_or_free(micros: Micros) -> String {
    if micros == 0 {
        "free".to_owned()
    } else {
        format!("up to {}", fmt_usd(micros))
    }
}
fn short(text: &str, max: usize) -> String {
    let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() <= max {
        one
    } else {
        format!("{}…", one.chars().take(max - 1).collect::<String>())
    }
}
fn display_path(path: &std::path::Path) -> String {
    let cwd = std::env::current_dir().ok();
    cwd.and_then(|c| {
        path.strip_prefix(c)
            .ok()
            .map(|p| format!("./{}", p.display()))
    })
    .unwrap_or_else(|| path.display().to_string())
}
fn fmt_elapsed(d: Duration) -> String {
    let s = d.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}
fn short_progress(p: &Progress) -> String {
    match (p.chars, p.thinking_chars) {
        (0, 0) => "waiting for the first words".to_owned(),
        (0, t) => format!("thinking, {t} characters so far"),
        (c, 0) => format!("{c} characters"),
        (c, t) => format!("{c} characters, {t} of thinking"),
    }
}
fn progress_text(p: &Progress) -> String {
    if p.chars > 0 {
        format!(
            "{} characters written (about {} words)",
            p.chars,
            p.chars / 6
        )
    } else if p.thinking_chars > 0 {
        format!(
            "thinking: {} characters of reasoning so far",
            p.thinking_chars
        )
    } else {
        "waiting for the first output; reasoning models can think for minutes first".to_owned()
    }
}
