#[path = "../../squad-protocol/tests/bass_ackwards_prd.rs"]
mod fixtures;
use squad_core::{
    export::bass_ackwards_prd::render_document,
    orchestrator::bass_ackwards_prd::{checks, mint_keys},
};
use squad_protocol::{bass_ackwards_prd::*, *};
#[test]
fn house_style_includes_check_findings_and_positions_not_keys() {
    let mut d: BassAckwardsPrdDocument = serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut d).unwrap();
    let done = BassAckwardsPrdDone {
        items: ["D1", "D2", "D3"]
            .map(|id| BassAckwardsPrdDoneEntry {
                id: id.into(),
                test: match id {
                    "D1" => "Public status page remains reachable",
                    "D2" => "Outage alerts reach the operator",
                    _ => "Recovery is verified before release",
                }
                .into(),
                verified_by: "Inspection".into(),
                support: 2,
                source_refs: vec![],
            })
            .into(),
        single_source: vec![],
    };
    let mut s = BassAckwardsPrdSetup {
        contest_id: ContestId::new(),
        end_result: "Live status page".into(),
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
    s.end_result = format!(
        "Original question:\nLive status page\n\nFinding ledger (fixed, surviving and deliberately accepted):\n\nSaved evidence 1:\n{}\nSaved evidence 2:\n{}\n",
        serde_json::json!({"id":"F1", "source":"01900000-0000-7000-8000-000000000001", "detail":{"title":"Lost alerts", "occurrences":[{"member":"alpha", "evidence":"Alerts can be lost"},{"member":"alpha", "evidence":"Alerts can be lost"}]}, "status":"fixed", "handling":"Persist alerts before sending."}),
        serde_json::json!({"id":"F2", "detail":{"title":"Host outage", "occurrences":[{"member":"beta", "evidence":"One host can fail"}]}, "status":"accepted", "handling":"Accepted: test recovery before launch."})
    );
    let c = checks(&d, &done);
    let text = render_document(&s, &done, &d, &c);
    let path = tempfile::tempdir().unwrap();
    std::fs::write(path.path().join("result.md"), &text).unwrap();
    let saved = std::fs::read_to_string(path.path().join("result.md")).unwrap();
    let first20 = saved.lines().take(20).collect::<Vec<_>>().join("\n");
    assert!(
        saved.starts_with("# Status page\n\nA PRD with ")
            && saved.contains("## Overview\nA hosted public page with alerts.")
    );
    assert_eq!(saved.split("\n\n").nth(1).unwrap().lines().count(), 2);
    assert!(
        !first20.contains('{') && !first20.contains("<!--") && !first20.contains("01900000-0000"),
        "{first20}"
    );
    assert!(saved.find("## Overview").unwrap() < saved.find("## Requirements").unwrap());
    assert!(saved.find("## Requirements").unwrap() < saved.find("## Definition of done").unwrap());
    assert!(saved.find("## Milestones").unwrap() < saved.find("## Risks addressed").unwrap());
    assert!(saved.contains("Raised by alpha. `\"Persist alerts before sending.\"`"));
    assert!(saved.contains("Raised by beta. `\"Accepted: test recovery before launch.\"`"));
    assert_eq!(saved.matches("Alerts can be lost").count(), 1);
    assert!(!saved.contains("01900000") && !saved.contains("Saved evidence"));
    let shareable = squad_core::export::result::render(
        &text,
        ContestKind::BassAckwardsPrd,
        &squad_core::export::result::ResultMeta {
            label: "PRD".into(),
            scope: "bass_ackwards_prd".into(),
            topic: s.end_result.clone(),
            ..Default::default()
        },
    );
    assert!(
        shareable.starts_with("# Status page\nModels: unknown · tier: unknown · Cross-check: unknown (independent verification unknown).\n\n")
            && shareable.contains("## Overview\n\nA hosted public page with alerts.")
    );
    let opening = shareable.lines().take(20).collect::<Vec<_>>().join("\n");
    assert!(
        !opening.contains('{')
            && !opening.contains("<!--")
            && !regex::Regex::new(r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
                .unwrap()
                .is_match(&opening)
    );
    assert!(
        shareable.contains("## Validation checks")
            && shareable.contains("Every DoD item served:")
            && shareable.contains("No missing dependency:")
    );
    assert!(
        shareable.contains("## Risks still open")
            && shareable.contains("## Run details")
            && !shareable.contains("<details>")
    );
    if let Ok(dir) = std::env::var("POLISH_E_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/saved-prd.md"), &shareable).unwrap();
    }
    assert_eq!(text.matches("A hosted public page with alerts.").count(), 1);
    assert!(text.contains("Checks have findings"));
    for section in [
        "## Definition of done",
        "## Dependency order",
        "## Milestones",
        "#### Phase 1 of milestone 1",
        "- [ ] Task 1",
        "### Checks",
        "Uncovered DoD: Done item 3",
    ] {
        assert!(text.contains(section));
    }
    assert!(!text.contains(d.lines()[0].key.as_ref().unwrap()));
}

