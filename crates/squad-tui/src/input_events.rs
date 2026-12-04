//! Crossterm event translation. Release events never edit; repeated Enter never
//! submits. Paste is one literal insertion, never recursively parsed as keys.
use crate::{
    help::bindings::{self, Action},
    widgets::input::EditorAction,
};
use crossterm::{
    event::{
        DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind, KeyModifiers,
        KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
};
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, Default)]
pub struct InputEvents {
    pub kitty: bool,
}
impl InputEvents {
    pub fn translate(&self, event: Event) -> Option<EditorAction> {
        if let Event::Paste(text) = event {
            return Some(EditorAction::Paste(text));
        }
        let Event::Key(key) = event else {
            return None;
        };
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            crate::help::bindings::ENTER if alt || (shift && self.kitty) => {
                Some(EditorAction::Insert("\n".into()))
            }
            KeyCode::Char('j') if control => Some(EditorAction::Insert("\n".into())),
            crate::help::bindings::ENTER if key.kind == KeyEventKind::Press => {
                Some(EditorAction::Submit)
            }
            crate::help::bindings::ENTER => None,
            KeyCode::Char('a') if control => Some(EditorAction::SelectAll),
            _ if bindings::matches(&key, Action::HistoryPrevious) => {
                Some(EditorAction::HistoryPrevious)
            }
            _ if bindings::matches(&key, Action::HistoryNext) => Some(EditorAction::HistoryNext),
            _ if bindings::matches(&key, Action::ClearLine) => Some(EditorAction::ClearToStart),
            _ if bindings::matches(&key, Action::DeleteWord) => Some(EditorAction::DeleteWord),
            _ if bindings::matches(&key, Action::KillLine) => Some(EditorAction::KillToEnd),
            _ if bindings::matches(&key, Action::LineEnd) => Some(EditorAction::End(false)),
            KeyCode::Left => Some(EditorAction::Left(shift)),
            KeyCode::Right => Some(EditorAction::Right(shift)),
            crate::help::bindings::UP => Some(EditorAction::Up(shift)),
            crate::help::bindings::DOWN => Some(EditorAction::Down(shift)),
            KeyCode::Home => Some(EditorAction::Home(shift)),
            crate::help::bindings::END => Some(EditorAction::End(shift)),
            KeyCode::Backspace => Some(EditorAction::Backspace),
            KeyCode::Delete => Some(EditorAction::Delete),
            KeyCode::Char(c) if !control && !alt => Some(EditorAction::Insert(c.to_string())),
            _ => None,
        }
    }
}

/// Own the keyboard stack entry and bracketed-paste mode for a terminal session.
/// Create after raw-mode setup, before the event reader starts. Crossterm's
/// capability query uses a two-second poll on Unix; errors use fallbacks.
/// Drop before terminal restoration. The writer must be the terminal writer.
pub struct KeyboardSession<W: Write> {
    writer: W,
    pub events: InputEvents,
    keyboard_pushed: bool,
    paste_enabled: bool,
}
impl<W: Write> KeyboardSession<W> {
    pub fn negotiate(writer: W) -> io::Result<Self> {
        let kitty = crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false);
        Self::with_capability(writer, kitty)
    }
    /// Inject an already-probed capability (also allows deterministic tests).
    pub fn with_capability(mut writer: W, kitty: bool) -> io::Result<Self> {
        execute!(writer, EnableBracketedPaste)?;
        if kitty
            && let Err(error) = execute!(
                writer,
                PushKeyboardEnhancementFlags(
                    KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                        | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                )
            )
        {
            let _ = execute!(writer, DisableBracketedPaste);
            return Err(error);
        }
        Ok(Self {
            writer,
            events: InputEvents { kitty },
            keyboard_pushed: kitty,
            paste_enabled: true,
        })
    }
    pub fn restore(&mut self) -> io::Result<()> {
        if self.keyboard_pushed {
            execute!(self.writer, PopKeyboardEnhancementFlags)?;
            self.keyboard_pushed = false;
        }
        if self.paste_enabled {
            execute!(self.writer, DisableBracketedPaste)?;
            self.paste_enabled = false;
        }
        Ok(())
    }
}
impl<W: Write> Drop for KeyboardSession<W> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

/// One gate before room modal dispatch. Repetition belongs to navigation only;
/// no activation shortcut may borrow a held key from an earlier screen.
#[derive(Default, Debug)]
pub struct ActivationGuard {
    enter_down: bool,
    enhanced: bool,
    enter_surface: Option<String>,
    shown: Option<String>,
}
impl ActivationGuard {
    pub fn frame_shown(&mut self, surface: String) {
        self.shown = Some(surface);
    }
    pub fn dispatch(
        &mut self,
        key: &crossterm::event::KeyEvent,
        surface: String,
        framed: bool,
        enhanced: bool,
    ) -> bool {
        self.enhanced |= enhanced || key.kind != KeyEventKind::Press;
        if key.kind == KeyEventKind::Release {
            if key.code == KeyCode::Enter {
                self.enter_down = false;
            }
            return false;
        }
        if key.kind == KeyEventKind::Repeat {
            return matches!(
                key.code,
                KeyCode::Up
                    | KeyCode::Down
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Home
                    | KeyCode::End
                    | KeyCode::PageUp
                    | KeyCode::PageDown
            );
        }
        if key.code != KeyCode::Enter {
            // Legacy keyboards have no release event. A deliberate different key
            // rearms Enter, without interpreting its repeat stream as a release.
            if !self.enhanced {
                self.enter_down = false;
            }
            return true;
        }
        let changed = self
            .enter_surface
            .as_ref()
            .is_some_and(|old| old != &surface);
        if (self.enhanced && self.enter_down)
            || (framed && changed && (self.enter_down || self.shown.as_ref() != Some(&surface)))
        {
            return false;
        }
        self.enter_down = true;
        self.enter_surface = Some(surface);
        true
    }
}
