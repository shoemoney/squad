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
#[tokio::test]
async fn success_settles_once_and_releases_unused_retry() {
    let f = priced(20_000_000).await;
    let id = f.send("@member0 paid").await[0];
    let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let reserved = totals(&f).1;
    assert!(reserved > 0);
    let submit = f.bus.executor_submit(g.owner.clone());
    // Duplicate starts must not create more reservations or unknown calls.
    for _ in 0..2 {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::StartAttempt {
                    input_tokens: None,
                    work_id: id,
                    attempt: g.work.attempt,
                    fence: g.fence
                })
                .await,
            RequestResult::Internal(InternalResult::Started(_))
        ));
        assert_eq!(totals(&f), (0, reserved, 1));
    }
    for _ in 0..3 {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: g.fence,
                    epoch: g.epoch,
                    record: account(&g, Some(0.000045))
                })
                .await,
            RequestResult::Accepted { .. }
        ));
        assert_eq!(totals(&f), (45, reserved / 2, 0));
    }
    assert!(matches!(
        submit.submit(reply(&g)).await,
        RequestResult::Accepted { .. }
    ));
    assert_eq!(totals(&f), (45, 0, 0));
}
#[tokio::test]
async fn failure_stop_and_restart_release_only_unused_calls() {
    for action in ["failure", "stop", "restart"] {
        let f = priced(20_000_000).await;
        let id = f.send("@member0 pending").await[0];
        let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
        let reserved = totals(&f).1;
        let submit = f.bus.executor_submit(g.owner.clone());
        match action {
            "failure" => {
                let failure = ErrorPayload {
                    code: ErrorCode::PROVIDER_ERROR,
                    text: Text::new("fixture failure").unwrap(),
                    work_id: Some(id),
                    debate_id: None,
                    case_id: None,
                    contest_id: None,
                    related_event_id: None,
                    earliest_cursor: None,
                    retry_action: None,
                    retryable: false,
                    provider_status: None,
                    recovery: None,
                    provider_message: None,
                };
                assert!(matches!(
                    submit
                        .submit(ExecutorRequest::Failed {
                            work_id: id,
                            attempt: g.work.attempt,
                            fence: g.fence,
                            epoch: g.epoch,
                            error: failure,
                            repair: None
                        })
                        .await,
                    RequestResult::Accepted { .. }
                ));
            }
            "stop" => {
                f.bus
                    .send(Request::Stop {
                        request_id: EventId::new(),
                        target: None,
                    })
                    .await;
            }
            _ => {
                squad_core::router::recovery::recover_on_open(&f.store).unwrap();
            }
        }
        assert_eq!(totals(&f), (0, reserved / 2, 1), "{action}");
        // The started unknown share remains payable even after fencing/recovery.
        let mut billed = account(&g, Some(0.000045));
        billed.outcome = if action == "stop" {
            UsageOutcome::Cancelled
        } else {
            UsageOutcome::Failed
        };
        for _ in 0..2 {
            assert!(matches!(
                submit
                    .submit(ExecutorRequest::Account {
                        fence: g.fence,
                        epoch: g.epoch,
                        record: billed.clone()
                    })
                    .await,
                RequestResult::Accepted { .. }
            ));
        }
        assert_eq!(totals(&f), (45, 0, 0), "{action}");
    }
}

#[tokio::test]
async fn competing_dispatches_cannot_spend_the_same_daily_capacity() {
    let f = priced(400_000).await;
    let ids = f.send("@all competing calls").await;
    let mut grants = Vec::new();
    for (id, member) in ids.into_iter().zip(["member0", "member1"]) {
        let submit = f.bus.executor_submit(ExecutorKey::Member(nick(member)));
        let RequestResult::Internal(InternalResult::Claimed(g)) =
            submit.submit(ExecutorRequest::Claim { work_id: id }).await
        else {
            panic!("claim")
        };
        grants.push((submit, g));
    }
    let start = |(submit, g): &(std::sync::Arc<dyn ExecutorSubmit>, ExecutionGrant)| {
        let submit = submit.clone();
        let g = g.clone();
        async move {
            submit
                .submit(ExecutorRequest::StartAttempt {
                    input_tokens: None,
                    work_id: g.work.work_id,
                    attempt: g.work.attempt,
                    fence: g.fence,
                })
                .await
        }
    };
    let (a, b) = tokio::join!(start(&grants[0]), start(&grants[1]));
    let results = [a, b];
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, RequestResult::Internal(InternalResult::Started(_))))
            .count(),
        1
    );
    assert_eq!(results.iter().filter(|r| matches!(r,RequestResult::Rejected {error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)).count(),1);
    assert_eq!(f.counts().1, 1);
    assert!(totals(&f).1 <= 400_000);
}

#[tokio::test]
async fn rollover_moves_only_unused_capacity_and_preserves_unknown_started_share() {
    let f = priced(20_000_000).await;
    let id = f.send("@member0 rollover").await[0];
    let mut g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let unit = totals(&f).1 / 2;
    let today = accounting_day().to_string();
    let tomorrow = (accounting_day() + chrono::Duration::days(1)).to_string();
    g.work.attempt = 2;
    let next = tomorrow.clone();
    f.store
        .call(move |db| {
            squad_store::accounting::start_priced(
                db,
                &g,
                chrono::Utc::now(),
                &next,
                None,
                20_000_000,
            )
        })
        .unwrap();
    let a = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &today))
        .unwrap();
    let b = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &tomorrow))
        .unwrap();
    assert_eq!((a.reserved_micros, a.unknown_calls), (unit, 1));
    assert_eq!((b.reserved_micros, b.unknown_calls), (unit, 1));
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

