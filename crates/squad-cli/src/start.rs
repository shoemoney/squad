//! The start menu and the saved-plan picker: state, keys and drawing. `App` owns one of each and
//! turns the [`Act`] they return into screen changes.
use chrono::{DateTime, Local};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};
use squad_ui::{text::display_width, theme::Theme};
use std::path::{Path, PathBuf};

/// What a key on the menu or the picker asks the app to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Act {
    None,
    Plan,
    /// Plan a New Feature: pick a repository, then describe the feature.
    Feature,
    /// Code Review: pick a repository; every writer reads all of its code.
    Review,
    /// Design Review: a page address, screenshots of it, and optionally a repository.
    Design,
    /// Start Debate: straight to the question box with the default models.
    QuickDebate,
    /// Custom debate: pick the models and the rounds first.
    Debate,
    Saved,
    Seats,
    Quit,
    Back,
    Open(PathBuf),
    /// A folder under `./squad-debates/`.
    OpenDebate(PathBuf),
}

pub const PLAN_LABEL: &str = "💡 Plan My Idea (recommended)";
pub const FEATURE_LABEL: &str = "🧩 Plan a New Feature";
pub const REVIEW_LABEL: &str = "🔍 Code Review";
pub const DESIGN_LABEL: &str = "🎨 Design Review";
pub const QUICK_LABEL: &str = "🥊 Start Debate";
pub const DEBATE_LABEL: &str = "🔧 Custom debate";
const SAVED_LABEL: &str = "📂 Open a saved plan or debate";
const QUIT_LABEL: &str = "🚪 Quit";

/// How many options the menu has.
pub const MENU_LEN: usize = 8;

/// The eight start options.
#[derive(Debug, Default)]
pub struct Menu {
    pub selected: usize,
}

impl Menu {
    /// The option a number key picks, 1 to 8, in menu order.
    fn option(index: usize) -> Act {
        match index {
            0 => Act::Plan,
            1 => Act::Feature,
            2 => Act::Review,
            3 => Act::Design,
            4 => Act::QuickDebate,
            5 => Act::Debate,
            6 => Act::Saved,
            _ => Act::Quit,
        }
    }

    pub fn key(&mut self, key: KeyEvent) -> Act {
        match key.code {
            KeyCode::Char('S') => Act::Seats,
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected = (self.selected + MENU_LEN - 1) % MENU_LEN;
                Act::None
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => {
                self.selected = (self.selected + 1) % MENU_LEN;
                Act::None
            }
            KeyCode::Char(c @ '1'..='8') => Self::option(usize::from(c as u8 - b'1')),
            KeyCode::Esc | KeyCode::Char('q') => Act::Quit,
            KeyCode::Enter => Self::option(self.selected),
            _ => Act::None,
        }
    }
}

/// One run folder under `squad-prds`.
#[derive(Clone, Debug)]
pub struct RunRow {
    pub name: String,
    pub path: PathBuf,
    pub modified: std::time::SystemTime,
    pub writers: usize,
    pub ultimate: bool,
    pub v2: bool,
    /// How the run was made (plans only; a debate is `Plan`).
    pub mode: crate::modes::Mode,
    /// A saved debate (`./squad-debates/`), not a plan.
    pub debate: bool,
    /// For a debate: whether its summary file exists.
    pub summary: bool,
}

impl RunRow {
    fn date(&self) -> String {
        DateTime::<Local>::from(self.modified)
            .format("%Y-%m-%d %H:%M")
            .to_string()
    }
    fn summary(&self) -> String {
        if self.debate {
            return format!(
                "{}  debate  summary {}",
                self.date(),
                if self.summary { "yes" } else { "no" }
            );
        }
        let yes = |b: bool| if b { "yes" } else { "no" };
        if self.mode.is_code() {
            // A code run's word replaces "writer".
            return format!(
                "{}  {} {} {}  Ultimate {}  v2 {}",
                self.date(),
                self.mode.tag(),
                self.writers,
                crate::price_words::words(self.mode, "PRDs"),
                yes(self.ultimate),
                yes(self.v2)
            );
        }
        format!(
            "{}  {} writer PRDs  Ultimate {}  v2 {}",
            self.date(),
            self.writers,
            yes(self.ultimate),
            yes(self.v2)
        )
    }
}

