use super::super::{
    HelpContext, HelpTopic,
    bindings::{self, Action},
};

#[allow(non_upper_case_globals)]
pub static GuidedStart: HelpTopic = HelpTopic {
    id: "guided-start",
    title: "Choose a task",
    summary: "Choose Build a plan to create or compare plans, Break something to review existing material, or Just chat to ask a question. A PRD is a product requirements document: a build spec saved as a file. Arrows move the preselected choice; Enter chooses it. Esc returns to the normal prompt.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static GuidedBuild: HelpTopic = HelpTopic {
    id: "guided-build",
    title: "Choose how to build",
    summary: "Choose a planning mode from the displayed list. Arrows move the preselected choice; Enter selects it. Choose Tournament for competing plans, Forge for one combined artifact, or the other mode descriptions for a narrower task. Esc returns to the task menu.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static GuidedBreak: HelpTopic = HelpTopic {
    id: "guided-break",
    title: "Choose how to review",
    summary: "Choose a review mode from the displayed list. Arrows move the preselected choice; Enter selects it. Negative Nancy repeats objections with a revision; Blow It Up also challenges the objections. Esc returns to the task menu.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static GuidedMaterial: HelpTopic = HelpTopic {
    id: "guided-material",
    title: "Supply the material",
    summary: "Write the requested question or material in the prompt, then press Enter to choose participants. Your chosen mode explains any extra sections it needs. Esc returns to mode selection.",
    keys: &[
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static GuidedParticipants: HelpTopic = HelpTopic {
    id: "guided-participants",
    title: "Choose who takes part",
    summary: "Leave the field empty for everyone, or enter space-separated model numbers or names shown on screen. Enter advances to the normal cost preview. Esc returns to your material so you can edit it. Unavailable choices explain what needs changing.",
    keys: &[
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static GuidedOffer: HelpTopic = HelpTopic {
    id: "guided-offer",
    title: "Choose your menu style",
    summary: "Keep guided menus is preselected. Choose expert mode if you prefer compact options and commands. Arrows move; Enter keeps the highlighted style. Ctrl+G changes it later. Esc keeps guidance.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::GuidedMenus, HelpContext::Commands],
};

#[allow(non_upper_case_globals)]
pub static ResultMenu: HelpTopic = HelpTopic {
    id: "result-menu",
    title: "Choose the next step",
    summary: "The contest has ended. More actions expands in place with Enter; Tab expands or folds it. Hidden action keys still work directly and are listed below. Review its result and choose an offered follow-up, save recovery when offered, or the labelled leave option. Arrows move the preselected option; Enter chooses it. Unavailable options explain why and how to repair them. Esc goes back.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &[
        "If a choice is refused, keep the material and follow its repair text before retrying. Esc closes help and returns to this step with your selection and material kept.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[
        HelpContext::FollowupConfirm,
        HelpContext::ResultReader,
        HelpContext::GuidedMenus,
        HelpContext::Commands,
    ],
};

#[allow(non_upper_case_globals)]
pub static FollowupConfirm: HelpTopic = HelpTopic {
    id: "followup-approval",
    title: "Approve the follow-up",
    summary: "Decide whether to run this follow-up. Once the price is ready, Enter runs only with Run highlighted and within the confirmation limit. When the step can cost more than that limit, Enter returns to the result even with Run highlighted; y explicitly approves a ready quote. Review the highlighted option; explicit y approves the step and may start paid work. The session spending limit still applies. q or Esc returns to your result. Arrows change the choice. The selection stays in place while help is open. Ctrl+C cancels work or plan first; otherwise quits (draft: confirm).",
    keys: &[
        ("Up", "Previous choice"),
        ("Down", "Next choice"),
        (
            "Enter",
            "Ready quote within limit: highlighted choice; above limit: back",
        ),
        ("y", "Run only after the price is ready"),
        ("q", "Back to the result"),
        ("Esc", "Back to the result"),
        ("F1", "Help"),
        (
            "Ctrl+C",
            "Cancel work or plan; otherwise quit (draft: confirm)",
        ),
    ],
    commands: &[],
    tips: &[
        "Review the source and maximum cost above. To change the material or participants, return to the result first; help never approves the follow-up.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ResultMenu, HelpContext::Confirm],
};

#[allow(non_upper_case_globals)]
pub static ChainRecovery: HelpTopic = HelpTopic {
    id: "chain-recovery",
    title: "Recover a saved plan chain",
    summary: "Use the recovery choices shown for this saved file. Close help before choosing; opening help does not change the file or send work.",
    keys: &[
        bindings::hint(Action::Up),
        bindings::hint(Action::Down),
        bindings::hint(Action::Enter),
        bindings::hint(Action::Escape),
        bindings::hint(Action::Quit),
    ],
    commands: &[],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::ResultMenu],
};
