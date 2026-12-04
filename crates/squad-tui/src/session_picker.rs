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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEntry {
    pub id: String,
    pub label: String,
    pub unavailable: bool,
}
pub type OpenSession = Result<(squad_protocol::SquadConfig, Arc<dyn RoomPort>), String>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionDestination {
    Existing(String),
    New,
}
pub type NewSession = Result<(String, squad_protocol::SquadConfig, Arc<dyn RoomPort>), String>;

#[derive(Debug)]
pub enum DeletionOutcome {
    Deleted,
    Kept(String),
    Retired(String),
    Unknown(String),
}
impl DeletionOutcome {
    pub fn retired(&self) -> bool {
        matches!(self, Self::Deleted | Self::Retired(_))
    }
    pub fn notice(&self, id: &str, files: bool) -> String {
        let detail = match self {
            Self::Kept(e) | Self::Retired(e) | Self::Unknown(e) => {
                if e.contains("Interrupted session deletion") {
                    "Interrupted deletion requires a recovery decision.".into()
                } else {
                    e.replace("(recommended)", "")
                }
            }
            Self::Deleted => String::new(),
        };
        match self {
            Self::Deleted => deletion_notice(id, files),
            Self::Kept(_) => format!("Nothing deleted. {detail}"),
            Self::Retired(_) => format!(
                "Conversation deleted; file cleanup incomplete; spending ledger kept. {detail}"
            ),
            Self::Unknown(_) => format!("Deletion status could not be verified. {detail}"),
        }
    }
}

