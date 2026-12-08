use squad_core::export::result;
use squad_protocol::*;

fn committed(seq: i64, content: EnvelopePayload) -> CommittedEnvelope {
    let envelope =
        squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], content);
    CommittedEnvelope {
        base: envelope.base,
        content: envelope.content,
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: chrono::Utc::now(),
            commit_index: 0,
            commit_size: 1,
        },
    }
}

fn receipt(id: ContestId, work: WorkId, cost: f64) -> EnvelopePayload {
    EnvelopePayload::UsageRecord(UsageRecord {
        provider_metadata: Default::default(),
        work_id: work,
        attempt: 1,
        target: Target::Member("alpha".parse().unwrap()),
        context_id: ContextId("fixture-context".into()),
        provider_request_id: None,
        model: Text::new("vendor/actual-member").unwrap(),
        started_at: chrono::Utc::now(),
        ended_at: None,
        outcome: UsageOutcome::Completed,
        usage: Some(Usage {
            input_tokens: 10,
            output_tokens: 20,
            cost_usd: Some(cost),
        }),
        estimated_cost_usd: None,
        debate_id: None,
        case_id: None,
        contest_id: Some(id),
        response_model: None,
        day: "2026-12-04".into(),
    })
}

#[test]
fn repeated_system_accounting_snapshots_count_once_and_accept_downward_corrections() {
    let id = ContestId::new();
    let work = WorkId::new();
    let mut events = vec![
        committed(1, receipt(id, work, 0.10)),
        committed(2, receipt(id, work, 0.10)),
    ];
    for kind in [
        ContestKind::Forecast,
        ContestKind::Census,
        ContestKind::Rank,
    ] {
        assert_eq!(
            result::metadata(&events, id, kind, "Topic", false).cost_usd,
            Some(0.10)
        );
    }
    events.push(committed(3, receipt(id, work, 0.08)));
    // Input order is immaterial; the committed sequence determines the latest receipt.
    events.reverse();
    let meta = result::metadata(&events, id, ContestKind::Rank, "Topic", false);
    assert_eq!(meta.cost_usd, Some(0.08));
    let saved = result::render(
        include_str!("fixtures/results/rank.healthy.md"),
        ContestKind::Rank,
        &meta,
    );
    assert_eq!(
        saved.matches("- **Recorded charge:** $0.08\n").count(),
        1,
        "{saved}"
    );
    assert!(
        !saved.contains("$0.10") && !saved.contains("$0.20"),
        "{saved}"
    );
}

#[test]
fn system_usage_attributes_the_recorded_judge_and_executed_members() {
    let id = ContestId::new();
    let preflight = ContestPreflight {
        contest_id: id,
        kind: ContestKind::Forecast,
        plan_id: PlanId::new(),
        expires_at: chrono::Utc::now(),
        estimate: DebateEstimate {
            estimated_usd: 0.1,
            reserved_usd: 0.2,
            remaining_usd: 1.0,
            model_calls: 3,
        },
        participants: vec!["alpha".parse().unwrap(), "beta".parse().unwrap()],
        confirmation_required: false,
        warning: None,
        settings: serde_json::json!({}),
    };
    let mut judge = receipt(id, WorkId::new(), 0.02);
    if let EnvelopePayload::UsageRecord(usage) = &mut judge {
        usage.target = Target::Judge;
        usage.model = Text::new("vendor/actual-judge").unwrap();
    }
    let events = vec![
        committed(1, EnvelopePayload::ContestPreflight(preflight)),
        committed(2, receipt(id, WorkId::new(), 0.01)),
        committed(3, judge),
    ];
    let meta = result::metadata(&events, id, ContestKind::Forecast, "Topic", false);
    assert_eq!(meta.judge.as_deref(), Some("vendor/actual-judge"));
    assert_eq!(meta.members, ["alpha"]);
    let saved = result::render(
        include_str!("fixtures/results/forecast.healthy.md"),
        ContestKind::Forecast,
        &meta,
    );
    assert!(
        saved.contains("- **Judge:** vendor/actual-judge"),
        "{saved}"
    );
    assert!(saved.contains("- **Members:** alpha\n"), "{saved}");
    assert!(
        saved.contains("- **Planned members:** alpha, beta\n"),
        "{saved}"
    );
}

#[test]
fn saved_money_distinguishes_recorded_charge_estimate_and_ceiling() {
    let id = ContestId::new();
    let mut estimated = receipt(id, WorkId::new(), 0.2);
    if let EnvelopePayload::UsageRecord(usage) = &mut estimated {
        usage.usage = None;
        usage.estimated_cost_usd = Some(0.2);
    }
    let plan = ContestPreflight {
        contest_id: id,
        kind: ContestKind::Rank,
        plan_id: PlanId::new(),
        expires_at: chrono::Utc::now(),
        estimate: DebateEstimate {
            estimated_usd: 0.3,
            reserved_usd: 0.5,
            remaining_usd: 1.0,
            model_calls: 2,
        },
        participants: vec!["alpha".parse().unwrap()],
        confirmation_required: false,
        warning: None,
        settings: serde_json::json!({}),
    };
    let events = vec![
        committed(1, EnvelopePayload::ContestPreflight(plan)),
        committed(2, receipt(id, WorkId::new(), 0.1)),
        committed(3, estimated),
    ];
    let meta = result::metadata(&events, id, ContestKind::Rank, "Topic", false);
    let saved = result::render(
        include_str!("fixtures/results/rank.healthy.md"),
        ContestKind::Rank,
        &meta,
    );
    for row in [
        "- **Recorded charge:** $0.10",
        "- **Estimate (unreconciled):** $0.20",
        "- **Total (charge + estimate):** $0.30",
        "- **Ceiling (not spent):** $0.50",
    ] {
        assert!(saved.contains(row), "{row}: {saved}");
    }
}

#[test]
fn judge_provenance_distinguishes_requested_binding_and_returned_model() {
    let id = ContestId::new();
    let mut judge = receipt(id, WorkId::new(), 0.02);
    if let EnvelopePayload::UsageRecord(usage) = &mut judge {
        usage.target = Target::Judge;
        usage.model = Text::new("vendor/requested").unwrap();
        usage.response_model = Some(Text::new("vendor/returned").unwrap());
    }
    let events = vec![committed(1, judge)];
    let meta = result::metadata(&events, id, ContestKind::Forecast, "Topic", false);
    assert_eq!(
        meta.judge.as_deref(),
        Some("vendor/returned (requested binding: vendor/requested)")
    );
    let saved = result::render(
        include_str!("fixtures/results/forecast.healthy.md"),
        ContestKind::Forecast,
        &meta,
    );
    assert!(
        saved.contains("- **Judge:** vendor/returned (requested binding: vendor/requested)"),
        "{saved}"
    );
}
