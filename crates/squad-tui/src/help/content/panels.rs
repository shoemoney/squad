use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Participants: HelpTopic = HelpTopic {
    id: "participants",
    title: "Model details",
    summary: "FREE models cost $0. Paid prices depend on the model, input, output and retries. Contest cost previews show likely and maximum cost. The session limit is this session’s spending budget, not your whole OpenRouter account. F8 shows model identity, presence, queue and reported session usage for each member. Missing usage or cost is named, not counted as zero; these session subtotals are not per-run prices. Esc / q / F8 close; Up and Down choose a member. Spent is known cost for this session on the current local day; pending is reserved money for unfinished or unsettled calls. Remaining is the limit minus spent and pending. Unknown counts calls whose final cost is unavailable; ~ marks incomplete accounting. A completed answer may retain a reservation until its cost is known.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Participants),
        super::super::bindings::hint(super::super::bindings::Action::Up),
        super::super::bindings::hint(super::super::bindings::Action::Down),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &[
        "The setting formerly called the daily spending limit applies to this session; it is not an account-wide ceiling.",
        "F8 also shows model identity, presence, queue and per-member usage. Up and Down choose a member; Esc / q / F8 close.",
        "Set SQUAD_DAILY_MAX_USD before starting Squad; 0 allows free models only. The default is $150 per local day in each session. Other tools using your OpenRouter key are not counted here.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Debug: HelpTopic = HelpTopic {
    id: "debug-panel",
    title: "Diagnostics",
    summary: "F12 shows diagnostic state and full identities. draws counts rendered frames; feed_items counts received feed events; max_feed_batch is the largest event batch. Error codes and provider status help diagnose failures. Esc / q / F12 close and return to the room.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Debug,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Grid: HelpTopic = HelpTopic {
    id: "grid",
    title: "Crosscheck grid",
    summary: "F5 collapses or expands cells in the latest crosscheck grid. On a completed grid it collapses the ledger to a summary or restores all cells. Page through the shared transcript.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Grid,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Detail: HelpTopic = HelpTopic {
    id: "detail",
    title: "Scores and details",
    summary: "F7 expands verdict reasons, probe matrices, decision scoring and survey details. These cards share transcript scrolling.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Detail,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static TraceClaim: HelpTopic = HelpTopic {
    id: "traceclaim",
    title: "Trace sources",
    summary: "F9 advances the selected trace claim. Inspect its quoted sources in the transcript.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Trace,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Verdict: HelpTopic = HelpTopic {
    id: "verdict",
    title: "Verdict and case",
    summary: "Read the ruling, weighted scores and reasoning. F7 expands detail; /judge requests a ruling where supported.",
    keys: &[super::super::bindings::hint(
        super::super::bindings::Action::Detail,
    )],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Reports: HelpTopic = HelpTopic {
    id: "reports",
    title: "Reports",
    summary: "Reports remain in the transcript and use its paging and search. /save saves the latest finished or picked contest first, otherwise the focused message or latest member reply; Space selections do not choose the saved result; /export writes a core-rendered Markdown report.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
        super::super::bindings::hint(super::super::bindings::Action::Search),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Actions: HelpTopic = HelpTopic {
    id: "actions",
    title: "Message actions",
    summary: "Enter on a focused message opens its action menu. Space selects messages; Ctrl+Y copies selected content.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Enter),
        super::super::bindings::hint(super::super::bindings::Action::Select),
        super::super::bindings::hint(super::super::bindings::Action::Copy),
    ],
    commands: &[("/help", "Open contextual help")],
    tips: &["Esc or F1 closes help and returns to the same screen."],
    see_also: &[HelpContext::Composer],
};

#[allow(non_upper_case_globals)]
pub static Case: HelpTopic = HelpTopic {
    id: "case",
    title: "Case card",
    summary: "Review the case material, rulings and followups in the shared transcript. Page to inspect the complete record.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        ("/export room", "Export transcript and evidence"),
    ],
    tips: &[
        "Ctrl+F searches loaded report text; End returns to live activity.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Reports],
};

#[allow(non_upper_case_globals)]
pub static CensusReport: HelpTopic = HelpTopic {
    id: "censusreport",
    title: "Census ledger report",
    summary: "The ledger records findings and the plan review across passes. Scroll the transcript or search for a finding.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export census",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Ctrl+F searches loaded report text; End returns to live activity.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Reports],
};

#[allow(non_upper_case_globals)]
pub static CrosscheckReport: HelpTopic = HelpTopic {
    id: "crosscheckreport",
    title: "Crosscheck grid report",
    summary: "The grid records audited gaps, rulings and accepted risks. F5 expands cells; search the transcript to locate a cell.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export crosscheck",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Ctrl+F searches loaded report text; End returns to live activity.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Reports],
};

#[allow(non_upper_case_globals)]
pub static SurveyReport: HelpTopic = HelpTopic {
    id: "surveyreport",
    title: "Survey claim map report",
    summary: "The map compares claims and votes from independent answers. F7 expands detail; the report includes skipped work.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export survey",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Ctrl+F searches loaded report text; End returns to live activity.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Reports],
};

#[allow(non_upper_case_globals)]
pub static ProbeReport: HelpTopic = HelpTopic {
    id: "probereport",
    title: "Probe matrix and decision tree",
    summary: "Compare hypothesis predictions in the matrix and follow the decision tree. F7 toggles the matrix; scroll to inspect tree branches.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export probe",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Ctrl+F searches loaded report text; End returns to live activity.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Reports],
};
