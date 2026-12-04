use squad_core::export::result;
use squad_protocol::*;

fn committed(seq: i64, content: EnvelopePayload) -> CommittedEnvelope {
    let envelope = squad_core::router::envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        content,
    );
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
    for kind in [ContestKind::Forecast, ContestKind::Census, ContestKind::Rank] {
        assert_eq!(result::metadata(&events, id, kind, "Topic", false).cost_usd, Some(0.10));
    }
    events.push(committed(3, receipt(id, work, 0.08)));
    // Input order is immaterial; the committed sequence determines the latest receipt.
    events.reverse();
    let meta = result::metadata(&events, id, ContestKind::Rank, "Topic", false);
    assert_eq!(meta.cost_usd, Some(0.08));
    let saved = result::render(include_str!("fixtures/results/rank.healthy.md"), ContestKind::Rank, &meta);
    assert!(saved.contains("- **Cost:** $0.0800"), "{saved}");
}
