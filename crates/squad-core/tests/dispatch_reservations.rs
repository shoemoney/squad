mod support;
use squad_protocol::*;
use support::*;

fn accounting_day() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap()
}
async fn fixture(count: usize, max: i64) -> Fixture {
    Fixture::with_accounting_day(count, max, accounting_day()).await
}

async fn priced(max: i64) -> Fixture {
    let f = fixture(2, max).await;
    f.store.call(|db| {
        db.execute(r#"UPDATE catalog SET pricing_json='{"prompt":"0.000001","completion":"0.000002"}'"#, [])?;
        Ok(())
    }).unwrap();
    f
}
fn totals(f: &Fixture) -> (i64, i64, u32) {
    let day = accounting_day().to_string();
    let d = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &day))
        .unwrap();
    (d.spent_micros, d.reserved_micros, d.unknown_calls)
}
async fn try_start(f: &Fixture, id: WorkId) -> RequestResult {
    let submit = f.bus.executor_submit(ExecutorKey::Member(nick("member0")));
    let RequestResult::Internal(InternalResult::Claimed(g)) =
        submit.submit(ExecutorRequest::Claim { work_id: id }).await
    else {
        panic!("claim")
    };
    submit
        .submit(ExecutorRequest::StartAttempt {
            input_tokens: None,
            work_id: id,
            attempt: g.work.attempt,
            fence: g.fence,
        })
        .await
}
#[tokio::test]
async fn cap_refuses_all_permitted_attempts_atomically_before_provider_start() {
    // One call fits, but both permitted attempts do not.
    let f = priced(200_000).await;
    let id = f.send("@member0 refused").await[0];
    assert!(
        matches!(try_start(&f,id).await, RequestResult::Rejected {error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)
    );
    assert_eq!(totals(&f), (0, 0, 0));
    assert_eq!(f.counts().1, 0);
    assert!(f.fake.captured_bodies().await.is_empty());
}
#[tokio::test]
async fn unavailable_prices_refuse_dispatch_and_known_free_prices_are_allowed() {
    let f = priced(20_000_000).await;
    f.store
        .call(|db| {
            db.execute("UPDATE catalog SET pricing_json='{}'", [])?;
            Ok(())
        })
        .unwrap();
    let id = f.send("@member0 unavailable").await[0];
    assert!(
        matches!(try_start(&f,id).await, RequestResult::Rejected {error,..} if error.code==ErrorCode::COST_UNKNOWN)
    );
    assert_eq!(totals(&f), (0, 0, 0));
    assert_eq!(f.counts().1, 0);
    f.store
        .call(|db| {
            db.execute(
                r#"UPDATE catalog SET pricing_json='{"prompt":0,"completion":0}'"#,
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let id = f.send("@member0 free").await[0];
    assert!(matches!(
        try_start(&f, id).await,
        RequestResult::Internal(InternalResult::Started(_))
    ));
}
async fn opus_class(max: i64) -> Fixture {
    let f = fixture(2, max).await;
    f.store.call(|db| {
        db.execute(r#"UPDATE catalog SET context_length=1000000,max_output=128000,pricing_json='{"prompt":"0.000015","completion":"0.000075"}'"#, [])?;
        Ok(())
    }).unwrap();
    f
}
async fn try_start_sized(f: &Fixture, id: WorkId, input_tokens: Option<u64>) -> RequestResult {
    let submit = f.bus.executor_submit(ExecutorKey::Member(nick("member0")));
    let RequestResult::Internal(InternalResult::Claimed(g)) =
        submit.submit(ExecutorRequest::Claim { work_id: id }).await
    else {
        panic!("claim")
    };
    submit
        .submit(ExecutorRequest::StartAttempt {
            work_id: id,
            attempt: g.work.attempt,
            fence: g.fence,
            input_tokens,
        })
        .await
}
#[tokio::test]
async fn reservation_is_sized_from_the_assembled_prompt_not_the_context_window() {
    // An Opus-class model at the default $20 cap: the old worst-case sizing
    // priced a full 1M-token prompt per attempt and refused every call.
    let f = opus_class(20_000_000).await;
    let id = f.send("@member0 sized").await[0];
    assert!(
        matches!(try_start_sized(&f, id, None).await, RequestResult::Rejected {error,..} if error.code==ErrorCode::DAILY_MAX_REACHED),
        "worst-case sizing no longer fits the default cap"
    );
    let f = opus_class(20_000_000).await;
    let id = f.send("@member0 sized").await[0];
    assert!(matches!(
        try_start_sized(&f, id, Some(2_000)).await,
        RequestResult::Internal(InternalResult::Started(_))
    ));
    let (_, reserved, _) = totals(&f);
    // Two permitted attempts of (2,000 prompt tokens + visible ceiling + reasoning budget).
    let per_attempt = reserved / 2;
    eprintln!("reserved for a 2k-token prompt: {reserved} micros ({per_attempt} per attempt)");
    assert!(reserved > 0 && reserved < 1_000_000, "{reserved}");
}
#[tokio::test]
async fn a_larger_prompt_reserves_more_and_is_capped_by_the_context_budget() {
    let f = opus_class(20_000_000).await;
    let a = f.send("@member0 small").await[0];
    try_start_sized(&f, a, Some(1_000)).await;
    let small = totals(&f).1;
    let f = opus_class(20_000_000).await;
    let b = f.send("@member0 big").await[0];
    try_start_sized(&f, b, Some(20_000)).await;
    let big = totals(&f).1;
    assert!(big > small, "{big} > {small}");
    let f = opus_class(20_000_000).await;
    let c = f.send("@member0 absurd").await[0];
    let result = try_start_sized(&f, c, Some(u64::MAX / 4)).await;
    assert!(
        matches!(result, RequestResult::Rejected { .. }),
        "a prompt estimate above the context budget is clamped to the worst case"
    );
}

#[tokio::test]
async fn terminal_failure_releases_only_unused_reserve_and_keeps_missing_id_unknown() {
    for unknown in [false, true] {
        let f = priced(20_000_000).await;
        let id = f.send("@member0 auth failure").await[0];
        let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
        let reserved = totals(&f).1;
        assert!(reserved > 0);
        let submit = f.bus.executor_submit(g.owner.clone());
        let mut record = account(&g, None);
        record.outcome = UsageOutcome::Failed;
        record.usage = None;
        record.provider_request_id = unknown.then(|| "gen-cost-unknown".into());
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: g.fence,
                    epoch: g.epoch,
                    record,
                })
                .await,
            RequestResult::Accepted { .. }
        ));
        let mut error = squad_core::router::error(ErrorCode::PROVIDER_ERROR, "fixture 401");
        error.work_id = Some(id);
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Failed {
                    work_id: id,
                    attempt: g.work.attempt,
                    fence: g.fence,
                    epoch: g.epoch,
                    error,
                    repair: None,
                })
                .await,
            RequestResult::Accepted { .. }
        ));
        assert_eq!(f.status(id), WorkStatus::Failed);
        // A provider ID is a reconciliation handle, not evidence that a
        // missing ID means the started request was free. Release only the
        // unstarted retry share in both cases; preserve this attempt's hold.
        let expected = (0, reserved / 2, 1);
        assert!(expected.1 > 0);
        f.store.call(move |db| {
            let (count, held, unknown_cost): (i64, i64, bool) = db.query_row(
                "SELECT COUNT(*),(SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?1 AND unresolved=1),COUNT(settled_cost_micros)=0 FROM attempts WHERE work_id=?1",
                [id.to_string()], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            assert_eq!(count, 1, "terminal result never buys a second request");
            assert_eq!(held, expected.1);
            assert!(unknown_cost, "neither missing nor known IDs invent a zero receipt");
            let cause: String = db.query_row("SELECT error_json FROM work WHERE work_id=?",[id.to_string()],|r|r.get(0))?;
            let cause: ErrorPayload = serde_json::from_str(&cause)?;
            assert_eq!(cause.code,ErrorCode::PROVIDER_ERROR);
            assert!(cause.provider_message.as_deref().unwrap_or("").contains("fixture 401") || cause.text.as_str().contains("fixture 401"));
            Ok(())
        }).unwrap();
        assert_eq!(
            totals(&f),
            expected,
            "durable terminal reserve: unknown={unknown}"
        );
        let events = f
            .store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        let published = events
            .iter()
            .rev()
            .find_map(|e| match &e.content {
                EnvelopePayload::BudgetState(b) => Some(b),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            published.reserved_usd,
            expected.1 as f64 / 1e6,
            "published terminal reserve: unknown={unknown}"
        );
        assert_eq!(published.unknown_calls, expected.2);
    }
}

