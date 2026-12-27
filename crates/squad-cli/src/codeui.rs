//! The screens only the code modes have: picking the repository, and the fit check's choices.
//! Both are plain state machines like the rest of the app: keys in, an `Act` out, `draw` into a buffer.
use crate::{
    cli_seats::{CliKind, plan::code_tokens},
    codepack::{self, Class, Pack, PackedSize},
    engine::FitReport,
    modes::Mode,
    plain, start,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};
use squad_ui::theme::Theme;
use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

/// Example feature requests that fade in and out in the empty feature box.
pub const FEATURE_HINTS: [&str; 5] = [
    "Add a web front end so people can use this from a browser",
    "Let users export every result as a PDF",
    "Add single sign-on with Google and GitHub",
    "Cache the slowest calls and show how often the cache helps",
    "Add a dark mode and a settings screen",
];

/// The example to show at `clock`, and how visible it is (0.0 faded out to 1.0 solid).
pub fn rotating_hint(clock: Duration, motion: bool) -> (&'static str, f32) {
    if !motion {
        return (FEATURE_HINTS[0], 1.0);
    }
    const PERIOD_MS: u128 = 4000;
    const FADE_MS: u128 = 600;
    let ms = clock.as_millis();
    let index = (ms / PERIOD_MS) as usize % FEATURE_HINTS.len();
    let into = ms % PERIOD_MS;
    let fade = if into < FADE_MS {
        into as f32 / FADE_MS as f32
    } else if into > PERIOD_MS - FADE_MS {
        (PERIOD_MS - into) as f32 / FADE_MS as f32
    } else {
        1.0
    };
    (FEATURE_HINTS[index], fade)
}

fn put(buf: &mut Buffer, body: Rect, y: u16, text: &str, style: Style) {
    if y < body.bottom() {
        buf.set_stringn(
            body.x + 1,
            y,
            text,
            usize::from(body.width.saturating_sub(2)),
            style,
        );
    }
}

fn selected_style(theme: &Theme) -> Style {
    theme
        .chrome()
        .add_modifier(Modifier::REVERSED | Modifier::BOLD)
}

/// What a key on the repository screen asks the app to do.
#[derive(Debug, PartialEq, Eq)]
pub enum RepoAct {
    None,
    Back,
    /// Read the repository shown: price the run.
    Read,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    Options,
    Path,
    Skipped,
    /// Typing the folders and files to read.
    Only,
}

/// The repository screen: the folder, what reading it would include, and the three choices.
#[derive(Debug)]
pub struct RepoView {
    pub mode: Mode,
    pub path: String,
    scan: Result<Pack, String>,
    /// The folder is being read on a worker thread (so the screen keeps answering keys).
    scanning: Option<Scanning>,
    focus: Focus,
    selected: usize,
    /// The highlight moved while this read was still on screen. Applying the
    /// result must not snap it back to the recommended row.
    highlight_moved: bool,
    suggestions: Vec<String>,
    pick: Option<usize>,
    scroll: usize,
    before_edit: String,
    /// The folder is inside a git repository.
    is_git: bool,
    /// The code each writer's plan seat takes per run, smallest first.
    rooms: Vec<(crate::cli_seats::CliKind, u64)>,
    /// The folders and files to read; empty reads everything.
    only: Vec<String>,
    picking: Option<PathPick>,
    /// What was typed in the folders box and left with Esc.
    draft: Option<String>,
}

#[derive(Debug)]
struct Scanning {
    started: std::time::Instant,
    rx: std::sync::mpsc::Receiver<Result<Pack, String>>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Set after the worker has queued its result. The screen may still say it is reading.
    finished: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// A folder with fewer text files than this is probably the wrong one, so Change folder is recommended.
pub const TINY_FOLDER_FILES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RepoChoice {
    Read,
    /// Shown so the numbers stay put, but there is nothing to read.
    Unavailable,
    Change,
    Limit,
    Back,
}

impl RepoView {
    /// Open on the git root of `start` (or `start` itself outside git).
    pub fn open(mode: Mode, start: &Path) -> Self {
        let root = codepack::find_root(start);
        let mut view = Self {
            mode,
            path: root.display().to_string(),
            scan: Err(String::new()),
            scanning: None,
            focus: Focus::Options,
            selected: 0,
            highlight_moved: false,
            suggestions: Vec::new(),
            pick: None,
            scroll: 0,
            before_edit: String::new(),
            is_git: true,
            rooms: Vec::new(),
            only: Vec::new(),
            picking: None,
            draft: None,
        };
        view.rescan();
        view
    }

    /// Say what the plan seats take, so a repo too big for them is not recommended.
    pub fn with_rooms(mut self, rooms: Vec<(crate::cli_seats::CliKind, u64)>) -> Self {
        self.rooms = rooms;
        self
    }

    /// How to read the folder shown.
    pub fn options(&self) -> codepack::PackOptions {
        codepack::PackOptions {
            only: self.only.clone(),
            ..Default::default()
        }
    }

    /// The first seat the code on screen does not fit: its kind, its room and its count.
    fn too_big_for(&self) -> Option<(crate::cli_seats::CliKind, u64, u64)> {
        let size = self.pack()?.text_size();
        self.rooms.iter().find_map(|&(kind, room)| {
            let counted = code_tokens(kind, size);
            (counted > room).then_some((kind, room, counted))
        })
    }

    /// Read the folder in the path box again.
    /// The read runs on its own thread; [`RepoView::poll`] picks the result up.
    pub fn rescan(&mut self) {
        use std::sync::{Arc, atomic::AtomicBool};
        self.stop_scan();
        let typed = codepack::expand_home(self.path.trim());
        self.is_git = codepack::is_git_repo(Path::new(&typed));
        self.selected = 0;
        self.highlight_moved = false;
        let cancel = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let flag = cancel.clone();
        let done = finished.clone();
        let options = self.options();
        std::thread::spawn(move || {
            let result = codepack::build_cancellable(Path::new(&typed), &options, &flag);
            // Publish only after the result is queued, so a waiter cannot observe
            // "finished" and then find the channel empty.
            if tx.send(result).is_ok() {
                done.store(true, std::sync::atomic::Ordering::Release);
            }
        });
        self.scan = Err(String::new());
        self.scanning = Some(Scanning {
            started: std::time::Instant::now(),
            rx,
            cancel,
            finished,
        });
        self.scroll = 0;
    }

