use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Startup: HelpTopic = HelpTopic {
    id: "startup",
    title: "Startup checklist",
    summary: "Squad asks every model for a short reply (/ping) before the room opens. Retry with r, continue without failed members with c when allowed, or quit with q. Rate limits can be temporary: follow the provider retry time before trying again. A model OpenRouter no longer has needs a replacement from squad setup. Free models are limited and unreliable; FREE marks them and PAID marks models that cost money. Ctrl+C exits.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[],
    tips: &[
        "After quitting, run squad setup to change unavailable models or replace the key.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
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
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static TooSmall: HelpTopic = HelpTopic {
    id: "toosmall",
    title: "Terminal too small",
    summary: "Help needs at least 60 columns and 16 rows to display; below that, resize or Esc closes the hidden reader. Resize to at least 80 columns and 24 rows. Your draft and room activity are preserved.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Quit,
    )],
    commands: &[],
    tips: &["Esc or F1 closes help and returns to the same screen."],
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
    tips: &[
        "Run squad doctor to inspect room configuration.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Startup],
};

#[allow(non_upper_case_globals)]
pub static WizardKey: HelpTopic = HelpTopic {
    id: "setup-key",
    title: "OpenRouter key",
    summary: "One OpenRouter key runs free and paid models. Creating a key is free. In key entry, paste your key privately; Enter validates and Alt+o opens the key page. All unmodified printable characters enter text. Esc opens Quit setup choices with Continue setup recommended. In destination choices, use the labelled options; Esc or q exits setup directly. F1 opens help; ? is typed literally.",
    keys: &[
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Key entry: quit choices (empty: exit); destination: exit",
        ),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("squad setup", "Open guided setup")],
    tips: &[
        "A key is saved when you confirm the roster, or explicitly choose Save key only after no usable models. It is saved in your settings file, readable only by you.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ModelPicker],
};
#[allow(non_upper_case_globals)]
pub static ModelPicker: HelpTopic = HelpTopic {
    id: "models",
    title: "Choose models",
    summary: "/models chooses 1–12 members. Arrows or j and k move; Space ticks; f selects working free models. Enter saves; r retries; Esc or q goes back. Ready passed a short ranking check and returned a usable vote for each entry. Proven passed the full recorded model check: ranking, finding problems, reviewing them and revising a plan. Passing a recorded plan contest alone does not complete the full model check. These checks cannot guarantee future answers or availability. F1 shows the highlighted model’s technical check evidence. FREE models cost nothing but can be slow or unreliable. PAID models spend your OpenRouter credits and need credits to be ticked. Paid scans need approval. The highlighted row shows the full OpenRouter ID and any failure.",
    keys: &[
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Open Quit setup choices (Continue setup recommended)",
        ),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[
        ("/models", "Choose models"),
        ("/ping", "Check model reachability"),
    ],
    tips: &[
        "Judge letters choose one judge; f can be a judge letter. Space does not tick members in judge, exhausted, low-ready or no-usable choices. Low-ready uses labelled letters rather than arrows; Enter uses its displayed default. Exhausted or no-usable menus choose the highlighted action rather than saving a roster. The member list highlighted row shows its full OpenRouter ID and failure.",
        "A rate limit means busy, not broken. Wait and retry.",
        "If no model answers, r tries again. Esc returns to the key during setup or to the saved session during model repair.",
        "For an OpenRouter ID not listed here, set SQUAD_MODEL_<NICK>=<OpenRouter model ID> in your selected settings file and restart. An explicit roster contains only the members you list.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::WizardKey, HelpContext::Startup],
};

#[allow(non_upper_case_globals)]
pub static ModelCheck: HelpTopic = HelpTopic {
    id: "ping",
    title: "Model reachability",
    summary: "/ping shows whether every member and the judge can answer. Recent passes are cached for 15 minutes by default. Rate limited means busy; retry later. Paid checks use the ordinary session spending limit. Esc closes the table.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Quit),
        super::super::bindings::hint(super::super::bindings::Action::Help),
    ],
    commands: &[("/ping", "Check the room models")],
    tips: &[
        "squad doctor checks configuration offline. squad doctor --online reads catalog and key status without billed model probes. Use /ping for reachability checks; --no-ping skips startup checks and --ping forces fresh startup requests.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Startup, HelpContext::ModelPicker],
};

#[allow(non_upper_case_globals)]
pub static ScanConsent: HelpTopic = HelpTopic {
    id: "scan-approval",
    title: "Approve a model scan",
    summary: "f scans free candidates with no paid budget. a includes the paid defaults and authorizes tiny billed checks against your configured session spending limit. No paid model is called before approval. Esc and q return to the key; ? closes help.",
    keys: &[
        ("f", "Scan free models"),
        ("a", "Approve paid checks"),
        ("Esc", "Back to key"),
        ("q", "Back to key"),
        ("?", "Help"),
    ],
    commands: &[],
    tips: &[
        "Free-tier keys skip this choice and check only free candidates.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::WizardKey, HelpContext::ModelPicker],
};

#[allow(non_upper_case_globals)]
pub static ModelScan: HelpTopic = HelpTopic {
    id: "model-scan",
    title: "Checking the models",
    summary: "Squad is checking which models can answer and follow the contest format. Keep waiting is the default. Results lead to model selection or the room. Ctrl+C stops the check. Help never approves paid checks or starts another scan.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Setup: cancel to key entry; opening room: quit",
        ),
    ],
    commands: &[],
    tips: &[
        "A failed check is explained in the results. Choose a working model or retry after its reported problem is repaired. Esc closes help; during setup, Esc or q outside help cancels the check and returns to the prior step without saving.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ModelPicker, HelpContext::Startup],
};
#[allow(non_upper_case_globals)]
pub static KeyCheck: HelpTopic = HelpTopic {
    id: "key-check",
    title: "Checking your key",
    summary: "Squad is checking the key with the configured provider. Keep waiting is the default. A successful check leads to scan choices; a failed check returns to key entry with its cause. Esc or Ctrl+C cancels the check and returns to key entry without saving.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Cancel this check or lookup; follow the displayed return or exit",
        ),
    ],
    commands: &[],
    tips: &[
        "Close help with Esc to return to the check. If the provider is unreachable, check connectivity with squad doctor --online after quitting, then retry setup.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::WizardKey, HelpContext::ModelScan],
};

#[allow(non_upper_case_globals)]
pub static CatalogWait: HelpTopic = HelpTopic {
    id: "catalog-wait",
    title: "Reading model information",
    summary: "Squad is reading model descriptions or prices. Keep waiting is the default. These requests do not generate model replies or approve a paid scan. The current operation and its result appear above. Esc, q or Ctrl+C outside help cancels the lookup. Cancelling initial catalog discovery may exit setup; cancelling model-price lookup keeps the model picker. No settings are saved.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        (
            super::super::bindings::hint(super::super::bindings::Action::Quit).0,
            "Cancel this check or lookup; follow the displayed return or exit",
        ),
    ],
    commands: &[],
    tips: &[
        "If the catalog is unreachable, the next step explains whether an included list or missing price estimate was used. Close help to continue. Never assume a failed price lookup makes a paid model free.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ScanConsent, HelpContext::ModelPicker],
};

