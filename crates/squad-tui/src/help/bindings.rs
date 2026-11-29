//! Canonical key identities shared by dispatch, footer and help.
use super::HelpContext;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Help,
    Escape,
    Focus,
    Participants,
    Detail,
    Grid,
    Trace,
    Debug,
    PageUp,
    PageDown,
    End,
    Search,
    Copy,
    Quit,
    Up,
    Down,
    Enter,
    Filter,
    Complete,
    ClearLine,
    Select,
    Retry,
    Regenerate,
    Stop,
    Confirm,
    Cancel,
    HistoryPrevious,
    HistoryNext,
    SearchPrevious,
    DeleteWord,
    KillLine,
    LineEnd,
}
pub struct Binding {
    pub context: Option<HelpContext>,
    pub key: &'static str,
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub action: Action,
    pub description: &'static str,
}
macro_rules! b {
    ($key:literal, $code:expr, $mods:expr, $action:ident, $description:literal) => {
        Binding {
            context: None,
            key: $key,
            code: $code,
            modifiers: $mods,
            action: Action::$action,
            description: $description,
        }
    };
}
use KeyModifiers as M;
pub const BINDINGS: &[Binding] = &[
    b!("F1", KeyCode::F(1), M::NONE, Help, "Help"),
    b!("?", KeyCode::Char('?'), M::NONE, Help, "help"),
    b!("Esc", KeyCode::Esc, M::NONE, Escape, "Close / stop"),
    b!("F6", KeyCode::F(6), M::NONE, Focus, "Focus"),
    b!("F8", KeyCode::F(8), M::NONE, Participants, "Models"),
    b!("F7", KeyCode::F(7), M::NONE, Detail, "Details"),
    b!("F5", KeyCode::F(5), M::NONE, Grid, "Grid"),
    b!("F9", KeyCode::F(9), M::NONE, Trace, "Trace claim"),
    b!("F12", KeyCode::F(12), M::NONE, Debug, "Debug"),
    b!("PgUp", KeyCode::PageUp, M::NONE, PageUp, "Page up"),
    b!("PgDn", KeyCode::PageDown, M::NONE, PageDown, "Page down"),
    b!("End", KeyCode::End, M::NONE, End, "Return live"),
    b!("Ctrl+F", KeyCode::Char('f'), M::CONTROL, Search, "Search"),
    b!("Ctrl+Y", KeyCode::Char('y'), M::CONTROL, Copy, "Copy"),
    b!("Ctrl+C", KeyCode::Char('c'), M::CONTROL, Quit, "Exit"),
    b!("Up", KeyCode::Up, M::NONE, Up, "Previous"),
    b!("Down", KeyCode::Down, M::NONE, Down, "Next"),
    b!("Enter", KeyCode::Enter, M::NONE, Enter, "Open / submit"),
    b!("/", KeyCode::Char('/'), M::NONE, Filter, "Filter topics"),
    b!(
        "Ctrl+U",
        KeyCode::Char('u'),
        M::CONTROL,
        ClearLine,
        "Clear to line start"
    ),
    b!("Tab", KeyCode::Tab, M::NONE, Complete, "Complete"),
    b!("Space", KeyCode::Char(' '), M::NONE, Select, "Select reply"),
    b!("t", KeyCode::Char('t'), M::NONE, Retry, "Retry reply"),
    b!(
        "r",
        KeyCode::Char('r'),
        M::NONE,
        Regenerate,
        "Regenerate reply"
    ),
    b!("x", KeyCode::Char('x'), M::NONE, Stop, "Stop reply"),
    b!("y", KeyCode::Char('y'), M::NONE, Confirm, "Confirm plan"),
    b!("n", KeyCode::Char('n'), M::NONE, Cancel, "Cancel plan"),
    b!(
        "Alt+Up",
        KeyCode::Up,
        M::ALT,
        HistoryPrevious,
        "Recall previous input"
    ),
    b!(
        "Alt+Down",
        KeyCode::Down,
        M::ALT,
        HistoryNext,
        "Recall next input"
    ),
    b!(
        "Shift+Enter",
        KeyCode::Enter,
        M::SHIFT,
        SearchPrevious,
        "Previous match"
    ),
    b!(
        "Ctrl+W",
        KeyCode::Char('w'),
        M::CONTROL,
        DeleteWord,
        "Delete previous word"
    ),
    b!(
        "Ctrl+K",
        KeyCode::Char('k'),
        M::CONTROL,
        KillLine,
        "Delete to end of line"
    ),
    b!(
        "Ctrl+E",
        KeyCode::Char('e'),
        M::CONTROL,
        LineEnd,
        "Go to end of line"
    ),
    Binding {
        context: Some(HelpContext::Transcript),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Quit,
        description: "Quit from transcript",
    },
];
pub fn key(action: Action) -> &'static str {
    hint(action).0
}
pub fn admission_hint() -> String {
    format!(
        "Admission pending · {} Confirm · {} Cancel",
        key(Action::Confirm).to_uppercase(),
        key(Action::Cancel).to_uppercase()
    )
}
pub fn help_quit_hint() -> String {
    format!("{} help · {} quit", key(Action::Help), key(Action::Quit))
}
pub const RECOVERY_KEYS: &[(&str, &str)] = &[("F1", "Help"), ("Ctrl+C", "Exit")];
pub fn parse(key: &str) -> Option<&'static Binding> {
    BINDINGS.iter().find(|b| b.key == key)
}
pub fn matches(key: &KeyEvent, action: Action) -> bool {
    BINDINGS.iter().any(|b| {
        b.context.is_none() && b.action == action
            && (b.code == key.code || matches!((b.code, key.code), (KeyCode::Char(a), KeyCode::Char(c)) if a == c.to_ascii_lowercase()))
            && key.modifiers.difference(M::SHIFT) == b.modifiers
    })
}
pub fn footer(ctx: HelpContext) -> String {
    let mut parts: Vec<_> = super::topic(ctx)
        .keys
        .iter()
        .take(3)
        .map(|(key, description)| format!("{key} {description}"))
        .collect();
    let help = parse("?").expect("help binding");
    parts.push(format!("{} {}", help.key, help.description));
    parts.join(" · ")
}

