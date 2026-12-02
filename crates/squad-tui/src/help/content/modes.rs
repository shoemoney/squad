use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Debate: HelpTopic = HelpTopic {
    id: "debate",
    title: "Debate mode",
    summary: "Head-to-head arguments followed by a judge. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $debate tabs or spaces",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export debate",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Grill: HelpTopic = HelpTopic {
    id: "grill",
    title: "Grill mode",
    summary: "Question and improve a plan through rounds. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $grill Design a backup plan",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export grill",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Tournament: HelpTopic = HelpTopic {
    id: "tournament",
    title: "Tournament mode",
    summary: "Elimination rounds choose a winner. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $tournament Design a puzzle game @peers",
            "Start with all entrants voting; omit @peers for one judge",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export tournament",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "With @peers, the round block counts received ballots. F7 toggles ballot progress, entries and critiques. Voter numbers follow the original entrant order, including eliminated entrants.",
        "Entrants vote blind on other entries, never their own. Five or more valid voters use the mean; fewer use the median. The round result explains any tie or judge fallback.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Census: HelpTopic = HelpTopic {
    id: "census",
    title: "Census mode",
    summary: "Collect independent findings and refine a plan. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $census Launch one region first",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export census",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Crosscheck: HelpTopic = HelpTopic {
    id: "crosscheck",
    title: "Crosscheck mode",
    summary: "Audit a plan for gaps and risks. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $crosscheck Launch one region first",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export crosscheck",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Survey: HelpTopic = HelpTopic {
    id: "survey",
    title: "Survey mode",
    summary: "Compare independent answers and claim votes. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $survey Which database fits a small CLI?",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export survey",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Probe: HelpTopic = HelpTopic {
    id: "probe",
    title: "Probe mode",
    summary: "Investigate hypotheses against evidence. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $probe Requests stall; logs can be inspected locally",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export probe",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Forge: HelpTopic = HelpTopic {
    id: "forge",
    title: "Forge mode",
    summary: "Fuse blind drafts into one artifact. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $forge Write a launch post",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export forge",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Forecast: HelpTopic = HelpTopic {
    id: "forecast",
    title: "Forecast mode",
    summary: "Pool probabilities with cruxes and signposts. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $forecast Will we ship by June 30?",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export forecast",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Decide: HelpTopic = HelpTopic {
    id: "decide",
    title: "Decide mode",
    summary: "Score options on a frozen rubric. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $decide Choose a database\n--\nSQLite\nPostgreSQL",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export decide",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Negotiate: HelpTopic = HelpTopic {
    id: "negotiate",
    title: "Negotiate mode",
    summary: "Rehearse a negotiation with private roles. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $negotiate Agree a support contract\n--\nThe vendor wants predictable scope.",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export negotiate",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static BlowItUp: HelpTopic = HelpTopic {
    id: "blow_it_up",
    title: "BlowItUp mode",
    summary: "Red-team a plan and retain surviving attacks. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $blow_it_up All requests are accepted without authentication.",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export blow_it_up",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static NegativeNancy: HelpTopic = HelpTopic {
    id: "negative_nancy",
    title: "Negative Nancy",
    summary: "Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter. Blow It Up attacks once then challenges the attacks.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $why_it_fails --rounds 3 All requests are accepted without authentication.",
            "Start the same mode using its plain alias",
        ),
        (
            "@all $negative_nancy --rounds 3 All requests are accepted without authentication.",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export negative_nancy",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "$why_it_fails is an alias for $negative_nancy. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter.",
        "Blow It Up attacks once then challenges the attacks. Negative Nancy only attacks, with one revision in the middle.",
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Readback: HelpTopic = HelpTopic {
    id: "readback",
    title: "Readback mode",
    summary: "Find ambiguous readings and propose repairs. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $readback The service retains records.",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export readback",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Debugging: HelpTopic = HelpTopic {
    id: "debug",
    title: "Debugging mode",
    summary: "Narrow a failure with tests you run. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $debug Requests stall after deployment\n--\nInspect local logs only",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export debug",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Trace: HelpTopic = HelpTopic {
    id: "trace",
    title: "Trace mode",
    summary: "Build claims backed by source quotations. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $trace When is support available?\n--\nSupport is available Monday through Friday.",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export trace",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Rank: HelpTopic = HelpTopic {
    id: "rank",
    title: "Rank mode",
    summary: "Order items through pairwise comparisons. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $rank impact for effort\n--\nfeature A\nfeature B\nfeature C",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export rank",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Tune: HelpTopic = HelpTopic {
    id: "tune",
    title: "Tune mode",
    summary: "Evolve a prompt against a hidden test set. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $tune Answer in one concise sentence\n--\nSummarize a support ticket",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export tune",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static BassAckwardsPrd: HelpTopic = HelpTopic {
    id: "bass_ackwards_prd",
    title: "BassAckwardsPrd mode",
    summary: "Plan backward from a desired result into a PRD. Review the preflight, then follow progress and any human prompts in the transcript.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $bass_ackwards_prd Our CLI is installed by 1000 teams",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
        ("/save", "Save selected result"),
        (
            "/export bass_ackwards_prd",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
    ],
    see_also: &[HelpContext::Composer],
};
