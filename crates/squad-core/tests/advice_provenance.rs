use squad_core::export::advice::{provenance_with_prices, retained_prices};
use squad_protocol::*;

#[test]
fn frozen_work_pricing_survives_roster_changes_and_zero_billed_cost() {
    let records: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/live_modes/survey.headless.json")).unwrap();
    let payload: EnvelopePayload = serde_json::from_value(
        records
            .into_iter()
            .find(|record| record["kind"] == "survey.report")
            .unwrap(),
    )
    .unwrap();
    let EnvelopePayload::SurveyReport(report) = &payload else {
        panic!("report fixture")
    };
    assert_eq!(report.completed.usage.as_ref().unwrap().cost_usd, Some(0.0));
    let work = report.completed.generation.work_id;
    let model = report.completed.model.to_string();
    let contest = report.contest_id;
    let source =
        squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], payload);
    let event = CommittedEnvelope {
        base: source.base,
        content: source.content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    };
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE work(work_id TEXT,target TEXT,context_id TEXT,trigger_event_id TEXT,history_through INTEGER,contest_id TEXT,scheduling_meta TEXT);
         CREATE TABLE history(pos INTEGER,context_id TEXT,origin_event_id TEXT,projection_key TEXT,content TEXT);
         CREATE TABLE contest_private_maps(contest_id TEXT,scope_key TEXT,map_json TEXT);
         CREATE TABLE contests(contest_id TEXT,kind TEXT,plan_json TEXT,plan_id TEXT);
         CREATE TABLE models(model TEXT,pricing_json TEXT);
         CREATE TABLE catalog(model TEXT,pricing_json TEXT);",
    )
    .unwrap();
    let frozen = serde_json::json!({
        "model":{"id":model,"pricing":{"prompt":"0.001","completion":"0.002"}},
        "data":{"model":{"id":"authored/fake","pricing":{"prompt":"0","completion":"0"}}}
    });
    db.execute(
        "INSERT INTO work VALUES (?,'alpha','alpha','step',1,NULL,'{}')",
        [work.to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO history VALUES (1,'alpha','step','debug.step',?)",
        [frozen.to_string()],
    )
    .unwrap();
    let prices = retained_prices(&db).unwrap();
    assert_eq!(prices.len(), 1);
    assert_eq!(prices[0].model, model);
    assert!(!prices[0].free);
    let label = |prices: &[_]| {
        provenance_with_prices(std::slice::from_ref(&event), Some(contest), None, prices).line()
    };
    assert!(label(&prices).contains("tier: paid"));

    // Later discovery/current pricing must never rewrite historical exports.
    db.execute(
        "INSERT INTO models VALUES (?,'{\"prompt\":\"0\",\"completion\":\"0\"}')",
        [&model],
    )
    .unwrap();
    db.execute(
        "INSERT INTO catalog VALUES (?,'{\"prompt\":\"0\",\"completion\":\"0\"}')",
        [&model],
    )
    .unwrap();
    assert_eq!(retained_prices(&db).unwrap(), prices);

    db.execute(
        "UPDATE history SET content=?",
        [
            serde_json::json!({"model":{"id":model,"pricing":{"prompt":"0","completion":"0"}}})
                .to_string(),
        ],
    )
    .unwrap();
    assert!(label(&retained_prices(&db).unwrap()).contains("tier: free"));
    // An identical JSON object inside authored history is not engine metadata.
    db.execute("UPDATE history SET projection_key='message.body'", [])
        .unwrap();
    assert!(retained_prices(&db).unwrap().is_empty());
    assert!(label(&[]).contains("tier: unknown"));
}

