#[path = "support/recovery_precision_fixture.rs"]
mod fixture;
use squad_protocol::*;

fn assert_recovery(mode: FollowupMode) {
    let (mut router, mut source, _root) = fixture::fixture(2_000_000, 4, 1, false);
    source.mode = mode;
    let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("quote missing")
    };
    assert!(
        estimate.reserved_usd > 0.000001 && estimate.reserved_usd < 0.01,
        "{estimate:?}"
    );
    assert_eq!(estimate.remaining_usd, 0.000001);
    let RequestResult::Rejected { error, .. } = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("one microdollar must refuse")
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    let estimate = fixture::recovery_quote(&error);
    assert!(
        estimate.reserved_usd > 0.000001 && estimate.reserved_usd < 0.01,
        "{estimate:?}"
    );
    assert_eq!(estimate.remaining_usd, 0.000001);
    let prices = fixture::money_tokens(error.text.as_str());
    fixture::assert_up_price(prices[0], estimate.reserved_usd);
    assert_eq!(
        prices[1], "$0.000001",
        "remaining one microdollar stays visible: {error:?}"
    );
    assert!(
        error
            .text
            .as_str()
            .contains(squad_store::accounting::SESSION_LIMIT_SCOPE),
        "{error:?}"
    );
    assert!(
        error
            .text
            .as_str()
            .to_ascii_lowercase()
            .contains("session limit")
    );
    let decision = error.recovery.unwrap();
    assert_eq!(decision.options.iter().filter(|o| o.selected).count(), 1);
    assert!(
        decision
            .options
            .iter()
            .any(|o| o.action == RecoveryAction::Cancel)
    );
    let raise = decision
        .options
        .iter()
        .find(|o| o.action == RecoveryAction::RaiseLimit)
        .unwrap();
    let raised: i64 = raise.draft.as_ref().unwrap().parse().unwrap();
    fixture::assert_raised_limit(&raise.label, raised);
    assert!(raise.label.contains("session limit"));
    for option in decision
        .options
        .iter()
        .filter(|o| o.action == RecoveryAction::Submit)
    {
        let candidate: SavedFollowup =
            serde_json::from_str(option.draft.as_ref().unwrap()).unwrap();
        assert_eq!(candidate.question, source.question);
        assert_eq!(candidate.plan, source.plan);
        assert_eq!(candidate.mode, source.mode);
        assert!(
            candidate
                .participants
                .iter()
                .all(|nick| source.participants.contains(nick))
        );
        if let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = router
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source: candidate,
                },
                None,
            )
            .unwrap()
            .result
        {
            let prices = fixture::money_tokens(&option.label);
            fixture::assert_up_price(prices[0], estimate.reserved_usd);
        }
    }
    fixture::assert_no_provider_calls(&router);
}
#[test]
fn followup_recovery_uses_authoritative_microdollars_and_session_scope() {
    assert_recovery(FollowupMode::NegativeNancy);
}
#[test]
fn prd_recovery_uses_authoritative_microdollars_and_session_scope() {
    assert_recovery(FollowupMode::Prd);
}

#[test]
fn affordable_followup_alternative_label_preserves_the_checked_quote() {
    let mut observed = Vec::new();
    for limit in [
        25, 50, 100, 150, 200, 300, 400, 500, 750, 1_000, 2_000, 3_000, 5_000,
    ] {
        let (mut router, mut source, _root) = fixture::fixture(2_000_000, 4, limit, false);
        // One costly seat makes a checked cheaper paid subset possible while
        // preserving the original roster's actual admission refusal.
        router.store.call(|db| {
            db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.00000001\",\"completion\":\"0.00000001\"}' WHERE slug='fixture/member3'", [])?;
            Ok(())
        }).unwrap();
        source.mode = FollowupMode::NegativeNancy;
        let result = router
            .process(
                Request::FollowupStart {
                    request_id: EventId::new(),
                    source: source.clone(),
                },
                None,
            )
            .unwrap()
            .result;
        let RequestResult::Rejected { error, .. } = &result else {
            observed.push(format!("limit {limit}: {result:?}"));
            continue;
        };
        let recovery = error.recovery.as_ref().expect("recovery");
        let Some(alternative) = recovery
            .options
            .iter()
            .find(|o| o.action == RecoveryAction::Submit)
        else {
            observed.push(format!("limit {limit}: {result:?}"));
            continue;
        };
        assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED, "{result:?}");
        assert!(!alternative.selected);
        let selected = recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].action, RecoveryAction::Cancel);
        let candidate: SavedFollowup =
            serde_json::from_str(alternative.draft.as_ref().unwrap()).unwrap();
        assert!(candidate.participants.len() < 4);
        assert_eq!(candidate.question, source.question);
        assert_eq!(candidate.plan, source.plan);
        assert_eq!(candidate.mode, source.mode);
        assert!(
            candidate
                .participants
                .iter()
                .all(|nick| source.participants.contains(nick))
        );
        let quote = router
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source: candidate,
                },
                None,
            )
            .unwrap()
            .result;
        let RequestResult::Internal(InternalResult::FollowupQuote { estimate, .. }) = quote else {
            panic!("alternative quote missing: {quote:?}")
        };
        assert!(estimate.reserved_usd <= estimate.remaining_usd);
        let prices = fixture::money_tokens(&alternative.label);
        fixture::assert_up_price(prices[0], estimate.reserved_usd);
        fixture::assert_no_provider_calls(&router);
        return;
    }
    panic!("no affordable checked subset fixture: {observed:#?}");
}
