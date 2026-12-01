//! The shareable `/save` rendering, on hand-written exports with the shapes the
//! real exporters produce (the end-to-end goldens live in squad-cli).
use squad_core::export::result::{self, ResultMeta};
use squad_protocol::ContestKind;

const PARTIAL_FORECAST: &str = "<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->\n# FORECAST\n\nPartial run; accepted evidence retained.\n\nOutcome: cancelled\n\n## forecast.frame — judge — 2026-11-29 18:46:19.914222756 UTC\n\n```json\n{\n  \"forecastable\": true,\n  \"question\": \"Will the project launch by 2027-12-31?\",\n  \"reason\": \"Dated observable event\",\n  \"resolutionCriteria\": \"Public production release\",\n  \"resolutionDate\": \"2027-12-31\",\n  \"voidRule\": \"Void if project ceases\",\n  \"factors\": [{\"direction\": \"up\", \"text\": \"Team staffed\"}, {\"direction\": \"down\", \"text\": \"No validation\"}],\n  \"references\": [\"01a228a1-1f30-70dd-a385-6e9fd6dd5abd\"]\n}\n```\n";

fn meta(partial: bool) -> ResultMeta {
    ResultMeta {
        label: "Forecast".into(),
        scope: "forecast".into(),
        topic: "Will the project launch by 2027-12-31?".into(),
        partial,
        contest_id: Some("01a228a1-1f30-70dd-a385-6e9fd6dd5abd".into()),
        ..Default::default()
    }
}

#[test]
fn partial_forecast_renders_its_frame_in_human_terms_with_the_label_on_top() {
    let saved = result::render(PARTIAL_FORECAST, ContestKind::Forecast, &meta(true));
    let mut lines = saved.lines();
    assert!(lines.next().unwrap().starts_with("<!-- Squad /save"));
    assert_eq!(
        lines.next().unwrap(),
        "# Forecast: Will the project launch by 2027-12-31?"
    );
    assert!(saved.contains("> **PARTIAL — stopped before completion.**"));
    let main = saved
        .split("## Appendix: evidence and provenance")
        .next()
        .unwrap();
    assert!(!main.contains('{') && !main.contains("```json"), "{main}");
    assert!(
        main.contains("- **Resolution criteria:** Public production release"),
        "{main}"
    );
    assert!(main.contains("| Direction | Text |"), "{main}");
    assert!(main.contains("It ended as: cancelled."), "{main}");
    assert!(
        !main.contains("01a228a1-1f30-70dd"),
        "no UUID in the body: {main}"
    );
    assert!(
        saved.contains("01a228a1-1f30-70dd-a385-6e9fd6dd5abd"),
        "the appendix keeps the contest ID"
    );
}

#[test]
fn both_first_lines_name_the_artifact_and_the_other_command() {
    assert!(result::export_note().starts_with("<!-- Squad /export"));
    assert!(result::export_note().contains("/save"));
    let saved = result::render(PARTIAL_FORECAST, ContestKind::Forecast, &meta(true));
    let first = saved.lines().next().unwrap();
    assert!(
        first.contains("/save") && first.contains("/export forecast"),
        "{first}"
    );
}

#[test]
fn a_finished_run_has_no_partial_label_and_no_uuid_before_the_appendix() {
    let export = "# FORGE\n\nFusion by @a beat the best draft.\n\nThe artifact 01a228a1-1f30-70dd-a385-6e9fd6dd5abd body.\n\n## Borda\n\n| Author |\n|---|\n| @a |\n";
    let m = ResultMeta {
        label: "Forge".into(),
        scope: "forge".into(),
        topic: "Launch".into(),
        ..Default::default()
    };
    let saved = result::render(export, ContestKind::Forge, &m);
    assert!(!saved.contains("PARTIAL"));
    let main = saved
        .split("## Appendix: evidence and provenance")
        .next()
        .unwrap();
    assert!(main.contains("The artifact 01a228a1 body."), "{main}");
    assert!(
        main.contains("## Result\n\nFusion by @a beat the best draft."),
        "{main}"
    );
}

#[test]
fn topic_title_shortens_uuids() {
    let mut m = meta(false);
    m.topic = "Review 01a228a1-1f30-70dd-a385-6e9fd6dd5abd".into();
    let saved = result::render_answers("## @a\n\nAnswer\n", &m);
    assert_eq!(saved.lines().nth(1).unwrap(), "# Forecast: Review 01a228a1");
}

#[test]
fn saved_debate_has_no_empty_verdict_heading() {
    let export = "# DEBATE\n\n## Verdict · debate abc · judge @judge\n\nWinner: @a\n\n### Decision\n\nBetter evidence.\n";
    let saved = result::render(export, ContestKind::Debate, &meta(false));
    assert!(saved.contains("Better evidence."));
    assert!(!saved.contains("## Verdict · debate"), "{saved}");
}

#[test]
fn tournament_summary_includes_the_champions_final_answer_or_non_answer_label() {
    for answer in ["Use stderr and suggest a fix.", "Did not answer: Noted."] {
        let source = format!(
            "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 2\n\n{answer}\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n"
        );
        let saved = result::render(&source, ContestKind::Tournament, &ResultMeta::default());
        let summary = saved.split("## Full result").next().unwrap();
        assert!(summary.contains(answer), "{saved}");
        assert!(
            saved.contains(&format!("### Champion's final answer\n\n{answer}")),
            "{saved}"
        );
    }
}

#[test]
fn accepted_champion_text_is_not_reclassified_at_export() {
    let previous = "Deliver a milestone with acceptance criteria and verification. ".repeat(100);
    let answer = format!(
        "Received. I will revise the plan when the next prompt arrives. {}",
        "I have noted the critiques. ".repeat(30)
    );
    let source = format!(
        "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 1\n\n{previous}\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Round 2 · replay 0 · alice · attempt 1\n\n{answer}\n\n## Accepted ranking · round 2 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n"
    );
    let saved = result::render(&source, ContestKind::Tournament, &ResultMeta::default());
    assert!(
        !saved.contains("Champion's final answer: Did not answer:"),
        "{saved}"
    );
    assert!(
        saved.contains(answer.trim_end()),
        "the original text must remain: {saved}"
    );
}

#[test]
fn quoted_tournament_answer_with_trailing_newline_has_no_stray_quote() {
    let source = "# Tournament\n\n## Round 1 · replay 0 · alice · attempt 1\n\n<!-- squad tournament answer -->\n> First line\n>\n> Last line\n>\n\n## Accepted ranking · round 1 · replay 0\n\n1. alice\n\n## Champion: alice · trophies 1\n\n1. alice\n2. bob\n";
    let saved = result::render(source, ContestKind::Tournament, &ResultMeta::default());
    assert!(
        saved.contains("### Champion's final answer\n\nFirst line\n\nLast line"),
        "{saved}"
    );
    assert!(!saved.lines().any(|line| line == ">"), "{saved}");
}
