//! Local session navigation: listing and opening are supplied by the CLI owner.
use crate::{
    app::App,
    session::{RoomFuture, RoomPort},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Clear, Paragraph, Widget, Wrap},
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct SessionEntry {
    pub id: String,
    pub label: String,
    pub unavailable: bool,
}
pub type OpenSession = Result<(squad_protocol::SquadConfig, Arc<dyn RoomPort>), String>;

/// One switch budget shared by index selection, destination open and recency.
/// Cancellation is cooperative so an already-opened destination can close before
/// the caller resumes its original room. No blocking lock task is detached.
#[derive(Clone)]
pub struct SessionOpenRequest {
    cancelled: tokio::sync::watch::Sender<bool>,
    status: tokio::sync::watch::Sender<&'static str>,
    pub deadline: tokio::time::Instant,
}
impl Default for SessionOpenRequest {
    fn default() -> Self {
        Self {
            cancelled: tokio::sync::watch::channel(false).0,
            status: tokio::sync::watch::channel("Opening selected session").0,
            deadline: tokio::time::Instant::now() + std::time::Duration::from_secs(30),
        }
    }
}
impl SessionOpenRequest {
    pub fn cancel(&self) {
        self.cancelled.send_replace(true);
        self.set_status("Cancelling session switch; keeping current room");
    }
    pub fn is_cancelled(&self) -> bool {
        *self.cancelled.borrow()
    }
    pub async fn cancelled(&self) {
        let mut receiver = self.cancelled.subscribe();
        loop {
            if *receiver.borrow_and_update() {
                return;
            }
            if receiver.changed().await.is_err() {
                return;
            }
        }
    }
    pub fn set_status(&self, message: &'static str) {
        self.status.send_replace(message);
    }
    pub fn status(&self) -> tokio::sync::watch::Receiver<&'static str> {
        self.status.subscribe()
    }
    pub fn cancelled_message() -> String {
        "Session switch cancelled. Current room and draft kept.".into()
    }
    pub fn timeout_message() -> String {
        "Session switch stopped after 30 seconds. Retry: choose the session again. Inspect: check the other Squad process; do not remove a live lock. Cancel: keep this room and draft.".into()
    }
}

pub trait SessionNavigation: Send + Sync {
    fn list(&self) -> Result<Vec<SessionEntry>, String>;
    fn rename(&self, _id: &str, _name: &str) -> Result<(), String> {
        Err("Session rename is unavailable here.".into())
    }
    fn delete(&self, _id: &str, _with_files: bool) -> Result<(), String> {
        Err("Session delete is unavailable here.".into())
    }
    fn title(&self, _id: &str) -> Option<String> {
        None
    }
    fn name(&self, id: &str) -> String {
        self.list()
            .ok()
            .and_then(|entries| entries.into_iter().find(|e| e.id == id))
            .map(|e| e.label.split(" · ").next().unwrap_or(&e.label).to_owned())
            .unwrap_or_default()
    }
    fn files_location(&self, _id: &str) -> String {
        "Saved files remain at their chosen paths.".into()
    }
    fn open(&self, id: &str) -> RoomFuture<'_, OpenSession>;
    fn open_cancellable(
        &self,
        id: &str,
        request: SessionOpenRequest,
    ) -> RoomFuture<'_, OpenSession> {
        let id = id.to_owned();
        Box::pin(async move {
            tokio::select! {
                biased;
                _ = request.cancelled() => Err(SessionOpenRequest::cancelled_message()),
                _ = tokio::time::sleep_until(request.deadline) => Err(SessionOpenRequest::timeout_message()),
                result = self.open(&id) => result,
            }
        })
    }
}