#[allow(non_upper_case_globals)]
pub static CreditsLink: HelpTopic = HelpTopic {
    id: "account-credits",
    title: "Account credits",
    summary: "A selected model needs account credits. This screen only shows the OpenRouter credits link; it does not make a payment or start another check. Enter or Esc returns to the recovery options. q also returns to the recovery options; Ctrl+C exits when no work is running.",
    keys: &[
        ("Enter", "Back to recovery options"),
        ("Esc", "Back to recovery options"),
        ("q", "Back to recovery options"),
        ("F1", "Help"),
        ("Ctrl+C", "Exit"),
    ],
    commands: &[],
    tips: &[
        "After adding credits in your browser, return to the recovery options and retry. You can choose different models instead of adding credits.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Startup, HelpContext::ModelPicker],
};

#[allow(non_upper_case_globals)]
pub static ReadinessGate: HelpTopic = HelpTopic {
    id: "contest-readiness",
    title: "Models are not ready for this contest",
    summary: "Some chosen models did not pass the contest checks. s swaps them for ready models and is the initial default; r runs anyway; c, q or Esc cancels. Arrows change the choice and Enter chooses it. Running anyway can stall or end early. Normal budget checks still apply. Ctrl+C exits.",
    keys: &[
        ("Up", "Previous choice"),
        ("Down", "Next choice"),
        ("Enter", "Choose the highlighted option"),
        ("Esc", "Cancel this contest request"),
        ("F1", "Help"),
        (
            "Ctrl+C",
            "Cancel work or plan; otherwise quit (draft: confirm)",
        ),
    ],
    commands: &[],
    tips: &[
        "If there are too few ready replacements, Swap opens model selection. Cancel keeps the request from being sent. Recheck or replace the affected models before starting again. Opening help never chooses Run anyway.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::ModelPicker, HelpContext::ModelCheck],
};
