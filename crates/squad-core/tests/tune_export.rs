use squad_core::export::tune::unified_diff;
#[test]
fn unified_diff_preserves_lines_and_absent_final_newlines() {
    assert_eq!(unified_diff("same", "same"), "");
    assert_eq!(
        unified_diff("old\n", "new\n"),
        "--- original\n+++ winner\n@@ -1,1 +1,1 @@\n-old\n+new\n"
    );
    let diff = unified_diff("old", "new");
    assert_eq!(diff.matches("\\ No newline at end of file").count(), 2);
}
#[test]
fn report_uses_the_winning_prompt_byte_for_byte_and_lineage() {
    use squad_protocol::{tune::*, *};
    use std::collections::BTreeMap;
    let prompt = "  exact winner\n\ntrailing  ";
    let setup = TuneSetup {
        prompt: "original".into(),
        task: "task".into(),
        participants: vec![],
        executor: ExecutorBinding {
            model: Text::new("fixture/model").unwrap(),
            effort: ReasoningEffort::Low,
        },
        generations: 1,
        length_budget: 151,
        rotation: vec![],
        seed: "seed".into(),
    };
    let c = TuneCandidate {
        id: "c0".into(),
        parent: None,
        generation: 0,
        author: None,
        prompt: "original".into(),
        changes: vec![],
        incomplete: false,
    };
    let winner = TuneCandidate {
        id: "c1".into(),
        parent: Some("c0".into()),
        generation: 1,
        author: Some("alice".parse().unwrap()),
        prompt: prompt.into(),
        changes: vec![TuneChange {
            what: "Added precision".into(),
            why: "Pass more cases".into(),
            targets: vec!["T1".into()],
        }],
        incomplete: false,
    };
    let mut run = squad_store::tune::TuneRun {
        setup,
        proposals: BTreeMap::new(),
        suite: None,
        candidates: vec![c, winner],
        champion: "c1".into(),
        champions: vec!["c0".into(), "c1".into()],
        generation: 1,
        generations: vec![],
        sheets: vec![],
        digests: vec![],
        holdout: None,
        report: Some(TuneReport {
            reason: "tuned".into(),
            result_line: "Tuned: 0.50 to 0.75 on held-out cases.".into(),
            winner: "c1".into(),
            prompt: prompt.into(),
            diff: unified_diff("original", prompt),
        }),
        jobs: vec![],
        maps: BTreeMap::new(),
        finalists: vec![],
        skipped: vec![],
        skipped_members: vec![],
        skipped_steps: BTreeMap::new(),
        redaction: vec![],
    };
    let report = squad_core::export::tune::report(&run);
    assert!(report.contains(prompt));
    assert!(report.contains("Added precision"));
    assert!(report.contains("alice"));
    assert!(report.contains("Generation 1"));
    assert!(report.contains("Original prompt"));
    assert!(!report.contains("Generation 0"));
    // A provider may omit the final newline. The closing fence must remain a
    // separate Markdown line, rather than becoming part of the diff content.
    run.report.as_mut().unwrap().diff = "-old\n+new".into();
    let fenced = squad_core::export::tune::report(&run);
    assert!(fenced.contains("```diff\n-old\n+new\n```\n"));
    let mut in_diff = false;
    let mut code = String::new();
    for event in pulldown_cmark::Parser::new(&fenced) {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(
                pulldown_cmark::CodeBlockKind::Fenced(language),
            )) if language.as_ref() == "diff" => in_diff = true,
            pulldown_cmark::Event::Text(text) if in_diff => code.push_str(&text),
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => in_diff = false,
            _ => {}
        }
    }
    assert_eq!(code, "-old\n+new\n");
    run.report.as_mut().unwrap().reason = "holdout_unavailable".into();
    let report = squad_core::export::tune::report(&run);
    assert!(report.contains("Reason: holdout unavailable"));
    assert!(!report.contains("holdout_unavailable"));
    assert!(report.contains(prompt));
    run.candidates[1].parent = Some("c1".into());
    let damaged = squad_core::export::tune::report(&run);
    assert!(
        damaged.contains("Saved Tune lineage is damaged"),
        "{damaged}"
    );
    assert!(
        damaged.contains("Accepted candidate evidence remains"),
        "{damaged}"
    );
    for instruction in ["Esc", "viewer", "@all", "Resume Tune"] {
        assert!(!damaged.contains(instruction), "{damaged}");
    }
}
