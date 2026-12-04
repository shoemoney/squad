use crate::help::{
    HelpContext, HelpTopic,
    bindings::{Action, hint},
};
#[allow(non_upper_case_globals)]
pub static Palette: HelpTopic = HelpTopic {
    id: "palette",
    title: "Command palette",
    summary: "Ctrl+P opens commands from the room when no modal owns input. Type or paste to filter; Backspace removes the last filter character. Rows say runs or inserts; inserted drafts are never sent. Dimmed rows explain why they are unavailable.",
    keys: &[
        ("Backspace", "Remove the last filter character"),
        hint(Action::Up),
        hint(Action::Down),
        hint(Action::PageUp),
        hint(Action::PageDown),
        hint(Action::Enter),
        hint(Action::Escape),
    ],
    commands: &[],
    tips: &[
        "Enter runs an action or inserts a draft at the composer cursor. Your previous draft is saved to history.",
        "Prefix matches rank before word starts, then subsequences. Provider-starting shortcuts require their original controls.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer, HelpContext::Commands],
};
