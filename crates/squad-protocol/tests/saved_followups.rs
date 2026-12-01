use squad_protocol::*;
use std::collections::BTreeMap;
fn report(data: serde_json::Value) -> EnvelopePayload {
    EnvelopePayload::ContestArtifact(ContestArtifact {
        kind: Some(ContestKind::NegativeNancy),
        round: None,
        actor: None,
        audience: None,
        body: Some(data),
        contest_id: ContestId::new(),
        step_id: StepId::new(),
        artifact_kind: Text::new("negative_nancy.report").unwrap(),
        work_id: None,
        source_refs: vec![],
        data: serde_json::json!({}),
    })
}
fn source() -> (SavedFollowup, BTreeMap<EventId, EnvelopePayload>) {
    let question = EventId::new();
    let plan = EventId::new();
    let mut events = BTreeMap::new();
    events.insert(
        question,
        EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new("@all $tournament ORIGINAL_GOAL").unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: "ORIGINAL_GOAL".into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: Some(ContestId::new()),
        }),
    );
    events.insert(plan,report(serde_json::json!({"finished":{"revisedPlan":format!("CHAMPION {}",vec!["secure";4999].join(" "))}})));
    (
        SavedFollowup {
            mode: FollowupMode::BlowItUp,
            question,
            plan: Some(plan),
            final_entries: vec![],
            findings: vec![],
            participants: vec!["member0".parse().unwrap(), "member1".parse().unwrap()],
            leader: None,
            summary: false,
        },
        events,
    )
}
#[test]
fn references_bypass_no_typed_limit_and_project_only_the_requested_final_material() {
    let (mut source, mut events) = source();
    let other = EventId::new();
    events.insert(
        other,
        report(serde_json::json!({"body":"OTHER_FINAL_ENTRY"})),
    );
    assert!(serde_json::to_vec(&source).unwrap().len() < 1024);
    let content = resolve_saved_followup(&source, |id| events.get(&id).cloned()).unwrap();
    assert_eq!(content.plan.split_whitespace().count(), 5000);
    let material = content.material(source.mode, false);
    assert!(
        material.len() > 32768
            && material.contains("ORIGINAL_GOAL")
            && !material.contains("OTHER_FINAL_ENTRY")
    );
    source.mode = FollowupMode::Forge;
    source.final_entries = vec![source.plan.unwrap(), other];
    let content = resolve_saved_followup(&source, |id| events.get(&id).cloned()).unwrap();
    let material = content.material(source.mode, false);
    assert!(material.contains("OTHER_FINAL_ENTRY"));
    assert_eq!(material.matches("CHAMPION").count(), 1);
    let summary = content.material(source.mode, true);
    assert!(summary.contains("partial coverage"));
    assert!(summary.len() < material.len());
    let raw = format!("@all {}", "x".repeat(32769));
    let failure = parser::parse(&raw, &Default::default(), &Default::default()).unwrap_err();
    assert_eq!(failure.code, ErrorCode::MESSAGE_TOO_LARGE);
}
#[test]
fn reports_include_fixed_surviving_and_accepted_rationales_without_other_history() {
    let (mut source, mut events) = source();
    let finding = EventId::new();
    events.insert(finding,report(serde_json::json!({"findings":[{"finding":"AUTH_RISK"}],"reasons":[{"reasonId":"R1","status":"fixed_by_revision","title":"RELEASE_RISK"},{"reasonId":"R2","status":"new_after_revision","title":"CAPACITY_RISK"}],"revision":{"dispositions":[{"reasonId":"R1","why":"release check added"}]}})));
    source.mode = FollowupMode::Prd;
    source.findings = vec![finding];
    let material = resolve_saved_followup(&source, |id| events.get(&id).cloned())
        .unwrap()
        .material(source.mode, false);
    for marker in [
        "AUTH_RISK",
        "RELEASE_RISK",
        "CAPACITY_RISK",
        "release check added",
        "fixed",
        "surviving",
    ] {
        assert!(material.contains(marker), "{marker}");
    }
    assert!(!material.contains("@all $tournament"));
    events.remove(&finding);
    assert!(
        resolve_saved_followup(&source, |id| events.get(&id).cloned())
            .unwrap_err()
            .contains("unavailable")
    );
}