#[test]
fn full_evidence_keeps_the_exact_source_ledger_without_exporting_arbitrary_settings() {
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
    let raw = exported
        .split("```json\n")
        .nth(1)
        .unwrap()
        .split("\n```")
        .next()
        .unwrap();
    let source: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert_eq!(source["endResult"], goal);
    assert_eq!(source["today"], "Prototype");
    assert!(!exported.contains("private-setting-sentinel") && !exported.contains("privateField"));
}

#[test]
fn readable_risks_keep_recorded_attackers_and_omit_unknown_attribution() {
    for name in [Some("alpha, beta"), None] {
        let mut detail =
            serde_json::json!({"title":"Capacity", "exploit":"Burst load exceeds storage"});
        if let Some(name) = name {
            detail["raisedBy"] = name.into();
        }
        let material = format!(
            "Goal\nSaved evidence fixture\n{}",
            serde_json::json!({"detail":detail,"status":"surviving","handling":"Bound admission"})
        );
        let text = squad_core::export::bass_ackwards_prd::readable_risks(&material);
        assert!(text.contains("Capacity") && text.contains("Bound admission"));
        if let Some(name) = name {
            assert!(text.contains(&format!("Raised by {name}.")));
        } else {
            assert!(!text.contains("Raised by") && !text.contains("not recorded"));
        }
    }
}

#[test]
fn risk_descriptions_only_repeat_the_title_once_without_losing_attribution_or_resolution() {
    let title = "Stale worker can commit twice";
    for status in ["fixed", "surviving"] {
        let material = format!(
            "Goal\nSaved evidence 1:\n{}",
            serde_json::json!({
                "detail":{"title":title,"exploit":format!("{title}."),"raisedBy":"alpha"},
                "status":status,"handling":"Fence stale writes."
            })
        );
        let text = squad_core::export::bass_ackwards_prd::readable_risks(&material);
        assert_eq!(text.matches(title).count(), 1, "{text}");
        assert!(text.contains("Raised by alpha.") && text.contains("Fence stale writes."));
    }
}