/// Run folders under `base/squad-prds`, newest first. A folder with nothing Squad wrote is skipped.
pub fn scan(base: &Path) -> Vec<RunRow> {
    let read = std::fs::read_dir(base.join("squad-prds"))
        .into_iter()
        .flatten();
    let mut rows: Vec<RunRow> = read
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            let (mut writers, mut ultimate, mut v2, mut newest) =
                (0, false, false, e.metadata().ok()?.modified().ok()?);
            for f in std::fs::read_dir(e.path()).ok()?.flatten() {
                let file = f.file_name().to_string_lossy().into_owned();
                if let Some(t) = f.metadata().ok().and_then(|m| m.modified().ok()) {
                    newest = newest.max(t);
                }
                if file.ends_with("-ultimate-v2.prd.md") {
                    v2 = true;
                } else if file.ends_with("-ultimate.prd.md") {
                    ultimate = true;
                } else if file.ends_with(".prd.md") && file != format!("{name}.prd.md") {
                    // `<folder>.prd.md` is a code run's final file, not a writer's PRD.
                    writers += 1;
                }
            }
            let mode = crate::files::read_code_info(&e.path())
                .map_or(crate::modes::Mode::Plan, |c| {
                    crate::modes::Mode::from_key(&c.mode)
                });
            Some(RunRow {
                name,
                path: e.path(),
                modified: newest,
                writers,
                ultimate,
                v2,
                mode,
                debate: false,
                summary: false,
            })
        })
        .collect();
    rows.extend(scan_debates(base));
    rows.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    rows
}

/// Debate folders under `base/squad-debates`: each holds a `…-debate-log.md`.
fn scan_debates(base: &Path) -> Vec<RunRow> {
    let Ok(read) = std::fs::read_dir(base.join("squad-debates")) else {
        return Vec::new();
    };
    read.flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            let (mut log, mut summary) = (false, false);
            let mut newest = e.metadata().ok()?.modified().ok()?;
            for f in std::fs::read_dir(e.path()).ok()?.flatten() {
                let file = f.file_name().to_string_lossy().into_owned();
                if let Some(t) = f.metadata().ok().and_then(|m| m.modified().ok()) {
                    newest = newest.max(t);
                }
                log |= file.ends_with("-debate-log.md");
                summary |= file.ends_with("-debate-summary.md");
            }
            log.then(|| RunRow {
                name,
                path: e.path(),
                modified: newest,
                writers: 0,
                ultimate: false,
                v2: false,
                mode: crate::modes::Mode::Plan,
                debate: true,
                summary,
            })
        })
        .collect()
}

/// The saved-plan picker with type-ahead filtering.
#[derive(Debug, Default)]
pub struct Picker {
    rows: Vec<RunRow>,
    pub filter: String,
    pub selected: usize,
    /// On the empty state: 0 is Plan My Idea, 1 is Back.
    pub empty_choice: usize,
    pub error: Option<String>,
}

impl Picker {
    pub fn open(base: &Path) -> Self {
        Self {
            rows: scan(base),
            ..Self::default()
        }
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn shown(&self) -> Vec<&RunRow> {
        let needle = self.filter.to_lowercase();
        self.rows
            .iter()
            .filter(|r| r.name.to_lowercase().contains(&needle))
            .collect()
    }
    pub fn fail(&mut self, message: String) {
        self.error = Some(message);
    }
    pub fn key(&mut self, key: KeyEvent) -> Act {
        if self.rows.is_empty() {
            return match key.code {
                KeyCode::Up | KeyCode::Down | KeyCode::Tab => {
                    self.empty_choice = 1 - self.empty_choice;
                    Act::None
                }
                KeyCode::Char('1') => Act::Plan,
                KeyCode::Char('2') | KeyCode::Esc => Act::Back,
                KeyCode::Enter if self.empty_choice == 0 => Act::Plan,
                KeyCode::Enter => Act::Back,
                _ => Act::None,
            };
        }
        let count = self.shown().len();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => Act::Back,
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Act::None
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(count.saturating_sub(1));
                Act::None
            }
            KeyCode::Enter => match self.shown().get(self.selected) {
                Some(row) if row.debate => Act::OpenDebate(row.path.clone()),
                Some(row) => Act::Open(row.path.clone()),
                None => Act::None,
            },
            KeyCode::Char('u') if ctrl => {
                self.filter.clear();
                self.selected = 0;
                Act::None
            }
            KeyCode::Char(c) if !ctrl => {
                self.filter.push(c);
                self.selected = 0;
                self.error = None;
                Act::None
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.selected = 0;
                Act::None
            }
            _ => Act::None,
        }
    }
}

