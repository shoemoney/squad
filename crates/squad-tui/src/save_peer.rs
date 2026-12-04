//! Saved costs count attempt identities using the ledger's per-attempt rounding.
use squad_protocol::*;
pub(super) fn cost(events: &[CommittedEnvelope], id: ContestId) -> Option<f64> {
    let mut costs = std::collections::BTreeMap::new();
    for event in events {
        if let EnvelopePayload::UsageRecord(u) = &event.content
            && u.contest_id == Some(id)
            && let Some(cost) = u.usage.as_ref().and_then(|u| u.cost_usd)
            && cost.is_finite()
            && cost >= 0.0
            && cost * 1_000_000.0 < i64::MAX as f64
        {
            costs.insert((u.work_id, u.attempt), (cost * 1_000_000.0).round() as i64);
        }
    }
    if costs.is_empty() {
        return None;
    }
    costs
        .values()
        .try_fold(0i64, |total, cost| total.checked_add(*cost))
        .map(|micros| micros as f64 / 1_000_000.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updates_to_one_attempt_are_counted_once() {
        let id = ContestId::new();
        let work = WorkId::new();
        let make = |cost: f64| {
            let payload = EnvelopePayload::UsageRecord(UsageRecord {
                work_id: work,
                attempt: 1,
                target: Target::Judge,
                context_id: ContextId("judge:test".into()),
                provider_request_id: None,
                provider_metadata: Default::default(),
                model: Text::new("fixture/voter").unwrap(),
                started_at: std::time::SystemTime::now().into(),
                ended_at: None,
                outcome: UsageOutcome::Completed,
                usage: Some(Usage {
                    input_tokens: 1,
                    output_tokens: 1,
                    cost_usd: Some(cost),
                }),
                estimated_cost_usd: Some(cost),
                debate_id: None,
                case_id: None,
                contest_id: Some(id),
                response_model: None,
                day: "2026-11-29".into(),
            });
            CommittedEnvelope {
                base: EnvelopeBase {
                    version: 1,
                    id: EventId::new(),
                    room_id: MainRoom::Main,
                    correlation_id: EventId::new(),
                    causation_id: None,
                    sender: Actor::System,
                    recipients: vec![Recipient::Me],
                    created_at: std::time::SystemTime::now().into(),
                },
                content: payload,
                commit: CommitFields {
                    seq: Cursor::new(1).unwrap(),
                    accepted_at: std::time::SystemTime::now().into(),
                    commit_index: 0,
                    commit_size: 1,
                },
            }
        };
        assert_eq!(cost(&[make(0.2), make(0.1), make(0.1)], id), Some(0.1));
        let mut other = make(0.2);
        if let EnvelopePayload::UsageRecord(record) = &mut other.content {
            record.attempt = 2;
        }
        assert_eq!(cost(&[make(0.1), make(0.1), other], id), Some(0.3));
        let mut unknown = make(10.0);
        if let EnvelopePayload::UsageRecord(record) = &mut unknown.content {
            record.usage = None;
            record.estimated_cost_usd = Some(999.0);
        }
        assert_eq!(cost(&[make(0.1), unknown], id), Some(0.1));
        // Recorded receipt updates can differ below the ledger's micro-dollar unit.
        assert_eq!(
            cost(&[make(0.0106269), make(0.0106269)], id),
            Some(0.010627)
        );
    }
}