// Exercise the documented per-request search contract without a provider call.
async fn bounded_search(max: i64) -> Fixture {
    const SEARCH: &str = "perplexity/sonar-pro-search";
    let mut f = priced(max).await;
    f.store
        .call(|db| {
            db.execute("UPDATE catalog SET slug=?", [SEARCH])?;
            Ok(())
        })
        .unwrap();
    for agent in &mut f.config.agents {
        agent.model = SEARCH.into();
    }
    f.config.judge.model = SEARCH.into();
    let binding = ExecutorBinding {
        model: Text::new(SEARCH).unwrap(),
        effort: ReasoningEffort::Medium,
    };
    let mut bindings: std::collections::BTreeMap<_, _> = f
        .config
        .agents
        .iter()
        .map(|a| (a.nick.to_string(), binding.clone()))
        .collect();
    bindings.insert("judge".into(), binding);
    f.bus = squad_core::bus::InProcessBus::start(
        squad_core::router::Router::new(
            f.store.clone(),
            f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            bindings,
            max,
        )
        .unwrap()
        .with_accounting_day(accounting_day()),
    )
    .unwrap();
    f
}

#[tokio::test]
async fn fixed_fees_reserve_each_attempt_and_missing_search_price_refuses_start() {
    for (pricing, max, expected) in [
        (
            r#"{"prompt":"0","completion":"0","request":"0.002","web_search":"0.018"}"#,
            39_999,
            ErrorCode::DAILY_MAX_REACHED,
        ),
        (
            r#"{"prompt":"0","completion":"0"}"#,
            1_000_000,
            ErrorCode::COST_UNKNOWN,
        ),
        (
            r#"{"prompt":"0","completion":"0","web_search":"bad"}"#,
            1_000_000,
            ErrorCode::COST_UNKNOWN,
        ),
    ] {
        let f = bounded_search(max).await;
        f.store.call(move |db| {
            db.execute("UPDATE catalog SET pricing_json=?,supported_params_json='[\"web_search_options\"]'",[pricing])?;
            Ok(())
        }).unwrap();
        let id = f.send("@member0 search").await[0];
        assert!(
            matches!(try_start(&f,id).await,RequestResult::Rejected{error,..} if error.code==expected)
        );
        assert_eq!(totals(&f), (0, 0, 0));
        assert!(f.fake.captured_bodies().await.is_empty());
    }
    let f = bounded_search(40_000).await;
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0","completion":"0","request":"0.002","web_search":"0.018"}"#],
            )?;
            Ok(())
        })
        .unwrap();
    let id = f.send("@member0 search").await[0];
    assert!(matches!(
        try_start(&f, id).await,
        RequestResult::Internal(InternalResult::Started(_))
    ));
    assert_eq!(totals(&f), (0, 40_000, 1));
}
