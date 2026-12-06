#[path = "../../squad-protocol/tests/bass_ackwards_prd.rs"]
mod fixtures;
use squad_core::{
    export::bass_ackwards_prd::render_document,
    orchestrator::bass_ackwards_prd::{checks, mint_keys},
};
use squad_protocol::{bass_ackwards_prd::*, *};
#[test]
fn shareable_evidence_references_the_retained_ledger_without_exporting_settings() {
    let id = ContestId::new();
    let goal = "Original question:\nQueue\n\nSaved evidence 1:\n{\"id\":\"F1\",\"source\":\"01900000-0000-7000-8000-000000000001\"}\n";
    let event = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
            contest_id: id,
            kind: ContestKind::BassAckwardsPrd,
            script_version: "bass-ackwards-prd-v1".parse().unwrap(),
            participants: vec![],
            source_event_ids: vec![],
            settings: serde_json::json!({"endResult":goal,"today":"Prototype", "privateField":"private-setting-sentinel"}),
        }),
    );
    let snapshot = squad_core::export::ExportSnapshot {
        events: vec![CommittedEnvelope {
            base: event.base,
            content: event.content,
            commit: CommitFields {
                seq: Cursor::new(1).unwrap(),
                accepted_at: chrono::Utc::now(),
                commit_index: 0,
                commit_size: 1,
            },
        }],
        ..Default::default()
    };
    let exported = squad_core::export::bass_ackwards_prd::render(&snapshot, id).unwrap();
    assert!(exported.contains("Record 1 in the retained contest."));
    assert!(!exported.contains(&id.to_string()));
    assert!(!exported.contains("```json"));
    assert!(!exported.contains("private-setting-sentinel"));
    assert!(!exported.contains("privateField"));
}

#[test]
fn summarized_risk_fragments_are_disclosed_and_empty_imports_do_not_claim_no_risks() {
    let material = format!(
        "[Context-sized extractive summary: partial coverage.]\nSaved evidence 1:\n{}",
        serde_json::json!({"id":"F1","detail":{"title":"An incomplete retained title frag"},"status":"fixed","handling":"Use a bounded retry before"})
    );
    let text = squad_core::export::bass_ackwards_prd::readable_risks(&material);
    assert!(text.contains("An incomplete retained title frag"));
    assert!(text.contains("Use a bounded retry before"));
    assert!(text.contains(
        "[Source excerpt 1](#imported-finding-excerpt-1) (partial title/mitigation as supplied;"
    ));
    assert!(text.contains("### Imported finding excerpt 1"));
    assert!(text.contains("No unresolved imported findings recorded."));
    assert!(text.contains("does not resolve other open questions or task risks."));
    assert!(!text.contains("task risks above"));
}

fn render_review_document(d: &BassAckwardsPrdDocument) -> String {
    let done = BassAckwardsPrdDone {
        items: ["D1", "D2"]
            .map(|id| BassAckwardsPrdDoneEntry {
                id: id.into(),
                test: "Verify the result".into(),
                verified_by: "Inspection".into(),
                support: 2,
                source_refs: vec![],
            })
            .into(),
        single_source: vec![],
    };
    let setup = BassAckwardsPrdSetup {
        contest_id: ContestId::new(),
        end_result: "Public status page".into(),
        today: None,
        participants: vec![],
        human_review: false,
        rotation: vec![],
        models: Default::default(),
        prompt_refs: Default::default(),
        room_words: 500,
        plan_words: 1000,
        prd_words: 2400,
        data_dir: "/tmp".into(),
        redaction_tokens: vec![],
    };
    render_document(&setup, &done, d, &checks(d, &done))
}

