mod support;
use squad_protocol::*;
use support::*;

fn accounting_day() -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap()
}
async fn fixture(count: usize, max: i64) -> Fixture {
    Fixture::with_accounting_day(count, max, accounting_day()).await
}

#[tokio::test]
async fn atomic_pending_to_actual_and_corrections_are_idempotent_after_cancel_and_clear() {
    let f = fixture(2, 20_000_000).await;
    let id = f.send("@member0 paid call").await[0];
    f.store
        .call(move |db| {
            squad_store::accounting::reserve(
                db,
                "reservation",
                Some(id),
                &accounting_day().to_string(),
                100,
                20_000_000,
            )
        })
        .unwrap();
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    let send = |record| ExecutorRequest::Account {
        fence: grant.fence,
        epoch: grant.epoch,
        record,
    };
    let unknown = account(&grant, None);
    assert!(matches!(
        submit.submit(send(unknown)).await,
        RequestResult::Accepted { .. }
    ));
    let day = accounting_day().to_string();
    let read_day = |day: String| {
        f.store
            .call(move |db| squad_store::accounting::daily(db, &day))
            .unwrap()
    };
    let pending = read_day(day.clone());
    assert_eq!(
        (
            pending.spent_micros,
            pending.reserved_micros,
            pending.unknown_calls
        ),
        (0, 100, 1)
    );
    f.bus
        .send(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    let known = account(&grant, Some(0.000045));
    for _ in 0..3 {
        assert!(matches!(
            submit.submit(send(known.clone())).await,
            RequestResult::Accepted { .. }
        ));
    }
    let actual = read_day(day.clone());
    assert_eq!(
        (
            actual.spent_micros,
            actual.reserved_micros,
            actual.unknown_calls
        ),
        (45, 0, 0)
    );
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    for event in events.iter().filter(|e| matches!(&e.content, EnvelopePayload::UsageRecord(r) if r.usage.as_ref().is_some_and(|u|u.cost_usd.is_some()))) {
        assert_eq!(event.commit.commit_size,2);
        let budget = events.iter().find(|e| e.commit.seq.get() == event.commit.seq.get()+1).unwrap();
        assert!(matches!(&budget.content,EnvelopePayload::BudgetState(b) if b.spent_usd == 0.000045));
    }
    f.bus
        .send(Request::Clear {
            request_id: EventId::new(),
        })
        .await;
    let correction = account(&grant, Some(0.000060));
    for _ in 0..2 {
        assert!(matches!(
            submit.submit(send(correction.clone())).await,
            RequestResult::Accepted { .. }
        ));
    }
    assert_eq!(read_day(day).spent_micros, 60);
    let wrong_owner = f.bus.executor_submit(ExecutorKey::Member(nick("member1")));
    assert!(matches!(
        wrong_owner.submit(send(correction.clone())).await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.counts().2, 60);
}

#[tokio::test]
async fn wrong_epoch_invalid_cost_and_missing_start_cannot_mutate_ledger() {
    let f = fixture(2, 20_000_000).await;
    let id = f.send("@member0 paid call").await[0];
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    let mut record = account(&grant, Some(0.000045));
    for epoch in [0, 99] {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch,
                    record: record.clone()
                })
                .await,
            RequestResult::Rejected { .. }
        ));
    }
    record.usage.as_mut().unwrap().cost_usd = Some(-1.0);
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record
            })
            .await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.counts(), (0, 1, 0));
    assert_eq!(
        f.store
            .call(|db| Ok(db.query_row(
                "SELECT COUNT(*) FROM events WHERE kind='usage.record'",
                [],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn local_day_rollover_shared_totals_and_raised_limit_use_the_configured_message() {
    let mut f = fixture(2, 20_000_000).await;
    f.use_paid_prices();
    let id = f.send("@member0 rollover").await[0];
    let old_day = (accounting_day() - chrono::Duration::days(1)).to_string();
    let old = old_day.clone();
    f.store
        .call(move |db| {
            squad_store::accounting::reserve(db, "rollover", Some(id), &old, 100, 20_000_000)
        })
        .unwrap();
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(20.0))
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    assert!(matches!(
        submit.submit(reply(&grant)).await,
        RequestResult::Accepted { .. }
    ));
    assert_eq!(
        f.store
            .call(move |db| squad_store::accounting::daily(db, &old_day))
            .unwrap()
            .reserved_micros,
        0
    );
    let refused = f.send("@member1 limit").await[0];
    let submit = f.bus.executor_submit(ExecutorKey::Member(nick("member1")));
    let RequestResult::Internal(InternalResult::Claimed(claim)) = submit
        .submit(ExecutorRequest::Claim { work_id: refused })
        .await
    else {
        panic!("claim")
    };
    let RequestResult::Rejected { error, .. } = submit
        .submit(ExecutorRequest::StartAttempt {
            input_tokens: None,
            work_id: refused,
            attempt: claim.work.attempt,
            fence: claim.fence,
        })
        .await
    else {
        panic!("refused")
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    assert!(
        error
            .text
            .as_str()
            .starts_with("This step may cost up to $"),
        "{}",
        error.text.as_str()
    );
    let bindings = f
        .config
        .agents
        .iter()
        .map(|a| {
            (
                a.nick.to_string(),
                ExecutorBinding {
                    model: Text::new(fake_openrouter::MODEL).unwrap(),
                    effort: ReasoningEffort::Medium,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new(fake_openrouter::MODEL).unwrap(),
                effort: ReasoningEffort::High,
            },
        )))
        .collect();
    f.bus = squad_core::bus::InProcessBus::start(
        squad_core::router::Router::new(
            f.store.clone(),
            f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            bindings,
            30_000_000,
        )
        .unwrap()
        .with_accounting_day(accounting_day()),
    )
    .unwrap();
    let id = f.send("@member1 raised").await[0];
    let grant = f.claim(id, ExecutorKey::Member(nick("member1"))).await;
    let result = f
        .bus
        .executor_submit(grant.owner.clone())
        .submit(ExecutorRequest::Account {
            fence: grant.fence,
            epoch: grant.epoch,
            record: account(&grant, Some(1.0)),
        })
        .await;
    assert!(matches!(result, RequestResult::Accepted { .. }));
    assert_eq!(f.counts().2, 21_000_000);
}

#[tokio::test]
async fn canonical_plan_reservation_splits_per_attempt_and_unknown_calls_survive_plan_release() {
    let f = fixture(2, 20_000_000).await;
    let (id, case) = f.round_case();
    let plan = PlanId::new();
    let day = accounting_day().to_string();
    let reserve_day = day.clone();
    f.store.call(move |db| {
        let tx=db.transaction()?;
        let (work,_)=squad_store::work::template(&tx,id)?.unwrap();
        squad_store::accounting::reserve(&tx,&format!("plan:{plan}"),None,&reserve_day,200,20_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",rusqlite::params![work.contest_id.unwrap().to_string(),plan.to_string(),format!("plan:{plan}")])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',100) WHERE work_id=?",rusqlite::params![plan.to_string(),id.to_string()])?;
        tx.commit()?;
        Ok(())
    }).unwrap();
    let grant = f.claim(id, ExecutorKey::Case(case)).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    let read_day = day.clone();
    let spend = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &read_day))
        .unwrap();
    assert_eq!((spend.reserved_micros, spend.unknown_calls), (200, 1));
    // Terminal engine release removes only the canonical unstarted remainder.
    f.store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("UPDATE spend_daily SET reserved_micros=reserved_micros-(SELECT amount_micros FROM reservations WHERE reservation_id=?)",[format!("plan:{plan}")])?;
        tx.execute("DELETE FROM reservations WHERE reservation_id=?",[format!("plan:{plan}")])?;
        tx.commit()?;
        Ok(())
    }).unwrap();
    let unresolved = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &day))
        .unwrap();
    assert_eq!(
        (unresolved.reserved_micros, unresolved.unknown_calls),
        (100, 1)
    );
    let mut record = account(&grant, Some(0.000045));
    // Receipts cannot choose their accounting day. Make the mismatch explicit
    // so this also verifies the durable attempt identity in every timezone.
    record.day = (accounting_day() + chrono::Duration::days(1)).to_string();
    let receipt_day = record.day.clone();
    for _ in 0..2 {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: record.clone()
                })
                .await,
            RequestResult::Accepted { .. }
        ));
    }
    let day = accounting_day().to_string();
    let actual = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &day))
        .unwrap();
    assert_eq!(
        (
            actual.spent_micros,
            actual.reserved_micros,
            actual.unknown_calls
        ),
        (45, 0, 0)
    );
    let foreign = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &receipt_day))
        .unwrap();
    assert_eq!(
        (
            foreign.spent_micros,
            foreign.reserved_micros,
            foreign.unknown_calls
        ),
        (0, 0, 0)
    );
}

