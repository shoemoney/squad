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
    fn open(&self, id: &str) -> RoomFuture<'_, OpenSession>;
}
#[derive(Default)]
pub struct SessionPicker {
    pub entries: Vec<SessionEntry>,
    pub selected: usize,
    pub notice: Option<String>,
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
        let Event::Key(key) = event else {
            return;
        };
        if key.kind != KeyEventKind::Press {
            return;
        }
        self.dirty = true;
        if key.code == KeyCode::Esc || (key.code == KeyCode::Char('q') && key.modifiers.is_empty())
        {
            self.session_picker = None;
            return;
        }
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
        let Some(picker) = &mut self.session_picker else {
            return;
        };
        match key.code {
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
        .title_bottom("↑/↓ choose · PgUp/PgDn page · Enter switch · F1 help · Ctrl+C exit");
    let inner = block.inner(rect);
    block.render(rect, buffer);
    let count = usize::from(inner.height.saturating_sub(4)).max(1);
    let top = picker.selected.saturating_sub(count - 1);
    let mut lines = vec!["Drafts stay with their sessions while this app is open.".to_owned()];
    for (i, entry) in picker.entries.iter().enumerate().skip(top).take(count) {
        lines.push(crate::text::help_prefix(
            &format!(
                "{} {}{}",
                if i == picker.selected { ">" } else { " " },
                if entry.unavailable { "[damaged] " } else { "" },
                entry.label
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
    lines.push(picker.notice.clone().unwrap_or_else(|| {
        picker
            .entries
            .get(picker.selected)
            .map(|entry| format!("Selected: {}", entry.label))
            .unwrap_or_else(|| "Esc keeps the current room and draft.".into())
    }));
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