#[test]
fn review_bare_local_alias_and_source_suffix_are_disclosed_as_ambiguous() {
    let mut d: BassAckwardsPrdDocument = serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut d).unwrap();
    d.milestones[0].phases[0].line_items[0].local_id = "N6".into();
    d.milestones[1].phases[0].line_items[0].sources = vec!["T2:N6".into()];
    d.milestones[1].phases[0].line_items[0].precondition = "N6 complete; T2:N6 complete.".into();
    let text = render_review_document(&d);
    let body = text.split("## Appendix").next().unwrap();
    assert!(
        body.contains(
            "Needs:\n\n  > Ambiguous task reference (Task 1 or Task 2) complete; Task 2 complete."
        ),
        "{body}"
    );
    let legend = text
        .lines()
        .find(|line| line.starts_with("- Task 1, Task 2"))
        .unwrap();
    assert!(
        legend.contains("Task 1") && legend.contains("Task 2"),
        "{legend}"
    );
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
fn prd_native_and_shareable_keep_review_warnings_and_build_readback_without_completion_claims() {
    let report: squad_protocol::bass_ackwards_prd::BassAckwardsPrdReport = serde_json::from_value(serde_json::json!({
        "reviewLog":[
            {"author":"alpha","quoteValid":true,"entry":{"ref":"R1:c1","lens":"GAPS","quote":"No prerequisites","comment":"Storage initialization assumes the development environment.","proposed":"Declare the environment prerequisite.","build":null}},
            {"author":"beta","quoteValid":false,"entry":{"ref":"R2:C1","lens":"READBACK","quote":"An unmatched quotation","comment":"Scaffolding serves the goals; it does not complete them.","proposed":null,"build":"I would create the repository and scripts before implementing persistence."}}],
        "mustHaveLog":[],"decisions":[],"humanNotes":[],"humanApplication":[],"skippedMembers":[],"droppedQuotes":1,"provenance":{},
        "markdown":"# Grocery CLI\n\nA draft.\n\n## Overview\nNo prerequisites\n\n## Definition of done\n- Records persist\n\n## Milestones\n- [ ] Task 1\n\n  (after: None; done: Done item 1)\n\n## Appendix\n\n## Validation checks\nChecks have findings.\n",
        "checks":{"mapped":true,"covered":false,"dependencies":true,"acyclic":true,"uncovered":["D1"],"levels":[],"criticalPath":[]},"path":null,"saveError":null
    })).unwrap();
    let native = squad_core::export::bass_ackwards_prd::saved_report_text(&report);
    let shareable = paid_document(&native, squad_protocol::ContestKind::BassAckwardsPrd);
    for saved in [&native, &shareable] {
        for text in [
            "Storage initialization assumes the development environment.",
            "Declare the environment prerequisite.",
            "I would create the repository and scripts before implementing persistence.",
            "it is not anchored evidence",
            "serves: Done item 1",
            "- [ ] Task 1",
        ] {
            assert!(saved.contains(text), "missing {text}\n{saved}");
        }
        assert!(!saved.contains("R1:c1") && !saved.contains("R2:C1"));
        assert!(!saved.contains("; done:"));
    }
}

#[test]
fn unjudged_source_tree_disclosure_keeps_author_fields_without_transport_ids() {
    let mut tree = fixtures::tree();
    for node in tree["nodes"].as_array_mut().unwrap() {
        node["nodeId"] = serde_json::json!(format!("T1:{}", node["nodeId"].as_str().unwrap()));
        if let Some(parent) = node["parent"].as_str() {
            node["parent"] = serde_json::json!(format!("T1:{parent}"));
        }
    }
    tree["todayAssumptions"] = serde_json::json!(["Repository exists"]);
    tree["gapNote"] = serde_json::json!("Hosting still needs confirmation");
    tree["reachesToday"] = serde_json::json!(false);
    let done: BassAckwardsPrdDone = serde_json::from_value(serde_json::json!({"items":[
        {"id":"D1","test":"Page reachable","verifiedBy":"Inspect","support":2,"sourceRefs":[]},
        {"id":"D2","test":"Source retained","verifiedBy":"Inspect","support":2,"sourceRefs":[]}],"singleSource":[]})).unwrap();
    let source = serde_json::json!([{"label":"T1","tree":tree}]);
    let text = squad_core::export::bass_ackwards_prd::source_tree_evidence(
        &source,
        &std::collections::BTreeMap::from([("T1".into(), "alpha".into())]),
        &done,
    )
    .unwrap();
    for node in source[0]["tree"]["nodes"].as_array().unwrap() {
        for field in ["deliverable", "precondition", "ownerRole", "risk"] {
            assert!(
                text.contains(node[field].as_str().unwrap()),
                "missing {field}: {text}"
            );
        }
    }
    for expected in [
        "Source tree 1 by alpha",
        "Parent deliverable: Tree 1 source task 1",
        "Serves: Done item 2",
        "Repository exists",
        "Hosting still needs confirmation",
        "assembled without a judge merge",
        "````markdown",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains("T1:") && !text.contains("\"nodeId\"") && !text.contains("\"serves\""));
}
