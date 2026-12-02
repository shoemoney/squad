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
    mint_keys(&mut d);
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
    assert!(saved.starts_with("# Status page\n\n## Overview\nA hosted public page with alerts."));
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
        shareable.starts_with("# Status page\n\n## Overview\n\nA hosted public page with alerts.")
    );
    let opening = shareable.lines().take(20).collect::<Vec<_>>().join("\n");
    assert!(
        !opening.contains('{')
            && !opening.contains("<!--")
            && !regex::Regex::new(r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
                .unwrap()
                .is_match(&opening)
    );
    assert!(shareable.contains("## Risks still open") && shareable.contains("<details>"));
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
        "#### Phase M1.P1",
        "- [ ] M1.P1.L1",
        "### Checks",
        "D3",
    ] {
        assert!(text.contains(section));
    }
    assert!(!text.contains(d.lines()[0].key.as_ref().unwrap()));
}
