use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Composer: HelpTopic = HelpTopic {
    id: "composer",
    title: "Room composer",
    summary: "Address members with @nick or @all, then write your message. Tab offers recipients, modes and commands.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::ClearLine),
        super::super::bindings::hint(super::super::bindings::Action::Focus),
        super::super::bindings::hint(super::super::bindings::Action::Complete),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc dismisses the outcome bar after overlays and active stop actions."],
    see_also: &[HelpContext::Composer, HelpContext::Palette],
};
#[allow(non_upper_case_globals)]
pub static Transcript: HelpTopic = HelpTopic {
    id: "transcript",
    title: "Transcript",
    summary: "Focus a reply to select, copy, retry, regenerate or stop its work. Page through history and use End to return live.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Focus),
        super::super::bindings::hint(super::super::bindings::Action::Select),
        super::super::bindings::hint(super::super::bindings::Action::Retry),
        super::super::bindings::hint(super::super::bindings::Action::Regenerate),
        super::super::bindings::hint(super::super::bindings::Action::Stop),
        super::super::bindings::hint(super::super::bindings::Action::Copy),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Search: HelpTopic = HelpTopic {
    id: "search",
    title: "Transcript search",
    summary: "Ctrl+F searches loaded transcript text. Enter and Down advance; Up and Shift+Enter move to the previous match.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Search),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Typeahead: HelpTopic = HelpTopic {
    id: "typeahead",
    title: "Suggestions",
    summary: "Type @, $ or / to find recipients, modes or commands. Tab opens the starter menu; Enter accepts a selected suggestion.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Complete),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Shift+Tab selects the previous suggestion."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Confirm: HelpTopic = HelpTopic {
    id: "confirm",
    title: "Plan confirmation",
    summary: "Review the frozen plan and estimated cost before approving. Press y to confirm or n to cancel.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Confirm),
        super::super::bindings::hint(super::super::bindings::Action::Cancel),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static ExportPath: HelpTopic = HelpTopic {
    id: "exportpath",
    title: "Export destination",
    summary: "Choose the Markdown destination for the requested export. Enter writes the report; Esc cancels.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Pick: HelpTopic = HelpTopic {
    id: "pick",
    title: "Participant selection",
    summary: "Choose from the eligible members by typing the @names. Other room messages remain available while selection waits.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static HumanStep: HelpTopic = HelpTopic {
    id: "humanstep",
    title: "Human review",
    summary: "The contest is waiting for your observation or decision. Read your pending question, answer example and the effect of /continue below.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[
        (
            "/answer <your observation or decision>",
            "Respond to the pending step using its example above",
        ),
        (
            "/continue",
            "Advance the pending step; read its consequence above",
        ),
        ("/help", "Open contextual help"),
    ],
    tips: &[],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Commands: HelpTopic = HelpTopic {
    id: "commands",
    title: "Commands",
    summary: "Supported room commands and their syntax",
    keys: super::super::bindings::RECOVERY_KEYS,
    commands: &[],
    tips: &[],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Settings: HelpTopic = HelpTopic {
    id: "settings",
    title: "Settings (/set)",
    summary: "Current room values, valid ranges and scope. Use /set NAME VALUE to change the next contest.",
    keys: super::super::bindings::RECOVERY_KEYS,
    commands: &[],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
