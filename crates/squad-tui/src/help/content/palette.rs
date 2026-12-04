use crate::help::{
    HelpContext, HelpTopic,
    bindings::{Action, hint},
};
#[allow(non_upper_case_globals)]
pub static Palette: HelpTopic = HelpTopic {
    id: "palette",
    title: "Command palette",
    summary: "Ctrl+P opens commands from the room when no modal owns input. Up/Down selects a row; PgUp/PgDn moves ten rows. Type or paste to filter; Backspace removes the last filter character. Rows say runs or inserts; inserted drafts are never sent. Dimmed rows explain why they are unavailable.",
    keys: &[
        ("Backspace", "Remove the last filter character"),
        hint(Action::Up),
        hint(Action::Down),
        hint(Action::PageUp),
        hint(Action::PageDown),
        (
            hint(Action::Enter).0,
            "Selected row: activate or explain unavailable; no matches: clear filter",
        ),
        (
            hint(Action::Escape).0,
            "Close palette; return to previous surface",
        ),
    ],
    commands: &[],
    tips: &[
        "Enter activates the selected available row: runs executes an action; inserts puts an unsent draft at the composer cursor and saves your previous draft to history. Disabled rows explain why they cannot activate; Enter repeats that reason. With no matches, Enter clears the filter.",
        "Prefix matches rank before word starts, then subsequences. Provider-starting shortcuts require their original controls.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer, HelpContext::Commands],
};
