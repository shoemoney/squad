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
            prd_staged: false,
            prd_free_roster: false,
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

#[test]
fn scripted_question_uses_only_explicit_task_fields() {
    let setup = ContestSetup {
        contest_id: ContestId::new(),
        kind: ContestKind::Forecast,
        script_version: "forecast-v1".parse().unwrap(),
        participants: vec!["member0".parse().unwrap(), "member1".parse().unwrap()],
        source_event_ids: vec![],
        settings: serde_json::json!({
            "question":"Will the offline marketplace ship?",
            "background":"The human supplied this deadline.",
            "models":{"member0":"PRIVATE_MODEL_BINDING"},
            "prompts":{"system":"PRIVATE_FROZEN_PROMPT"},
            "redactionTokens":["PRIVATE_PERSONA"],
        }),
    };
    let payload = EnvelopePayload::ForecastSetup(setup);
    let question = stored_question(&payload).unwrap();
    assert_eq!(
        question,
        "Will the offline marketplace ship?\n\nBackground:\nThe human supplied this deadline."
    );
    assert!(!question.contains("PRIVATE_"));
    assert!(stored_script_setup(&payload).is_some());
}

#[test]
fn detailed_typed_report_remains_available_when_it_has_no_markdown_body() {
    let data = serde_json::json!({"probabilityPct":55,"resolutionCriteria":"A working release","openRisks":["capacity"]});
    let mut payload = report(data.clone());
    if let EnvelopePayload::ContestArtifact(artifact) = &mut payload {
        artifact.kind = Some(ContestKind::Forecast);
        artifact.artifact_kind = "forecast.report".parse().unwrap();
    }
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&stored_plan(&payload).unwrap()).unwrap(),
        data
    );
}

#[test]
fn attack_provenance_survives_patch_and_prd_ledgers() {
    let (mut source, mut events) = source();
    let id = EventId::new();
    events.insert(id, report(serde_json::json!({
        "findings":[{"finding":{"title":"Capacity", "sourceVectorIds":["v1","v2"]}}],
        "provenance":[{"vectorId":"v1","attacker":"beta"},{"vectorId":"v2","attacker":"alpha"},{"vectorId":"other","attacker":"unrelated"}]
    })));
    source.findings = vec![id];
    for mode in [FollowupMode::Patch, FollowupMode::Prd] {
        source.mode = mode;
        let content = resolve_saved_followup(&source, |id| events.get(&id).cloned()).unwrap();
        let row: serde_json::Value = serde_json::from_str(&content.findings[0]).unwrap();
        assert_eq!(row["detail"]["raisedBy"], "alpha, beta");
        assert!(!content.findings[0].contains("unrelated"));
    }
}

#[test]
fn context_summary_bounds_all_material_and_preserves_valid_ledger_dispositions() {
    let content = FollowupContent {
        question: "Original goal 🦀 ".repeat(500), plan: "Plan paragraph 🦀.\n\n".repeat(3000), final_entries: vec![],
        findings: (0..100).map(|i| serde_json::json!({"id": format!("F{i}"), "status": "accepted", "detail": {"title": format!("Risk {i}")}, "handling": "Verify retained rationale. ".repeat(100)}).to_string()).collect(),
    };
    for budget in [512, 2048, 4096, 8192] {
        let summary = content.context_summary(FollowupMode::Prd, budget);
        assert!(summary.len() <= budget, "{} > {budget}", summary.len());
        assert!(summary.contains("partial coverage"));
        assert!(!summary.contains(&"Verify retained rationale. ".repeat(10)));
    }
    let summary = content.context_summary(FollowupMode::Prd, 8192);
    assert!(summary.contains("accepted"));
    assert!(summary.contains("\"id\":\"F0\""));
}

#[test]
fn smallest_context_summary_retains_a_real_goal_and_plan_for_every_chain_stage() {
    let content = FollowupContent {
        question: "retain-goal-token a bounded offline queue".repeat(20),
        plan: "retain-plan-token authenticate and bound every request".repeat(20),
        final_entries: vec![],
        findings: vec!["Saved evidence remains available".into()],
    };
    for mode in [
        FollowupMode::BlowItUp,
        FollowupMode::Patch,
        FollowupMode::NegativeNancy,
        FollowupMode::Prd,
    ] {
        let summary = content.context_summary(mode, 512);
        assert!(summary.len() <= 512);
        assert!(
            summary.contains("retain-goal-token") && summary.contains("retain-plan-token"),
            "{mode:?}: {summary}"
        );
        assert!(summary.contains("partial coverage"));
    }
}
