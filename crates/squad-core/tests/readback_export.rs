use squad_core::export::readback::report_text;
use squad_protocol::readback::*;
#[test]
fn report_distinguishes_unread_final_rewrite_and_keeps_raw_answers_in_export() {
    let report = ReadbackReport {
        rounds: vec![],
        raw_answers: vec!["1b".into(), "1a".into()],
        final_spec: "Final exact spec".into(),
        reason: "rounds_complete".into(),
        last_rewrite_not_read_back: true,
        convergence: vec![ReadbackConvergence {
            round: 1,
            spec_version: 1,
            accepted_interpretations: 6,
            ledger_entries: 3,
            resolved: 1,
            open: 2,
            cut: 0,
        }],
    };
    let out = report_text(&report, true);
    assert!(out.starts_with("# READBACK\n"));
    assert!(out.contains("Result: rounds complete"));
    assert!(!out.contains("rounds_complete"));
    assert!(out.contains("Final exact spec"));
    assert!(out.contains("last rewrite was not read back"));
    assert!(out.contains("| 1 | 1 | 6 | 3 | 1 | 2 | 0 |"));
    assert!(out.contains("- 1b\n- 1a"));
    assert!(!report_text(&report, false).contains("Human raw answers"));
}

#[test]
fn open_items_follow_the_document_title() {
    let report: ReadbackReport = serde_json::from_value(serde_json::json!({
        "rounds": [{"spec":"A spec", "interpretations":{}, "provenance":{},
            "ledger":{"entries":[{"entryId":"retention","passage":"A spec",
                "question":"For how long?", "readings":[], "behaviourChange":"Expiry"}]},
            "choices":null, "rewrite":null, "skipped":[]}],
        "rawAnswers":[], "finalSpec":"A spec", "reason":"no_readings_chosen",
        "lastRewriteNotReadBack":false, "convergence":[]
    }))
    .unwrap();
    let audit = report_text(&report, true);
    assert!(audit.starts_with("Complete with 1 open items\n"));
    assert!(audit.contains("# READBACK\n"));
    assert!(audit.contains("For how long?"));
    for details in [false, true] {
        let text = report_text(&report, details);
        assert!(text.starts_with("Complete with 1 open items"));
        let document = squad_core::export::result::render(
            &text,
            squad_protocol::ContestKind::Readback,
            &squad_core::export::result::ResultMeta {
                label: "Readback".into(),
                scope: "readback".into(),
                topic: "A spec".into(),
                ..Default::default()
            },
        );
        assert!(document.starts_with("# Readback: A spec\n"));
        assert!(document.contains("Complete with 1 open items"));
        assert!(document.contains("For how long?"));
        assert!(document.contains("A spec"));
    }
}

#[test]
fn corrupted_excess_reading_labels_keep_evidence_without_byte_overflow() {
    let readings = (0..300)
        .map(|i| serde_json::json!({"readingId":format!("r{i}"),"text":format!("reading {i}"),"sourceLabels":[]}))
        .collect::<Vec<_>>();
    let report: ReadbackReport = serde_json::from_value(serde_json::json!({
        "rounds":[{"spec":"A spec","interpretations":{},"provenance":{},
            "ledger":{"entries":[{"entryId":"one","passage":"A spec","question":"Which?",
                "readings":readings,"behaviourChange":"Meaning"}]},"choices":null,"rewrite":null,"skipped":[]}],
        "rawAnswers":[],"finalSpec":"A spec","reason":"no_readings_chosen",
        "lastRewriteNotReadBack":false,"convergence":[]
    })).unwrap();
    let text = report_text(&report, true);
    assert!(text.contains("- a. reading 0"));
    assert!(text.contains("- #300. reading 299"));
}