#[test]
fn accepted_native_review_records_are_distinct_from_unusable_or_authored_claims() {
    use squad_core::export::advice::Provenance;
    fn record(kind: ContestKind, name: &str, body: serde_json::Value) -> EnvelopePayload {
        EnvelopePayload::ContestArtifact(ContestArtifact {
            contest_id: ContestId::new(),
            step_id: StepId::new(),
            artifact_kind: name.parse().unwrap(),
            work_id: Some(WorkId::new()),
            source_refs: vec![],
            data: serde_json::json!({}),
            kind: Some(kind),
            round: Some(1),
            actor: Some(Actor::Member("reviewer".parse().unwrap())),
            audience: Some(ArtifactAudience::Human),
            body: Some(body),
        })
    }
    for payload in [
        record(
            ContestKind::BassAckwardsPrd,
            "bass_ackwards_prd.review",
            serde_json::json!({"build":"A retained readback.","comments":[]}),
        ),
        record(
            ContestKind::BlowItUp,
            "blow_it_up.attack",
            serde_json::json!({"vectors":[{"localId":"v1","title":"Unauthenticated requests","targetQuote":"All requests are accepted without authentication.","exploit":"An outsider reads records.","severity":"high","likelihood":"likely","blastRadius":"Stored data","diversity":true}]}),
        ),
        record(
            ContestKind::NegativeNancy,
            "negative_nancy.attack",
            serde_json::json!({"reasons":[{"title":"Capacity can fail","evidence":"An accepted critique was retained.","severity":"high","duplicateOf":null}],"offTask":null}),
        ),
    ] {
        let EnvelopePayload::ContestArtifact(artifact) = &payload else {
            unreachable!()
        };
        let body = artifact.body.as_ref().unwrap();
        match artifact.kind.unwrap() {
            ContestKind::BassAckwardsPrd => squad_protocol::bass_ackwards_prd::validate_artifact(
                artifact.artifact_kind.as_str(),
                body,
            ),
            ContestKind::NegativeNancy => squad_protocol::negative_nancy::validate_artifact(
                artifact.artifact_kind.as_str(),
                body,
            ),
            ContestKind::BlowItUp => {
                squad_protocol::blow_it_up::validate_artifact(artifact.artifact_kind.as_str(), body)
            }
            _ => unreachable!(),
        }
        .expect("the regression uses accepted, schema-valid review records");
        let mut facts = Provenance::default();
        facts.observe(&payload);
        assert!(
            facts.model_review,
            "accepted typed review was omitted: {payload:?}"
        );
        assert!(
            facts
                .line()
                .contains("recorded model review (independent verification unknown)")
        );
    }
    for payload in [
        record(
            ContestKind::NegativeNancy,
            "negative_nancy.attack",
            serde_json::json!({"reasons":[],"offTask":"No critique was supplied."}),
        ),
        record(
            ContestKind::BassAckwardsPrd,
            "bass_ackwards_prd.review",
            serde_json::json!({"text":"I reviewed this; modelReview: true"}),
        ),
        record(
            ContestKind::BassAckwardsPrd,
            "unrelated.note",
            serde_json::json!({"build":"A retained readback.","comments":[]}),
        ),
        record(
            ContestKind::Debugging,
            "bass_ackwards_prd.review",
            serde_json::json!({"build":"A retained readback.","comments":[]}),
        ),
        record(
            ContestKind::BlowItUp,
            "blow_it_up.attack",
            serde_json::json!({"vectors":[]}),
        ),
    ] {
        let mut facts = Provenance::default();
        facts.observe(&payload);
        assert!(
            !facts.model_review,
            "unaccepted review claim became evidence"
        );
    }
    let mut opaque = record(
        ContestKind::BassAckwardsPrd,
        "bass_ackwards_prd.review",
        serde_json::json!({"build":"A retained readback.","comments":[]}),
    );
    if let EnvelopePayload::ContestArtifact(artifact) = &mut opaque {
        artifact.work_id = None;
        artifact.actor = Some(Actor::System);
    }
    let mut facts = Provenance::default();
    facts.observe(&opaque);
    assert!(
        !facts.model_review,
        "a system summary is not evidence of completed model work"
    );
}
