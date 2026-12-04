use serde_json::json;
use squad_core::{export::debugging::*, orchestrator::debugging::validate_output};
use squad_protocol::{debugging::*, *};
#[test]
fn unsafe_unproposed_nonsplitting_and_changed_procedure_rejected() {
    let rows = json!([{"hypothesis":{"hypothesisId":"H1","cause":"A","sources":["A:a"],"supporting":[],"contradicting":[],"priorSpread":["high"]},"status":"live","consistentResults":0,"failedPrediction":null},{"hypothesis":{"hypothesisId":"H2","cause":"B","sources":["A:b"],"supporting":[],"contradicting":[],"priorSpread":["low"]},"status":"live","consistentResults":0,"failedPrediction":null}]);
    let mut data = json!({"differential":rows,"allowNewHypothesis":false,"proposals":{"P":{"tests":[{"localId":"t","test":"Read state","procedure":"Read state","effort":"minutes","safety":"read_only","outcomes":["A","B"],"predictions":[{"hypothesisId":"H1","outcome":"A","cannotPredictReason":null},{"hypothesisId":"H2","outcome":"B","cannotPredictReason":null}]}],"newHypothesis":null}}});
    let s = json!({"testRef":"P:t","instruction":"Read state","outcomes":[{"label":"O1","description":"A"},{"label":"O2","description":"B"}],"predictions":[{"hypothesisId":"H1","outcome":"O1"},{"hypothesisId":"H2","outcome":"O2"}],"addedHypotheses":[],"notSelected":[]});
    validate_output(&WorkKind::DebuggingSelect, &data, &s).unwrap();
    for (key, v) in [
        ("testRef", json!("invented")),
        ("instruction", json!("Do something else")),
        (
            "predictions",
            json!([{"hypothesisId":"H1","outcome":"O1"},{"hypothesisId":"H2","outcome":"O1"}]),
        ),
    ] {
        let mut invalid = s.clone();
        invalid[key] = v;
        assert!(validate_output(&WorkKind::DebuggingSelect, &data, &invalid).is_err());
    }
    data["proposals"]["P"]["tests"][0]["safety"] = json!("risky");
    assert!(validate_output(&WorkKind::DebuggingSelect, &data, &s).is_err());
    let patch = json!({"summary":"A cause","nextTest":null,"patch":"Change DNS","patchRationale":"A cause","risks":[]});
    data["patchAllowed"] = json!(false);
    assert!(validate_output(&WorkKind::DebuggingReport, &data, &patch).is_err());
    data["patchAllowed"] = json!(true);
    assert!(validate_output(&WorkKind::DebuggingReport, &data, &patch).is_err());
    data["differential"][1]["status"] = json!("eliminated");
    assert!(validate_output(&WorkKind::DebuggingReport, &data, &patch).is_err());
    data["differential"][0]["consistentResults"] = json!(1);
    validate_output(&WorkKind::DebuggingReport, &data, &patch).unwrap();
}
#[test]
fn report_retains_raw_results_and_unanchored_quotes() {
    let r = DebuggingReport {
        brief: "A failure".into(),
        limits: "Read only".into(),
        differential: vec![],
        tables: Default::default(),
        provenance: Default::default(),
        rounds: vec![DebuggingRound {
            round: 1,
            proposals: Default::default(),
            selection: None,
            result: Some(DebuggingResult {
                round: 1,
                outcome: "other".into(),
                evidence: "RAW OBSERVATION".into(),
                unexpected: true,
            }),
            elimination: None,
        }],
        quotes: vec![DebuggingQuoteCheck {
            quote: "Unsupported quote".into(),
            unanchored: true,
        }],
        skipped: vec!["member1 · hypothesizing".into()],
        raw_answers: vec!["other RAW OBSERVATION".into()],
        reason: "rounds_complete".into(),
        patch_allowed: false,
        narrative: None,
    };
    let out = report_text(&r, true);
    assert!(out.contains("Result: rounds complete"));
    assert!(!out.contains("rounds_complete"));
    for text in [
        "DIFFERENTIAL",
        "RAW OBSERVATION",
        "unexpected",
        "Unanchored quote (not evidence)",
        "Skipped:",
        "No patch: the evidence does not yet isolate a cause.",
    ] {
        assert!(out.contains(text), "{text}");
    }
    assert!(!out.contains("confirmed"));
}
#[test]
fn merge_preserves_minorities_quotes_and_prior_disagreement() {
    let data = json!({"tables":{"Table 1":{"hypotheses":[{"localId":"a","cause":"DNS","supporting":["Network requests fail"],"contradicting":[],"prior":"high"}]},"Table 2":{"hypotheses":[{"localId":"b","cause":"DNS","supporting":[],"contradicting":["Health checks pass"],"prior":"low"}]}}});
    let merged = json!({"hypotheses":[{"hypothesisId":"H1","cause":"DNS","sources":["Table 1:a","Table 2:b"],"supporting":["Network requests fail"],"contradicting":["Health checks pass"],"priorSpread":["high","low"]}]});
    validate_output(&WorkKind::DebuggingMerge, &data, &merged).unwrap();
    for (field, value) in [
        ("sources", json!(["Table 1:a"])),
        ("contradicting", json!([])),
        ("priorSpread", json!(["high"])),
    ] {
        let mut invalid = merged.clone();
        invalid["hypotheses"][0][field] = value;
        assert!(validate_output(&WorkKind::DebuggingMerge, &data, &invalid).is_err());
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
fn debugging_keeps_all_outcomes_of_the_unselected_supporting_test() {
    let mut report: squad_protocol::debugging::DebuggingReport = serde_json::from_value(serde_json::json!({
        "brief":"A stale result", "limits":"Read only", "differential":[],"tables":{},"provenance":{},
        "rounds":[{"round":1,"proposals":{"Proposal 1":{"tests":[{"localId":"t2","test":"Compare the direct database and app","procedure":"Read both views","effort":"minutes","safety":"read_only","outcomes":["Database old, app old","Database old, app new","Database new, app new","Database new, app lookup error"],"predictions":[]}],"newHypothesis":null}},"selection":null,"result":null,"elimination":null}],
        "quotes":[],"skipped":[],"rawAnswers":[],"reason":"rounds_complete","patchAllowed":false,"narrative":null
    })).unwrap();
    let mut selected = report.rounds[0].proposals["Proposal 1"].tests[0].clone();
    selected.local_id = "t1".into();
    selected.test = "Read the application state".into();
    selected.outcomes = vec!["Old state".into(), "New state".into()];
    report.rounds[0]
        .proposals
        .get_mut("Proposal 1")
        .unwrap()
        .tests
        .push(selected);
    report.rounds[0].selection = Some(serde_json::from_value(serde_json::json!({
        "testRef":"Proposal 1:t1", "instruction":"Read the application state",
        "outcomes":[{"label":"O1","description":"Old state"},{"label":"O2","description":"New state"}],
        "predictions":[],"addedHypotheses":[],
        "notSelected":[{"testRef":"Proposal 1:t2","why":"Keep this as supporting evidence; another test was selected."}]
    })).unwrap());
    let saved = paid_document(
        &squad_core::export::debugging::report_text(&report, true),
        squad_protocol::ContestKind::Debugging,
    );
    for outcome in &report.rounds[0].proposals["Proposal 1"].tests[0].outcomes {
        assert!(saved.contains(outcome), "missing {outcome}");
    }
}

#[test]
fn saved_debug_narrative_preserves_authored_field_names_and_literals() {
    let literal = "MAX_RETRIES; M1.P2.L3; failedPrediction=null; consistentResults=0; 01900000-0000-7000-8000-000000000099; press Enter\n- **Kept title**: Kept title.";
    let report: DebuggingReport = serde_json::from_value(json!({
        "brief":"A diagnostic", "limits":"Read only", "differential":[],"tables":{},"provenance":{},"rounds":[],
        "quotes":[],"skipped":[],"rawAnswers":[],"reason":"rounds_complete","patchAllowed":false,
        "narrative":{"summary":literal,"nextTest":null,"patch":null,"patchRationale":"No evidence","risks":[literal]}
    })).unwrap();
    let full = report_text(&report, true);
    let saved = paid_document(&full, ContestKind::Debugging);
    assert_eq!(saved.matches(literal).count(), 2, "{saved}");
    assert!(saved.contains("````markdown"));
    assert!(!saved.contains("no failed prediction recorded"));
}