pub const fn hint(action: Action) -> (&'static str, &'static str) {
    let mut i = 0;
    while i < BINDINGS.len() {
        if BINDINGS[i].action as u8 == action as u8 {
            return (BINDINGS[i].key, BINDINGS[i].description);
        }
        i += 1;
    }
    panic!("missing binding")
}

const fn code(action: Action) -> KeyCode {
    let mut i = 0;
    while i < BINDINGS.len() {
        if BINDINGS[i].action as u8 == action as u8 {
            return BINDINGS[i].code;
        }
        i += 1;
    }
    panic!("missing binding")
}
pub const ENTER: KeyCode = code(Action::Enter);
pub const UP: KeyCode = code(Action::Up);
pub const DOWN: KeyCode = code(Action::Down);
pub const PAGE_UP: KeyCode = code(Action::PageUp);
pub const PAGE_DOWN: KeyCode = code(Action::PageDown);
pub const END: KeyCode = code(Action::End);
pub const ESCAPE: KeyCode = code(Action::Escape);
pub const COMPLETE: KeyCode = code(Action::Complete);
pub const SELECT: KeyCode = code(Action::Select);
pub const RETRY: KeyCode = code(Action::Retry);
pub const REGENERATE: KeyCode = code(Action::Regenerate);
pub const STOP: KeyCode = code(Action::Stop);
pub const CONFIRM: KeyCode = code(Action::Confirm);
pub const CANCEL: KeyCode = code(Action::Cancel);

pub fn key_strip(input: bool) -> String {
    let keys = [Action::Search, Action::Focus, Action::Help, Action::Quit];
    let mut parts = vec![if input {
        "INPUT".to_owned()
    } else {
        "TRANSCRIPT".to_owned()
    }];
    for action in keys {
        let (mut key, description) = hint(action);
        if action == Action::Help && !input {
            key = "?";
        }
        parts.push(format!(
            "{key} {}",
            match action {
                Action::Help => "help",
                Action::Quit => "quit",
                Action::Focus => "focus",
                Action::Search => "search",
                _ => description,
            }
        ));
    }
    parts.join(" · ")
}

pub const TRANSCRIPT_QUIT: KeyCode = {
    let mut i = 0;
    loop {
        if BINDINGS[i].context.is_some() && BINDINGS[i].action as u8 == Action::Quit as u8 {
            break BINDINGS[i].code;
        }
        i += 1;
    }
};