#[test]
fn final_task_references_counts_and_parallel_levels_are_readable_without_editing_literals() {
    let mut d: BassAckwardsPrdDocument = serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut d).unwrap();
    d.overview = "Merged into four ordered milestones. Keep `four milestones` literally.".into();
    d.milestones[0].title = "Milestone 1: Foundation".into();
    let first_key = d.milestones[0].phases[0].line_items[0].key.clone().unwrap();
    d.milestones[0].phases[0].line_items[0].sources = vec!["T1:N6".into()];
    d.milestones[1].phases[0].line_items[0].precondition = format!(
        "{first_key} and N6 complete; keep `{first_key}`, https://example.test/{first_key}, /tmp/{first_key}, {first_key}@example.test, reset_password."
    );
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
    let mut c = checks(&d, &done);
    c.levels = vec![vec![
        first_key.clone(),
        d.milestones[1].phases[0].line_items[0].key.clone().unwrap(),
    ]];
    let text = render_document(&setup, &done, &d, &c);
    let body = text.split("## Appendix").next().unwrap();
    assert!(body.contains("PRD structure checks passed: 4/4."));
    assert!(body.contains("Merged into 2 ordered milestones. Keep `four milestones` literally."));
    assert!(body.contains("### Milestone 1 — Foundation\n"));
    assert!(body.contains("- Level 1: Task 1, Task 2\n"));
    assert!(body.contains("Needs:\n\n  > Task 1 and Task 1 complete"));
    assert!(body.contains("after: No prerequisites"));
    for literal in [
        format!("`{first_key}`"),
        format!("https://example.test/{first_key}"),
        format!("/tmp/{first_key}"),
        format!("{first_key}@example.test"),
        "reset_password".into(),
    ] {
        assert!(body.contains(&literal), "lost {literal}: {body}");
    }
    assert!(text.contains("### Source reference map\n") && text.contains("- Task 1\n"));
    assert!(
        text.contains(&d.overview),
        "exact supplied overview remains in evidence"
    );
    assert!(text.contains(&d.milestones[1].phases[0].line_items[0].precondition));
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
fn review_milestone_count_only_repairs_the_merge_summary_assertion() {
    let mut d: BassAckwardsPrdDocument = serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut d).unwrap();
    d.overview = "Merged T1-T3 trees into four ordered milestones; verify coverage.\nDo not split deployment into four milestones. An alternative divides the work into four milestones.".into();
    let text = render_review_document(&d);
    let body = text.split("## Appendix").next().unwrap();
    assert!(
        body.contains("Merged T1-T3 trees into 2 ordered milestones;"),
        "{body}"
    );
    assert!(
        body.contains("Do not split deployment into four milestones."),
        "{body}"
    );
    assert!(
        body.contains("An alternative divides the work into four milestones."),
        "{body}"
    );
    assert!(text.contains(&d.overview));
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

#[test]
fn paid_chain_finding_and_stable_task_references_have_defined_readable_names() {
    let mut document: BassAckwardsPrdDocument =
        serde_json::from_value(fixtures::document()).unwrap();
    mint_keys(&mut document).unwrap();
    document.milestones[0].phases[0].line_items[0].key = Some("K9".into());
    document.open_questions = vec!["Review F19, F22, F26 and F27 before K9.".into()];
    let ledger = [("F19", "Restore epoch guard"), ("F22", "Signed export metadata"), ("F26", "Quota headroom"), ("F27", "Clock change")].into_iter().enumerate().map(|(i,(id,title))| format!("\nSaved evidence {}:\n{}\n", i+1, serde_json::json!({"id":id,"detail":{"title":title},"status":"surviving","handling":"Needs verification"}))).collect::<String>();
    let setup = BassAckwardsPrdSetup {
        contest_id: ContestId::new(),
        end_result: ledger,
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
    let done = BassAckwardsPrdDone {
        items: ["D1", "D2", "D3"]
            .into_iter()
            .map(|id| BassAckwardsPrdDoneEntry {
                id: id.into(),
                test: format!("Verify {id}"),
                verified_by: "Inspection".into(),
                support: 2,
                source_refs: vec![],
            })
            .collect(),
        single_source: vec![],
    };
    let text = render_document(&setup, &done, &document, &checks(&document, &done));
    let questions = text
        .split("## Open questions")
        .nth(1)
        .unwrap()
        .split("## Risks")
        .next()
        .unwrap();
    for name in [
        "Restore epoch guard",
        "Signed export metadata",
        "Quota headroom",
        "Clock change",
        "Task 1",
    ] {
        assert!(questions.contains(name), "{questions}");
    }
    for code in ["F19", "F22", "F26", "F27", "K9"] {
        assert!(!questions.contains(code), "{questions}");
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