async fn settle(
    f: &Fixture,
    outcome: UsageOutcome,
    id: WorkId,
    generation: Option<&str>,
) -> (i64, i64, u32) {
    let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let reserved = totals(f).1;
    assert!(reserved > 0);
    let mut record = account(&g, None);
    record.usage = None;
    record.outcome = outcome;
    record.provider_request_id = generation.map(str::to_owned);
    let submit = f.bus.executor_submit(g.owner.clone());
    for _ in 0..2 {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: g.fence,
                    epoch: g.epoch,
                    record: record.clone()
                })
                .await,
            RequestResult::Accepted { .. }
        ));
    }
    let (spent, left, unknown) = totals(f);
    assert_eq!(spent, 0);
    assert!(left <= reserved);
    (spent, reserved - left, unknown)
}
#[tokio::test]
async fn started_calls_without_generation_id_keep_unknown_charge_until_resolved() {
    // A missing generation ID is not proof that a started request was unsent or
    // free. Keep its possible charge even when the local stream failed/stopped.
    for outcome in [UsageOutcome::Failed, UsageOutcome::Cancelled] {
        let f = priced(20_000_000).await;
        let id = f.send("@member0 started without a receipt").await[0];
        let (_, _, unknown) = settle(&f, outcome, id, None).await;
        let held = totals(&f).1;
        assert!(
            held > 0,
            "a started missing-ID call keeps a positive possible-charge hold"
        );
        assert_eq!(
            unknown, 1,
            "no receipt means one unresolved call, not a known zero"
        );
        assert_eq!(
            f.counts().1,
            1,
            "accounting replay cannot create another provider attempt"
        );
        assert!(
            f.fake.captured_bodies().await.is_empty(),
            "this accounting fixture makes no real request"
        );
        assert!(matches!(
            f.bus
                .send(Request::Stop {
                    request_id: EventId::new(),
                    target: None
                })
                .await,
            RequestResult::Accepted { .. }
        ));
        assert!(
            totals(&f).1 > 0,
            "explicit Stop cannot forgive the already-started unknown charge"
        );
        assert_eq!(totals(&f).2, 1);
    }
}
#[tokio::test]
async fn calls_with_a_generation_id_stay_reserved_until_the_cost_is_known() {
    for outcome in [UsageOutcome::Failed, UsageOutcome::Cancelled] {
        let f = priced(20_000_000).await;
        let id = f.send("@member0 billed maybe").await[0];
        let (_, released, unknown) = settle(&f, outcome, id, Some("gen-1")).await;
        assert_eq!(released, 0, "a failed cost lookup keeps the share reserved");
        assert_eq!(unknown, 1);
    }
}
#[tokio::test]
async fn unfinished_calls_are_not_released_by_a_pending_snapshot() {
    let f = priced(20_000_000).await;
    let id = f.send("@member0 in flight").await[0];
    let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let reserved = totals(&f).1;
    let mut record = account(&g, None);
    record.usage = None;
    record.outcome = UsageOutcome::Unknown;
    record.ended_at = None;
    f.bus
        .executor_submit(g.owner.clone())
        .submit(ExecutorRequest::Account {
            fence: g.fence,
            epoch: g.epoch,
            record,
        })
        .await;
    assert_eq!(totals(&f), (0, reserved, 1));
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

#[tokio::test]
async fn ordinary_text_dispatch_ignores_optional_search_prices_and_reserves_request_fee() {
    let f = priced(50_000_000).await;
    f.store.call(|db| {
        db.execute("UPDATE catalog SET pricing_json=?, supported_params_json='[\"web_search_options\"]'", [r#"{"prompt":"0","completion":"0","request":"0.002","web_search":"0.01","image":"0.02","audio":"0.03"}"#])?;
        Ok(())
    }).unwrap();
    let id = f.send("@member0 text").await[0];
    assert!(matches!(
        try_start(&f, id).await,
        RequestResult::Internal(InternalResult::Started(_))
    ));
    assert_eq!(totals(&f), (0, 4_000, 1));
}

#[tokio::test]
async fn unexpected_search_charge_is_published_and_blocks_the_next_call_at_cap() {
    let f = priced(50_000).await;
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0","completion":"0","request":"0.002","web_search":"0.01"}"#],
            )?;
            Ok(())
        })
        .unwrap();
    let id = f.send("@member0 text").await[0];
    let g = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    assert_eq!(totals(&f), (0, 4_000, 1));
    let submit = f.bus.executor_submit(g.owner.clone());
    // The provider reports its full total, including an unexpected search fee.
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: g.fence,
                epoch: g.epoch,
                record: account(&g, Some(0.049))
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    assert!(matches!(
        submit.submit(reply(&g)).await,
        RequestResult::Accepted { .. }
    ));
    assert_eq!(totals(&f), (49_000, 0, 0));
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
    assert_eq!(published.spent_usd, 0.049);
    let next = f.send("@member0 next").await[0];
    assert!(
        matches!(try_start(&f,next).await, RequestResult::Rejected {error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)
    );
    assert_eq!(totals(&f), (49_000, 0, 0));
}
