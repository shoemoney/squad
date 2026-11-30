use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Startup: HelpTopic = HelpTopic {
    id: "startup",
    title: "Startup checklist",
    summary: "Model aliases resolve, then /ping checks every model before the room opens. Retry with r, continue without failed members with c when allowed, or quit with q. Rate limits are temporary. Free models are limited and unreliable; FREE marks their roster entries. Ctrl+C exits.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[],
    tips: &["After quitting, run squad setup to change unavailable models or replace the key."],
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

#[allow(non_upper_case_globals)]
pub static WizardKey: HelpTopic = HelpTopic {
    id: "setup-key",
    title: "OpenRouter key",
    summary: "One OpenRouter key runs free and paid models. Creating a key is free. Paste it privately; Enter validates, o opens the key page, Esc quits without saving.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("squad setup", "Open guided setup")],
    tips: &["No key is saved until you confirm the roster."],
    see_also: &[HelpContext::ModelPicker],
};
#[allow(non_upper_case_globals)]
pub static ModelPicker: HelpTopic = HelpTopic {
    id: "models",
    title: "Choose models",
    summary: "/models opens the model picker. Arrows or j and k move; Space toggles; f selects working free models. Enter saves 1–12 members. r retries, Esc goes back, q quits. FREE means zero prompt and completion prices; free models are limited and unreliable. Paid scans need approval.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[
        ("/models", "Choose models"),
        ("/ping", "Check model reachability"),
    ],
    tips: &["A rate limit means busy, not broken. Wait and retry."],
    see_also: &[HelpContext::WizardKey, HelpContext::Startup],
};

#[allow(non_upper_case_globals)]
pub static ModelCheck: HelpTopic = HelpTopic {
    id: "ping",
    title: "Model reachability",
    summary: "/ping shows whether every member and the judge can answer. Recent passes are cached for 15 minutes. Rate limited means busy; retry later. Paid checks use the ordinary daily budget. Esc closes the table.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("/ping", "Check the room models")],
    tips: &[
        "squad doctor runs the same check. --no-ping skips it; --ping forces fresh startup requests.",
    ],
    see_also: &[HelpContext::Startup, HelpContext::ModelPicker],
};

#[allow(non_upper_case_globals)]
pub static ScanConsent: HelpTopic = HelpTopic {
    id: "scan-approval",
    title: "Approve a model scan",
    summary: "f scans free candidates with no paid budget. a includes the paid defaults and authorizes tiny billed checks against your configured daily cap. No paid model is called before approval. Esc returns to the key, q quits, and ? closes help.",
    keys: &[
        ("f", "Scan free models"),
        ("a", "Approve paid checks"),
        ("Esc", "Back to key"),
        ("q", "Quit"),
        ("?", "Help"),
    ],
    commands: &[],
    tips: &["Free-tier keys skip this choice and check only free candidates."],
    see_also: &[HelpContext::WizardKey, HelpContext::ModelPicker],
};