    fn stop_scan(&mut self) {
        if let Some(s) = self.scanning.take() {
            s.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// True while the repository is still being read.
    pub fn is_scanning(&self) -> bool {
        self.scanning.is_some()
    }

    /// The worker has queued a result that [`RepoView::poll`] has not taken.
    /// The screen still shows "Reading the repo…" until the next poll.
    pub fn result_waiting(&self) -> bool {
        self.scanning
            .as_ref()
            .is_some_and(|s| s.finished.load(std::sync::atomic::Ordering::Acquire))
    }

    /// Take the finished read, if there is one. Returns true when the screen changed.
    pub fn poll(&mut self) -> bool {
        use std::sync::mpsc::TryRecvError;
        let Some(s) = &self.scanning else {
            return false;
        };
        match s.rx.try_recv() {
            Ok(result) => {
                self.finish_scan(result);
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.finish_scan(Err("Squad could not read the repository.".to_owned()));
                true
            }
        }
    }

    /// Show a finished read. A highlight the user moved while "Reading the repo…"
    /// was still up stays on that row; otherwise the screen opens on the recommendation.
    fn finish_scan(&mut self, result: Result<Pack, String>) {
        let moved = self.highlight_moved;
        self.scan = result;
        self.scanning = None;
        self.highlight_moved = false;
        if moved {
            let n = self.items().len();
            self.selected = if n == 0 { 0 } else { self.selected.min(n - 1) };
        } else {
            self.selected = self.recommended();
        }
    }

    pub fn pack(&self) -> Option<&Pack> {
        self.scan.as_ref().ok()
    }
    /// The folder the shown pack was read from.
    pub fn root(&self) -> Option<&Path> {
        self.pack().map(|p| p.root.as_path())
    }
    pub fn editing(&self) -> bool {
        self.focus == Focus::Path
    }
    /// Pasted text goes into whichever box is being typed in.
    pub fn paste(&mut self, text: &str) {
        if self.focus == Focus::Path {
            self.path.extend(text.chars().filter(|c| !c.is_control()));
            self.refresh_suggestions();
        } else if self.focus == Focus::Only
            && let Some(pick) = &mut self.picking
        {
            pick.paste(text);
        }
    }

    /// The choices for what the folder turned out to be, the recommended one marked.
    fn items(&self) -> Vec<(RepoChoice, String)> {
        let back = (RepoChoice::Back, "← Back".to_owned());
        match &self.scan {
            // "Change folder" stays on 2, the number it has while reading.
            Ok(pack) if self.too_big_for().is_some() => {
                // One file cannot be cut further, so only other files help.
                let (limit, read) = if pack.only_file().is_some() {
                    (
                        "Choose other files (recommended)",
                        "Read it anyway (a paid model is offered if it fits)",
                    )
                } else {
                    (
                        "Choose folders or files (recommended)",
                        "Read all of it anyway",
                    )
                };
                vec![
                    (RepoChoice::Limit, limit.to_owned()),
                    (RepoChoice::Change, "Change folder".to_owned()),
                    (RepoChoice::Read, read.to_owned()),
                    back,
                ]
            }
            Ok(_) if self.is_git || !self.only.is_empty() => {
                let read = if self.only.is_empty() {
                    "Read this repo (recommended)"
                } else {
                    "Read only what you chose (recommended)"
                };
                vec![
                    (RepoChoice::Read, read.to_owned()),
                    (RepoChoice::Change, "Change folder".to_owned()),
                    back,
                ]
            }
            Ok(pack) => {
                let tiny = pack.files.len() < TINY_FOLDER_FILES;
                let (read, change) = if tiny {
                    ("Read this folder anyway", "Change folder (recommended)")
                } else {
                    ("Read this folder anyway (recommended)", "Change folder")
                };
                vec![
                    (RepoChoice::Read, read.to_owned()),
                    (RepoChoice::Change, change.to_owned()),
                    back,
                ]
            }
            // Still reading: the same three rows, so the number keys never shift.
            Err(m) if m.is_empty() => vec![
                (RepoChoice::Read, "Read this repo (recommended)".to_owned()),
                (RepoChoice::Change, "Change folder".to_owned()),
                back,
            ],
            // Nothing to read: the first row is shown but cannot be chosen.
            Err(_) => vec![
                (
                    RepoChoice::Unavailable,
                    "Read this repo (nothing to read here)".to_owned(),
                ),
                (RepoChoice::Change, "Change folder (recommended)".to_owned()),
                back,
            ],
        }
    }

    #[cfg(test)]
    pub(crate) fn recommended_label(&self) -> String {
        self.items()[self.recommended()].1.clone()
    }

    /// The row marked "(recommended)", which the screen opens on.
    fn recommended(&self) -> usize {
        self.items()
            .iter()
            .position(|i| i.1.contains("(recommended)"))
            .unwrap_or(0)
    }

    fn choose(&mut self, index: usize) -> RepoAct {
        match self.items().get(index).map(|i| i.0) {
            Some(RepoChoice::Read) if self.scan.is_ok() => RepoAct::Read,
            Some(RepoChoice::Read) => RepoAct::None,
            Some(RepoChoice::Change) => {
                self.before_edit = self.path.clone();
                self.focus = Focus::Path;
                self.refresh_suggestions();
                RepoAct::None
            }
            Some(RepoChoice::Limit) => {
                let typed = self.draft.clone().unwrap_or_else(|| self.only.join(", "));
                self.picking = Some(PathPick::new(self.root(), &self.rooms).with_typed(typed));
                self.focus = Focus::Only;
                RepoAct::None
            }
            Some(RepoChoice::Back) => RepoAct::Back,
            Some(RepoChoice::Unavailable) | None => RepoAct::None,
        }
    }

    fn refresh_suggestions(&mut self) {
        self.suggestions = codepack::complete_dirs(&self.path, 6);
        self.pick = None;
    }

    pub fn key(&mut self, key: KeyEvent) -> RepoAct {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if self.scanning.is_some() && key.code == KeyCode::Esc && self.focus == Focus::Options {
            self.stop_scan();
            self.scan = Err(
                "Reading the repo was cancelled. Choose Change folder to pick another, or press Esc again to go back."
                    .to_owned(),
            );
            self.selected = self.recommended();
            self.highlight_moved = false;
            return RepoAct::None;
        }
        match self.focus {
            Focus::Options => match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    if self.scanning.is_some() {
                        self.highlight_moved = true;
                    }
                    let n = self.items().len();
                    self.selected = (self.selected + n - 1) % n;
                    RepoAct::None
                }
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                    if self.scanning.is_some() {
                        self.highlight_moved = true;
                    }
                    let n = self.items().len();
                    self.selected = (self.selected + 1) % n;
                    RepoAct::None
                }
                KeyCode::Char(d @ '1'..='4') => self.choose(usize::from(d as u8 - b'1')),
                KeyCode::Char('c') => {
                    let at = self.items().iter().position(|i| i.0 == RepoChoice::Change);
                    at.map_or(RepoAct::None, |i| self.choose(i))
                }
                KeyCode::Esc => RepoAct::Back,
                KeyCode::Char('s') if self.scan.is_ok() => {
                    self.focus = Focus::Skipped;
                    self.scroll = 0;
                    RepoAct::None
                }
                KeyCode::Enter => self.choose(self.selected),
                _ => RepoAct::None,
            },
            Focus::Skipped => {
                let total = self.pack().map_or(0, |p| p.skipped.len());
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.scroll = (self.scroll + 1).min(total.saturating_sub(1));
                    }
                    KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
                    KeyCode::PageDown => {
                        self.scroll = (self.scroll + 10).min(total.saturating_sub(1));
                    }
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('1' | 's' | 'q') => {
                        self.focus = Focus::Options;
                    }
                    _ => {}
                }
                RepoAct::None
            }
            Focus::Only => {
                let Some(pick) = &mut self.picking else {
                    self.focus = Focus::Options;
                    return RepoAct::None;
                };
                match key.code {
                    KeyCode::Esc => {
                        self.draft = Some(pick.typed.clone());
                        self.focus = Focus::Options;
                    }
                    KeyCode::Enter => {
                        if let Some(chosen) = pick.enter() {
                            self.draft = None;
                            self.only = chosen;
                            self.focus = Focus::Options;
                            self.rescan();
                        }
                    }
                    _ => pick.key(key),
                }
                RepoAct::None
            }
            Focus::Path => {
                match key.code {
                    KeyCode::Esc => {
                        self.path = self.before_edit.clone();
                        self.focus = Focus::Options;
                    }
                    KeyCode::Enter => {
                        if let Some(i) = self.pick {
                            // Enter on a highlighted suggestion goes into it, as Tab does.
                            self.path = self.suggestions[i].clone();
                            self.refresh_suggestions();
                        } else {
                            self.path = self.path.trim().to_owned();
                            if !self.path.is_empty() {
                                let root = codepack::find_root(Path::new(&codepack::expand_home(
                                    &self.path,
                                )));
                                self.path = root.display().to_string();
                            }
                            self.only.clear();
                            self.draft = None;
                            self.rescan();
                            self.focus = Focus::Options;
                            self.selected = 0;
                        }
                    }
                    KeyCode::Tab => {
                        let target = self
                            .pick
                            .map(|i| self.suggestions[i].clone())
                            .unwrap_or_else(|| {
                                if self.suggestions.len() == 1 {
                                    self.suggestions[0].clone()
                                } else {
                                    codepack::common_prefix(&self.suggestions)
                                }
                            });
                        if target.len() > self.path.len() {
                            self.path = target;
                        }
                        self.refresh_suggestions();
                    }
                    KeyCode::Down => {
                        if !self.suggestions.is_empty() {
                            self.pick =
                                Some(self.pick.map_or(0, |i| (i + 1) % self.suggestions.len()));
                        }
                    }
                    KeyCode::Up => {
                        if !self.suggestions.is_empty() {
                            let n = self.suggestions.len();
                            self.pick = Some(self.pick.map_or(n - 1, |i| (i + n - 1) % n));
                        }
                    }
                    KeyCode::Backspace => {
                        self.path.pop();
                        self.refresh_suggestions();
                    }
                    KeyCode::Char('u') if ctrl => {
                        self.path.clear();
                        self.refresh_suggestions();
                    }
                    KeyCode::Char(c) if !ctrl => {
                        self.path.push(c);
                        self.refresh_suggestions();
                    }
                    _ => {}
                }
                RepoAct::None
            }
        }
    }

    /// The footer hints for the state the screen is in.
    pub fn hints(&self) -> &'static [(&'static str, &'static str)] {
        if self.scanning.is_some() && self.focus == Focus::Options {
            return &[("Esc", "Stop reading"), ("2", "Change folder")];
        }
        match self.focus {
            Focus::Options if self.too_big_for().is_some() => &[
                ("Enter", "Choose"),
                ("1-4", "Jump"),
                ("s", "Files left out"),
                ("Esc", "Back"),
            ],
            Focus::Options => &[
                ("Enter", "Choose"),
                ("1-3", "Jump"),
                ("s", "Files left out"),
                ("Esc", "Back"),
            ],
            Focus::Path => &[
                ("Type", "Folder"),
                ("Tab", "Complete"),
                ("Enter", "Use it"),
                ("Esc", "Cancel"),
            ],
            Focus::Skipped => &[("↑/↓", "Scroll"), ("Enter", "Back")],
            Focus::Only => self.picking.as_ref().map_or(&[], PathPick::hints),
        }
    }

    pub fn draw(&self, theme: &Theme, body: Rect, buf: &mut Buffer) {
        let mut y = body.y;
        let heading = match self.mode {
            Mode::Review => "Code Review: every writer reads all of the code",
            _ => "Plan a New Feature: every writer reads all of the code",
        };
        put(buf, body, y, heading, theme.chrome());
        y += 2;
        // The folder box.
        let editing = self.focus == Focus::Path;
        let label = Span::styled("Folder  ", theme.quiet_chrome());
        let path = if editing {
            keep_end(&self.path, usize::from(body.width.saturating_sub(11)))
        } else {
            self.path.clone()
        };
        let mut spans = vec![label, Span::styled(path, theme.chrome())];
        if editing {
            spans.push(Span::styled(
                " ",
                theme.chrome().add_modifier(Modifier::REVERSED),
            ));
        }
        if y < body.bottom() {
            Paragraph::new(Line::from(spans)).render(
                Rect::new(body.x + 1, y, body.width.saturating_sub(2), 1),
                buf,
            );
        }
        y += 1;
        if editing {
            for (i, s) in self.suggestions.iter().enumerate() {
                let style = if self.pick == Some(i) {
                    selected_style(theme)
                } else {
                    theme.body()
                };
                put(buf, body, y, &format!("  {s}"), style);
                y += 1;
            }
            if self.suggestions.is_empty() {
                put(
                    buf,
                    body,
                    y,
                    "  No folder starts like that.",
                    theme.quiet_chrome(),
                );
            }
            return;
        }
        y += 1;
        if self.focus == Focus::Only
            && let Some(pick) = &self.picking
        {
            pick.draw(theme, body, buf, y);
            return;
        }
        match &self.scan {
            Err(message) if message.is_empty() => {
                if let Some(s) = &self.scanning {
                    put(
                        buf,
                        body,
                        y,
                        &format!(
                            "Reading the repo… {}s   (Esc stops)",
                            s.started.elapsed().as_secs()
                        ),
                        theme.quiet_chrome(),
                    );
                }
            }
            Err(message) => {
                for row in wrap(message, usize::from(body.width.saturating_sub(2))) {
                    put(buf, body, y, &row, theme.warning());
                    y += 1;
                }
            }
            Ok(pack) if self.focus == Focus::Skipped => {
                put(
                    buf,
                    body,
                    y,
                    &format!("Left out of {}: {} files", pack.name, pack.skipped.len()),
                    theme.chrome(),
                );
                y += 1;
                let room = usize::from(body.bottom().saturating_sub(y + 2));
                for s in pack.skipped.iter().skip(self.scroll).take(room) {
                    put(
                        buf,
                        body,
                        y,
                        &plain::ellipsize(
                            &format!("{}  ({})", s.path, s.why),
                            usize::from(body.width.saturating_sub(2)),
                        ),
                        theme.body(),
                    );
                    y += 1;
                }
                start::draw_options(
                    theme,
                    body,
                    buf,
                    body.bottom().saturating_sub(1),
                    &["← Back (recommended)"],
                    0,
                );
                return;
            }
            Ok(pack) => {
                // Too big: the warning below carries the one number.
                let tokens = self
                    .too_big_for()
                    .is_none()
                    .then(|| plan_tokens(&self.rooms, pack.text_size()).unwrap_or(pack.est_tokens));
                y = draw_summary(theme, pack, self.is_git, tokens, body, buf, y);
                let width = usize::from(body.width.saturating_sub(2));
                if !self.only.is_empty() {
                    let only = format!("Only         {}", self.only.join(", "));
                    put(buf, body, y, &plain::ellipsize(&only, width), theme.body());
                    y += 1;
                }
                if let Some((kind, room, counted)) = self.too_big_for() {
                    let (counted, room) = codepack::fmt_over(counted, room);
                    let seat = kind.seat_name();
                    let text = match pack.only_file() {
                        Some(file) => format!(
                            "{file} alone is about {counted} tokens, and your plans take up to about {room} per run ({seat} is the smallest). Choose other files."
                        ),
                        None => format!(
                            "Too big for your plans: about {counted} tokens, and they take up to about {room} per run ({seat} is the smallest)."
                        ),
                    };
                    for row in wrap(&text, width) {
                        put(buf, body, y, &row, theme.warning());
                        y += 1;
                    }
                }
            }
        }
        y += 1;
        let items = self.items();
        if usize::from(y) + items.len() <= usize::from(body.bottom()) {
            let labels: Vec<&str> = items.iter().map(|i| i.1.as_str()).collect();
            start::draw_options(theme, body, buf, y, &labels, self.selected);
        } else {
            // Not enough room for the list: a single line that still names the way out.
            put(
                buf,
                body,
                body.bottom().saturating_sub(1),
                if self.too_big_for().is_some() {
                    "Enter chooses folders (recommended) · c change folder · Esc back"
                } else if self.scan.is_ok() {
                    "Enter reads this folder · c change folder · Esc back"
                } else {
                    "c change folder (recommended) · Esc back"
                },
                theme.chrome(),
            );
        }
    }
}