pub(crate) fn render_switch_wait(
    status: &str,
    area: Rect,
    buffer: &mut Buffer,
    theme: &crate::theme::Theme,
) {
    Clear.render(area, buffer);
    Paragraph::new(format!(
        "{status}\n\nCurrent room and draft stay open.\nThis switch stops after 30 seconds."
    ))
    .block(
        Block::bordered()
            .title("Switching sessions")
            .title_bottom("Esc / Ctrl+C / q cancel switch"),
    )
    .style(theme.quiet_chrome())
    .wrap(Wrap { trim: false })
    .render(area, buffer);
}
#[derive(Default)]
pub enum PickerEdit {
    #[default]
    Browse,
    Rename {
        text: String,
        cursor: usize,
    },
    Delete {
        choice: usize,
        files: String,
    },
}
#[derive(Default)]
pub struct SessionPicker {
    pub entries: Vec<SessionEntry>,
    pub selected: usize,
    pub notice: Option<String>,
    pub list_unavailable: bool,
    pub edit: PickerEdit,
}
impl App {
    pub fn open_sessions(&mut self) {
        self.help = None;
        let result = self
            .session_navigation
            .as_ref()
            .ok_or_else(|| {
                "Session navigation is unavailable here. Use squad sessions from the shell."
                    .to_owned()
            })
            .and_then(|n| n.list());
        self.session_picker = Some(match result {
            Ok(entries) => SessionPicker {
                entries,
                ..Default::default()
            },
            Err(message) => SessionPicker {
                notice: Some(message),
                list_unavailable: true,
                ..Default::default()
            },
        });
        self.completion_open = false;
        self.dirty = true;
    }
    pub(crate) fn session_picker_event(&mut self, event: crossterm::event::Event) {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
        if let Event::Paste(text) = &event {
            if let Some(SessionPicker {
                edit:
                    PickerEdit::Rename {
                        text: value,
                        cursor,
                    },
                ..
            }) = &mut self.session_picker
            {
                let clean: String = text.chars().filter(|c| !c.is_control()).collect();
                value.insert_str(*cursor, &clean);
                *cursor += clean.len();
                self.dirty = true;
            }
            return;
        }
        let Event::Key(key) = event else {
            return;
        };
        if key.kind != KeyEventKind::Press {
            return;
        }
        self.dirty = true;
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }
        if key.code == KeyCode::F(1) {
            self.help = Some(crate::widgets::help::HelpState::new(
                crate::help::HelpContext::Sessions,
            ));
            return;
        }
        if let Some(picker) = &mut self.session_picker {
            match &mut picker.edit {
                PickerEdit::Rename { text, cursor } => {
                    match key.code {
                        KeyCode::Esc => {
                            picker.edit = PickerEdit::Browse;
                            picker.notice = None;
                        }
                        KeyCode::Enter => {
                            if text.trim().is_empty() {
                                picker.notice = Some(
                                    "Name cannot be empty. Enter a name or Esc to cancel.".into(),
                                );
                            } else if let Some(entry) = picker.entries.get(picker.selected) {
                                let result = self
                                    .session_navigation
                                    .as_ref()
                                    .ok_or_else(|| "Session navigation unavailable".to_owned())
                                    .and_then(|n| n.rename(&entry.id, text));
                                match result {
                                    Ok(()) => {
                                        if self.session_id.as_deref() == Some(&entry.id) {
                                            self.session_name = Some(text.trim().to_owned());
                                        }
                                        picker.edit = PickerEdit::Browse;
                                        picker.notice = Some("Session renamed.".into());
                                        if let Some(n) = &self.session_navigation
                                            && let Ok(entries) = n.list()
                                        {
                                            picker.entries = entries;
                                        }
                                    }
                                    Err(error) => picker.notice = Some(error),
                                }
                            }
                        }
                        KeyCode::Home => *cursor = 0,
                        KeyCode::End => *cursor = text.len(),
                        KeyCode::Left => {
                            *cursor = text[..*cursor]
                                .char_indices()
                                .next_back()
                                .map_or(0, |(i, _)| i);
                        }
                        KeyCode::Right => {
                            if let Some(c) = text[*cursor..].chars().next() {
                                *cursor += c.len_utf8();
                            }
                        }
                        KeyCode::Backspace => {
                            if *cursor > 0 {
                                let previous = text[..*cursor]
                                    .char_indices()
                                    .next_back()
                                    .map_or(0, |(i, _)| i);
                                text.replace_range(previous..*cursor, "");
                                *cursor = previous;
                            }
                        }
                        KeyCode::Delete => {
                            if let Some(c) = text[*cursor..].chars().next() {
                                text.replace_range(*cursor..*cursor + c.len_utf8(), "");
                            }
                        }
                        KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            text.clear();
                            *cursor = 0;
                        }
                        KeyCode::Char(c)
                            if !key
                                .modifiers
                                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                        {
                            text.insert(*cursor, c);
                            *cursor += c.len_utf8();
                        }
                        _ => {}
                    }
                    return;
                }
                PickerEdit::Delete { choice, .. } => {
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => picker.edit = PickerEdit::Browse,
                        KeyCode::Up | KeyCode::Left => *choice = choice.saturating_sub(1),
                        KeyCode::Down | KeyCode::Right | KeyCode::Tab => {
                            *choice = (*choice + 1) % 3
                        }
                        KeyCode::Enter if *choice == 0 => picker.edit = PickerEdit::Browse,
                        KeyCode::Enter => {
                            if let Some(entry) = picker.entries.get(picker.selected) {
                                let result = self
                                    .session_navigation
                                    .as_ref()
                                    .ok_or_else(|| "Session navigation unavailable".to_owned())
                                    .and_then(|n| n.delete(&entry.id, *choice == 2));
                                match result {
                                    Ok(()) => {
                                        picker.entries.remove(picker.selected);
                                        picker.selected = picker
                                            .selected
                                            .min(picker.entries.len().saturating_sub(1));
                                        picker.edit = PickerEdit::Browse;
                                        picker.notice = Some(
                                            "Session deleted. Daily spend is retained.".into(),
                                        );
                                    }
                                    Err(error) => picker.notice = Some(error),
                                }
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                PickerEdit::Browse => {}
            }
        }
        if key.code == KeyCode::Esc || (key.code == KeyCode::Char('q') && key.modifiers.is_empty())
        {
            self.session_picker = None;
            return;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }
        let Some(picker) = &mut self.session_picker else {
            return;
        };
        match key.code {
            KeyCode::Char('r') => {
                if let Some(entry) = picker.entries.get(picker.selected) {
                    let text = self
                        .session_navigation
                        .as_ref()
                        .map(|n| n.name(&entry.id))
                        .unwrap_or_else(|| entry.label.clone());
                    let cursor = text.len();
                    picker.edit = PickerEdit::Rename { text, cursor };
                    picker.notice = None;
                }
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(entry) = picker.entries.get(picker.selected) {
                    if self.session_id.as_deref() == Some(&entry.id) {
                        picker.notice = Some("Cannot delete the currently open session. Switch to another session first.".into());
                    } else {
                        let files = self
                            .session_navigation
                            .as_ref()
                            .map(|n| n.files_location(&entry.id))
                            .unwrap_or_default();
                        picker.edit = PickerEdit::Delete { choice: 0, files };
                        picker.notice = None;
                    }
                }
            }
            KeyCode::Up => picker.selected = picker.selected.saturating_sub(1),
            KeyCode::Down => {
                picker.selected = (picker.selected + 1).min(picker.entries.len().saturating_sub(1))
            }
            KeyCode::PageUp => picker.selected = picker.selected.saturating_sub(8),
            KeyCode::PageDown => {
                picker.selected = (picker.selected + 8).min(picker.entries.len().saturating_sub(1))
            }
            KeyCode::Enter => {
                if let Some(entry) = picker.entries.get(picker.selected) {
                    if entry.unavailable {
                        picker.notice = Some("Session is damaged. Restore its store from backup or choose another session.".into());
                    } else if self.session_id.as_deref() == Some(&entry.id) {
                        self.session_picker = None;
                    } else if self.awaiting_ack
                        || self
                            .session
                            .provider_wait_hint(squad_protocol::DateTime::from(
                                std::time::SystemTime::now(),
                            ))
                            .is_some()
                        || self.session.snapshot.context.active_contest.is_some()
                        || !self.session.snapshot.preflights.is_empty()
                    {
                        picker.notice = Some("Finish or /stop active work and cancel pending plans before switching. Esc returns to the room.".into());
                    } else {
                        self.switch_session = Some(entry.id.clone());
                        self.session_switching
                            .store(true, std::sync::atomic::Ordering::Release);
                        self.quit = true;
                    }
                } else if picker.list_unavailable {
                    self.open_sessions();
                } else {
                    self.session_picker = None;
                    self.open_start_menu();
                }
            }
            _ => {}
        }
    }
}
pub fn render(picker: &SessionPicker, area: Rect, buffer: &mut Buffer) {
    let rect = Rect::new(
        area.x + 2,
        area.y + 1,
        area.width.saturating_sub(4),
        area.height.saturating_sub(2),
    );
    Clear.render(area, buffer);
    let block = Block::bordered()
        .title("Sessions · Esc / q close")
        .title_bottom("↑/↓ choose · Enter switch · r rename · d delete · F1 help · Ctrl+C exit");
    let inner = block.inner(rect);
    block.render(rect, buffer);
    if let PickerEdit::Rename { text, cursor } = &picker.edit {
        let width = usize::from(inner.width.saturating_sub(2));
        let before: String = text[..*cursor]
            .chars()
            .rev()
            .take(width / 2)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        let after = crate::text::help_prefix(&text[*cursor..], width / 2);
        Paragraph::new(format!(
            "Rename session\n\n{before}│{after}\n\nEnter saves · Esc cancels · Ctrl+U clears\n{}",
            picker.notice.as_deref().unwrap_or("Name cannot be empty.")
        ))
        .wrap(Wrap { trim: false })
        .render(inner, buffer);
        return;
    }
    if let PickerEdit::Delete { choice, files } = &picker.edit {
        let name = picker
            .entries
            .get(picker.selected)
            .map(|e| e.label.as_str())
            .unwrap_or("");
        let name = crate::text::help_prefix(name, usize::from(inner.width) * 3);
        let files = crate::text::help_prefix(files, usize::from(inner.width) * 4);
        let id = picker
            .entries
            .get(picker.selected)
            .map(|e| e.id.as_str())
            .unwrap_or("");
        let mut text = format!("Delete session: {name}\nID: {id}\n\n{files}\n\n");
        for (i, label) in [
            "Keep",
            "Delete conversation; keep files",
            "Delete conversation and session files",
        ]
        .iter()
        .enumerate()
        {
            text.push_str(&format!(
                "{} {label}\n",
                if *choice == i { ">" } else { " " }
            ));
        }
        text.push_str("\n↑/↓ choose · Enter confirms · Esc keeps\nDaily spend is retained.\n");
        text.push_str(picker.notice.as_deref().unwrap_or(""));
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(inner, buffer);
        return;
    }
    let count = usize::from(inner.height.saturating_sub(12)).max(1);
    let top = picker.selected.saturating_sub(count - 1);
    let mut lines = vec!["Drafts stay with their sessions while this app is open.".to_owned()];
    for (i, entry) in picker.entries.iter().enumerate().skip(top).take(count) {
        lines.push(crate::text::help_prefix(
            &format!(
                "{} {}{}",
                if i == picker.selected { ">" } else { " " },
                if entry.unavailable { "[damaged] " } else { "" },
                row_label(&entry.label, usize::from(inner.width.saturating_sub(3)))
            ),
            usize::from(inner.width),
        ));
    }
    if picker.entries.is_empty() {
        lines.push(if picker.list_unavailable {
            "Session list unavailable. Enter retries; Esc goes back.".into()
        } else {
            "No saved sessions.
> [Enter] Start work in this room · Esc back"
                .into()
        });
    }
    if let Some(entry) = picker.entries.get(picker.selected) {
        lines.push(format!("Selected: {}", entry.label));
    }
    if let Some(notice) = &picker.notice {
        lines.push(notice.clone());
    }
    if let Some(entry) = picker.entries.get(picker.selected) {
        lines.push(format!(
            "Session ID: {}",
            crate::markdown::sanitize(&entry.id)
        ));
    }
    Paragraph::new(lines.join("\n"))
        .wrap(Wrap { trim: false })
        .render(inner, buffer);
}

/// Reserve space for date, mode and cost even when the name is long.
fn row_label(label: &str, width: usize) -> String {
    let fields: Vec<_> = label.rsplitn(4, " · ").collect();
    if fields.len() != 4 {
        return crate::text::help_prefix(label, width);
    }
    let details = format!(" · {} · {} · {}", fields[2], fields[1], fields[0]);
    let available = width.saturating_sub(unicode_width::UnicodeWidthStr::width(details.as_str()));
    format!(
        "{}{}",
        crate::text::help_prefix(fields[3], available),
        details
    )
}
