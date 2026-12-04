use super::super::{HelpContext, HelpTopic};
#[allow(non_upper_case_globals)]
pub static Debate: HelpTopic = HelpTopic {
    id: "debate",
    title: "Debate mode",
    summary: "Head-to-head arguments followed by a judge. Choose it for two opposing positions; choose Survey for independent views. Follow arguments in the room, then read the ruling.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export debate",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Grill: HelpTopic = HelpTopic {
    id: "grill",
    title: "Grill mode",
    summary: "Question and improve a plan through rounds. Choose it to improve one plan through questions; choose Crosscheck for an audit. Answer any participant selection, then review the revised plan.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export grill",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "With @all and a brief, models draft answers first. At Choose who gets grilled, type one listed @name and press Enter. That model answers the others, then produces a revised plan.",
        "Use Grill the plan from a finished result to question the saved plan. Ctrl+C cancels active work and keeps the room.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Tournament: HelpTopic = HelpTopic {
    id: "tournament",
    title: "Tournament mode",
    summary: "Elimination rounds choose a winner. Choose it to create competing plans and pick a winner; choose Rank for items you already have. Read the winning plan and choose a follow-up.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export tournament",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "With @peers, the round block counts received ballots. Outside saved-result or status notices, F7 toggles ballot progress, entries and critiques. Voter numbers follow the original entrant order, including eliminated entrants.",
        "Entrants vote blind on other entries, never their own. Five or more valid voters use the mean; fewer use the median. The round result explains any tie or judge fallback.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Census: HelpTopic = HelpTopic {
    id: "census",
    title: "Census mode",
    summary: "Collect independent findings and refine a plan. Choose it to refine a plan across passes; choose Survey for a single comparison. At the plan pause, supply a revision or use /continue.",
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
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Crosscheck: HelpTopic = HelpTopic {
    id: "crosscheck",
    title: "Crosscheck mode",
    summary: "Audit a plan for gaps and risks. Choose it to find gaps in an existing plan; choose Census to revise through passes. Review findings and their supporting evidence.",
    keys: &[
        super::super::bindings::hint(super::super::bindings::Action::Help),
        super::super::bindings::hint(super::super::bindings::Action::Escape),
        super::super::bindings::hint(super::super::bindings::Action::PageUp),
        super::super::bindings::hint(super::super::bindings::Action::PageDown),
    ],
    commands: &[
        (
            "@all $crosscheck Launch one region first\n--\nRecover safely from outages",
            "Start (use your configured roster)",
        ),
        ("/stop", "Stop active work"),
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
        "Paste the plan first, then -- on its own line, then the goal and constraints. Without the separator, the whole input is treated as a plan and the goal is inferred. Review the resulting gaps and supporting evidence.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Survey: HelpTopic = HelpTopic {
    id: "survey",
    title: "Survey mode",
    summary: "Compare independent answers and claim votes. Choose it for independent answers and agreement; choose Debate for opposing arguments. Review the claim votes and combined answer.",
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
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Probe: HelpTopic = HelpTopic {
    id: "probe",
    title: "Probe mode",
    summary: "Investigate hypotheses against evidence. Choose it to compare explanations from supplied evidence; choose Debug when you can run tests. Review the hypotheses and evidence report.",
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
        "Describe the unexplained observation and any safety limits. The squad proposes explanations and checks, predicts outcomes and writes an investigation report; no physical test is run for you.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Forge: HelpTopic = HelpTopic {
    id: "forge",
    title: "Forge mode",
    summary: "Fuse blind drafts into one artifact. Choose it to combine competing drafts; choose Tournament to retain a single winner. Compare the combined artifact with the originals.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export forge",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Forecast: HelpTopic = HelpTopic {
    id: "forecast",
    title: "Forecast mode",
    summary: "Pool probabilities with cruxes and signposts. Choose it for a future event with a deadline; choose Decide for a choice you control. Review pooled probabilities, cruxes and signposts.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export forecast",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Decide: HelpTopic = HelpTopic {
    id: "decide",
    title: "Decide mode",
    summary: "Score options on a frozen rubric. Choose it to score explicit options against criteria; choose Rank for pairwise ordering. Review scores, tradeoffs and the recommendation.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export decide",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Negotiate: HelpTopic = HelpTopic {
    id: "negotiate",
    title: "Negotiate mode",
    summary: "Rehearse a negotiation with private roles. Choose it to rehearse both sides of a deal; choose Debate to test an argument. Review deals and unfinished tables before using the advice.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export negotiate",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static BlowItUp: HelpTopic = HelpTopic {
    id: "blow_it_up",
    title: "Blow It Up",
    summary: "Red-team a plan and retain surviving attacks. Choose it to challenge attacks as well as the plan; choose Negative Nancy for repeated objections. Review surviving findings, then patch the plan.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export blow_it_up",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static NegativeNancy: HelpTopic = HelpTopic {
    id: "negative_nancy",
    title: "Negative Nancy",
    summary: "Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter. Blow It Up attacks once then challenges the attacks. Choose it for repeated objections with a revision midway; Blow It Up also challenges attacks. Review the revised plan and remaining reasons it could fail.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export negative_nancy",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "$why_it_fails is an alias for $negative_nancy. --rounds 1..5 changes each half (default 3); --author nick picks the rewriter.",
        "Blow It Up attacks once then challenges the attacks. Negative Nancy only attacks, with one revision in the middle.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Readback: HelpTopic = HelpTopic {
    id: "readback",
    title: "Readback mode",
    summary: "Find ambiguous readings and propose repairs. Choose it to expose ambiguous wording; choose Trace to check quotations against sources. Answer the requested reading or use /continue to leave entries open.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export readback",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Paste the specification to review. The squad compares independent readings; choose readings with 1a 2b, or type /answer 1: followed by your intended meaning. It rewrites the specification and reads it back again.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Debugging: HelpTopic = HelpTopic {
    id: "debug",
    title: "Debugging mode",
    summary: "Narrow a failure with tests you run. Choose it when you can run a proposed test; choose Probe for an evidence-only investigation. Run the proposed test yourself, then report observations with /answer.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export debug",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Type the failure, then -- on its own line, then any limits on investigation. Run the proposed test yourself and submit /answer O1 followed by what you observed; /answer unknown records an inconclusive test.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Trace: HelpTopic = HelpTopic {
    id: "trace",
    title: "Trace mode",
    summary: "Build claims backed by source quotations. Choose it when you have source text to quote; choose Survey for independent opinions. Review each claim and its supporting quotations.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export trace",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Type your question, then -- on its own line, then the source text. Add another -- line between sources. The squad extracts claims, checks exact quotations and assembles a source-backed brief.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Rank: HelpTopic = HelpTopic {
    id: "rank",
    title: "Rank mode",
    summary: "Order items through pairwise comparisons. Choose it to order existing items pairwise; choose Decide for an explicit scoring rubric. Review the order and explanations.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export rank",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static Tune: HelpTopic = HelpTopic {
    id: "tune",
    title: "Tune mode",
    summary: "Evolve a prompt against a hidden test set. Choose it to improve a reusable prompt against cases; choose Forge to improve one artifact. Review held-out results before keeping the prompt.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export tune",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Type the reusable prompt, then -- on its own line, then the task to test. The squad builds test cases, tries prompt variants and checks held-out cases before selecting a prompt.",
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};
#[allow(non_upper_case_globals)]
pub static BassAckwardsPrd: HelpTopic = HelpTopic {
    id: "bass_ackwards_prd",
    title: "Write requirements backward",
    summary: "Plan backward from a desired result into a PRD. Choose it to work backward from an outcome into requirements; choose Tournament to explore competing plans. Review the requirements and saved document; answer review prompts if enabled.",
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
        (
            "/save",
            "Save latest finished or picked contest; otherwise focused message or latest member reply",
        ),
        (
            "/export bass_ackwards_prd",
            "Export latest contest transcript and evidence for this mode",
        ),
    ],
    tips: &[
        "Results appear in the transcript. After closing notices, suggestions, history and quotes, Esc twice within two seconds also stops the active contest.",
        "Availability and participant requirements are checked before admission.",
        "Esc or F1 closes help and returns to the same screen.",
    ],
    see_also: &[HelpContext::Composer],
};

#[cfg(test)]
mod mode_b_review_tests {
    #[test]
    fn grill_help_names_the_typed_pick_and_the_saved_plan_path() {
        let tips = super::Grill.tips.join(" ");
        assert!(tips.contains("type one listed @name and press Enter"));
        assert!(tips.contains("produces a revised plan"));
        assert!(tips.contains("Grill the plan from a finished result"));
        assert!(tips.contains("keeps the room"));
    }
}

#[cfg(test)]
mod mode_c_review_tests {
    use super::*;
    #[test]
    fn structured_mode_help_explains_material_and_next_steps() {
        for topic in [&Crosscheck, &Debugging, &Trace, &Tune] {
            assert!(
                topic
                    .tips
                    .iter()
                    .any(|tip| tip.contains("-- on its own line")),
                "{}",
                topic.id
            );
        }
        assert!(Debugging.tips.iter().any(|tip| tip.contains("/answer O1")));
        assert!(
            Readback
                .tips
                .iter()
                .any(|tip| tip.contains("1a 2b") && tip.contains("/answer 1:"))
        );
        assert!(
            Probe
                .tips
                .iter()
                .any(|tip| tip.contains("no physical test"))
        );
        assert!(Crosscheck.commands[0].0.contains("\n--\n"));
    }
}
