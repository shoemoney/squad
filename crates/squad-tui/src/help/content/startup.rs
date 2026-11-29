use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Startup: HelpTopic = HelpTopic {
    id: "startup",
    title: "Startup checklist",
    summary: "Model aliases and identity checks resolve before the room opens. Wait for readiness; Ctrl+C exits.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static MissingKey: HelpTopic = HelpTopic {
    id: "missingkey",
    title: "Missing API key",
    summary: "Set OPENROUTER_API_KEY in the selected environment file or process environment, then restart. Run squad doctor to check configuration.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static TooSmall: HelpTopic = HelpTopic {
    id: "toosmall",
    title: "Terminal too small",
    summary: "Resize to at least 80 columns and 24 rows. Your draft and room activity are preserved.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Quit,
    )],
    commands: &[],
    tips: &[],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static RoomLocked: HelpTopic = HelpTopic {
    id: "roomlocked",
    title: "Room already open",
    summary: "A second process owns this room. Close that process before reopening; do not delete its lock while it runs.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Quit,
    )],
    commands: &[],
    tips: &["Run squad doctor to inspect room configuration."],
    see_also: &[HelpContext::Startup],
};