/// The size a plan run shows for the code: counted the way the smallest seat counts it.
pub fn plan_tokens(
    rooms: &[(crate::cli_seats::CliKind, u64)],
    size: (usize, usize),
) -> Option<u64> {
    rooms.first().map(|&(kind, _)| code_tokens(kind, size))
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        if !row.is_empty() && row.chars().count() + 1 + word.chars().count() > width {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(word);
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows
}

/// What reading the repo would include and leave out. Returns the row after it.
fn draw_summary(
    theme: &Theme,
    pack: &Pack,
    is_git: bool,
    tokens: Option<u64>,
    body: Rect,
    buf: &mut Buffer,
    mut y: u16,
) -> u16 {
    let width = usize::from(body.width.saturating_sub(2));
    let mut line = |text: String, style: Style, y: &mut u16| {
        put(buf, body, *y, &plain::ellipsize(&text, width), style);
        *y += 1;
    };
    if is_git {
        line(format!("Repository  {}", pack.name), theme.chrome(), &mut y);
    } else {
        let text = format!(
            "{} is not a git repository: Squad will read every text file under it ({} files)",
            pack.name,
            pack.files.len()
        );
        for row in wrap(&text, width) {
            line(row, theme.warning(), &mut y);
        }
    }
    line(
        format!(
            "Files read   {}  (README {} · manifests {} · source {} · tests {})",
            pack.files.len(),
            pack.count(Class::Readme),
            pack.count(Class::Manifest),
            pack.count(Class::Source),
            pack.count(Class::Test)
        ),
        theme.body(),
        &mut y,
    );
    let why: Vec<String> = pack
        .skip_summary()
        .into_iter()
        .take(3)
        .map(|(why, n)| format!("{why} {n}"))
        .collect();
    line(
        format!(
            "Left out     {} files{}",
            pack.skipped.len(),
            if why.is_empty() {
                String::new()
            } else {
                format!(": {}", why.join(" · "))
            }
        ),
        theme.body(),
        &mut y,
    );
    line(
        format!(
            "Size         {} of code, {} lines{}",
            codepack::fmt_bytes(pack.bytes),
            pack.lines(),
            tokens.map_or_else(String::new, |n| format!(
                ", about {} tokens",
                codepack::fmt_tokens(n)
            ))
        ),
        theme.body(),
        &mut y,
    );
    y
}

/// What the folders box shows for what is typed in it.
pub struct FoldersBox {
    /// Suggestions for the last path typed: path, bytes, and whether it fits by itself.
    pub rows: Vec<(String, u64, bool)>,
    /// The one line about everything typed, and whether it fits.
    pub line: Option<(String, bool)>,
}

/// [`PathPick`]'s answers, for a screen that draws the box itself (the web page).
pub fn folders_box(
    root: &Path,
    files: Vec<(String, u64)>,
    rooms: &[(CliKind, u64)],
    typed: &str,
) -> FoldersBox {
    let mut pick = PathPick::of(Some(root), files, rooms, typed);
    let line = pick.fit_line();
    let rows = std::mem::take(&mut pick.found.paths);
    FoldersBox {
        rows: rows
            .into_iter()
            // As many as the page lists.
            .take(12)
            .map(|(path, bytes)| {
                let fits = pick.fits(&path);
                (path, bytes, fits)
            })
            .collect(),
        line,
    }
}

/// What a key on the fit screen asks the app to do.
#[derive(Debug, PartialEq, Eq)]
pub enum FitAct {
    None,
    Swap,
    NoTests,
    Paths(Vec<String>),
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Swap,
    NoTests,
    Paths,
    Cancel,
}

/// Typing the folders and files to keep, with type-ahead over what would be read.
#[derive(Debug)]
struct PathPick {
    /// Comma separated.
    typed: String,
    files: Vec<(String, u64)>,
    /// Every suggestion for the last path typed; the screen shows six around the mark.
    found: codepack::Suggestions,
    mark: Option<usize>,
    /// Enter has said this choice is too big; the next one takes it anyway.
    warned: bool,
    /// What each writer's plan seat takes per run, smallest first.
    rooms: Vec<(CliKind, u64)>,
    /// What Squad's own words add to a pack of some of `files`.
    own: PackedSize,
    root: Option<PathBuf>,
    /// What the files measured so far take in a pack.
    sizes: RefCell<HashMap<String, PackedSize>>,
}

const SHOWN: usize = 6;
/// A choice up to this size is read to say how big it is, even when it is clearly too big.
const MEASURED_BYTES: u64 = 512 * 1024;

impl PathPick {
    fn new(root: Option<&Path>, rooms: &[(CliKind, u64)]) -> Self {
        let files = root.map(codepack::readable_files).unwrap_or_default();
        Self::of(root, files, rooms, "")
    }

    fn of(
        root: Option<&Path>,
        files: Vec<(String, u64)>,
        rooms: &[(CliKind, u64)],
        typed: &str,
    ) -> Self {
        let own = codepack::own_size(&files);
        let mut pick = Self {
            typed: typed.to_owned(),
            files,
            found: codepack::Suggestions::default(),
            mark: None,
            warned: false,
            rooms: rooms.to_vec(),
            own,
            root: root.map(Path::to_path_buf),
            sizes: RefCell::default(),
        };
        pick.refresh();
        pick
    }

    fn with_typed(mut self, typed: String) -> Self {
        self.typed = typed;
        self.refresh();
        self
    }

    /// Characters and lines of what `wanted` names, once packed. The real files are measured,
    /// so what is called fitting is not refused after all. Only a choice too big to read as
    /// somebody types is estimated from its bytes, when those alone rule it out.
    fn size(&self, wanted: &[String]) -> (usize, usize) {
        let files = || {
            self.files
                .iter()
                .filter(|f| codepack::under_only(&f.0, wanted))
        };
        let guess = |bytes: u64| {
            let lines = bytes as usize / 35;
            let chars = bytes as usize + lines * 7;
            PackedSize {
                chars,
                lines,
                bytes: chars,
            }
        };
        let bytes = files().map(|f| f.1).sum();
        // The smallest seat decides, and none counts fewer than a token for four characters.
        let smallest = self.rooms.first().map_or(0, |r| r.1);
        if bytes > MEASURED_BYTES && bytes / 4 > smallest {
            return (self.own + guess(bytes)).text();
        }
        let mut sizes = self.sizes.borrow_mut();
        files()
            .fold(self.own, |total, (path, bytes)| {
                let size = *sizes.entry(path.clone()).or_insert_with(|| {
                    let root = self.root.as_deref();
                    root.and_then(|root| codepack::packed_size(root, path))
                        .unwrap_or_else(|| guess(*bytes))
                });
                total + size
            })
            .text()
    }

    fn last(&self) -> &str {
        self.typed.rsplit(',').next().unwrap_or("").trim_start()
    }

    fn refresh(&mut self) {
        self.found = codepack::suggest_paths(&self.files, self.last());
        self.mark = None;
        self.warned = false;
    }

    fn chosen(&self) -> Vec<String> {
        self.typed
            .split(',')
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// Enter: take the marked suggestion, or else hand over the typed paths, if any.
    fn enter(&mut self) -> Option<Vec<String>> {
        if let Some(mark) = self.mark {
            self.take(mark);
            return None;
        }
        let chosen = self.chosen();
        if !self.warned && self.too_big() {
            self.warned = true;
            return None;
        }
        Some(chosen).filter(|c| !c.is_empty())
    }

    fn too_big(&self) -> bool {
        self.fit_line().is_some_and(|(_, fits)| !fits)
    }

    /// Put a suggestion in place of the last path typed.
    fn take(&mut self, index: usize) {
        if let Some((name, _)) = self.found.paths.get(index) {
            let name = name.clone();
            self.replace_last(&name);
        }
    }

    fn replace_last(&mut self, with: &str) {
        let head = self.typed.len() - self.typed.rsplit(',').next().map_or(0, str::len);
        self.typed.truncate(head);
        if head > 0 {
            self.typed.push(' ');
        }
        self.typed.push_str(with);
        self.refresh();
    }

    fn paste(&mut self, text: &str) {
        self.typed.extend(text.chars().filter(|c| !c.is_control()));
        self.refresh();
    }

    /// Editing keys. Enter and Esc belong to the screen that holds the box.
    fn key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let n = self.found.paths.len();
        match key.code {
            // Past either end is the typed text again.
            KeyCode::Down if n > 0 => {
                self.mark = Some(self.mark.map_or(0, |i| i + 1)).filter(|i| *i < n);
                return;
            }
            KeyCode::Up if n > 0 => {
                self.mark = self.mark.map_or(Some(n - 1), |i| i.checked_sub(1));
                return;
            }
            KeyCode::Tab => return self.complete(),
            KeyCode::Backspace => {
                self.typed.pop();
            }
            KeyCode::Char('u') if ctrl => self.typed.clear(),
            KeyCode::Char(c) if !ctrl => self.typed.push(c),
            _ => return,
        }
        self.refresh();
    }

    fn complete(&mut self) {
        if let Some(mark) = self.mark {
            return self.take(mark);
        }
        if self.found.continuing == 0 {
            return self.take(0);
        }
        let names: Vec<String> = self.found.paths[..self.found.continuing]
            .iter()
            .map(|m| m.0.clone())
            .collect();
        let target = codepack::common_prefix(&names);
        let typed = self.last().trim_start_matches("./");
        // As long as before but in the real case is a step too.
        if target.len() >= typed.len() && target != typed {
            self.replace_last(&target);
        }
    }

    fn hints(&self) -> &'static [(&'static str, &'static str)] {
        if self.found.paths.is_empty() && self.chosen().is_empty() {
            return &[("Esc", "Back")];
        }
        if self.mark.is_some() {
            return &[("↑/↓", "Move"), ("Enter", "Take it"), ("Esc", "Back")];
        }
        if self.chosen().is_empty() {
            return &[("↑/↓", "Mark"), ("Tab", "Complete"), ("Esc", "Back")];
        }
        macro_rules! keys {
            ($enter:literal) => {
                if self.found.paths.is_empty() {
                    &[("Enter", $enter), ("Esc", "Back")]
                } else if self.found.continuing == 0 {
                    &[
                        ("↑/↓", "Mark"),
                        ("Tab", "Take the first"),
                        ("Enter", $enter),
                        ("Esc", "Back"),
                    ]
                } else {
                    &[
                        ("↑/↓", "Mark"),
                        ("Tab", "Complete"),
                        ("Enter", $enter),
                        ("Esc", "Back"),
                    ]
                }
            };
        }
        match (self.too_big(), self.warned) {
            (false, _) => keys!("Use typed"),
            (true, false) => keys!("What now"),
            (true, true) => keys!("Other ways"),
        }
    }

    /// Whether these files fit every plan seat in one run, said in one line. Nothing while
    /// the typed text does not name files yet.
    fn fit_line(&self) -> Option<(String, bool)> {
        let chosen = self.chosen();
        let named = |one: &String| {
            let one = std::slice::from_ref(one);
            self.files.iter().any(|f| codepack::under_only(&f.0, one))
        };
        if chosen.is_empty() || !chosen.iter().all(named) {
            return None;
        }
        let size = self.size(&chosen);
        let over = |&&(kind, room): &&(CliKind, u64)| code_tokens(kind, size) > room;
        // Smallest first, so the first seat it does not fit is the one that decides.
        let refusing = self.rooms.iter().find(over);
        let &(kind, room) = refusing.or_else(|| self.rooms.first())?;
        let tokens = code_tokens(kind, size);
        Some(if refusing.is_some() {
            let (about, room) = codepack::fmt_over(tokens, room);
            let seat = kind.seat_name();
            let text = format!("About {about} tokens: too big for {seat} ({room}).");
            (text, false)
        } else {
            let about = codepack::fmt_tokens(tokens);
            (format!("About {about} tokens: fits your plans."), true)
        })
    }

    fn fits(&self, path: &str) -> bool {
        let only = [path.to_owned()];
        // Every row on screen asks, so what is clearly too big is not read for it.
        let Some(&(_, smallest)) = self.rooms.first() else {
            return false;
        };
        let inside = self
            .files
            .iter()
            .filter(|f| codepack::under_only(&f.0, &only));
        if inside.map(|f| f.1).sum::<u64>() / 4 > smallest {
            return false;
        }
        let size = self.size(&only);
        self.rooms
            .iter()
            .all(|&(kind, room)| code_tokens(kind, size) <= room)
    }

    fn draw(&self, theme: &Theme, body: Rect, buf: &mut Buffer, mut y: u16) {
        put(
            buf,
            body,
            y,
            "Folders or files to read (comma separated)",
            theme.chrome(),
        );
        y += 1;
        // The end of a long text, where the typing is; one column is the cursor's.
        let shown = keep_end(&self.typed, usize::from(body.width.saturating_sub(3)));
        let line = Line::from(vec![
            Span::styled(shown, theme.chrome()),
            Span::styled(" ", theme.chrome().add_modifier(Modifier::REVERSED)),
        ]);
        if y < body.bottom() {
            Paragraph::new(line).render(
                Rect::new(body.x + 1, y, body.width.saturating_sub(2), 1),
                buf,
            );
        }
        y += 1;
        if let Some((mut text, fits)) = self.fit_line() {
            let style = if fits {
                theme.accent()
            } else {
                theme.warning()
            };
            if self.warned {
                text.push_str(
                    " Choose less (recommended), or press Enter again to keep it and see the \
                     other ways.",
                );
            }
            for row in wrap(&text, usize::from(body.width.saturating_sub(2))) {
                put(buf, body, y, &row, style);
                y += 1;
            }
        } else {
            y += 1;
        }
        let last = self.last().trim_end();
        let nothing = self.found.paths.is_empty()
            && !last.is_empty()
            && !self
                .files
                .iter()
                .any(|f| codepack::under_only(&f.0, &[last.to_owned()]));
        if nothing {
            put(buf, body, y, "No folder or file matches.", theme.warning());
            put(
                buf,
                body,
                y + 1,
                "Delete some letters (recommended), or press Esc to go back.",
                theme.quiet_chrome(),
            );
            return;
        }
        let from = self.mark.map_or(0, |m| m.saturating_sub(SHOWN - 1));
        let mut any_fits = false;
        for (i, (name, bytes)) in self.found.paths.iter().enumerate().skip(from).take(SHOWN) {
            let fits = self.fits(name);
            any_fits |= fits;
            let marked = self.mark == Some(i);
            let pointer = if marked { "> " } else { "  " };
            let tail = format!(
                "  {}{}",
                codepack::fmt_bytes(*bytes),
                if fits { "  fits" } else { "" }
            );
            let room = usize::from(body.width).saturating_sub(tail.len() + 4);
            let row = format!("{pointer}{}{tail}", keep_end(name, room));
            let style = if marked {
                selected_style(theme)
            } else {
                theme.body()
            };
            put(buf, body, y, &row, style);
            y += 1;
        }
        if any_fits {
            put(
                buf,
                body,
                y,
                "fits = small enough by itself to read in one run",
                theme.quiet_chrome(),
            );
        }
    }
}

