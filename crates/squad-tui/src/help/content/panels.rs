use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Participants: HelpTopic = HelpTopic {
    id: "participants",
    title: "Participant details",
    summary: "F8 shows model identity, presence, queue and accounting details. Up and Down choose a member.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Debug: HelpTopic = HelpTopic {
    id: "debug",
    title: "Debug panel",
    summary: "F12 shows diagnostic state and full identities. Toggle it again to return to the room.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Grid: HelpTopic = HelpTopic {
    id: "grid",
    title: "Crosscheck grid",
    summary: "F5 collapses or expands cells in the latest crosscheck grid. Page through the shared transcript.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Detail: HelpTopic = HelpTopic {
    id: "detail",
    title: "Scores and details",
    summary: "F7 expands verdict reasons, probe matrices, decision scoring and survey details. These cards share transcript scrolling.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static TraceClaim: HelpTopic = HelpTopic {
    id: "traceclaim",
    title: "Trace sources",
    summary: "F9 advances the selected trace claim. Inspect its quoted sources in the transcript.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Verdict: HelpTopic = HelpTopic {
    id: "verdict",
    title: "Verdict and case",
    summary: "Read the ruling, weighted scores and reasoning. F7 expands detail; /judge requests a ruling where supported.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Reports: HelpTopic = HelpTopic {
    id: "reports",
    title: "Reports",
    summary: "Reports remain in the transcript and use its paging and search. /save saves selected content; /export writes a core-rendered Markdown report.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Actions: HelpTopic = HelpTopic {
    id: "actions",
    title: "Message actions",
    summary: "Enter on a focused message opens its action menu. Space selects messages; Ctrl+Y copies selected content.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Help,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &[],
    see_also: &[HelpContext::Composer],
};
