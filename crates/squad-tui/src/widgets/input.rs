//! Grapheme editor independent of protocol payload types; submission yields a String.
use crate::text::{boundaries, byte_at_column, cursor_position, normalize_newlines, wrap};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{StatefulWidget, Widget},
};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAction {
    Insert(String),
    /// A bracketed paste: inserted like `Insert`, and a multi-line block leaves a receipt.
    Paste(String),
    Left(bool),
    Right(bool),
    Up(bool),
    Down(bool),
    Home(bool),
    End(bool),
    Backspace,
    ClearToStart,
    DeleteWord,
    KillToEnd,
    Delete,
    SelectAll,
    HistoryPrevious,
    HistoryNext,
    Submit,
}

/// Literal text for a single-line field: every newline form becomes one space.
pub fn single_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionKind {
    History,
    Edit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputError {
    pub bytes: usize,
    pub max_bytes: usize,
}

/// Shared UTF-8 byte validation for typed text, paste, and submission.
pub fn validate_input(text: &str) -> Result<(), InputError> {
    let max_bytes = squad_protocol::constants::MAX_MESSAGE_BYTES;
    if text.len() > max_bytes {
        Err(InputError {
            bytes: text.len(),
            max_bytes,
        })
    } else {
        Ok(())
    }
}

/// What [`InputState::save_for_replacement`] put into history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedText {
    Nothing,
    Draft,
    Edited,
    Both,
}