/// Text cut at the front to fit `width` columns, so its end stays on screen.
fn keep_end(text: &str, width: usize) -> String {
    use squad_ui::text::{boundaries, display_width};
    let (mut used, mut start) = (0, text.len());
    // From the end, so a very long text costs no more than what is shown.
    for part in boundaries(text).windows(2).rev() {
        used += display_width(&text[part[0]..part[1]]);
        if used > width {
            return format!("…{}", &text[start..]);
        }
        if used < width {
            start = part[0];
        }
    }
    text.to_owned()
}

/// The fit check's screen: which models cannot hold the pack, and the ways out.
#[derive(Debug)]
pub struct FitView {
    pub report: FitReport,
    root: Option<std::path::PathBuf>,
    items: Vec<(Choice, String)>,
    selected: usize,
    /// Typing the paths to keep, when the choice was made.
    paths: Option<PathPick>,
    plans: Option<PlanSize>,
    /// What the folders box opens with: the paths already tried, or left with Esc.
    typed: String,
}

/// How big the code is against what the plan seats take.
#[derive(Clone, Debug)]
pub struct PlanSize {
    pub code_tokens: u64,
    /// The seat to plan for and the code it takes, when known.
    pub seat: Option<(CliKind, u64)>,
    /// More than one seat is too small for this code, and `seat` is the smallest.
    pub smallest: bool,
    /// Every writer still in the run, for judging what is typed in the folders box.
    pub rooms: Vec<(CliKind, u64)>,
}

