use squad_core::{
    export::{ExportSnapshot, forecast::render},
    orchestrator::forecast::aggregate,
};
use squad_protocol::*;
fn event(id: ContestId, kind: &str, body: serde_json::Value, seq: i64) -> CommittedEnvelope {
    let e = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::ContestArtifact(ContestArtifact {
            contest_id: id,
            step_id: StepId::new(),
            artifact_kind: Text::new(kind).unwrap(),
            kind: Some(ContestKind::Forecast),
            round: Some(0),
            actor: Some(Actor::System),
            audience: Some(ArtifactAudience::Human),
            body: Some(body.clone()),
            data: body,
            work_id: None,
            source_refs: vec![],
        }),
    );
    CommittedEnvelope {
        base: e.base,
        content: e.content,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: chrono::Utc::now(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}
#[test]
fn failed_crux_export_preserves_app_number_and_unrounded_inputs() {
    let id = ContestId::new();
    let aggregate = aggregate(&[10, 20, 80, 90]).unwrap();
    let snapshot = ExportSnapshot {
        events: vec![event(
            id,
            "forecast.aggregate",
            serde_json::to_value(&aggregate).unwrap(),
            1,
        )],
        ..Default::default()
    };
    let out = render(&snapshot, id).unwrap();
    assert!(out.contains("Partial run"));
    assert!(out.contains("The room is split."));
    assert!(out.contains("Pooled probability: **50.0%**"));
    assert!(out.contains("sortedLogOdds"));
    assert!(out.contains("trimmedLogOdds"));
    assert!(out.contains("\"k\": 0"));
    assert!(!out.contains("promptProvenance"));
    assert!(render(&snapshot, ContestId::new()).is_err());
}
#[test]
fn export_keeps_delivered_bundle_and_timestamp() {
    let id = ContestId::new();
    let b = forecast::ForecastBundle {
        recipient: "a".parse().unwrap(),
        entries: vec![forecast::ForecastBundleEntry {
            label: "F1".into(),
            reference_class: "[number withheld]".into(),
            factors: vec![],
            rationale: "Original delivered projection".into(),
        }],
    };
    let out = render(
        &ExportSnapshot {
            events: vec![event(
                id,
                "forecast.bundle",
                serde_json::to_value(b).unwrap(),
                1,
            )],
            ..Default::default()
        },
        id,
    )
    .unwrap();
    assert!(out.contains("Original delivered projection"));
    assert!(out.contains("number withheld"));
    assert!(out.contains("forecast.bundle"));
}

#[test]
fn crux_reference_key_uses_frozen_labels_even_when_member_order_differs() {
    let id = ContestId::new();
    let pooled = aggregate(&[20, 50, 80]).unwrap();
    let member = |nick: &str, label: &str, probability: u8| serde_json::json!({"member":nick,"label":label,"first":{"probabilityPct":probability,"baseRate":{"referenceClass":"Comparable releases","ratePct":25},"factors":[],"rationale":"Retained estimate"},"revision":null,"finalProbabilityPct":probability,"notRevised":true,"uncitedMove":false});
    let mut report: forecast::ForecastReport = serde_json::from_value(serde_json::json!({"contestId":id,"frame":{"question":"Will it launch?","resolutionCriteria":"Public launch","resolutionDate":"2027-12-31","resolutionSource":"Release notes","voidRule":"Void if cancelled","forecastable":true,"reason":"Observable"},"firstAggregate":pooled,"finalAggregate":pooled,"members":[member("beta","F3",80),member("alpha","F2",20),member("gamma","F1",50)],"cruxes":{"cruxes":[{"text":"Readiness","higherLabels":["F3"],"lowerLabels":["F2"]}],"signposts":[],"sharedAssumptions":[],"weakEvidence":[]},"skipped":[]})).unwrap();
    let authored = "> MAX_RETRIES M1.P2.L3 01900000-0000-7000-8000-000000000001 press Enter";
    report.cruxes.as_mut().unwrap().cruxes[0].text =
        Text::new(format!("Readiness\n\n{authored}")).unwrap();
    let rendered = squad_core::export::forecast::report_text(&report);
    assert!(rendered.contains("higher: @beta; lower: @alpha"));
    assert!(rendered.contains("@beta (initial forecast 80%)."));
    assert!(rendered.contains("@alpha (initial forecast 20%)."));
    let saved =
        squad_core::export::result::render(&rendered, ContestKind::Forecast, &Default::default());
    assert!(saved.contains("Forecast reference key"));
    assert!(saved.contains(authored), "authored prose changed: {saved}");
    assert!(
        !saved.contains("F1") && !saved.contains("F2") && !saved.contains("F3"),
        "{saved}"
    );
    assert!(
        saved.contains("@beta (initial forecast 80%)")
            && saved.contains("@alpha (initial forecast 20%)")
    );
}

#[test]
fn ledger_d23_member_evidence_and_revision_provenance_survive_save() {
    let pooled = aggregate(&[20, 50, 80]).unwrap();
    let report: forecast::ForecastReport = serde_json::from_value(serde_json::json!({
        "contestId": ContestId::new(),
        "frame":{"question":"Will it launch?","resolutionCriteria":"Public launch","resolutionDate":"2027-12-31","resolutionSource":"Release notes","voidRule":"Void if cancelled","forecastable":true,"reason":"Observable"},
        "firstAggregate":pooled,"finalAggregate":pooled,
        "members":[{"member":"alpha","label":"F2","first":{"probabilityPct":20,"baseRate":{"referenceClass":"Comparable offline migrations","ratePct":25},"factors":[{"direction":"up","text":"Staffing approved"},{"direction":"down","text":"Migration untested"},{"direction":"up","text":"Rollback rehearsed"}],"rationale":"MAX_RETRIES remains a deliberate authored constant."},"revision":{"probabilityPct":30,"changeReason":"Beta supplied a concrete launch rehearsal.","citedLabels":["F1"]},"finalProbabilityPct":30,"notRevised":false,"uncitedMove":false},
        {"member":"beta","label":"F1","first":{"probabilityPct":80,"baseRate":{"referenceClass":"Comparable launches","ratePct":null},"factors":[],"rationale":"Rehearsal evidence"},"revision":null,"finalProbabilityPct":80,"notRevised":true,"uncitedMove":false}],
        "cruxes":null,"skipped":[]
    })).unwrap();
    let full = squad_core::export::forecast::report_text(&report);
    let saved =
        squad_core::export::result::render(&full, ContestKind::Forecast, &Default::default());
    for text in [
        "Comparable offline migrations",
        "25%",
        "Staffing approved",
        "Migration untested",
        "Rollback rehearsed",
        "MAX_RETRIES remains a deliberate authored constant.",
        "Beta supplied a concrete launch rehearsal.",
        "Cited forecasts: @beta",
        "Base rate: Not supplied",
    ] {
        assert!(saved.contains(text), "missing {text}: {saved}");
    }
    assert!(!saved.contains("F1") && !saved.contains("F2"));
}