fn option_line(theme: &Theme, chosen: bool, number: usize, label: &str) -> Line<'static> {
    let style = if chosen {
        theme
            .chrome()
            .add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        theme.body()
    };
    let marker = if chosen { "▸" } else { " " };
    Line::from(Span::styled(format!(" {marker} {number}  {label} "), style))
}

/// A labelled list keyed by the key that does it, one marked recommended, centred from row `y`.
/// Used where numbers cannot pick (typing screens): the way out is always the last row.
pub(crate) fn draw_keyed_options(
    theme: &Theme,
    body: Rect,
    buf: &mut Buffer,
    y: u16,
    rows: &[(&str, &str)],
) {
    let key_w = rows
        .iter()
        .map(|(k, _)| display_width(k))
        .max()
        .unwrap_or(0);
    let width = (rows
        .iter()
        .map(|(_, l)| display_width(l))
        .max()
        .unwrap_or(0)
        + key_w
        + 8)
    .min(usize::from(body.width)) as u16;
    let x = body.x + body.width.saturating_sub(width) / 2;
    for (i, (key, label)) in rows.iter().enumerate() {
        let row = y + i as u16;
        if row >= body.bottom() {
            break;
        }
        let first = i == 0;
        let style = if first {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.body()
        };
        let text = format!(" {} {key:<key_w$}  {label} ", if first { "▸" } else { " " });
        let text: String = text.chars().take(usize::from(width)).collect();
        Paragraph::new(Line::from(Span::styled(text, style)))
            .render(Rect::new(x, row, width, 1), buf);
    }
}

/// A short centred list of numbered options starting at row `y`; returns the row after it.
pub(crate) fn draw_options(
    theme: &Theme,
    body: Rect,
    buf: &mut Buffer,
    mut y: u16,
    labels: &[&str],
    selected: usize,
) -> u16 {
    let width =
        (labels.iter().map(|l| display_width(l)).max().unwrap_or(0) as u16 + 9).min(body.width);
    let x = body.x + body.width.saturating_sub(width) / 2;
    for (i, label) in labels.iter().enumerate() {
        if y >= body.bottom() {
            break;
        }
        Paragraph::new(option_line(theme, i == selected, i + 1, label))
            .render(Rect::new(x, y, width, 1), buf);
        y += 1;
    }
    y
}

pub const MENU_HINTS: &[(&str, &str)] = &[
    ("↑/↓", "Move"),
    ("Enter", "Choose"),
    ("1-8", "Jump"),
    ("Shift+S", "CLI seats"),
    ("Esc", "Quit"),
];
pub const PICKER_HINTS: &[(&str, &str)] = &[
    ("Type", "Filter"),
    ("↑/↓", "Move"),
    ("Enter", "Open"),
    ("Esc", "Back"),
];
pub const EMPTY_HINTS: &[(&str, &str)] = &[
    ("↑/↓", "Move"),
    ("Enter", "Choose"),
    ("1/2", "Jump"),
    ("Esc", "Back"),
];

/// Draws the menu; returns the row after the last option.
pub fn draw_menu(theme: &Theme, menu: &Menu, body: Rect, buf: &mut Buffer, y: u16) -> u16 {
    Paragraph::new(Line::styled("What would you like to do?", theme.chrome()).centered())
        .render(Rect::new(body.x, y, body.width, 1), buf);
    draw_options(
        theme,
        body,
        buf,
        y + 2,
        &[
            PLAN_LABEL,
            FEATURE_LABEL,
            REVIEW_LABEL,
            DESIGN_LABEL,
            QUICK_LABEL,
            DEBATE_LABEL,
            SAVED_LABEL,
            QUIT_LABEL,
        ],
        menu.selected,
    )
}

