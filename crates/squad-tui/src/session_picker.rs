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
pub trait SessionNavigation: Send + Sync {
    fn list(&self) -> Result<Vec<SessionEntry>, String>;
    fn rename(&self, _id: &str, _name: &str) -> Result<(), String> {
        Err("Session rename is unavailable here.".into())
    }
    fn reserved_member(&self, _id: &str) -> Option<String> {
        None
    }
    fn rename_member(&self, _id: &str, _old: &str, _name: &str) -> Result<(), String> {
        Err("Member rename is unavailable here.".into())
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
}
#[derive(Default)]
pub enum PickerEdit {
    #[default]
    Browse,
    Rename {
        text: String,
        cursor: usize,
        member: Option<String>,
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
                        ..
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
            self.finish_room_exit();
            return;
        }
        if key.code == KeyCode::F(1) {
            self.help = Some(crate::widgets::help::HelpState::new(
                crate::help::HelpContext::Sessions,
            ));
            return;
        }
        let pending_review = self.cost_review().is_some();
        if let Some(picker) = &mut self.session_picker {
            match &mut picker.edit {
                PickerEdit::Rename {
                    text,
                    cursor,
                    member,
                } => {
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
                                    .and_then(|n| match member {
                                        Some(old) => n.rename_member(&entry.id, old, text),
                                        None => n.rename(&entry.id, text),
                                    });
                                match result {
                                    Ok(()) => {
                                        if member.is_none()
                                            && self.session_id.as_deref() == Some(&entry.id)
                                        {
                                            self.session_name = Some(text.trim().to_owned());
                                        }
                                        picker.notice = Some(
                                            if member.is_some() {
                                                "Member renamed. Enter opens this session."
                                            } else {
                                                "Session renamed."
                                            }
                                            .into(),
                                        );
                                        picker.edit = PickerEdit::Browse;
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
                                        if self.session_id.as_ref() == Some(&entry.id) {
                                            self.session.full_log_path = None;
                                            self.tournament_archive = None;
                                            if self.notice.as_deref().is_some_and(|notice| {
                                                notice.starts_with("Full log: ")
                                            }) {
                                                self.notice = None;
                                            }
                                        }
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
            self.finish_room_exit();
            return;
        }
        if key.code == KeyCode::Enter
            && self
                .session_picker
                .as_ref()
                .and_then(|p| p.entries.get(p.selected))
                .is_some_and(|entry| {
                    !entry.unavailable && self.session_id.as_deref() != Some(&entry.id)
                })
            && self.cancel_before_room_exit()
        {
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
                    picker.edit = PickerEdit::Rename {
                        text,
                        cursor,
                        member: None,
                    };
                    picker.notice = None;
                }
            }
            KeyCode::Char('m') => {
                if let Some(entry) = picker.entries.get(picker.selected)
                    && let Some(member) = self
                        .session_navigation
                        .as_ref()
                        .and_then(|n| n.reserved_member(&entry.id))
                {
                    picker.edit = PickerEdit::Rename {
                        text: String::new(),
                        cursor: 0,
                        member: Some(member),
                    };
                    picker.notice = Some("Enter a new, unused nickname.".into());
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
                        || pending_review
                    {
                        picker.notice = Some("Finish or /stop active work and cancel pending plans before switching. Esc returns to the room.".into());
                    } else {
                        let target = entry.id.clone();
                        if self.finish_room_exit() {
                            self.switch_session = Some(target);
                            self.session_switching
                                .store(true, std::sync::atomic::Ordering::Release);
                        }
                    }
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
    let (title, footer) = match picker.edit {
        PickerEdit::Browse if picker.entries.is_empty() => (
            "Sessions · Esc / q close",
            "Enter starts · Esc closes · F1 help · Ctrl+C exit",
        ),
        PickerEdit::Browse => (
            "Sessions · Esc / q close",
            "↑/↓ choose · Enter switch · r rename · m rename member · d delete · F1 help",
        ),
        PickerEdit::Rename {
            member: Some(_), ..
        } => (
            "Rename member",
            "Enter saves · Esc cancels · Ctrl+U clears · F1 help · Ctrl+C exit",
        ),
        PickerEdit::Rename { .. } => (
            "Rename session",
            "Enter saves · Esc cancels · Ctrl+U clears · F1 help · Ctrl+C exit",
        ),
        PickerEdit::Delete { .. } => (
            "Delete session",
            "↑/↓ choose · Enter confirms · Esc keeps · F1 help · Ctrl+C exit",
        ),
    };
    let block = Block::bordered().title(title).title_bottom(footer);
    let inner = block.inner(rect);
    block.render(rect, buffer);
    if let PickerEdit::Rename {
        text,
        cursor,
        member,
    } = &picker.edit
    {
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
        let label = member.as_ref().map_or_else(
            || "Rename session".into(),
            |nick| format!("Rename member @{nick} · reserved for Tournament selection"),
        );
        Paragraph::new(format!(
            "{label}\n\n{before}│{after}\n\nEnter saves · Esc cancels · Ctrl+U clears\n{}",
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
            "Keep (recommended)",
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
        lines.push(
            "No saved sessions.
> [Enter] Start work in this room · Esc back"
                .into(),
        );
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
