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
        assert!(document.starts_with("# Readback: `\"A spec\"`\n"));
        assert!(document.contains("Complete with 1 open items"));
        assert!(document.contains("For how long?"));
        let words = document.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.contains("revised spec") && words.contains("new Readback"),
            "{document}"
        );
        assert!(!document.contains("/answer"));
        assert!(document.contains("A spec"));
    }
}

fn paid_document(raw: &str, kind: squad_protocol::ContestKind) -> String {
    squad_core::export::result::render(
        raw,
        kind,
        &squad_core::export::result::ResultMeta {
            label: squad_protocol::human::label(&kind),
            topic: "Paid evidence regression".into(),
            ..Default::default()
        },
    )
}

#[test]
fn readback_keeps_all_three_accepted_interpretations_and_their_fields() {
    let mut interpretations = serde_json::Map::new();
    for reader in 1..=3 {
        interpretations.insert(format!("Reader {reader}"), serde_json::json!({
            "build": format!("Accepted build description {reader}"),
            "behaviours": (1..=4).map(|i| serde_json::json!({"localId":format!("b{i}"), "situation":format!("Situation {reader}/{i}"), "behaviour":format!("Behaviour {reader}/{i}"), "specQuote":"The service retains records."})).collect::<Vec<_>>(),
            "edgeCases": (1..=5).map(|i| serde_json::json!({"case":format!("Edge {reader}/{i}"),"answer":format!("Answer {reader}/{i}")})).collect::<Vec<_>>(),
            "assumptions": (1..=5).map(|i| serde_json::json!({"text":format!("Assumption {reader}/{i}")})).collect::<Vec<_>>()
        }));
    }
    let report: squad_protocol::readback::ReadbackReport = serde_json::from_value(serde_json::json!({
        "rounds":[{"spec":"The service retains records.","interpretations":interpretations,
            "provenance":{"Reader 1":"alpha","Reader 2":"beta","Reader 3":"gamma"},
            "ledger":{"entries":[{"entryId":"retention","passage":"The service retains records.","question":"For how long?","readings":[],"behaviourChange":"Expiry"}]},
            "choices":null,"rewrite":null,"skipped":[]}],
        "rawAnswers":[],"finalSpec":"The service retains records.","reason":"no_readings_chosen",
        "lastRewriteNotReadBack":false,"convergence":[]
    })).unwrap();
    let saved = paid_document(
        &squad_core::export::readback::report_text(&report, true),
        squad_protocol::ContestKind::Readback,
    );
    for reader in 1..=3 {
        assert!(saved.contains(&format!("Accepted build description {reader}")));
        for i in 1..=4 {
            assert!(saved.contains(&format!("Behaviour {reader}/{i}")));
        }
        for i in 1..=5 {
            for field in ["Edge", "Answer", "Assumption"] {
                assert!(
                    saved.contains(&format!("{field} {reader}/{i}")),
                    "{field} {reader}/{i}"
                );
            }
        }
    }
}