impl PlanSize {
    pub fn lines(&self) -> [String; 2] {
        let code = format!(
            "This code is about {} tokens.",
            codepack::fmt_tokens(self.code_tokens)
        );
        let room = self.seat.map_or_else(
            || "That is more than your plans take in one run.".into(),
            |(kind, room)| {
                let (seat, room) = (kind.seat_name(), codepack::fmt_tokens(room));
                if self.smallest {
                    format!("The {seat} seat is the smallest: up to about {room} per run.")
                } else {
                    format!("The {seat} seat takes up to about {room} per run.")
                }
            },
        );
        [code, room]
    }
}

impl FitView {
    pub fn new(report: FitReport, root: Option<&Path>) -> Self {
        let mut items = Vec::new();
        if !report.swap_to.is_empty() {
            items.push((
                Choice::Swap,
                "Swap in models that fit (recommended)".to_owned(),
            ));
        }
        if report.can_trim && report.has_tests {
            items.push((Choice::NoTests, "Leave out the tests".to_owned()));
        }
        if report.can_trim {
            items.push((
                Choice::Paths,
                "Limit to some folders or files (type-ahead)".to_owned(),
            ));
        }
        items.push((Choice::Cancel, "Cancel; nothing is sent".to_owned()));
        // Without a swap the first remaining choice is the recommended one.
        if report.swap_to.is_empty()
            && let Some((_, label)) = items.first_mut()
            && !label.contains("Cancel")
        {
            label.push_str(" (recommended)");
        }
        Self {
            report,
            root: root.map(Path::to_path_buf),
            items,
            selected: 0,
            paths: None,
            plans: None,
            typed: String::new(),
        }
    }