pub fn draw_picker(theme: &Theme, picker: &Picker, body: Rect, buf: &mut Buffer, y: u16) {
    let centered = |text: &str, style, y: u16, buf: &mut Buffer| {
        if y < body.bottom() {
            Paragraph::new(Line::styled(text.to_owned(), style).centered())
                .render(Rect::new(body.x, y, body.width, 1), buf);
        }
    };
    let mut y = y;
    if picker.is_empty() {
        centered(
            "No saved plans or debates yet in ./squad-prds/ or ./squad-debates/.",
            theme.chrome(),
            y,
            buf,
        );
        y += 2;
        draw_options(
            theme,
            body,
            buf,
            y,
            &[PLAN_LABEL, "← Back"],
            picker.empty_choice,
        );
        return;
    }
    centered("Open a saved plan or debate", theme.chrome(), y, buf);
    y += 1;
    let filter = if picker.filter.is_empty() {
        Line::styled("Type to filter by name", theme.quiet_chrome())
    } else {
        Line::from(vec![
            Span::styled("Filter: ", theme.quiet_chrome()),
            Span::styled(format!("{}▏", picker.filter), theme.chrome()),
        ])
    };
    if y + 1 < body.bottom() {
        Paragraph::new(filter.centered()).render(Rect::new(body.x, y + 1, body.width, 1), buf);
    }
    y += 3;
    if let Some(error) = &picker.error {
        centered(error, theme.error(), y, buf);
        y += 1;
    }
    let shown = picker.shown();
    if shown.is_empty() {
        centered(
            &format!(
                "No saved plan or debate matches “{}”. Backspace to widen it.",
                picker.filter
            ),
            theme.quiet_chrome(),
            y,
            buf,
        );
        return;
    }
    // The two-row labelled list sits at the bottom when the screen is tall enough for both.
    let list_rows = if body.bottom().saturating_sub(y) >= 8 {
        3
    } else {
        0
    };
    if list_rows > 0 {
        draw_keyed_options(
            theme,
            body,
            buf,
            body.bottom() - 2,
            &[
                ("Enter", "Open the highlighted one (recommended)"),
                ("Esc", "← Back to the menu"),
            ],
        );
    }
    let room = usize::from(body.bottom().saturating_sub(y + list_rows)).max(1);
    let first = (picker.selected + 1).saturating_sub(room);
    let width = body.width.saturating_sub(2);
    for (i, row) in shown.iter().enumerate().skip(first).take(room) {
        let chosen = i == picker.selected;
        let summary = row.summary();
        let name_room = usize::from(width).saturating_sub(display_width(&summary) + 5);
        let shown_name = if row.debate {
            format!("🥊 {}", row.name)
        } else if row.mode.is_code() {
            format!(
                "{} {}",
                if row.mode == crate::modes::Mode::Review {
                    "🔍"
                } else if row.mode == crate::modes::Mode::Design {
                    "🎨"
                } else {
                    "🧩"
                },
                row.name
            )
        } else {
            row.name.clone()
        };
        let name: String = shown_name
            .chars()
            .take(
                name_room
                    .max(8)
                    .saturating_sub(usize::from(row.debate || row.mode.is_code())),
            )
            .collect();
        let pad = " ".repeat(name_room.max(8).saturating_sub(display_width(&name)));
        let text = format!(
            " {} {name}{pad}  {summary} ",
            if chosen { "▸" } else { " " },
        );
        let style = if chosen {
            theme
                .chrome()
                .add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            theme.body()
        };
        buf.set_stringn(
            body.x + 1,
            y + (i - first) as u16,
            text,
            usize::from(width),
            style,
        );
    }
}

#[cfg(test)]
mod seats_shortcut_tests {
    use super::*;
    #[test]
    fn shift_s_opens_seats_without_adding_a_ninth_menu_option() {
        assert_eq!(MENU_LEN, 8);
        assert_eq!(
            Menu::default().key(KeyEvent::new(KeyCode::Char('S'), KeyModifiers::SHIFT)),
            Act::Seats
        );
    }
}
