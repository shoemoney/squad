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
    enter_latched: bool,
    approval_preframe_events: usize,
    legacy_rearmed_surface: Option<String>,
    enhanced: bool,
    enter_surface: Option<String>,
    shown: Option<String>,
    preframe_events: usize,
}
impl ActivationGuard {
    /// The caller supplies the binding's role; a shortcut letter is not
    /// navigation merely because another view uses it for scrolling.
    pub fn kind_allows_role(key: &crossterm::event::KeyEvent, movement: bool) -> bool {
        key.kind == KeyEventKind::Press || (key.kind == KeyEventKind::Repeat && movement)
    }
    pub fn kind_allows_dispatch(key: &crossterm::event::KeyEvent) -> bool {
        Self::kind_allows_role(
            key,
            matches!(
                key.code,
                KeyCode::Up
                    | KeyCode::Down
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Home
                    | KeyCode::End
                    | KeyCode::PageUp
                    | KeyCode::PageDown
            ),
        )
    }
    pub fn frame_shown(&mut self, surface: String) {
        self.frame_shown_with_pending(surface, 0);
    }
    pub fn frame_shown_with_pending(&mut self, surface: String, pending: usize) {
        if self.shown.as_ref() != Some(&surface) {
            self.approval_preframe_events = pending;
        }
        if self.shown.as_ref() != Some(&surface) && self.enter_surface.is_some() {
            self.preframe_events = pending;
        }
        self.shown = Some(surface);
    }
    pub fn non_key_event(&mut self) {
        self.preframe_events = self.preframe_events.saturating_sub(1);
        self.approval_preframe_events = self.approval_preframe_events.saturating_sub(1);
    }
    /// Observe a non-activating raw key without trusting reply bytes as a gesture.
    pub fn passive_key(
        &mut self,
        key: &crossterm::event::KeyEvent,
        surface: String,
        enhanced: bool,
    ) {
        self.non_key_event();
        self.enhanced |= enhanced || key.kind == KeyEventKind::Release;
        if key.code == KeyCode::Enter && key.kind != KeyEventKind::Release {
            self.enter_down = true;
            self.enter_latched = true;
            self.enter_surface.get_or_insert(surface);
        }
    }
    /// Call only for classified user editing/navigation on the displayed view.
    pub fn user_gesture(&mut self, surface: String, framed: bool) {
        if !self.enhanced && (!framed || self.shown.as_ref() == Some(&surface)) {
            self.enter_down = false;
            self.legacy_rearmed_surface = Some(surface);
        }
    }
    pub fn dispatch_approval(
        &mut self,
        key: &crossterm::event::KeyEvent,
        surface: String,
        framed: bool,
        enhanced: bool,
    ) -> bool {
        let activates = key.kind == KeyEventKind::Press
            && (key.code == KeyCode::Enter
                || (matches!(key.code, KeyCode::Char(_))
                    && !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)));
        if framed
            && activates
            && (self.shown.as_ref() != Some(&surface)
                || self.approval_preframe_events > 0
                || (key.code == KeyCode::Enter
                    && !self.enhanced
                    && !enhanced
                    && self.enter_latched))
        {
            self.non_key_event();
            if key.code == KeyCode::Enter {
                self.enter_latched = true;
                self.enter_down = true;
            }
            return false;
        }
        self.dispatch(key, surface, framed, enhanced)
    }
    pub fn dispatch(
        &mut self,
        key: &crossterm::event::KeyEvent,
        surface: String,
        framed: bool,
        enhanced: bool,
    ) -> bool {
        self.approval_preframe_events = self.approval_preframe_events.saturating_sub(1);
        if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
            self.enter_latched = true;
        }
        if self.preframe_events > 0 {
            self.preframe_events -= 1;
            if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press {
                self.enter_down = true;
                return false;
            }
        }
        self.enhanced |= enhanced || key.kind == KeyEventKind::Release;
        if key.kind == KeyEventKind::Release {
            if key.code == KeyCode::Enter {
                self.enter_down = false;
                self.enter_latched = false;
            }
            return false;
        }
        if key.kind == KeyEventKind::Repeat {
            return Self::kind_allows_dispatch(key);
        }
        if key.code != KeyCode::Enter {
            return true;
        }
        let known_enter = self.enter_surface.is_some();
        if ((self.enhanced || framed) && self.enter_down)
            || (framed
                && known_enter
                && (self.shown.as_ref() != Some(&surface)
                    || (!self.enhanced && self.legacy_rearmed_surface.as_ref() != Some(&surface))))
        {
            self.enter_down = true;
            self.legacy_rearmed_surface = None;
            return false;
        }

        self.enter_down = true;
        self.enter_surface = Some(surface);
        self.legacy_rearmed_surface = None;
        true
    }
}

#[cfg(test)]
mod deferred_activation_tests {
    use super::*;
    use crate::{
        app::App,
        fx::TerminalCaps,
        now_what::Action,
        widgets::menu::{Menu, OptionRow},
    };
    #[test]
    fn deferred_keys_cannot_activate_a_new_modal() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        for (size, kind) in [(80, 24), (120, 36)].into_iter().flat_map(|size| {
            [KeyEventKind::Press, KeyEventKind::Repeat]
                .into_iter()
                .map(move |kind| (size, kind))
        }) {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.screen = None;
            assert!(app.composer_active());
            let began = std::time::Instant::now() - std::time::Duration::from_secs(1);
            let prefix = Event::Key(KeyEvent::new(KeyCode::Char(']'), KeyModifiers::ALT));
            let mut repeat = KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE);
            repeat.kind = kind;
            app.handle(prefix.clone(), std::time::Duration::ZERO);
            app.terminal_replies = Default::default();
            assert!(app.terminal_replies.push_at(prefix, began).is_empty());
            assert!(
                app.terminal_replies
                    .push_at(Event::Key(repeat), began)
                    .is_empty()
            );
            app.now_what.menu = Some(Menu::new(
                vec!["New decision".into()],
                vec![OptionRow {
                    key: 'q',
                    label: "Leave".into(),
                    compact_label: None,
                    description: "Leave".into(),
                    price: None,
                    action: Action::Leave,
                }],
                0,
            ));
            app.expire(std::time::Duration::ZERO);
            assert!(
                app.now_what.menu.is_some(),
                "deferred {kind:?} selected a new modal at {size:?}"
            );
            assert!(app.pending.is_none());
        }
    }
}
