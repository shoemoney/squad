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
    assert!(saved.contains("Raised by alpha. Persist alerts before sending."));
    assert!(saved.contains("Raised by beta. Accepted: test recovery before launch."));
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
        shareable.starts_with("# Status page\n\n")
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
