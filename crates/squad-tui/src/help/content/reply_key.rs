use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static ReplyKey: HelpTopic = HelpTopic {
    id: "reply-key",
    title: "Change key for this failed reply",
    summary: "Check a replacement OpenRouter key and return to the same failed reply. The key applies to this run and is not saved to a file. Input, saved partial output and receipts are kept. Checking a key sends no generation; a later explicit Retry still passes the spending limit.",
    keys: &[
        ("Enter", "Check replacement key (recommended)"),
        ("Esc", "Back to the failed reply"),
        ("Alt+o", "Open the key page"),
        ("Backspace", "Remove a character"),
        ("F1", "Help"),
    ],
    commands: &[],
    tips: &[
        "A rejected or unchanged key keeps you here. Esc returns without replacing the key.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Error],
};
