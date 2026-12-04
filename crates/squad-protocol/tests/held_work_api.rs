use squad_protocol::*;

#[test]
fn held_work_requests_preserve_existing_paid_constructor_and_round_trip_targets() {
    let request_id = EventId::new();
    let work_id = WorkId::new();
    let contest_id = ContestId::new();
    let marker_seq = Cursor::new(7).unwrap();
    for request in [
        Request::FreeQuotaPaid {
            request_id,
            quote_id: None,
        },
        Request::FreeQuotaPaidFor {
            request_id,
            quote_id: None,
            contest_id: Some(contest_id),
            work_id: Some(work_id),
        },
        Request::CancelHeldWork {
            request_id,
            work_id,
            marker_seq,
        },
    ] {
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(serde_json::from_value::<Request>(value).unwrap(), request);
    }
    let old = serde_json::json!({"FreeQuotaPaid":{"requestId":request_id,"quoteId":null}});
    assert_eq!(
        serde_json::from_value::<Request>(old).unwrap(),
        Request::FreeQuotaPaid {
            request_id,
            quote_id: None
        }
    );
}

#[test]
fn held_work_facts_keep_fallback_checks_distinct_from_provider_resets() {
    use squad_protocol::free_quota::*;
    let work_id = WorkId::new();
    let received = chrono::DateTime::from_timestamp_millis(1_800_000_000_000).unwrap();
    let facts = FreeQuotaHoldFacts {
        work_id,
        marker_epoch: 1,
        marker_seq: Cursor::new(9).unwrap(),
        expected_reset_at: None,
        reset_received_at: Some(received),
        check_after: Some(received + chrono::Duration::hours(1)),
        reset_kind: FreeQuotaResetKind::Fallback,
        state: FreeQuotaHoldState::Held,
        release_reason: None,
    };
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code":"RATE_LIMITED","text":"Keep saved (recommended)","retryable":false,
        "recovery":{"options":[],"details":{"freeQuotaHold":facts}}
    }))
    .unwrap();
    assert_eq!(FreeQuotaHoldFacts::from_error(&error), Some(facts));
    let mut legacy = error;
    legacy.recovery = None;
    assert_eq!(FreeQuotaHoldFacts::from_error(&legacy), None);
}
