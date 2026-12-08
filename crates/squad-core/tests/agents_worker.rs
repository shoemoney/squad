mod support;
use squad_protocol::*;
use std::time::Duration;
use support::{fake_openrouter::*, *};

#[tokio::test]
async fn ordinary_identified_eof_settles_first_receipt_and_retries_once() {
    let f = Fixture::new(2, 20_000_000).await;
    f.fake
        .completions(vec![
            disconnected(),
            raw_sse(stream_body_chunked_with_identity(
                "bounded replacement answer",
                "stop",
                100,
                "ordinary-eof-retry",
                MODEL,
            )),
        ])
        .await;
    f.fake
        .generation(
            GENERATION,
            serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000025}),
        )
        .await;
    let id = f.send("@member0 answer once").await[0];
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.status(id) == WorkStatus::Completed).await;
    runtime.shutdown().await.unwrap();
    let attempts = f
        .store
        .call(move |db| {
            let mut statement = db.prepare(
                "SELECT a.attempt, a.outcome, a.reported_cost_micros, a.provider_request_id,
                    s.state, s.settled_cost_micros
             FROM attempts a JOIN admission_starts s
               ON s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt
             WHERE a.work_id=? ORDER BY a.attempt",
            )?;
            let rows = statement
                .query_map([id.to_string()], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
        .unwrap();
    assert_eq!(
        attempts,
        vec![
            (
                1,
                "failed".into(),
                25,
                GENERATION.into(),
                "settled".into(),
                25
            ),
            (
                2,
                "completed".into(),
                45,
                "ordinary-eof-retry".into(),
                "settled".into(),
                45
            ),
        ]
    );
    assert_eq!(f.counts(), (1, 2, 70));
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
    let runtime = f.start(OpenMode::Interactive);
    tokio::time::sleep(Duration::from_millis(150)).await;
    runtime.shutdown().await.unwrap();
    assert_eq!(f.counts(), (1, 2, 70));
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
}

#[tokio::test]
async fn full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work() {
    let f = Fixture::new(2, 20_000_000).await;
    let mut mailbox = f.bus.register(ExecutorKey::Member(nick("member0")));
    f.send("@member0 missed wake").await;
    // The durable acknowledgement may precede its best-effort wake delivery.
    squad_test_support::timeout(
        Duration::from_secs(5),
        "full mailbox initial wake delivery",
        async {
            while mailbox.is_empty() {
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(mailbox.len(), 1);
    let mut pending = Vec::new();
    for _ in 0..constants::INGRESS_CAPACITY + 10 {
        let bus = f.bus.clone();
        pending.push(tokio::spawn(async move {
            bus.send(Request::SetVars {
                request_id: EventId::new(),
                updates: vec![VariableUpdate {
                    name: VariableName::Rounds,
                    value: 3,
                }],
            })
            .await
        }));
    }
    squad_test_support::timeout(
        Duration::from_secs(5),
        "whole full-mailbox acknowledgement batch",
        async {
            for task in pending {
                let result = task.await.unwrap();
                assert!(matches!(result, RequestResult::Accepted { .. }));
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(mailbox.len(), 1);
    mailbox.recv().await.unwrap();
    f.fake
        .completions(vec![streaming("durable recovery", "stop")])
        .await;
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.counts().0 == 1).await;
    runtime.shutdown().await.unwrap();
}

#[tokio::test]
async fn dispatch_rechecks_outstanding_reservations_against_current_limit() {
    let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let f = Fixture::with_accounting_day(2, 50, day).await;
    f.use_paid_prices();
    let id = f.send("@member0 reserved before the limit changed").await[0];
    f.store
        .call(move |db| {
            squad_store::accounting::reserve(
                db,
                "over-current-limit",
                Some(id),
                &day.to_string(),
                100,
                20_000_000,
            )
        })
        .unwrap();
    let submit = f.bus.executor_submit(ExecutorKey::Member(nick("member0")));
    let RequestResult::Internal(InternalResult::Claimed(grant)) =
        submit.submit(ExecutorRequest::Claim { work_id: id }).await
    else {
        panic!("claim")
    };
    assert!(
        matches!(submit.submit(ExecutorRequest::StartAttempt{ input_tokens: None,work_id:id,attempt:grant.work.attempt,fence:grant.fence}).await,RequestResult::Rejected{error,..} if error.code==ErrorCode::DAILY_MAX_REACHED)
    );
    assert_eq!(f.counts().1, 0);
    assert_eq!(f.status(id), WorkStatus::Failed);
    let reserved = f
        .store
        .call(|db| {
            Ok(db.query_row(
                "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                [],
                |r| r.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(reserved, 0);
}

#[tokio::test]
async fn recovered_work_keeps_its_concrete_binding_after_alias_resolution_changes() {
    let mut f = Fixture::new(2, 20_000_000).await;
    f.send("@member0 frozen model").await;
    let mut changed = f.snapshot.members[0].model.clone().unwrap();
    changed.id = "fixture/new-alias-target".into();
    f.snapshot.members[0].model = Some(changed);
    f.fake
        .completions(vec![streaming("original model", "stop")])
        .await;
    let runtime = f.start(OpenMode::Interactive);
    f.until(|| f.counts().0 == 1).await;
    let requests = f.fake.captured_bodies().await;
    assert_eq!(requests[0]["model"], MODEL);
    assert!(
        requests[0]["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains(MODEL)
    );
    runtime.shutdown().await.unwrap();
}
