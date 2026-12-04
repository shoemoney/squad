use squad_protocol::*;
use std::collections::BTreeMap;

#[test]
fn restored_human_request_round_trips_recorded_answers_through_tagged_envelopes() {
    let pending = parser::PendingHuman {
        contest_id: ContestId::new(),
        kind: ContestKind::BassAckwardsPrd,
        state_version: 7,
        step_id: StepId::new(),
        prompt: "Review the saved PRD".into(),
        items: vec!["Operations".into()],
        choices: vec![vec!["Keep".into()]],
        outcome_labels: vec!["Confirmed".into()],
        answers: BTreeMap::from([(1, "Keep the saved operations deployment note".into())]),
    };
    let payload = EnvelopePayload::ContestHumanRequested(ContestHumanRequested { pending });
    let wire = serde_json::to_value(&payload).unwrap();
    let replay: EnvelopePayload = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(replay, payload);
    assert_eq!(
        serde_json::to_value(replay).unwrap(),
        wire,
        "valid wire representation must remain unchanged"
    );
    let mut malformed = wire;
    malformed["payload"]["pending"]["answers"] =
        serde_json::json!({"not-a-number":"not a valid answer index"});
    assert!(serde_json::from_value::<EnvelopePayload>(malformed).is_err());
}