pub trait SessionNavigation: Send + Sync {
    fn open_new(&self, _config: squad_protocol::SquadConfig) -> RoomFuture<'_, NewSession> {
        Box::pin(async {
            Err("Start a new session is unavailable here. Keep returns; Esc keeps.".into())
        })
    }
    fn list(&self) -> Result<Vec<SessionEntry>, String>;
    fn rename(&self, _id: &str, _name: &str) -> Result<(), String> {
        Err("Session rename is unavailable here.".into())
    }
    fn delete(&self, _id: &str, _with_files: bool) -> Result<(), String> {
        Err("Session delete is unavailable here.".into())
    }
    fn delete_outcome(&self, id: &str, files: bool) -> DeletionOutcome {
        match self.delete(id, files) {
            Ok(()) => DeletionOutcome::Deleted,
            Err(error) => DeletionOutcome::Unknown(error),
        }
    }
    fn was_retired(&self, _id: &str) -> bool {
        false
    }
    fn needs_recovery(&self, _id: &str) -> bool {
        false
    }
    fn recover(&self, _id: &str, _finish: bool) -> Result<String, String> {
        Err("Recovery unavailable; Back keeps data.".into())
    }
    fn recover_new(&self, _id: &str) -> Result<String, String> {
        Err("Restore into a new session is unavailable here. Leave files unchanged or Esc to cancel.".into())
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PickerEdit {
    #[default]
    Browse,
    Recovery {
        choice: usize,
    },
    Outcome {
        choice: usize,
        message: String,
    },
    Busy {
        choice: usize,
    },
    Rename {
        text: String,
        cursor: usize,
    },
    Delete {
        choice: usize,
        files: String,
    },
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionPicker {
    pub keep_current: bool,
    pub entries: Vec<SessionEntry>,
    pub selected: usize,
    pub notice: Option<String>,
    pub edit: PickerEdit,
}
impl App {
    pub fn show_session_outcome(&mut self, message: String) {
        self.open_sessions();
        if let Some(picker) = &mut self.session_picker {
            picker.edit = PickerEdit::Outcome { choice: 0, message };
        }
    }
    pub fn session_navigation_failed(&mut self, message: &str) {
        self.session_switching
            .store(false, std::sync::atomic::Ordering::Release);
        self.quit = false;
        if let Some(picker) = &mut self.session_picker {
            picker.edit = PickerEdit::Outcome {
                choice: 0,
                message: format!(
                    "Could not open destination: {message}. Current room and draft kept. Choose Manage sessions to try deletion again."
                ),
            };
            picker.notice = None;
        }
        self.notice = None;
        self.dirty = true;
    }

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
                keep_current: true,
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
        if self
            .session_picker
            .as_ref()
            .is_some_and(|p| !p.accepts_event(&event))
        {
            return;
        }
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
        // Destructive decisions accept only the printed plain key. Keep exits
        // above this gate so Ctrl+C remains available from every picker state.
        if !key.modifiers.is_empty()
            && (key.code == KeyCode::Enter
                || (matches!(key.code, KeyCode::Char('d') | KeyCode::Delete)
                    && self
                        .session_picker
                        .as_ref()
                        .is_some_and(|picker| matches!(picker.edit, PickerEdit::Browse))))
        {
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
                PickerEdit::Outcome { choice, .. } => {
                    match key.code {
                        KeyCode::Up | KeyCode::Down => *choice = 1 - *choice,
                        KeyCode::Esc => self.session_picker = None,
                        KeyCode::Enter if *choice == 0 => self.session_picker = None,
                        KeyCode::Enter => {
                            if let Some(n) = &self.session_navigation {
                                match n.list() {
                                    Ok(rows) => {
                                        picker.entries = rows;
                                        picker.selected = 0;
                                    }
                                    Err(error) => {
                                        picker.notice = Some(format!(
                                            "Could not refresh sessions: {error}. Esc returns; open Sessions to retry."
                                        ))
                                    }
                                }
                            }
                            picker.edit = PickerEdit::Browse;
                        }
                        _ => {}
                    }
                    return;
                }
                PickerEdit::Recovery { choice } => {
                    match key.code {
                        KeyCode::Esc => picker.edit = PickerEdit::Browse,
                        KeyCode::Up | KeyCode::Down => {
                            let count = if picker.entries.get(picker.selected).is_some_and(|e| {
                                e.label.contains("Restore destination unavailable")
                            }) {
                                3
                            } else {
                                2
                            };
                            *choice = if key.code == KeyCode::Up {
                                (*choice + count - 1) % count
                            } else {
                                (*choice + 1) % count
                            };
                        }
                        KeyCode::Enter => {
                            if let Some(entry) = picker.entries.get(picker.selected) {
                                if entry.label.starts_with("[Recovery] Unavailable:") {
                                    picker.edit = PickerEdit::Browse;
                                    picker.notice=Some("Unavailable path left unchanged. Choose another session, or repair the named path from backup.".into());
                                    return;
                                }
                                let restart =
                                    entry.label.contains("Restore destination unavailable");
                                if restart && *choice == 2 {
                                    picker.edit = PickerEdit::Browse;
                                    picker.notice = Some(
                                        "Remaining files left where they are; no changes made."
                                            .into(),
                                    );
                                    return;
                                }
                                if self.session_id.as_deref() == Some(&entry.id) {
                                    if self.awaiting_ack
                                        || self.session.execution_in_flight()
                                        || self.session.snapshot.context.active_contest.is_some()
                                        || !self.session.snapshot.preflights.is_empty()
                                    {
                                        picker.edit = PickerEdit::Busy { choice: 0 };
                                    } else {
                                        self.switch_session = Some(SessionDestination::New);
                                        self.session_switching
                                            .store(true, std::sync::atomic::Ordering::Release);
                                        self.quit = true;
                                    }
                                    return;
                                }
                                let result = self
                                    .session_navigation
                                    .as_ref()
                                    .ok_or_else(|| "Recovery unavailable".into())
                                    .and_then(|n| {
                                        if restart && *choice == 0 {
                                            n.recover_new(&entry.id)
                                        } else {
                                            n.recover(&entry.id, *choice == 1)
                                        }
                                    });
                                let message = result.unwrap_or_else(|error| format!("Recovery incomplete. Inspect the current recovery state before choosing again. {error}"));
                                if let Some(n) = &self.session_navigation
                                    && let Ok(rows) = n.list()
                                {
                                    picker.entries = rows;
                                    picker.selected = 0;
                                }
                                picker.edit = PickerEdit::Outcome { choice: 0, message };
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                PickerEdit::Busy { choice } => {
                    match key.code {
                        KeyCode::Esc => picker.edit = PickerEdit::Browse,
                        KeyCode::Up | KeyCode::Down => *choice = 1 - *choice,
                        KeyCode::Enter if *choice == 0 => picker.edit = PickerEdit::Browse,
                        KeyCode::Enter => {
                            self.session_picker = None;
                            self.stop_for_session_deletion();
                            self.notice = Some("Stopping work; conversation, draft, files and spending ledger kept. /sessions: return to deletion choices after stopping.".into());
                        }
                        _ => {}
                    }
                    return;
                }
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
                        KeyCode::Esc => picker.edit = PickerEdit::Browse,
                        KeyCode::Up => *choice = choice.saturating_sub(1),
                        KeyCode::Down => *choice = (*choice + 1) % 3,
                        KeyCode::Enter if *choice == 0 => picker.edit = PickerEdit::Browse,
                        KeyCode::Enter => {
                            if let Some(entry) = picker.entries.get(picker.selected) {
                                if self.session_id.as_deref() == Some(&entry.id) {
                                    if self.awaiting_ack
                                        || self.session.execution_in_flight()
                                        || self
                                            .session
                                            .provider_wait_hint(std::time::SystemTime::now().into())
                                            .is_some()
                                        || self.session.snapshot.context.active_contest.is_some()
                                        || !self.session.snapshot.preflights.is_empty()
                                    {
                                        picker.edit = PickerEdit::Busy { choice: 0 };
                                        picker.notice = None;
                                    } else {
                                        self.switch_session = Some(SessionDestination::New);
                                        self.session_switching
                                            .store(true, std::sync::atomic::Ordering::Release);
                                        self.quit = true;
                                    }
                                    return;
                                }
                                let outcome = self
                                    .session_navigation
                                    .as_ref()
                                    .map(|n| n.delete_outcome(&entry.id, *choice == 2))
                                    .unwrap_or_else(|| {
                                        DeletionOutcome::Kept("Navigation unavailable.".into())
                                    });
                                let notice = outcome.notice(&entry.id, *choice == 2);
                                if let Some(n) = &self.session_navigation
                                    && let Ok(rows) = n.list()
                                {
                                    picker.entries = rows;
                                    picker.selected =
                                        picker.selected.min(picker.entries.len().saturating_sub(1));
                                }
                                picker.edit = PickerEdit::Outcome {
                                    choice: 0,
                                    message: notice,
                                };
                                picker.notice = None;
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
        if picker.keep_current && key.code == KeyCode::Enter {
            self.session_picker = None;
            return;
        }
        match key.code {
            KeyCode::Char('r') => {
                if let Some(entry) = picker.entries.get(picker.selected) {
                    if self
                        .session_navigation
                        .as_ref()
                        .is_some_and(|n| n.needs_recovery(&entry.id))
                    {
                        return;
                    }
                    picker.keep_current = false;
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
            KeyCode::Char('d') => {
                picker.keep_current = false;
                if let Some(entry) = picker.entries.get(picker.selected) {
                    if self
                        .session_navigation
                        .as_ref()
                        .is_some_and(|n| n.needs_recovery(&entry.id))
                    {
                        picker.edit = PickerEdit::Recovery { choice: 0 };
                        return;
                    }
                    let files = self
                        .session_navigation
                        .as_ref()
                        .map(|n| n.files_location(&entry.id))
                        .unwrap_or_default();
                    picker.edit = PickerEdit::Delete { choice: 0, files };
                    picker.notice = None;
                }
            }
            KeyCode::Up => {
                if picker.selected == 0 {
                    picker.keep_current = true;
                } else {
                    picker.selected -= 1;
                }
            }
            KeyCode::Down if picker.keep_current => picker.keep_current = false,
            KeyCode::Down => {
                picker.selected = (picker.selected + 1).min(picker.entries.len().saturating_sub(1))
            }
            KeyCode::Enter => {
                if let Some(entry) = picker.entries.get(picker.selected) {
                    if self
                        .session_navigation
                        .as_ref()
                        .is_some_and(|n| n.needs_recovery(&entry.id))
                    {
                        picker.edit = PickerEdit::Recovery { choice: 0 };
                    } else if entry.unavailable {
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
                        self.switch_session = Some(SessionDestination::Existing(entry.id.clone()));
                        self.session_switching
                            .store(true, std::sync::atomic::Ordering::Release);
                        self.quit = true;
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
impl SessionPicker {
    /// Keep ignored input out of the application routing path as well as this modal.
    pub(crate) fn accepts_event(&self, event: &crossterm::event::Event) -> bool {
        use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
        let Event::Key(key) = event else {
            return matches!(event, Event::Resize(..))
                || (matches!(event, Event::Paste(_))
                    && matches!(self.edit, PickerEdit::Rename { .. }));
        };
        if key.kind != KeyEventKind::Press {
            return false;
        }
        if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
            return true;
        }
        if matches!(self.edit, PickerEdit::Rename { .. }) {
            return (key.code == KeyCode::Char('u') && key.modifiers == KeyModifiers::CONTROL)
                || (matches!(key.code, KeyCode::Char(_))
                    && !key.modifiers.intersects(
                        KeyModifiers::CONTROL
                            | KeyModifiers::ALT
                            | KeyModifiers::SUPER
                            | KeyModifiers::HYPER
                            | KeyModifiers::META,
                    ))
                || (key.modifiers.is_empty()
                    && matches!(
                        key.code,
                        KeyCode::Enter
                            | KeyCode::Esc
                            | KeyCode::F(1)
                            | KeyCode::Home
                            | KeyCode::End
                            | KeyCode::Left
                            | KeyCode::Right
                            | KeyCode::Backspace
                            | KeyCode::Delete
                    ));
        }
        if !key.modifiers.is_empty() {
            return false;
        }
        if matches!(
            key.code,
            KeyCode::Enter | KeyCode::Esc | KeyCode::F(1) | KeyCode::Up | KeyCode::Down
        ) {
            return true;
        }
        matches!(self.edit, PickerEdit::Browse)
            && match key.code {
                KeyCode::Char('q') => true,
                KeyCode::Char('d') => self.entries.get(self.selected).is_some(),
                KeyCode::Char('r') => self
                    .entries
                    .get(self.selected)
                    .is_some_and(|e| !e.label.starts_with("[Recovery]")),
                _ => false,
            }
    }
}
impl SessionPicker {
    pub fn deferred_deletion(&self, current: &str) -> Option<(String, bool)> {
        let PickerEdit::Delete { choice, .. } = self.edit else {
            return None;
        };
        let entry = self.entries.get(self.selected)?;
        (entry.id == current && (1..=2).contains(&choice)).then(|| (entry.id.clone(), choice == 2))
    }
    pub fn deferred_recovery(&self, current: &str) -> Option<(String, bool, bool)> {
        let PickerEdit::Recovery { choice } = self.edit else {
            return None;
        };
        let entry = self.entries.get(self.selected)?;
        (entry.id == current && choice < 2 && !entry.label.starts_with("[Recovery] Unavailable:"))
            .then(|| {
                (
                    entry.id.clone(),
                    choice == 1,
                    choice == 0 && entry.label.contains("Restore destination unavailable"),
                )
            })
    }
    pub fn browse_menu(&self) -> crate::widgets::menu::Menu<Option<String>> {
        use crate::widgets::menu::{Menu, OptionRow};
        let mut options = vec![OptionRow {
            key: '0',
            label: "Keep current room".into(),
            compact_label: None,
            description: String::new(),
            price: None,
            action: None,
        }];
        options.extend(self.entries.iter().map(|entry| OptionRow {
            key: ' ',
            label: entry.label.clone(),
            compact_label: None,
            description: String::new(),
            price: None,
            action: Some(entry.id.clone()),
        }));
        let mut menu = Menu::new(vec![], options, 0);
        menu.selected = if self.keep_current {
            0
        } else {
            self.selected + 1
        };
        menu.recommended = Some(0);
        menu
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
        PickerEdit::Outcome { .. } => (
            "Session outcome",
            "↑/↓ choose · Enter select · Esc back · F1 help · Ctrl+C quit",
        ),
        PickerEdit::Recovery { .. } => (
            "Session recovery",
            "↑/↓ choose · Enter select · Esc back · F1 help · Ctrl+C quit",
        ),
        PickerEdit::Browse => (
            "Sessions · Esc / q close",
            if picker.entries.is_empty() {
                "Enter select · Esc/q back · F1 help · Ctrl+C quit"
            } else if picker
                .entries
                .get(picker.selected)
                .is_some_and(|e| e.label.starts_with("[Recovery]"))
            {
                "↑/↓ choose · Enter/d recover · Esc back · F1 help · Ctrl+C quit"
            } else {
                "↑/↓ choose · Enter select · r rename · d delete · F1 help · Ctrl+C exit"
            },
        ),
        PickerEdit::Busy { .. } => (
            "Work must stop before deletion",
            "↑/↓ choose · Enter select · Esc back · F1 help · Ctrl+C quit",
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
    if let PickerEdit::Outcome { choice, message } = &picker.edit {
        let message = crate::markdown::sanitize(message);
        let text = format!(
            "{} Return to room (recommended)\n{} Manage sessions / recovery\nEsc: return to room\n\n{message}",
            if *choice == 0 { ">" } else { " " },
            if *choice == 1 { ">" } else { " " }
        );
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(inner, buffer);
        return;
    }
    if let PickerEdit::Recovery { choice } = &picker.edit {
        if let Some(entry) = picker.entries.get(picker.selected)
            && entry.label.starts_with("[Recovery] Unavailable:")
        {
            Paragraph::new(format!(
                "> Back to session management (recommended)\nEsc: leave this path unchanged\n\n{}",
                crate::markdown::sanitize(&entry.label)
            ))
            .wrap(Wrap { trim: false })
            .render(inner, buffer);
            return;
        }
        if picker
            .entries
            .get(picker.selected)
            .is_some_and(|e| e.label.contains("Restore destination unavailable"))
        {
            Paragraph::new(format!("Restore destination unavailable. Deleted conversation text cannot be recovered. Only files remaining at the source can be restored here.\n\n{} Restore remaining files into a new session (recommended)\n{} Finish deleting remaining session files\n{} Leave the files where they are\nEsc: cancel; no changes\n\nThe spending ledger is retained.",if *choice==0 { ">" } else { " " },if *choice==1 { ">" } else { " " },if *choice==2 { ">" } else { " " })).wrap(Wrap {trim:false}).render(inner,buffer);
            return;
        }
        let retired = picker
            .entries
            .get(picker.selected)
            .is_some_and(|e| e.label.contains("Retired"));
        let restore = if retired {
            "Restore files into a NEW EMPTY session (recommended)"
        } else {
            "Restore session (recommended)"
        };
        let text = format!(
            "{} {restore}\n{} Finish deleting conversation and remaining session files\nEsc: leave unchanged\n\nInterrupted deletion: Restore keeps the conversation.\nAlready deleted: Restore moves remaining files into a NEW EMPTY session. Deleted conversation text cannot be recovered.\nBilling ledger is retained by both actions. If this room is open, a new empty room opens first; restoring keeps its draft for later reopening.",
            if *choice == 0 { ">" } else { " " },
            if *choice == 1 { ">" } else { " " }
        );
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(inner, buffer);
        return;
    }
    if let PickerEdit::Busy { choice } = &picker.edit {
        Paragraph::new(format!("Nothing deleted. This session has running/paused work or a pending plan.\n\n{} Back (recommended)\n{} Stop work / cancel plan and return\n\nEsc: Back. After stopping, /sessions opens deletion choices again.", if *choice == 0 { ">" } else { " " }, if *choice == 1 { ">" } else { " " }))
            .wrap(Wrap { trim: false }).render(inner, buffer);
        return;
    }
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
            "Rename session\n\n{before}│{after}\n\nEsc: keep name (recommended) · Enter saves · Ctrl+U clears\n←/→ Home/End move · Backspace/Delete edit · type or paste text\n{}",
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
        let mut text = format!(
            "Delete session: {name}\nID: {id}\n\n{files}\nIf open: start a new empty session before deletion. Unsent input is deleted too.\n\n"
        );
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
        text.push_str("\n↑/↓ choose · Enter confirms · Esc keeps\nSpending ledger is kept.\n");
        text.push_str(picker.notice.as_deref().unwrap_or(""));
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .render(inner, buffer);
        return;
    }
    let count = usize::from(inner.height.saturating_sub(13)).max(1);
    let top = picker.selected.saturating_sub(count - 1);
    let menu = picker.browse_menu();
    let mut lines = vec![
        format!(
            "{} {}{}",
            if menu.selected == 0 { ">" } else { " " },
            menu.options[0].label,
            if menu.recommended == Some(0) {
                " (recommended)"
            } else {
                ""
            }
        ),
        "Enter: selected action · Esc: return without switching".to_owned(),
        "Drafts stay with their sessions while this app is open.".to_owned(),
    ];
    let mut recovery_header = false;
    for (i, entry) in picker.entries.iter().enumerate().skip(top).take(count) {
        if entry.unavailable && entry.label.starts_with("[Recovery]") && !recovery_header {
            lines.push("Recovery: interrupted / retired sessions with remaining files".into());
            recovery_header = true;
        }
        lines.push(crate::text::help_prefix(
            &format!(
                "{} {}{}",
                if i == picker.selected && !picker.keep_current {
                    ">"
                } else {
                    " "
                },
                if entry.unavailable && !entry.label.starts_with("[Recovery]") {
                    "[damaged] "
                } else {
                    ""
                },
                row_label(&entry.label, usize::from(inner.width.saturating_sub(3)))
            ),
            usize::from(inner.width),
        ));
    }
    if picker.entries.is_empty() && picker.keep_current {
        lines.push("No saved sessions. Keep returns to this room.".into());
    } else if picker.entries.is_empty() {
        lines.push(
            "No saved sessions.
> [Enter] Start work in this room · Esc back"
                .into(),
        );
    }
    if let Some(entry) = picker.entries.get(picker.selected) {
        lines.push(format!(
            "Session ID: {}",
            crate::markdown::sanitize(&entry.id)
        ));
    }
    if let Some(entry) = picker.entries.get(picker.selected) {
        lines.push(format!("Selected: {}", entry.label));
    }
    if let Some(notice) = &picker.notice {
        lines.push(notice.clone());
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

/// Compact enough to stay on one line in the 80-column Sessions view.
pub fn deletion_notice(id: &str, with_files: bool) -> String {
    let short = crate::text::help_prefix(id, 8);
    format!(
        "Deleted {short}; files {}; spending ledger kept.",
        if with_files { "deleted" } else { "kept" }
    )
}

/// Open first: allocation failure must never close or delete the original room.
pub async fn navigate(
    navigation: &dyn SessionNavigation,
    target: &SessionDestination,
    config: squad_protocol::SquadConfig,
    room: &dyn RoomPort,
    deletion: Option<(&str, bool)>,
) -> NewSessionWithNotice {
    let (id, config, next_room) = match target {
        SessionDestination::Existing(id) => {
            let (config, room) = navigation.open(id).await?;
            (id.clone(), config, room)
        }
        SessionDestination::New => navigation.open_new(config).await?,
    };
    let mut deleted = false;
    let notice = match room.shutdown().await {
        Err(error) => Some(format!(
            "Previous session could not close: {error}. Conversation, files and spending ledger kept. /sessions opens Sessions; Esc closes."
        )),
        Ok(()) => deletion.map(|(old, files)| {
            let outcome = navigation.delete_outcome(old, files);
            deleted = outcome.retired();
            outcome.notice(old, files)
        }),
    };
    Ok((id, config, next_room, notice, deleted))
}
pub type NewSessionWithNotice = Result<
    (
        String,
        squad_protocol::SquadConfig,
        Arc<dyn RoomPort>,
        Option<String>,
        bool,
    ),
    String,
>;

/// The current room must release its lease before either recovery action.
pub async fn navigate_recovery(
    navigation: &dyn SessionNavigation,
    config: squad_protocol::SquadConfig,
    old_room: &dyn RoomPort,
    id: &str,
    finish: bool,
) -> NewSessionWithNotice {
    navigate_recovery_choice(navigation, config, old_room, id, finish, false).await
}
pub async fn navigate_recovery_choice(
    navigation: &dyn SessionNavigation,
    config: squad_protocol::SquadConfig,
    old_room: &dyn RoomPort,
    id: &str,
    finish: bool,
    restart: bool,
) -> NewSessionWithNotice {
    let (next_id, config, room, mut notice, mut retired) =
        navigate(navigation, &SessionDestination::New, config, old_room, None).await?;
    if notice.is_none() {
        notice = Some(
            (if restart {
                navigation.recover_new(id)
            } else {
                navigation.recover(id, finish)
            })
            .unwrap_or_else(|error| format!("Recovery incomplete. {error}")),
        );
        retired = navigation.was_retired(id);
    }
    Ok((next_id, config, room, notice, retired))
}
