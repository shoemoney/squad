//! Canonical key identities shared by dispatch, footer and help.
use super::HelpContext;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Palette,
    Guidance,
    Redraw,
    Suspend,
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
    Editor,
    Globals,
    HistoryPrevious,
    HistoryNext,
    SearchPrevious,
    DeleteWord,
    KillLine,
    LineEnd,
    MenuChoice,
    Setup,
    ResultDetails,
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
    Binding {
        context: Some(HelpContext::GuidedMenus),
        key: "$",
        code: KeyCode::Char('$'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Switch to the mode prompt",
    },
    Binding {
        context: Some(HelpContext::GuidedMenus),
        key: "@",
        code: KeyCode::Char('@'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Switch to the member prompt",
    },
    Binding {
        context: Some(HelpContext::WizardKey),
        key: "Alt+o",
        code: KeyCode::Char('o'),
        modifiers: M::ALT,
        action: Action::Setup,
        description: "Open key page",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "e",
        code: KeyCode::Char('e'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Toggle expert model details",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "f",
        code: KeyCode::Char('f'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Select working free models",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "u",
        code: KeyCode::Char('u'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Use ready models",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "s",
        code: KeyCode::Char('s'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Include shaky models",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "j",
        code: KeyCode::Char('j'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Next model",
    },
    Binding {
        context: Some(HelpContext::ModelPicker),
        key: "k",
        code: KeyCode::Char('k'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Previous model",
    },
    Binding {
        context: Some(HelpContext::GuidedMenus),
        key: "0",
        code: KeyCode::Char('0'),
        modifiers: M::NONE,
        action: Action::Setup,
        description: "Back",
    },
    b!(
        "Ctrl+G",
        KeyCode::Char('g'),
        M::CONTROL,
        Guidance,
        "Toggle expert / guided menus"
    ),
    b!(
        "Ctrl+P",
        KeyCode::Char('p'),
        M::CONTROL,
        Palette,
        "commands"
    ),
    b!(
        "Ctrl+L",
        KeyCode::Char('l'),
        M::CONTROL,
        Redraw,
        "Clear and repaint the screen"
    ),
    b!(
        "Ctrl+Z",
        KeyCode::Char('z'),
        M::CONTROL,
        Suspend,
        "Suspend unavailable: notice explains Ctrl+C to quit"
    ),
    b!("F1", KeyCode::F(1), M::NONE, Help, "Help"),
    b!("?", KeyCode::Char('?'), M::NONE, Help, "Help"),
    b!(
        "Esc",
        KeyCode::Esc,
        M::NONE,
        Escape,
        "Dismiss overlays first; then Esc twice within 2s stops a contest; guided input: back"
    ),
    b!("F6", KeyCode::F(6), M::NONE, Focus, "Focus"),
    b!(
        "F8",
        KeyCode::F(8),
        M::NONE,
        Participants,
        "Models: identity and usage"
    ),
    b!("F7", KeyCode::F(7), M::NONE, Detail, "Details"),
    b!("F5", KeyCode::F(5), M::NONE, Grid, "Grid"),
    b!("F9", KeyCode::F(9), M::NONE, Trace, "Trace claim"),
    b!("F12", KeyCode::F(12), M::NONE, Debug, "Diagnostics"),
    b!("PgUp", KeyCode::PageUp, M::NONE, PageUp, "Page up"),
    b!("PgDn", KeyCode::PageDown, M::NONE, PageDown, "Page down"),
    b!("End", KeyCode::End, M::NONE, End, "Return live"),
    b!("Ctrl+F", KeyCode::Char('f'), M::CONTROL, Search, "Search"),
    b!("Ctrl+Y", KeyCode::Char('y'), M::CONTROL, Copy, "Copy"),
    b!(
        "Ctrl+C",
        KeyCode::Char('c'),
        M::CONTROL,
        Quit,
        "Cancel work or pending plan; otherwise quit (draft: confirm)"
    ),
    b!("Up", KeyCode::Up, M::NONE, Up, "Previous"),
    b!("Down", KeyCode::Down, M::NONE, Down, "Next"),
    b!("Enter", KeyCode::Enter, M::NONE, Enter, "Open / submit"),
    b!(
        "/",
        KeyCode::Char('/'),
        M::NONE,
        Filter,
        "Help reader: filter topics; composer: start a slash command"
    ),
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
        "Recall previous submitted input"
    ),
    b!(
        "Alt+Down",
        KeyCode::Down,
        M::ALT,
        HistoryNext,
        "Recall next submitted input"
    ),
    b!(
        "Shift+Enter",
        KeyCode::Enter,
        M::SHIFT,
        SearchPrevious,
        "Previous search match; newline in the composer (Kitty)"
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
        context: Some(HelpContext::Composer),
        key: "Ctrl+J",
        code: KeyCode::Char('j'),
        modifiers: M::CONTROL,
        action: Action::Editor,
        description: "newline",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Alt+Enter",
        code: KeyCode::Enter,
        modifiers: M::ALT,
        action: Action::Editor,
        description: "newline",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Up / Down",
        code: KeyCode::Up,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Recall previous / next submitted input on the first / last line",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Esc",
        code: KeyCode::Esc,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "With suggestions closed: put your draft back after recalling history",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Ctrl+A",
        code: KeyCode::Char('a'),
        modifiers: M::CONTROL,
        action: Action::Editor,
        description: "Select all input",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Left",
        code: KeyCode::Left,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Extend selection left",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Right",
        code: KeyCode::Right,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Extend selection right",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Up",
        code: KeyCode::Up,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Extend selection up",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Down",
        code: KeyCode::Down,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Extend selection down",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Home",
        code: KeyCode::Home,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Select to line start",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+End",
        code: KeyCode::End,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Select to line end",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Shift+Tab",
        code: KeyCode::BackTab,
        modifiers: M::SHIFT,
        action: Action::Editor,
        description: "Previous suggestion",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Mouse wheel",
        code: KeyCode::Null,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Scroll transcript or roster under pointer",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Left click",
        code: KeyCode::Null,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Focus composer or transcript; select clicked reply (SQUAD_MOUSE=off disables capture for native selection)",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Ctrl+R",
        code: KeyCode::Char('r'),
        modifiers: M::CONTROL,
        action: Action::Editor,
        description: "Insert last recipients and focus composer",
    },
    Binding {
        context: Some(HelpContext::Commands),
        key: "g",
        code: KeyCode::Char('g'),
        modifiers: M::NONE,
        action: Action::Globals,
        description: "Global keys in help",
    },
    Binding {
        context: Some(HelpContext::Participants),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Escape,
        description: "Close panel",
    },
    Binding {
        context: Some(HelpContext::Debug),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Escape,
        description: "Close panel",
    },
    Binding {
        context: Some(HelpContext::Settings),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Escape,
        description: "Close panel",
    },
    Binding {
        context: Some(HelpContext::Actions),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Escape,
        description: "Close panel",
    },
    Binding {
        context: Some(HelpContext::Confirm),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Cancel,
        description: "Cancel plan",
    },
    Binding {
        context: Some(HelpContext::Transcript),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Quit,
        description: "Quit from transcript (draft: confirm)",
    },
    Binding {
        context: Some(HelpContext::Commands),
        key: "Tab",
        code: KeyCode::Tab,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Toggle the topic index in help",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Left",
        code: KeyCode::Left,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Move cursor left",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Right",
        code: KeyCode::Right,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Move cursor right",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Home",
        code: KeyCode::Home,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Go to line start",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Backspace",
        code: KeyCode::Backspace,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Delete previous character; edit the filter inside help",
    },
    Binding {
        context: Some(HelpContext::Composer),
        key: "Delete",
        code: KeyCode::Delete,
        modifiers: M::NONE,
        action: Action::Editor,
        description: "Delete next character",
    },
    Binding {
        context: Some(HelpContext::ScanConsent),
        key: "f",
        code: KeyCode::Char('f'),
        modifiers: M::NONE,
        action: Action::Select,
        description: "Scan free models",
    },
    Binding {
        context: Some(HelpContext::ScanConsent),
        key: "a",
        code: KeyCode::Char('a'),
        modifiers: M::NONE,
        action: Action::Confirm,
        description: "Approve paid model checks",
    },
    Binding {
        context: Some(HelpContext::GuidedMenus),
        key: "w",
        code: KeyCode::Char('w'),
        modifiers: M::NONE,
        action: Action::MenuChoice,
        description: "Write or revise the PRD in a result menu",
    },
    Binding {
        context: Some(HelpContext::ResultReader),
        key: "d",
        code: KeyCode::Char('d'),
        modifiers: M::NONE,
        action: Action::ResultDetails,
        description: "Toggle technical run details / return to result",
    },
    Binding {
        context: Some(HelpContext::ResultReader),
        key: "Home",
        code: KeyCode::Home,
        modifiers: M::NONE,
        action: Action::Up,
        description: "Start of document",
    },
    Binding {
        context: Some(HelpContext::ResultReader),
        key: "g",
        code: KeyCode::Char('g'),
        modifiers: M::NONE,
        action: Action::Up,
        description: "Start of document",
    },
    Binding {
        context: Some(HelpContext::ResultReader),
        key: "End",
        code: KeyCode::End,
        modifiers: M::NONE,
        action: Action::End,
        description: "End of document",
    },
    Binding {
        context: Some(HelpContext::ResultReader),
        key: "G",
        code: KeyCode::Char('G'),
        modifiers: M::SHIFT,
        action: Action::End,
        description: "End of document",
    },
    Binding {
        context: Some(HelpContext::FreeQuota),
        key: "b",
        code: KeyCode::Char('b'),
        modifiers: M::NONE,
        action: Action::Escape,
        description: "Back to room; account quota stays in force",
    },
    Binding {
        context: Some(HelpContext::FreeQuota),
        key: "p",
        code: KeyCode::Char('p'),
        modifiers: M::NONE,
        action: Action::MenuChoice,
        description: "Review paid switching; request a quote",
    },
    Binding {
        context: Some(HelpContext::FreeQuota),
        key: "c",
        code: KeyCode::Char('c'),
        modifiers: M::NONE,
        action: Action::Confirm,
        description: "Approve the exact displayed paid quote when available",
    },
    Binding {
        context: Some(HelpContext::FreeQuota),
        key: "q",
        code: KeyCode::Char('q'),
        modifiers: M::NONE,
        action: Action::Cancel,
        description: "Quit when idle; cancel active work first",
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
pub const RECOVERY_KEYS: &[(&str, &str)] = &[
    ("F1", "Help"),
    (
        "Ctrl+C",
        "Cancel work or plan; otherwise quit (draft: confirm)",
    ),
];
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
    parts.push(format!("{} help", help.key));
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
/// Setup and guided menu shortcuts are registered here alongside room keys.
/// These identities also drive setup footers and handlers.
const fn named_code(name: &str) -> KeyCode {
    let mut i = 0;
    while i < BINDINGS.len() {
        let a = BINDINGS[i].key.as_bytes();
        let b = name.as_bytes();
        if a.len() == b.len() {
            let mut j = 0;
            while j < a.len() && a[j] == b[j] {
                j += 1;
            }
            if j == a.len() {
                return BINDINGS[i].code;
            }
        }
        i += 1;
    }
    panic!("missing named key")
}
pub const FREE_QUOTA_REVIEW: KeyCode = named_code("p");
pub const FREE_QUOTA_APPROVE: KeyCode = named_code("c");
pub const HELP_QUESTION: KeyCode = named_code("?");
pub const HELP_FUNCTION: KeyCode = code(Action::Help);
pub const QUIT_LETTER: KeyCode = TRANSCRIPT_QUIT;
pub const COMMAND_PREFIX: KeyCode = named_code("$");
pub const MEMBER_PREFIX: KeyCode = named_code("@");
pub const FILTER_PREFIX: KeyCode = code(Action::Filter);
pub const OPEN_KEY_PAGE: KeyCode = named_code("Alt+o");
pub const EXPERT: KeyCode = named_code("e");
pub const FREE_MODELS: KeyCode = named_code("f");
pub const APPROVE_PAID: KeyCode = named_code("a");
pub const USE_READY: KeyCode = named_code("u");
pub const INCLUDE_SHAKY: KeyCode = named_code("s");
pub const PREVIOUS_ROW: KeyCode = named_code("k");
pub const NEXT_ROW: KeyCode = named_code("j");
pub const BACK_NUMBER: KeyCode = named_code("0");
pub const BACKSPACE: KeyCode = named_code("Backspace");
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
pub const SETUP_RETRY: KeyCode = named_code("r");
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

pub fn newline_hint() -> String {
    format!(
        "{} newline · {} send",
        parse("Ctrl+J").unwrap().key,
        key(Action::Enter)
    )
}

/// Every key the composer help lists: its context rows plus the editing keys
/// that dispatch through the shared table.
pub fn composer_rows() -> impl Iterator<Item = &'static Binding> {
    let editor = BINDINGS.iter().filter(|b| b.action == Action::Editor);
    let shared = BINDINGS.iter().filter(|b| {
        matches!(
            b.action,
            Action::HistoryPrevious
                | Action::HistoryNext
                | Action::SearchPrevious
                | Action::DeleteWord
                | Action::KillLine
                | Action::LineEnd
        )
    });
    editor.chain(shared)
}

/// Canonical spelling for help/palette lookup only; dispatch still uses key events.
/// Accepts Ctrl+L, C-l and ctrl l (and corresponding Alt/Shift spellings).
pub fn normalize_key_alias(value: &str) -> String {
    let parts: Vec<_> = value
        .split(|c: char| c == '+' || c == '-' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    parts
        .iter()
        .enumerate()
        .map(|(i, part)| match part.as_str() {
            "c" | "control" if i + 1 < parts.len() => "ctrl",
            "a" | "meta" if i + 1 < parts.len() => "alt",
            "s" if i + 1 < parts.len() => "shift",
            other => other,
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Shared exact key lookup for discovery surfaces; does not change binding types.
pub fn key_alias_matches(key: &str, query: &str) -> bool {
    normalize_key_alias(key) == normalize_key_alias(query)
}

/// Escape and q close read-only panels. The toggle is an additional route back.
pub fn close_hint(toggle: &str) -> String {
    format!("Esc / q / {toggle} close")
}

/// Guided menus use the same key labels as their dispatcher.
pub fn guided_prompt_hint(text_entry: bool) -> String {
    let help = if text_entry {
        key(Action::Help).to_owned()
    } else {
        format!("{}/{}", key(Action::Help), parse("?").unwrap().key)
    };
    format!(
        "{} / {}: normal prompt · {} commands · {help} help · {}: expert/guided",
        parse("$").unwrap().key,
        parse("@").unwrap().key,
        key(Action::Palette),
        key(Action::Guidance)
    )
}

pub const RESULT_DETAILS: KeyCode = code(Action::ResultDetails);

/// Context-specific bindings override the same global chord in the reference.
pub fn reference_rows(context: HelpContext) -> Vec<&'static Binding> {
    let mut rows: Vec<&'static Binding> = Vec::new();
    for binding in BINDINGS
        .iter()
        .filter(|b| b.context.is_none() || b.context == Some(context))
    {
        if let Some(index) = rows
            .iter()
            .position(|prior| prior.code == binding.code && prior.modifiers == binding.modifiers)
        {
            if binding.context.is_some() {
                rows[index] = binding;
            }
        } else {
            rows.push(binding);
        }
    }
    rows
}
