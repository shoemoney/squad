use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static SessionRename: HelpTopic = HelpTopic {
    id: "session-rename",
    title: "Rename session",
    summary: "Edit the selected session name. Saving changes its name; the conversation is kept.",
    keys: &[
        ("Enter", "Save name (recommended)"),
        ("Esc", "Back without renaming"),
        ("Left", "Move left"),
        ("Right", "Move right"),
        ("Home", "Start of name"),
        ("End", "End of name"),
        ("Backspace", "Remove previous character"),
        ("Delete", "Remove next character"),
    ],
    commands: &[],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Sessions],
};
#[allow(non_upper_case_globals)]
pub static SessionDelete: HelpTopic = HelpTopic {
    id: "session-delete",
    title: "Delete session",
    summary: "Review the selected session and its files before deleting. Keep is selected first.",
    keys: &[
        ("Up", "Previous labelled action"),
        ("Down", "Next labelled action"),
        ("Enter", "Choose selected action; Keep (recommended)"),
        ("Esc", "Back; keep session"),
    ],
    commands: &[],
    tips: &[
        "Deleting removes the named session files. Review the confirmation before choosing Delete.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Sessions],
};