#[tokio::test]
async fn missing_plan_reservation_rejects_dispatch_without_leaving_running_work() {
    let f = fixture(2, 20_000_000).await;
    let (id, case) = f.round_case();
    f.store.call(move |db|{
        db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',100) WHERE work_id=?",rusqlite::params![PlanId::new().to_string(),id.to_string()])?;
        Ok(())
    }).unwrap();
    let submit = f.bus.executor_submit(ExecutorKey::Case(case));
    let RequestResult::Internal(InternalResult::Claimed(grant)) =
        submit.submit(ExecutorRequest::Claim { work_id: id }).await
    else {
        panic!("claim")
    };
    assert!(matches!(
        submit
            .submit(ExecutorRequest::StartAttempt {
                input_tokens: None,
                work_id: id,
                attempt: grant.work.attempt,
                fence: grant.fence
            })
            .await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.status(id), WorkStatus::Failed);
    assert_eq!(f.counts().1, 0);
}

#[tokio::test]
async fn cancelled_receipt_reconciles_after_clear_without_restarting_provider_work() {
    let f = fixture(2, 20_000_000).await;
    let id = f.send("@member0 cancelled paid call").await[0];
    f.store
        .call(move |db| {
            squad_store::accounting::reserve(
                db,
                "late-cancel",
                Some(id),
                &accounting_day().to_string(),
                583_480,
                20_000_000,
            )
        })
        .unwrap();
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let mut record = account(&grant, None);
    record.outcome = UsageOutcome::Cancelled;
    record.provider_request_id = Some("gen-delayed-cancel".into());
    let result = f
        .bus
        .executor_submit(grant.owner.clone())
        .submit(ExecutorRequest::Account {
            fence: grant.fence,
            epoch: grant.epoch,
            record,
        })
        .await;
    assert!(matches!(result, RequestResult::Accepted { .. }));
    let pending = f
        .store
        .call(|db| squad_store::accounting::daily(db, &accounting_day().to_string()))
        .unwrap();
    assert_eq!(
        (
            pending.spent_micros,
            pending.reserved_micros,
            pending.unknown_calls
        ),
        (0, 583_480, 1)
    );
    f.bus
        .send(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    f.bus
        .send(Request::Clear {
            request_id: EventId::new(),
        })
        .await;
    let mut runtime = f.start(OpenMode::OneShot);
    runtime.ready().await.unwrap();
    f.fake
        .generation(
            "gen-delayed-cancel",
            serde_json::json!({
                "tokens_prompt":11,"tokens_completion":17,"total_cost":0.014226,
            }),
        )
        .await;
    f.until(|| f.counts().2 == 14_226).await;
    runtime.shutdown().await.unwrap();
    let settled = f
        .store
        .call(|db| squad_store::accounting::daily(db, &accounting_day().to_string()))
        .unwrap();
    assert_eq!(
        (
            settled.spent_micros,
            settled.reserved_micros,
            settled.unknown_calls
        ),
        (14_226, 0, 0)
    );
    assert_eq!(f.counts(), (0, 1, 14_226));
    assert!(f.fake.captured_bodies().await.is_empty());
    f.store
        .call(|db| {
            let attempt: (i64, String, i64) = db.query_row(
                "SELECT epoch,outcome,reported_cost_micros FROM attempts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(attempt, (1, "cancelled".into(), 14_226));
            assert_eq!(
                db.query_row("SELECT epoch FROM room_meta", [], |r| r.get::<_, i64>(0))?,
                2
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn capped_dispatch_returns_a_funded_visible_ceiling_including_reasoning_and_fixed_fees() {
    let fixture = Fixture::new(2, 20_000_000).await;
    // Select the paid class before allocation; this test exercises output fitting,
    // not an unapproved free-to-paid catalog transition.
    fixture.use_paid_prices();
    let (work_id, case) = fixture.final_case();
    let queued_class: String = fixture
        .store
        .call(move |db| {
            Ok(db.query_row(
        "SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",
        [work_id.to_string()], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(
        queued_class, "paid",
        "a fresh case without a saved plan must record its current paid choice at queue time"
    );
    let plan = PlanId::new();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let reserve_day = day.clone();
    fixture.store.call(move|db| {
        let tx=db.transaction()?;
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\",\"request\":\"0.0001\"}'",[])?;
        let (work,_)=squad_store::work::template(&tx,work_id)?.unwrap();let contest=work.contest_id.unwrap();
        tx.execute("UPDATE contests SET plan_json=? WHERE contest_id=?",rusqlite::params![serde_json::json!({"settings":{"remainingBudgetCapMicros":2500,"worstCaseUsd":0.01}}).to_string(),contest.to_string()])?;
        squad_store::accounting::reserve(&tx,&format!("plan:{plan}"),None,&reserve_day,2500,20_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",rusqlite::params![contest.to_string(),plan.to_string(),format!("plan:{plan}")])?;
        tx.execute("UPDATE work SET max_output_tokens=512,scheduling_meta=json_set(scheduling_meta,'$.binding.effort','low','$.planId',?,'$.attemptReservationMicros',10000) WHERE work_id=?",rusqlite::params![plan.to_string(),work_id.to_string()])?;
        tx.commit()?;Ok(())
    }).unwrap();
    let submit = fixture.bus.executor_submit(ExecutorKey::Case(case));
    let RequestResult::Internal(InternalResult::Claimed(grant)) =
        submit.submit(ExecutorRequest::Claim { work_id }).await
    else {
        panic!("scoped judge claim")
    };
    let result = submit
        .submit(ExecutorRequest::StartAttempt {
            work_id,
            attempt: grant.work.attempt,
            fence: grant.fence,
            input_tokens: Some(20),
        })
        .await;
    let RequestResult::Internal(InternalResult::Started(started)) = result else {
        panic!("immutable-input judge can use a smaller funded visible allowance: {result:?}")
    };
    let visible = started
        .work
        .max_output_tokens
        .expect("effective wire ceiling must be returned to the executor");
    assert!(visible > 0 && visible < 512);
    let prices = squad_store::accounting::CatalogPrices::for_model(
        "fixture/model",
        &serde_json::json!({"prompt":"0.000001","completion":"0.000002","request":"0.0001"}),
        &["reasoning".into()],
    )
    .unwrap();
    assert!(prices.cost(20, u64::from(visible + constants::REASONING_LOW_TOKENS)) <= 0.0025);
    fixture
        .store
        .call(move |db| {
            let spend = squad_store::accounting::daily(db, &day)?;
            assert!(spend.spent_micros + spend.reserved_micros <= 2500);
            assert_eq!(spend.unknown_calls, 1);
            let stored: u32 = db.query_row(
                "SELECT max_output_tokens FROM work WHERE work_id=?",
                [work_id.to_string()],
                |row| row.get(0),
            )?;
            assert_eq!(
                stored, visible,
                "restart cannot restore a larger unfunded request allowance"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn capped_fixed_round_judge_refuses_without_breaking_its_sql_ceiling() {
    let fixture = Fixture::new(2, 20_000_000).await;
    let (work_id, case) = fixture.round_case();
    let plan = PlanId::new();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    fixture.store.call(move|db| {
        let tx=db.transaction()?;
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\",\"request\":\"0.0001\"}'",[])?;
        let (work,_)=squad_store::work::template(&tx,work_id)?.unwrap();let contest=work.contest_id.unwrap();
        tx.execute("UPDATE contests SET plan_json=? WHERE contest_id=?",rusqlite::params![serde_json::json!({"settings":{"remainingBudgetCapMicros":2500}}).to_string(),contest.to_string()])?;
        squad_store::accounting::reserve(&tx,&format!("plan:{plan}"),None,&day,2500,20_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",rusqlite::params![contest.to_string(),plan.to_string(),format!("plan:{plan}")])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',10000) WHERE work_id=?",rusqlite::params![plan.to_string(),work_id.to_string()])?;
        tx.commit()?;Ok(())
    }).unwrap();
    let submit = fixture.bus.executor_submit(ExecutorKey::Case(case));
    let RequestResult::Internal(InternalResult::Claimed(grant)) =
        submit.submit(ExecutorRequest::Claim { work_id }).await
    else {
        panic!("scoped round judge claim")
    };
    let result = submit
        .submit(ExecutorRequest::StartAttempt {
            work_id,
            attempt: grant.work.attempt,
            fence: grant.fence,
            input_tokens: Some(20),
        })
        .await;
    assert!(
        matches!(result,RequestResult::Rejected{ref error,..} if error.code==ErrorCode::COST_EXCEEDED_APPROVAL),
        "fixed512-token contract exceeds the approved cap with daily headroom and must refuse before a provider call: {result:?}"
    );
    fixture
        .store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT max_output_tokens FROM work WHERE work_id=?",
                    [work_id.to_string()],
                    |row| row.get::<_, u32>(0)
                )?,
                512
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work_id.to_string()],
                    |row| row.get::<_, u32>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[path = "support/mode_starts.rs"]
mod native_mode_starts;

#[tokio::test]
async fn native_forge_unsized_start_uses_its_frozen_prompt_bound_at_unchanged_or_lower_prices() {
    for lower_price in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (store, mut router) = native_mode_starts::room(dir.path());
        store.call(|db| {
            db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}'", [])?;
            Ok(())
        }).unwrap();
        assert!(matches!(
            native_mode_starts::start(&mut router, "@all $forge Write a short launch post")
                .unwrap(),
            RequestResult::Accepted { .. }
        ));
        squad_core::orchestrator::forge::drive(&mut router).unwrap();
        let work_id: WorkId = store
            .call(|db| {
                Ok(db.query_row(
                    "SELECT work_id FROM work WHERE kind='forge.draft' AND target='alice'",
                    [],
                    |r| r.get::<_, String>(0),
                )?)
            })
            .unwrap()
            .parse()
            .unwrap();
        if lower_price {
            store.call(|db| {
                db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.0000005\",\"completion\":\"0.000001\"}'", [])?;
                Ok(())
            }).unwrap();
        }
        let bus = squad_core::bus::InProcessBus::start(router).unwrap();
        let submit = bus.executor_submit(ExecutorKey::Member(nick("alice")));
        let RequestResult::Internal(InternalResult::Claimed(grant)) =
            submit.submit(ExecutorRequest::Claim { work_id }).await
        else {
            panic!("claim real prepared Forge draft");
        };
        assert_eq!(grant.work.kind, WorkKind::ForgeDraft);
        let result = submit
            .submit(ExecutorRequest::StartAttempt {
                work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                input_tokens: None,
            })
            .await;
        assert!(
            matches!(result, RequestResult::Internal(InternalResult::Started(_))),
            "unchanged/lower native call must fit its quoted share, lower_price={lower_price}: {result:?}"
        );
        store
            .call(move |db| {
                let held: i64 = db.query_row(
                    "SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=1",
                    [work_id.to_string()],
                    |r| r.get(0),
                )?;
                assert!(held > 0, "native call retains a funded paid hold");
                let attempts: i64 = db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work_id.to_string()],
                    |r| r.get(0),
                )?;
                assert_eq!(attempts, 1);
                Ok(())
            })
            .unwrap();
    }
}

#[tokio::test]
async fn higher_receipt_crossing_daily_limit_emits_one_explicit_billing_notice() {
    let f = fixture(1, 1_000_000).await;
    let id = f.send("@member0 receipt correction").await[0];
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    let record = account(&grant, Some(1.25));
    for _ in 0..2 {
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: record.clone()
                })
                .await,
            RequestResult::Accepted { .. }
        ));
    }
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    let notices: Vec<_> = events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::SystemNotice(n)
                if n.code.as_str() == billing::CORRECTION_NOTICE_CODE =>
            {
                Some(n)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        notices.len(),
        1,
        "an over-limit actual correction needs a visible explanation, once"
    );
    assert!(notices[0].text.as_str().contains("$1.250000"));
    assert!(
        notices[0]
            .text
            .as_str()
            .contains("further paid requests are blocked")
    );
}

#[tokio::test]
async fn ordinary_estimate_correction_emits_one_notice_for_lower_equal_and_higher_receipts() {
    for actual in [0.125, 0.5, 0.6] {
        let f = fixture(1, 1_000_000).await;
        let id = f.send("@member0 receipt correction").await[0];
        f.store
            .call(move |db| {
                squad_store::accounting::reserve(
                    db,
                    "estimate",
                    Some(id),
                    &accounting_day().to_string(),
                    500_000,
                    1_000_000,
                )
            })
            .unwrap();
        let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
        let submit = f.bus.executor_submit(grant.owner.clone());
        assert!(matches!(
            submit
                .submit(ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: account(&grant, None)
                })
                .await,
            RequestResult::Accepted { .. }
        ));
        f.bus
            .send(Request::Stop {
                request_id: EventId::new(),
                target: None,
            })
            .await;
        f.store
            .call(move |db| {
                squad_store::accounting::finalize_lost_ids(
                    db,
                    chrono::Utc::now() + chrono::Duration::minutes(6),
                )
            })
            .unwrap();
        let mut record = account(&grant, Some(actual));
        if actual == 0.6 {
            record.usage = None;
            record.provider_metadata.insert(
                billing::AUTHORITATIVE_COST_KEY.into(),
                serde_json::json!(actual),
            );
        }
        for _ in 0..2 {
            assert!(matches!(
                submit
                    .submit(ExecutorRequest::Account {
                        fence: grant.fence,
                        epoch: grant.epoch,
                        record: record.clone()
                    })
                    .await,
                RequestResult::Accepted { .. }
            ));
        }
        let events = f
            .store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        let notices: Vec<_> = events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::SystemNotice(n) if n.code.as_str() == "BILLING_COST_CORRECTED" => {
                    Some(n)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            notices.len(),
            1,
            "a first actual receipt replaces the estimate visibly once, actual={actual}"
        );
        assert!(notices[0].text.as_str().contains("$0.500000"));
        assert!(
            !notices[0]
                .text
                .as_str()
                .contains("further paid requests are blocked")
        );
    }
}

#[tokio::test]
async fn corrected_real_receipt_below_limit_emits_one_notice_for_each_actual_change() {
    for corrected in [0.05, 0.2] {
        let f = fixture(1, 1_000_000).await;
        let id = f.send("@member0 corrected provider receipt").await[0];
        let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
        let submit = f.bus.executor_submit(grant.owner.clone());
        for amount in [0.1, 0.1, corrected, corrected] {
            assert!(matches!(
                submit
                    .submit(ExecutorRequest::Account {
                        fence: grant.fence,
                        epoch: grant.epoch,
                        record: account(&grant, Some(amount))
                    })
                    .await,
                RequestResult::Accepted { .. }
            ));
        }
        let events = f
            .store
            .call(|db| squad_store::events::page(db, None, usize::MAX))
            .unwrap();
        let notices: Vec<_> = events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::SystemNotice(notice)
                    if notice.code.as_str() == "BILLING_COST_CORRECTED" =>
                {
                    Some(notice)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            notices.len(),
            1,
            "a revised real receipt gets one notice; first and duplicate receipts get none, corrected={corrected}"
        );
        assert!(
            notices[0]
                .text
                .as_str()
                .contains("previous provider charge")
        );
        assert!(notices[0].text.as_str().contains("$0.100000"));
    }
}

#[tokio::test]
async fn metadata_only_correction_emits_current_cost_and_rehydrated_receipt_cannot_flip_it() {
    let f = fixture(1, 1_000_000).await;
    let id = f.send("@member0 corrected metadata receipt").await[0];
    let grant = f.claim(id, ExecutorKey::Member(nick("member0"))).await;
    let submit = f.bus.executor_submit(grant.owner.clone());
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(0.1))
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    let mut corrected = account(&grant, None);
    corrected.usage = None;
    corrected.provider_metadata.insert(
        billing::AUTHORITATIVE_COST_KEY.into(),
        serde_json::json!(0.05),
    );
    assert!(matches!(
        submit
            .submit(ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: corrected
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    let emitted = events
        .iter()
        .rev()
        .find_map(|event| match &event.content {
            EnvelopePayload::UsageRecord(record) if record.work_id == id => Some(record.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        billing::reported_cost_usd(&emitted),
        Some(0.05),
        "the emitted normalized receipt must report the newly settled cost, not old usage_json cost"
    );
    let repeated =
        squad_agents::accounting::AttemptAccounting::from_record(emitted, grant.fence, grant.epoch)
            .unwrap();
    repeated.submit(submit.as_ref()).await.unwrap();
    let actual = f
        .store
        .call(move |db| squad_store::accounting::daily(db, &accounting_day().to_string()))
        .unwrap();
    assert_eq!(
        actual.spent_micros, 50_000,
        "rehydrating and repeating the emitted receipt cannot restore the old cost"
    );
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    assert_eq!(events.iter().filter(|event|matches!(&event.content,EnvelopePayload::SystemNotice(notice) if notice.code.as_str()==billing::COST_CORRECTION_NOTICE_CODE)).count(),1,"duplicate receipt causes no extra correction notice");
}
