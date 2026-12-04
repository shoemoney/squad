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
    assert!(
        out.find("not externally calibrated").unwrap() < out.find("Pooled probability").unwrap()
    );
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
    let mut report: forecast::ForecastReport = serde_json::from_value(serde_json::json!({"contestId":id,"frame":{"question":"Will it launch?","resolutionCriteria":"Public launch","resolutionDate":"2027-12-31","resolutionSource":"Release notes","voidRule":"Void if cancelled","forecastable":true,"reason":"Observable"},"firstAggregate":pooled,"finalAggregate":pooled,"members":[member("beta","F3",80),member("alpha","F2",20),member("gamma","F1",50)],"cruxes":{"cruxes":[{"text":"Readiness","higherLabels":["F3"],"lowerLabels":["F2"]}],"signposts":[],"sharedAssumptions":["Resource sufficiency is unconfirmed"],"weakEvidence":["No staffing evidence"]},"skipped":[]})).unwrap();
    let rendered = squad_core::export::forecast::report_text(&report);
    assert!(
        rendered.find("No staffing evidence").unwrap()
            < rendered.find("Pooled probability").unwrap()
    );
    assert!(
        rendered
            .find("Resource sufficiency is unconfirmed")
            .unwrap()
            < rendered.find("Pooled probability").unwrap()
    );
    assert!(rendered.contains("higher: F3; lower: F2"));
    assert!(rendered.contains("F3: @beta (initial forecast 80%)."));
    assert!(rendered.contains("F2: @alpha (initial forecast 20%)."));
    report.members[0].revision = Some(serde_json::from_value(serde_json::json!({"probabilityPct":80,"changeReason":"My estimate remains 80%.","citedLabels":[]})).unwrap());
    let warned = squad_core::export::forecast::report_text(&report);
    assert!(
        warned.find("structured estimate remains 80%").unwrap()
            < warned.find("Pooled probability").unwrap()
    );
    assert_eq!(report.members[0].final_probability_pct, 80);
    let saved =
        squad_core::export::result::render(&rendered, ContestKind::Forecast, &Default::default());
    assert!(saved.contains("Forecast reference key"));
    assert!(saved.contains("F3: @beta") && saved.contains("F2: @alpha"));
}

#[test]
fn revision_export_warns_and_retains_original_numeric_prose() {
    let id = ContestId::new();
    let body = serde_json::json!({"probabilityPct":50,"changeReason":"My estimate is 50%.","citedLabels":[]});
    let snapshot = ExportSnapshot {
        events: vec![event(id, "forecast.revise", body.clone(), 1)],
        ..Default::default()
    };
    let out = render(&snapshot, id).unwrap();
    assert!(out.contains("structured estimate remains 50%"));
    assert!(out.contains("My estimate is 50%."));
    assert!(out.find("Revision prose").unwrap() < out.find("My estimate").unwrap());
}