impl SavedText {
    pub fn notice(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::Draft => Some("Draft saved to history · Up recalls it."),
            Self::Edited => Some("Edited entry saved to history · Up recalls it."),
            Self::Both => Some("Draft and edited entry saved to history · Up recalls them."),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct InputState {
    text: String,
    cursor: usize,
    anchor: Option<usize>,
    history: Vec<String>,
    history_index: Option<usize>,
    draft: Option<(String, usize, Option<usize>)>,
    scroll: usize,
    width: usize,
    /// Lines of the last multi-line paste, shown until the next edit.
    paste_receipt: Option<usize>,
}

/// Columns the editor keeps for the `> ` gutter and the soft-wrap marker.
const GUTTER: u16 = 2;
const MARKER: u16 = 1;

/// Total composer rows (title plus editor) the layout may give a draft: a third
/// of the screen, never fewer than three editor rows.
pub fn max_input_rows(screen_height: u16) -> u16 {
    (screen_height / 3).max(4)
}

fn text_width(area_width: u16) -> usize {
    usize::from(area_width.saturating_sub(GUTTER + MARKER)).max(1)
}

/// Byte where the caret sits when it is moved to the end of visual row `index`.
/// A soft-wrapped row ends before its last grapheme, because the byte after it
/// is the start of the next row and would draw the caret there.
fn row_end(rows: &[crate::text::VisualRow], index: usize) -> usize {
    let row = &rows[index];
    let soft = rows
        .get(index + 1)
        .is_some_and(|next| next.source_start == row.source_end);
    match (soft, row.cells.last()) {
        (true, Some(cell)) => cell.source.start,
        _ => row.source_end,
    }
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn selection(&self) -> Option<Range<usize>> {
        self.anchor
            .filter(|&a| a != self.cursor)
            .map(|a| a.min(self.cursor)..a.max(self.cursor))
    }
    /// Rows the composer wants including its title row: one editor row for a
    /// single line, growing with the draft up to [`max_input_rows`].
    pub fn desired_height(&self, width: u16, screen_height: u16) -> u16 {
        let rows = wrap(&self.text, text_width(width)).len();
        let editor = rows.clamp(1, usize::from(max_input_rows(screen_height) - 1));
        editor as u16 + 1
    }
    /// `(position, total)` of the recalled history entry on screen, if any.
    pub fn history_position(&self) -> Option<(usize, usize)> {
        self.history_index.map(|i| (i + 1, self.history.len()))
    }
    /// Esc while a recalled entry is shown: put the stashed draft back.
    pub fn restore_draft(&mut self) -> bool {
        if self.history_index.take().is_none() {
            return false;
        }
        if let Some((text, cursor, anchor)) = self.draft.take() {
            self.text = text;
            self.cursor = cursor;
            self.anchor = anchor;
        }
        true
    }
    /// Clear the composer to make room for template text, saving everything the
    /// user typed to history first: the edited text of a recalled entry (when it
    /// differs from the entry) and the draft that was stashed behind it.
    pub fn save_for_replacement(&mut self) -> SavedText {
        let recalled = self
            .history_index
            .and_then(|i| self.history.get(i))
            .is_some_and(|entry| *entry != self.text);
        let edited = (recalled && !self.text.is_empty()).then(|| self.text.clone());
        self.restore_draft();
        let edited = edited.inspect(|text| self.history.push(text.clone()));
        let draft = !self.text.is_empty();
        self.accept_submission();
        match (edited.is_some(), draft) {
            (false, false) => SavedText::Nothing,
            (false, true) => SavedText::Draft,
            (true, false) => SavedText::Edited,
            (true, true) => SavedText::Both,
        }
    }
    /// Whether applying `action` would change anything. Only history recall
    /// depends on state; every other edit is always applicable.
    pub fn can_apply(&self, action: &EditorAction) -> bool {
        match action {
            EditorAction::HistoryPrevious => {
                !self.history.is_empty() && self.history_index != Some(0)
            }
            EditorAction::HistoryNext => self.history_index.is_some(),
            _ => true,
        }
    }
    /// A key replayed on the user's behalf must never be the end of their
    /// text: when `text` is no longer in the composer (nor stashed behind a
    /// recalled entry, nor already in history), put it in history. Returns
    /// whether it had to.
    pub fn keep_in_history(&mut self, text: &str) -> bool {
        let stashed = self.history_index.is_some()
            && self
                .draft
                .as_ref()
                .is_some_and(|(draft, _, _)| draft == text);
        if text.is_empty()
            || self.text.contains(text)
            || stashed
            || self.history.iter().any(|entry| entry == text)
        {
            return false;
        }
        self.history.push(text.to_owned());
        true
    }
    /// Receipt for the last multi-line paste, until the next edit.
    pub fn paste_receipt(&self) -> Option<String> {
        self.paste_receipt
            .map(|lines| format!("pasted {lines} lines"))
    }
    /// `line 4/9` for a multi-line draft (logical lines), or `row 3/9` when a
    /// single long line has wrapped past the editor.
    pub fn position_label(&self, visible_rows: u16) -> Option<String> {
        let lines = self.text.matches('\n').count() + 1;
        if lines > 1 {
            let line = self.text[..self.cursor].matches('\n').count() + 1;
            return Some(format!("line {line}/{lines}"));
        }
        let rows = self.visual_rows();
        (rows.len() > usize::from(visible_rows)).then(|| {
            let (row, _) = cursor_position(&rows, self.cursor);
            format!("row {}/{}", row + 1, rows.len())
        })
    }
    /// Visual rows at the width of the last render. Before the first render
    /// there is no width, so lines are logical lines.
    fn visual_rows(&self) -> Vec<crate::text::VisualRow> {
        wrap(
            &self.text,
            if self.width == 0 {
                usize::MAX / 4
            } else {
                self.width
            },
        )
    }
    pub(crate) fn move_to(&mut self, byte: usize, select: bool) {
        if select {
            self.anchor.get_or_insert(self.cursor);
        } else {
            self.anchor = None;
        }
        self.cursor = byte;
    }
    fn replace(&mut self, range: Range<usize>, value: &str) -> Result<(), InputError> {
        let value = normalize_newlines(value);
        let mut next = self.text.clone();
        next.replace_range(range.clone(), &value);
        validate_input(&next)?;
        self.text = next;
        // Inserting a combining mark can join adjacent clusters. Snap forward.
        let target = range.start + value.len();
        self.cursor = boundaries(&self.text)
            .into_iter()
            .find(|&b| b >= target)
            .unwrap_or(self.text.len());
        self.anchor = None;
        Ok(())
    }
    pub fn apply(&mut self, action: EditorAction) -> Result<Option<String>, InputError> {
        let bounds = boundaries(&self.text);
        let previous = bounds
            .iter()
            .copied()
            .rev()
            .find(|&b| b < self.cursor)
            .unwrap_or(0);
        let next = bounds
            .iter()
            .copied()
            .find(|&b| b > self.cursor)
            .unwrap_or(self.text.len());
        if !matches!(action, EditorAction::Paste(_)) {
            self.paste_receipt = None;
        }
        let action_kind = if matches!(
            action,
            EditorAction::HistoryPrevious | EditorAction::HistoryNext
        ) {
            ActionKind::History
        } else {
            ActionKind::Edit
        };
        match action {
            EditorAction::Insert(value) => {
                self.replace(self.selection().unwrap_or(self.cursor..self.cursor), &value)?
            }
            EditorAction::Paste(value) => {
                self.replace(self.selection().unwrap_or(self.cursor..self.cursor), &value)?;
                let lines = normalize_newlines(&value).matches('\n').count() + 1;
                self.paste_receipt = (lines > 1).then_some(lines);
            }
            EditorAction::ClearToStart => {
                let start = self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1);
                self.replace(start..self.cursor, "")?;
            }
            EditorAction::DeleteWord => {
                let range = self.selection().unwrap_or_else(|| {
                    let head = self.text[..self.cursor].trim_end_matches(char::is_whitespace);
                    let word = head.trim_end_matches(|c: char| !c.is_whitespace());
                    word.len()..self.cursor
                });
                self.replace(range, "")?;
            }
            EditorAction::KillToEnd => {
                let rest = &self.text[self.cursor..];
                let end = match rest.find('\n') {
                    Some(0) => self.cursor + 1,
                    Some(i) => self.cursor + i,
                    None => self.text.len(),
                };
                self.replace(self.cursor..end, "")?;
            }
            EditorAction::Backspace => {
                self.replace(self.selection().unwrap_or(previous..self.cursor), "")?
            }
            EditorAction::Delete => {
                self.replace(self.selection().unwrap_or(self.cursor..next), "")?
            }
            EditorAction::Left(select) => self.move_to(
                if !select {
                    self.selection().map_or(previous, |r| r.start)
                } else {
                    previous
                },
                select,
            ),
            EditorAction::Right(select) => self.move_to(
                if !select {
                    self.selection().map_or(next, |r| r.end)
                } else {
                    next
                },
                select,
            ),
            EditorAction::Home(select) => {
                let rows = self.visual_rows();
                let (row, _) = cursor_position(&rows, self.cursor);
                self.move_to(rows[row].source_start, select);
            }
            EditorAction::End(select) => {
                let rows = self.visual_rows();
                let (row, _) = cursor_position(&rows, self.cursor);
                self.move_to(row_end(&rows, row), select);
            }
            EditorAction::Up(select) | EditorAction::Down(select) => {
                let down = matches!(action, EditorAction::Down(_));
                let rows = self.visual_rows();
                let (row, column) = cursor_position(&rows, self.cursor);
                // Shell and chat convention: Up on the first row recalls the
                // previous input, Down on the last row steps forward again.
                if !select && !down && row == 0 && !self.history.is_empty() {
                    return self.apply(EditorAction::HistoryPrevious);
                }
                if !select && down && row + 1 >= rows.len() && self.history_index.is_some() {
                    return self.apply(EditorAction::HistoryNext);
                }
                let target = if down {
                    (row + 1).min(rows.len() - 1)
                } else {
                    row.saturating_sub(1)
                };
                let byte = byte_at_column(&rows[target], column);
                let byte = if byte == rows[target].source_end {
                    row_end(&rows, target)
                } else {
                    byte
                };
                self.move_to(byte, select);
            }
            EditorAction::SelectAll => {
                self.anchor = Some(0);
                self.cursor = self.text.len();
            }
            EditorAction::HistoryPrevious => {
                if self.history.is_empty() {
                    return Ok(None);
                }
                let index = match self.history_index {
                    Some(i) => i.saturating_sub(1),
                    None => {
                        self.draft = Some((self.text.clone(), self.cursor, self.anchor));
                        self.history.len() - 1
                    }
                };
                self.history_index = Some(index);
                self.text = self.history[index].clone();
                self.cursor = self.text.len();
                self.anchor = None;
            }
            EditorAction::HistoryNext => {
                if let Some(i) = self.history_index {
                    if i + 1 < self.history.len() {
                        self.history_index = Some(i + 1);
                        self.text = self.history[i + 1].clone();
                        self.cursor = self.text.len();
                        self.anchor = None;
                    } else {
                        self.history_index = None;
                        if let Some((text, cursor, anchor)) = self.draft.take() {
                            self.text = text;
                            self.cursor = cursor;
                            self.anchor = anchor;
                        }
                    }
                }
            }
            EditorAction::Submit => {
                validate_input(&self.text)?;
                if self.text.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(self.text.clone()));
            }
        }
        // Clearing the whole composer ends a history recall: the entry is gone, so the title must
        // stop saying "history 2/2 · Down newer · Esc restore draft", and Down must not swap the
        // fresh text for the stashed draft.
        if self.history_index.is_some()
            && self.text.is_empty()
            && !matches!(action_kind, ActionKind::History)
        {
            self.history_index = None;
            // The stashed draft is never discarded: it goes to history, one Alt+Up away.
            if let Some((draft, _, _)) = self.draft.take()
                && !draft.is_empty()
                && !self.history.contains(&draft)
            {
                self.history.push(draft);
            }
        }
        Ok(None)
    }
    /// Seeds recall history (oldest first) once, for a restored session. A
    /// composer that already has history of its own is left alone.
    pub fn seed_history(&mut self, entries: &[String]) {
        if self.history.is_empty() {
            self.history = entries.iter().filter(|e| !e.is_empty()).cloned().collect();
        }
    }
    /// Call only after the application accepts a human submission.
    pub fn accept_submission(&mut self) {
        if !self.text.is_empty() {
            self.history.push(std::mem::take(&mut self.text));
        }
        self.cursor = 0;
        self.anchor = None;
        self.history_index = None;
        self.draft = None;
        self.scroll = 0;
        self.paste_receipt = None;
    }
    /// Undo `accept_submission` for a rejected draft: drop its history entry
    /// and put the text back with the cursor at the end.
    pub fn restore_submission(&mut self, draft: &str) {
        if self.history.last().is_some_and(|h| h == draft) {
            self.history.pop();
        }
        self.text = draft.to_string();
        self.cursor = self.text.len();
        self.anchor = None;
        self.history_index = None;
        self.draft = None;
        self.scroll = 0;
        self.paste_receipt = None;
    }
    /// Fit the viewport to `area`, keep the caret row visible, and return the
    /// screen position of the caret.
    pub fn cursor_in(&mut self, area: Rect) -> Option<(u16, u16)> {
        if area.width <= GUTTER + MARKER || area.height == 0 {
            return None;
        }
        self.width = text_width(area.width);
        let rows = wrap(&self.text, self.width);
        let (row, column) = cursor_position(&rows, self.cursor);
        let height = usize::from(area.height);
        self.scroll = self.scroll.min(row);
        if row >= self.scroll + height {
            self.scroll = row + 1 - height;
        }
        self.scroll = self.scroll.min(rows.len().saturating_sub(height));
        Some((
            area.x + GUTTER + column.min(self.width) as u16,
            area.y + (row - self.scroll) as u16,
        ))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InputWidget;
impl StatefulWidget for InputWidget {
    type State = InputState;
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut InputState) {
        Self::render_with_hint(area, buf, state, true);
    }
}
impl InputWidget {
    pub fn render_with_hint(area: Rect, buf: &mut Buffer, state: &mut InputState, show_help: bool) {
        if state.cursor_in(area).is_none() {
            return;
        }
        ratatui::widgets::Clear.render(area, buf);
        let rows = wrap(&state.text, state.width);
        let selection = state.selection();
        let height = usize::from(area.height);
        let dim = Style::default().add_modifier(Modifier::DIM);
        let selected = Style::default().add_modifier(Modifier::REVERSED);
        let marker_x = area.x + GUTTER + state.width as u16;
        for (visible, row) in rows.iter().enumerate().skip(state.scroll).take(height) {
            let y = area.y + (visible - state.scroll) as u16;
            let gutter = if visible == 0 { "> " } else { "  " };
            buf.set_stringn(area.x, y, gutter, usize::from(GUTTER), Style::default());
            let mut end_column = 0;
            for cell in &row.cells {
                let style = if selection
                    .as_ref()
                    .is_some_and(|s| s.start < cell.source.end && cell.source.start < s.end)
                {
                    selected
                } else {
                    Style::default()
                };
                end_column = cell.column + cell.width;
                if cell.column + cell.width <= state.width {
                    buf.set_stringn(
                        area.x + GUTTER + cell.column as u16,
                        y,
                        &cell.display,
                        cell.width,
                        style,
                    );
                } else {
                    // A grapheme wider than the editor is never dropped silently.
                    buf.set_string(area.x + GUTTER + cell.column as u16, y, "…", style);
                }
            }
            // A selected line break is drawn as a highlighted blank at the row end.
            let newline_selected = rows.get(visible + 1).is_some_and(|next| {
                next.source_start > row.source_end
                    && selection
                        .as_ref()
                        .is_some_and(|s| s.start <= row.source_end && row.source_end < s.end)
            });
            if newline_selected && end_column < state.width {
                buf.set_string(area.x + GUTTER + end_column as u16, y, " ", selected);
            }
            let soft = rows
                .get(visible + 1)
                .is_some_and(|next| next.source_start == row.source_end);
            let first = visible == state.scroll;
            let last = visible + 1 == state.scroll + height;
            let (mark, style) = if first && state.scroll > 0 {
                ("▲", dim)
            } else if last && visible + 1 < rows.len() {
                ("▼", dim)
            } else if soft {
                ("↩", dim)
            } else {
                ("", dim)
            };
            if !mark.is_empty() {
                buf.set_string(marker_x, y, mark, style);
            }
        }
        if state.text.is_empty() && area.width > GUTTER {
            buf.set_stringn(
                area.x + GUTTER,
                area.y,
                if show_help {
                    format!(
                        "@all your question…  ·  {} help",
                        crate::help::bindings::key(crate::help::bindings::Action::Help)
                    )
                } else {
                    "@all your question…".to_owned()
                },
                usize::from(area.width - GUTTER),
                dim,
            );
        }
    }
}
