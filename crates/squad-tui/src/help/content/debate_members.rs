use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static DebateMembers: HelpTopic = HelpTopic {
    id: "debate-members",
    title: "Pick exactly two Debate members",
    summary: "Choose two of your existing seats, then review the draft. No model is changed and no request is sent here. Back is selected first (recommended).",
    keys: &[
        ("Up", "Previous row"),
        ("Down", "Next row"),
        ("Space", "Check or uncheck this member"),
        (
            "Enter",
            "Choose this row; review requires exactly two selected members",
        ),
        ("Esc", "Back; keep the original draft"),
        ("F1", "Help"),
    ],
    commands: &[],
    tips: &[
        "A third selection is refused until you uncheck a member. Protected source text remains unchanged.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Debate],
};