    /// Pasted text goes into the folders box when it is open.
    pub fn paste(&mut self, text: &str) {
        if let Some(pick) = &mut self.paths {
            pick.paste(text);
        }
    }

    /// Opened from a plan seat that refused the prompt, not from the paid size check.
    pub fn for_plans(mut self, plans: PlanSize) -> Self {
        self.plans = Some(plans);
        self
    }

    /// The paths the refused run was narrowed to, so they can be cut down, not typed again.
    pub fn with_typed(mut self, typed: String) -> Self {
        self.typed = typed;
        self
    }

    fn pick(&mut self, index: usize) -> FitAct {
        match self.items.get(index).map(|i| i.0) {
            Some(Choice::Swap) => FitAct::Swap,
            Some(Choice::NoTests) => FitAct::NoTests,
            Some(Choice::Paths) => {
                let rooms = self.plans.as_ref().map_or(&[][..], |p| &p.rooms);
                let pick = PathPick::new(self.root.as_deref(), rooms);
                self.paths = Some(pick.with_typed(self.typed.clone()));
                FitAct::None
            }
            Some(Choice::Cancel) => FitAct::Cancel,
            None => FitAct::None,
        }
    }

    pub fn key(&mut self, key: KeyEvent) -> FitAct {
        if let Some(pick) = &mut self.paths {
            match key.code {
                KeyCode::Esc => {
                    self.typed = std::mem::take(&mut pick.typed);
                    self.paths = None;
                }
                KeyCode::Enter => {
                    if let Some(list) = pick.enter() {
                        return FitAct::Paths(list);
                    }
                }
                _ => pick.key(key),
            }
            return FitAct::None;
        }
        let n = self.items.len();
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected = (self.selected + n - 1) % n;
                FitAct::None
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.selected = (self.selected + 1) % n;
                FitAct::None
            }
            KeyCode::Enter => self.pick(self.selected),
            KeyCode::Esc | KeyCode::Char('q') => FitAct::Cancel,
            KeyCode::Char(c @ '1'..='9') => {
                let i = usize::from(c as u8 - b'1');
                if i < n { self.pick(i) } else { FitAct::None }
            }
            _ => FitAct::None,
        }
    }

    pub fn hints(&self) -> &'static [(&'static str, &'static str)] {
        if let Some(pick) = &self.paths {
            pick.hints()
        } else {
            &[("Enter", "Choose"), ("1-4", "Jump"), ("Esc", "Cancel")]
        }
    }

    pub fn draw(&self, theme: &Theme, body: Rect, buf: &mut Buffer) {
        let mut y = body.y;
        let r = &self.report;
        let width = usize::from(body.width.saturating_sub(2));
        let (title, size) = match &self.plans {
            Some(plans) => {
                let [code, room] = plans.lines();
                // The open box says how big its own choice is: one figure at a time.
                let size = match self.paths {
                    Some(_) => vec![room],
                    None => vec![code, room],
                };
                ("The code is too big for your plans", size)
            }
            None => (
                "The code is too big for some models",
                vec![format!(
                    "Each call needs about {} tokens (code {}, prompt, room to answer).",
                    codepack::fmt_tokens(r.needed),
                    codepack::fmt_tokens(r.pack_tokens)
                )],
            ),
        };
        put(buf, body, y, title, theme.chrome());
        y += 1;
        for line in size {
            put(
                buf,
                body,
                y,
                &plain::ellipsize(&line, width),
                theme.quiet_chrome(),
            );
            y += 1;
        }
        y += 1;
        for row in &r.too_small {
            put(
                buf,
                body,
                y,
                &plain::ellipsize(
                    &if row.context == 0 {
                        // A window of 0 means the model takes no images (Design Review).
                        format!(
                            "{}: {} cannot look at screenshots (text only)",
                            row.who,
                            crate::engine::short_model(&row.model)
                        )
                    } else {
                        format!(
                            "{}: {} holds only {} tokens",
                            row.who,
                            crate::engine::short_model(&row.model),
                            codepack::fmt_tokens(row.context)
                        )
                    },
                    usize::from(body.width.saturating_sub(2)),
                ),
                theme.warning(),
            );
            y += 1;
            if y + 6 >= body.bottom() {
                break;
            }
        }
        for (from, to) in &r.swap_to {
            put(
                buf,
                body,
                y,
                &plain::ellipsize(
                    &format!(
                        "Swap: {} -> {}",
                        crate::engine::short_model(from),
                        crate::engine::short_model(to)
                    ),
                    usize::from(body.width.saturating_sub(2)),
                ),
                theme.accent(),
            );
            y += 1;
            if y + 6 >= body.bottom() {
                break;
            }
        }
        if r.can_trim && r.tests_cut > 0 && y + 6 < body.bottom() {
            // Count first, so a narrow screen still shows it.
            put(
                buf,
                body,
                y,
                &plain::ellipsize(
                    &format!(
                        "{} test files already cut by the {} limit ({}).",
                        r.tests_cut,
                        codepack::fmt_bytes(codepack::MAX_PACK_BYTES),
                        if r.has_tests {
                            "some tests remain"
                        } else {
                            "all of the tests"
                        }
                    ),
                    usize::from(body.width.saturating_sub(2)),
                ),
                theme.quiet_chrome(),
            );
            y += 1;
        }
        y += 1;
        if let Some(pick) = &self.paths {
            pick.draw(theme, body, buf, y);
            return;
        }
        let labels: Vec<&str> = self.items.iter().map(|(_, l)| l.as_str()).collect();
        start::draw_options(theme, body, buf, y, &labels, self.selected);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hint_rotates_and_fades_and_holds_still_without_motion() {
        let (first, _) = rotating_hint(Duration::ZERO, true);
        let (later, _) = rotating_hint(Duration::from_millis(4000), true);
        assert_ne!(first, later);
        assert_eq!(
            rotating_hint(Duration::from_millis(9000), false).0,
            FEATURE_HINTS[0]
        );
        let (_, fade_in) = rotating_hint(Duration::from_millis(100), true);
        let (_, solid) = rotating_hint(Duration::from_millis(2000), true);
        assert!(fade_in < solid);
        assert!((solid - 1.0).abs() < f32::EPSILON);
    }

    fn picker(rooms: &[(CliKind, u64)]) -> PathPick {
        let mut pick = PathPick::new(None, rooms);
        pick.files = [
            ("crates/cli/src/web/mod.rs", 200_000),
            ("crates/cli/src/web/page.rs", 3_000),
            ("crates/cli/src/app.rs", 40_000),
        ]
        .map(|(path, bytes)| (path.to_owned(), bytes))
        .into();
        pick.refresh();
        pick
    }

    fn press(pick: &mut PathPick, code: KeyCode) {
        pick.key(KeyEvent::new(code, KeyModifiers::NONE));
    }

    fn seen(pick: &PathPick) -> String {
        let area = Rect::new(0, 0, 80, 20);
        let mut buf = Buffer::empty(area);
        let theme = Theme::new(squad_ui::fx::ColorTier::NoColor);
        pick.draw(&theme, area, &mut buf, 0);
        buf.content()
            .chunks(80)
            .map(|row| {
                let row: String = row.iter().map(|c| c.symbol()).collect();
                row.trim_end().to_owned() + "\n"
            })
            .collect()
    }

    #[test]
    fn suggestions_can_be_marked_and_taken_without_typing() {
        let mut pick = picker(&[]);
        press(&mut pick, KeyCode::Down);
        assert!(seen(&pick).contains("> crates/"), "{}", seen(&pick));
        assert!(pick.hints().contains(&("Enter", "Take it")));
        assert_eq!(pick.enter(), None);
        assert_eq!(pick.typed, "crates/");
        // Nothing marked: Enter uses what is typed, and the key line says so only then.
        assert!(pick.hints().contains(&("Enter", "Use typed")));
        assert!(!picker(&[]).hints().iter().any(|h| h.0 == "Enter"));
        assert_eq!(pick.enter(), Some(vec!["crates/".to_owned()]));
        press(&mut pick, KeyCode::Up);
        assert_eq!(pick.mark, Some(pick.found.paths.len() - 1));
        press(&mut pick, KeyCode::Down);
        assert_eq!(pick.mark, None);
    }

    #[test]
    fn tab_takes_the_first_match_from_the_middle_of_a_path() {
        let mut pick = picker(&[]);
        pick.paste("app.rs, WEB");
        assert!(pick.hints().contains(&("Tab", "Take the first")));
        press(&mut pick, KeyCode::Tab);
        assert_eq!(pick.typed, "app.rs, crates/cli/src/web/");
        assert!(pick.hints().contains(&("Tab", "Complete")));
        // The way a shell writes a path is no obstacle.
        pick.typed = "./crates/cli/src/w".into();
        pick.refresh();
        press(&mut pick, KeyCode::Tab);
        assert_eq!(pick.typed, "crates/cli/src/web/");
        pick.typed = "CRATES/CLI/SRC/".into();
        pick.refresh();
        press(&mut pick, KeyCode::Tab);
        assert_eq!(pick.typed, "crates/cli/src/");
        assert_eq!(PathPick::new(None, &[]).hints(), &[("Esc", "Back")]);
    }

    #[test]
    fn what_the_box_calls_fitting_is_never_smaller_than_the_real_pack() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("tests")).unwrap();
        for file in 0..40 {
            let test = |n| format!("#[test]\nfn renamed_total_{file}_{n}_adds_up() {{}}\n");
            let tests: String = (0..30).map(test).collect();
            std::fs::write(root.join(format!("tests/app_{file}.rs")), tests).unwrap();
        }
        let options = codepack::PackOptions {
            include_tests: true,
            only: vec!["src/app.rs".to_owned()],
        };
        // Usual lines, and lines so short that their numbers weigh more than they do.
        for (line, count) in [
            ("    let renamed_total = add(first);\n", 400),
            ("}\n", 9_000),
        ] {
            std::fs::write(root.join("src/app.rs"), line.repeat(count)).unwrap();
            let pack = codepack::build(root, &options).unwrap();
            for kind in [CliKind::Antigravity, CliKind::Claude, CliKind::Codex] {
                let real = code_tokens(kind, pack.text_size());
                let mut pick = PathPick::new(Some(root), &[(kind, real - 1)]);
                assert!(!pick.fits("src/app.rs"), "{kind:?}: one over {real}");
                pick.paste("src/app.rs");
                assert!(seen(&pick).contains("too big for"), "{}", seen(&pick));
                // Nor far bigger: the list of left-out tests is all that is guessed.
                let pick = PathPick::new(Some(root), &[(kind, real + 6_000)]);
                assert!(
                    pick.fits("src/app.rs"),
                    "{kind:?}: {real} and room to spare"
                );
            }
        }
    }

    #[test]
    fn a_row_that_is_clearly_too_big_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("app.rs"), "}\n".repeat(9_000)).unwrap();
        let pick = PathPick::new(Some(root), &[(CliKind::Antigravity, 1_000)]);
        assert!(!pick.fits("app.rs"));
        assert!(
            pick.sizes.borrow().is_empty(),
            "read for a mark in the list"
        );
    }

    #[test]
    fn a_size_that_rounds_to_its_limit_is_shown_exactly() {
        assert_eq!(
            codepack::fmt_over(29_040, 29_000),
            ("29040".into(), "29000".into())
        );
        assert_eq!(
            codepack::fmt_over(29_100, 29_000),
            ("29.1k".into(), "29.0k".into())
        );
    }

    #[test]
    fn a_choice_that_is_far_too_big_shows_its_real_size() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("app.rs"), "}\n".repeat(9_000)).unwrap();
        let only = vec!["app.rs".to_owned()];
        let options = codepack::PackOptions {
            include_tests: true,
            only: only.clone(),
        };
        let kind = CliKind::Antigravity;
        let real = code_tokens(kind, codepack::build(root, &options).unwrap().text_size());
        let pick = PathPick::new(Some(root), &[(kind, 1_000)]);
        let said = code_tokens(kind, pick.size(&only));
        assert!((real..real + 500).contains(&said), "{said} for {real}");
    }

    #[test]
    fn a_long_list_of_short_test_names_is_counted_line_by_line() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("tests")).unwrap();
        for file in 0..900 {
            std::fs::write(root.join(format!("tests/{file}.c")), "int x;\n").unwrap();
        }
        std::fs::write(root.join("app.c"), "int main(void) { return 0; }\n").unwrap();
        let options = codepack::PackOptions {
            include_tests: true,
            only: vec!["app.c".to_owned()],
        };
        let pack = codepack::build(root, &options).unwrap();
        for kind in [CliKind::Antigravity, CliKind::Claude, CliKind::Codex] {
            let real = code_tokens(kind, pack.text_size());
            let pick = PathPick::new(Some(root), &[(kind, real - 1)]);
            assert!(!pick.fits("app.c"), "{kind:?}: one over {real}");
        }
    }

    #[test]
    fn a_path_that_matches_nothing_says_so() {
        let mut pick = picker(&[]);
        pick.paste("zzz");
        assert!(seen(&pick).contains("No folder or file matches."));
        // A whole file name matches only itself, which is not "nothing".
        press(&mut pick, KeyCode::Char('u'));
        pick.typed = "crates/cli/src/app.rs".into();
        pick.refresh();
        assert!(!seen(&pick).contains("No folder or file matches."));
    }

    #[test]
    fn the_box_says_what_fits_before_enter() {
        let rooms = [(CliKind::Antigravity, 29_000), (CliKind::Claude, 101_000)];
        let mut pick = picker(&rooms);
        pick.paste("crates/cli/src/app.rs");
        let text = seen(&pick);
        assert!(
            text.contains("About 16.4k tokens: fits your plans."),
            "{text}"
        );
        pick.typed.clear();
        pick.paste("crates/cli/src/web/");
        let text = seen(&pick);
        assert!(
            text.contains("About 81.6k tokens: too big for Gemini (29.0k)."),
            "{text}"
        );
        // In the list, what fits by itself carries the word, with a legend.
        assert!(text.contains("page.rs  3 KB  fits\n"), "{text}");
        assert!(text.contains("mod.rs  196 KB\n"), "{text}");
        assert!(text.contains("fits = small enough"), "{text}");
        // A name that is only half typed says nothing, and no mark means no legend.
        pick.typed = "crates/cli/src/web/mod".into();
        pick.refresh();
        let text = seen(&pick);
        assert!(!text.contains("tokens") && !text.contains("fits"), "{text}");
    }
    const WEB: [(CliKind, u64); 2] = [(CliKind::Antigravity, 29_000), (CliKind::Claude, 101_000)];

    fn words(pick: &PathPick) -> String {
        let text = seen(pick);
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_first_enter_on_a_too_big_choice_stays_in_the_box() {
        let mut pick = picker(&WEB);
        pick.paste("crates/cli/src/web/");
        assert!(pick.hints().contains(&("Enter", "What now")));
        assert_eq!(pick.enter(), None);
        assert!(
            words(&pick).contains(
                "too big for Gemini (29.0k). Choose less (recommended), or press Enter \
                 again to keep it and see the other ways."
            ),
            "{}",
            seen(&pick)
        );
        assert!(pick.hints().contains(&("Enter", "Other ways")));
        assert_eq!(pick.enter(), Some(vec!["crates/cli/src/web/".to_owned()]));
        // Changing the text arms it again.
        press(&mut pick, KeyCode::Backspace);
        press(&mut pick, KeyCode::Char('/'));
        assert_eq!(pick.enter(), None);
        // A choice that fits goes at once.
        let mut pick = picker(&WEB);
        pick.paste("crates/cli/src/app.rs");
        assert!(pick.enter().is_some());
    }

    #[test]
    fn a_long_choice_shows_its_end() {
        let mut pick = picker(&WEB);
        let typed = format!(
            "{}crates/cli/src/app.rs",
            "crates/cli/src/web/page.rs, ".repeat(4)
        );
        pick.paste(&typed);
        let row = seen(&pick).lines().nth(1).unwrap().to_owned();
        assert!(row.starts_with(" …"), "{row}");
        assert!(row.ends_with("crates/cli/src/app.rs"), "{row}");
        // Wide characters take two columns each.
        let cut = keep_end("日本語日本語abc", 8);
        assert_eq!(cut, "…本語abc");
        assert_eq!(keep_end("日本語", 6), "日本語");
        assert_eq!(keep_end("日本語a", 6), "…本語a");
        assert_eq!(keep_end("abcdef", 5), "…cdef");
    }

    #[test]
    fn the_box_comes_back_with_what_was_typed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("web")).unwrap();
        std::fs::write(dir.path().join("web/a.rs"), "fn a() {}\n".repeat(50)).unwrap();
        std::fs::write(dir.path().join("web/b.rs"), "fn b() {}\n").unwrap();
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        let report = FitReport {
            kind: crate::engine::Kind::Members,
            too_small: vec![],
            needed: 0,
            pack_tokens: 0,
            swap_to: vec![],
            can_trim: true,
            has_tests: false,
            tests_cut: 0,
        };
        let mut view = FitView::new(report, Some(dir.path())).with_typed("web/b.rs, web/".into());
        view.key(key(KeyCode::Enter));
        let pick = view.paths.as_ref().unwrap();
        assert_eq!(pick.typed, "web/b.rs, web/");
        assert_eq!(pick.found.paths[0].0, "web/a.rs");
        // Esc keeps the edit.
        view.key(key(KeyCode::Char('a')));
        view.key(key(KeyCode::Esc));
        view.key(key(KeyCode::Enter));
        assert_eq!(view.paths.as_ref().unwrap().typed, "web/b.rs, web/a");

        let mut repo =
            RepoView::open(Mode::Review, dir.path()).with_rooms(vec![(CliKind::Claude, 1)]);
        let settle = |repo: &mut RepoView| {
            while repo.is_scanning() {
                repo.poll();
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        settle(&mut repo);
        repo.key(key(KeyCode::Enter));
        repo.paste("web/b");
        repo.key(key(KeyCode::Esc));
        repo.key(key(KeyCode::Enter));
        assert_eq!(repo.picking.as_ref().unwrap().typed, "web/b");
        repo.paste(".rs");
        repo.key(key(KeyCode::Enter));
        repo.key(key(KeyCode::Enter));
        settle(&mut repo);
        repo.key(key(KeyCode::Enter));
        assert_eq!(repo.picking.as_ref().unwrap().typed, "web/b.rs");
    }
}
