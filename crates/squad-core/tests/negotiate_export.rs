use squad_core::export::{ExportSnapshot, negotiate::render};
use squad_protocol::*;
#[test]
fn missing_contest_is_not_an_empty_report() {
    assert!(matches!(
        render(&ExportSnapshot::default(), ContestId::new()),
        Err(squad_core::export::ExportError::ContestNotFound)
    ));
}
#[test]
fn partial_stopped_export_keeps_committed_transcripts() {
    let c = ContestId::new();
    let step = StepId::new();
    let mut e = CommittedEnvelope {
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::System,
            recipients: vec![Recipient::Me],
            created_at: chrono::Utc::now(),
        },
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: chrono::Utc::now(),
            commit_index: 0,
            commit_size: 1,
        },
        content: EnvelopePayload::NegotiateState(NegotiateState {
            contest_id: c,
            state_version: 1,
            state: NegotiateStatus::Stopped,
            step_id: Some(step),
            round: 1,
            artifact_event_ids: vec![],
            terminal_reason: Some("stopped".parse().unwrap()),
        }),
    };
    e.content = EnvelopePayload::ContestArtifact(ContestArtifact {
        kind: Some(ContestKind::Negotiate),
        round: Some(1),
        actor: Some(Actor::System),
        audience: Some(ArtifactAudience::Human),
        body: Some(
            serde_json::json!({"table":2,"round":1,"actor":"b","counterpart":true,"body":{"message":"Walk away","response":"walk_away","counterOffer":null,"violatedInterest":"price"}}),
        ),
        contest_id: c,
        step_id: step,
        artifact_kind: "negotiate.turn".parse().unwrap(),
        work_id: None,
        source_refs: vec![],
        data: serde_json::json!({}),
    });
    let text = render(
        &ExportSnapshot {
            events: vec![e],
            ..Default::default()
        },
        c,
    )
    .unwrap();
    assert!(text.contains("Walk away"));
    assert!(text.contains("round 1"));
    assert!(text.contains("\"table\": 2"));
    assert!(!text.contains("COMPLETE"));
}

fn human_report_fixture() -> negotiate::NegotiateReport {
    serde_json::from_value(serde_json::json!({
        "setup":{"packVersion":"fixture","ourSide":"Reliable delivery","counterpart":"Predictable payment","participants":["a","b","c","d"],"models":{},"prompts":{},"rounds":1,"tables":[],"roomWords":500,"planWords":1200,"redactionTokens":[]},
        "maps":{"a":{"ourInterests":["Reliable delivery"],"ourBatna":"Use another supplier","counterpartInterests":[{"text":"Steady cash","basis":"inferred"}],"counterpartBatna":"Other buyers","zopa":[{"issue":"price","ourLimit":"120","theirLikelyLimit":"100"}],"tactics":["Ask first"]}},
        "brief":null,"packages":{"a":{"opener":"Ask for schedule","gives":["Earlier payment"],"gets":["Delivery guarantee"],"walkAway":"Prefer fallback"}},
        "tables":[{"table":1,"negotiator":"a","counterpart":"b","roundsUsed":1,"outcome":"no_deal","turns":[{"table":1,"round":1,"actor":"b","counterpart":true,"body":{"message":"Discuss delivery","response":"counter","counterOffer":"110 on delivery","violatedInterest":null}}]}],
        "playbook":null,"counts":{"no_deal":1},"skipped":[],"noRehearsalEvidence":false
    })).unwrap()
}

#[test]
fn human_report_renders_maps_packages_and_exchanges_as_document_prose() {
    let report = human_report_fixture();
    let text = squad_core::export::negotiate::report(&report);
    for evidence in [
        "Use another supplier",
        "Earlier payment",
        "Delivery guarantee",
        "Discuss delivery",
        "110 on delivery",
        "inferred",
        "no deal",
    ] {
        assert!(text.contains(evidence), "missing {evidence}: {text}");
    }
    assert!(text.starts_with("# NEGOTIATE\n"));
    assert!(!text.contains("```json"));
    assert!(!text.contains("\"counterOffer\""));
    assert!(!text.contains("no_deal"));
}

#[test]
fn stopped_tables_are_unfinished_with_matching_counts() {
    let mut report = human_report_fixture();
    // Cancellation before the first exchange still closes every drawn table.
    report.tables[0].outcome = None;
    report.tables[0].turns.clear();
    report.tables[0].rounds_used = 0;
    report.counts.clear();
    report.no_rehearsal_evidence = true;
    let stopped = squad_core::export::negotiate::report(&report);
    assert!(!stopped.contains("pending"), "{stopped}");
    assert!(stopped.contains("| unfinished | 0 |"), "{stopped}");
    assert!(stopped.contains("- unfinished: 1"), "{stopped}");
    assert!(stopped.contains("No rehearsal evidence."));
}
