//! A transmitted stream without a complete local result is not a retry budget.
#[path = "support/unknown_exposure.rs"]
mod unknown_exposure;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use support::fake_openrouter::*;
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
#[allow(dead_code)]
#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

#[tokio::test]
async fn idless_partial_stream_keeps_unknown_hold_without_retry_or_reopen_send() {
    assert_idless_partial_stream_is_parked(false, false).await;
}

#[tokio::test]
async fn post_send_failure_classification_write_error_keeps_one_unknown_hold() {
    assert_idless_partial_stream_is_parked(true, false).await;
}

#[tokio::test]
async fn idless_in_band_503_keeps_unknown_wire_without_retry_or_reopen_send() {
    assert_idless_partial_stream_is_parked(false, true).await;
}

async fn assert_idless_partial_stream_is_parked(fail_classification: bool, in_band_error: bool) {
    let mut f = Fixture::new().await;
    f.config.ping.enabled = false;
    // Override the default complete reply with an accepted partial response.
    let value = serde_json::json!({"choices":[{"index":0,"delta":{"content":"A partial paid answer"},"finish_reason":null}]});
    let mut stream = format!("data: {value}\n\n");
    if in_band_error {
        let failure =
            serde_json::json!({"error":{"code":503,"message":"Fixture upstream failure"}});
        stream.push_str(&format!("event: error\ndata: {failure}\n\n"));
    }
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(stream),
        )
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    if fail_classification {
        f.db().execute_batch(
            r#"CREATE TRIGGER fail_terminal_failure_witness
             BEFORE UPDATE OF scheduling_meta ON work
             WHEN json_extract(NEW.scheduling_meta,'$.nativeGenerations."1".failureOutcome') IS NOT NULL
             BEGIN SELECT RAISE(ABORT,'fixture rejected physical failure classification'); END;"#,
        ).unwrap();
    }
    assert!(matches!(
        room.submit(request(&f.config, "@member0 answer once"))
            .await,
        RequestResult::Accepted { .. }
    ));
    let end = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let terminal: bool = f
            .db()
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM work WHERE target='member0' AND status='failed')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        if terminal {
            break;
        }
        assert!(
            tokio::time::Instant::now() < end,
            "stream must reach an unknown terminal result"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let db = f.db();
    let (attempts, unknown, work_id): (i64, i64, String) = db
        .query_row(
            "SELECT (SELECT COUNT(*) FROM attempts),
           (SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily),
           (SELECT work_id FROM work WHERE target='member0')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(attempts, 1, "no automatic second provider ordinal");
    assert_eq!(unknown, 1, "an incomplete answer is not known free");
    assert!(
        !unknown_exposure::unresolved_holds(&db, &work_id).is_empty(),
        "possible billed cost stays held"
    );
    let raw: String = db
        .query_row(
            "SELECT error_json FROM work WHERE target='member0'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
    assert!(
        error
            .recovery
            .as_ref()
            .is_some_and(|r| r.details["resultUnknown"] == true),
        "{error:?}"
    );
    assert_eq!(
        error.code,
        if fail_classification || in_band_error {
            ErrorCode::PROVIDER_ERROR
        } else {
            ErrorCode::PROVIDER_NETWORK_ERROR
        },
        "the original failure cause is separate from result uncertainty"
    );
    assert!(!error.retryable);
    assert!(
        error
            .text
            .as_str()
            .contains("will not be submitted again automatically")
    );
    let holds = unknown_exposure::unresolved_holds(&db, &work_id);
    if in_band_error {
        let (start, day, amount, state, generation_id): (
            String,
            String,
            i64,
            String,
            Option<String>,
        ) = db
            .query_row(
                "SELECT start_id,day,amount_micros,state,provider_request_id
                 FROM admission_starts WHERE generation_work_id=? AND sent_at IS NOT NULL",
                [&work_id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .unwrap();
        assert_eq!((state.as_str(), generation_id), ("unknown", None));
        assert!(amount > 0, "the accepted wire must be priced");
        let daily = squad_store::accounting::daily(&db, &day).unwrap();
        assert_eq!(
            (
                daily.spent_micros,
                daily.reserved_micros,
                daily.unknown_calls
            ),
            (0, amount, 1)
        );
        assert_eq!(holds, vec![(format!("wire:{start}"), 1, day, amount)]);
    }
    assert_eq!(f.count("message.final"), 0);
    let calls = || f.fake.server.received_requests();
    let first = calls()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method.as_str() == "POST")
        .count();
    assert_eq!(first, 1, "one accepted incomplete HTTP request");
    room.shutdown().await.unwrap();
    if fail_classification {
        db.execute_batch("DROP TRIGGER fail_terminal_failure_witness")
            .unwrap();
    }
    let reopened = f.open(OpenMode::Interactive).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        calls()
            .await
            .unwrap()
            .iter()
            .filter(|r| r.method.as_str() == "POST")
            .count(),
        1,
        "reopen cannot resend the unknown request"
    );
    if in_band_error {
        assert_eq!(unknown_exposure::unresolved_holds(&db, &work_id), holds);
    }
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    if in_band_error {
        let retry = reopened
            .submit(Request::Retry {
                request_id: EventId::new(),
                work_id: work_id.parse().unwrap(),
            })
            .await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(review),
            ..
        } = retry
        else {
            panic!("Retry must ask for fresh consent: {retry:?}");
        };
        assert_eq!(review.reason, QuestionReviewReason::Requested);
        assert!(review.quote.upper_bound_micros > 0);
        assert!(review.quote.upper_bound_micros < f.config.budget.ordinary_confirm_micros);
        assert!(review.work_ids.is_empty());
        assert_eq!(f.fake.captured_bodies().await.len(), 1);
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            1
        );
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(raw_sse(stream_body_chunked_with_identity(
                "A newly approved answer",
                "stop",
                100,
                "manual-retry-new-generation",
                "fixture/member0",
            )))
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let approval = Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: review.run_id,
            confirm: true,
        };
        let accepted = reopened.submit(approval.clone()).await;
        assert!(
            matches!(accepted, RequestResult::Accepted { .. }),
            "{accepted:?}"
        );
        assert_eq!(reopened.submit(approval).await, accepted);
        f.wait(|| f.count("message.final") == 1).await;
        assert_eq!(f.fake.captured_bodies().await.len(), 2);
        assert_eq!(unknown_exposure::unresolved_holds(&db, &work_id), holds);
        let replacement: String = db
            .query_row(
                "SELECT generation_work_id FROM admission_starts WHERE provider_request_id=?",
                ["manual-retry-new-generation"],
                |row| row.get(0),
            )
            .unwrap();
        assert_ne!(replacement, work_id);
    }
    reopened.shutdown().await.unwrap();
}

#[tokio::test]
async fn identified_partial_eof_holds_possible_cost_and_retries_under_a_fresh_grant() {
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    let mut f = Fixture::new().await;
    f.config.ping.enabled = false;
    let calls = Arc::new(AtomicUsize::new(0));
    let prior_send = Arc::new(Mutex::new(None));
    let database = f.config.data_dir.join("squad.db");
    let respond = {
        let calls = calls.clone();
        let prior_send = prior_send.clone();
        move |_: &HttpRequest| match calls.fetch_add(1, Ordering::SeqCst) {
            0 => raw_sse(event(serde_json::json!({
                "id": "generation-partial",
                "model": "fixture/member0",
                "usage": {"prompt_tokens": 10, "completion_tokens": 3},
                "choices": [{"index":0,"delta":{"content":"A partial paid answer"},"finish_reason":null}]
            }))),
            1 => {
                let db = rusqlite::Connection::open(&database).unwrap();
                let proof: (String, bool, String, i64, i64, bool) = db
                    .query_row(
                        "SELECT a.outcome, a.ended_at IS NOT NULL, first.state,
                                first.amount_micros, d.reserved_micros,
                                second.state='sending' AND second.start_id<>first.start_id
                         FROM admission_starts first
                         JOIN attempts a ON a.work_id=first.generation_work_id
                             AND a.attempt=first.generation_attempt
                         JOIN admission_starts second ON second.generation_work_id=a.work_id
                             AND second.generation_attempt=2
                         JOIN spend_daily d ON d.day=first.day
                         WHERE first.generation_attempt=1
                           AND first.provider_request_id='generation-partial'",
                        [],
                        |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        },
                    )
                    .unwrap();
                *prior_send.lock().unwrap() = Some(proof);
                raw_sse(stream_body_chunked_with_identity(
                    "The bounded retry completed",
                    "stop",
                    100,
                    "generation-retry",
                    "fixture/member0",
                ))
            }
            _ => panic!("a third send exceeds the logical reply attempt bound"),
        }
    };
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(respond)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(&f.config, "@member0 answer once"))
            .await,
        RequestResult::Accepted { .. }
    ));
    let end = tokio::time::Instant::now() + Duration::from_secs(5);
    while f.count("message.final") == 0 {
        assert!(
            tokio::time::Instant::now() < end,
            "the bounded retry did not publish its answer"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let (outcome, ended, first_state, first_hold, daily_reserved, separate_second_start) =
        prior_send
            .lock()
            .unwrap()
            .take()
            .expect("recorded ledger at the second POST");
    assert_eq!(
        (outcome.as_str(), ended, first_state.as_str()),
        ("failed", true, "unknown")
    );
    assert!(first_hold > 0 && daily_reserved >= first_hold);
    assert!(separate_second_start);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(f.count("message.final"), 1);
    room.shutdown().await.unwrap();
}

mod support;
#[tokio::test]
async fn unit_review4_next_ordinal_cannot_authorize_a_durably_unknown_stream_result() {
    for completed_without_result in [false, true] {
        let f = support::Fixture::new(2, 20_000_000).await;
        let id = f.send("@member0 answer once").await[0];
        let owner = ExecutorKey::Member(support::nick("member0"));
        let grant = f.claim(id, owner.clone()).await;
        let submit = f.bus.executor_submit(owner);
        let mut account = squad_agents::accounting::AttemptAccounting::new(
            &grant,
            chrono::Utc::now(),
            chrono::Local::now().format("%Y-%m-%d").to_string(),
        );
        if !completed_without_result {
            account
                .record
                .provider_metadata
                .insert("resultUnknown".into(), serde_json::json!(true));
        }
        account.record.usage = Some(Usage {
            input_tokens: 10,
            output_tokens: 3,
            cost_usd: Some(0.00001),
        });
        account.finish(
            if completed_without_result {
                UsageOutcome::Completed
            } else {
                UsageOutcome::Failed
            },
            chrono::Utc::now(),
        );
        account.submit(submit.as_ref()).await.unwrap();
        let next = submit
            .submit(ExecutorRequest::StartAttempt {
                work_id: id,
                attempt: grant.work.attempt + 1,
                fence: grant.fence,
                input_tokens: Some(10),
            })
            .await;
        assert!(
            matches!(next, RequestResult::Rejected { .. }),
            "an ended failed Account is not a committed provider result: {next:?}"
        );
        assert_eq!(
            f.store
                .call(|db| Ok(
                    db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?
                ))
                .unwrap(),
            1
        );
    }
}

#[tokio::test]
async fn unit_review4_saved_terminal_response_and_positive_unsent_proof_keep_bounded_retry() {
    for unsent in [false, true] {
        let f = support::Fixture::new(2, 20_000_000).await;
        let id = f.send("@member0 answer once").await[0];
        let owner = ExecutorKey::Member(support::nick("member0"));
        let grant = f.claim(id, owner.clone()).await;
        let submit = f.bus.executor_submit(owner);
        let mut account = squad_agents::accounting::AttemptAccounting::new(
            &grant,
            chrono::Utc::now(),
            chrono::Local::now().format("%Y-%m-%d").to_string(),
        );
        if unsent {
            account
                .record
                .provider_metadata
                .insert("knownUnsent".into(), serde_json::json!(true));
            account.record.usage = Some(Usage {
                input_tokens: 0,
                output_tokens: 0,
                cost_usd: Some(0.0),
            });
        } else {
            account.record.provider_metadata.insert("providerTerminalResponse".into(),serde_json::json!({"status":500,"error":"A definitive server rejection","kind":"Upstream"}));
        }
        account.finish(UsageOutcome::Failed, chrono::Utc::now());
        account.submit(submit.as_ref()).await.unwrap();
        let next = submit
            .submit(ExecutorRequest::StartAttempt {
                work_id: id,
                attempt: grant.work.attempt + 1,
                fence: grant.fence,
                input_tokens: Some(10),
            })
            .await;
        assert!(
            matches!(next, RequestResult::Internal(InternalResult::Started(_))),
            "a durable positive local response/unsent fact retains its admitted retry: {next:?}"
        );
        assert_eq!(
            f.store
                .call(|db| Ok(
                    db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?
                ))
                .unwrap(),
            2
        );
    }
}

#[tokio::test]
async fn unit_review4_only_next_ordinal_committed_repair_authorizes_a_new_call() {
    for next_repair in [false, true] {
        let f = support::Fixture::new(2, 20_000_000).await;
        let id = f.send("@member0 repair once").await[0];
        let owner = ExecutorKey::Member(support::nick("member0"));
        let grant = f.claim(id, owner.clone()).await;
        let submit = f.bus.executor_submit(owner);
        let mut account = squad_agents::accounting::AttemptAccounting::new(
            &grant,
            chrono::Utc::now(),
            chrono::Local::now().format("%Y-%m-%d").to_string(),
        );
        account.finish(UsageOutcome::Failed, chrono::Utc::now());
        account.submit(submit.as_ref()).await.unwrap();
        if next_repair {
            f.store.call(move |db| {
                db.execute("INSERT INTO mode_repairs VALUES (?,2,'saved rejected result','[\"schema failure\"]')",[id.to_string()])?;
                Ok(())
            }).unwrap();
        }
        let next = submit
            .submit(ExecutorRequest::StartAttempt {
                work_id: id,
                attempt: grant.work.attempt + 1,
                fence: grant.fence,
                input_tokens: Some(10),
            })
            .await;
        assert_eq!(
            matches!(next, RequestResult::Internal(InternalResult::Started(_))),
            next_repair,
            "only a committed NEXT result licenses this retry; current-ordinal rejection is separately exercised by interrupted_start_recovery: {next:?}"
        );
        assert_eq!(
            f.store
                .call(|db| Ok(
                    db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?
                ))
                .unwrap(),
            if next_repair { 2 } else { 1 }
        );
    }
}

#[tokio::test]
async fn unit_review4_late_result_account_after_clear_settles_cost_without_resurrecting_content() {
    let f = support::Fixture::new(2, 20_000_000).await;
    let id = f.send("@member0 clear this answer").await[0];
    let owner = ExecutorKey::Member(support::nick("member0"));
    let grant = f.claim(id, owner.clone()).await;
    let submit = f.bus.executor_submit(owner);
    assert!(matches!(
        f.bus
            .send(Request::Clear {
                request_id: EventId::new()
            })
            .await,
        RequestResult::Accepted { .. }
    ));
    let before = f
        .store
        .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?))
        .unwrap();
    let mut account = squad_agents::accounting::AttemptAccounting::new(
        &grant,
        chrono::Utc::now(),
        chrono::Local::now().format("%Y-%m-%d").to_string(),
    );
    account.record.usage = Some(Usage {
        input_tokens: 10,
        output_tokens: 3,
        cost_usd: Some(0.000045),
    });
    account.record.provider_metadata.insert("providerResult".into(),serde_json::json!({"content":"CLEARED_VISIBLE_RESULT_MUST_NOT_RETURN","finishReason":"stop"}));
    account.record.provider_metadata.insert(
        "providerTerminalResponse".into(),
        serde_json::json!({"error":"CLEARED_VISIBLE_RESULT_MUST_NOT_RETURN"}),
    );
    account.record.provider_metadata.insert(
        "resultUnknownCause".into(),
        serde_json::json!("CLEARED_VISIBLE_RESULT_MUST_NOT_RETURN"),
    );
    account.finish(UsageOutcome::Completed, chrono::Utc::now());
    for _ in 0..2 {
        account.submit(submit.as_ref()).await.unwrap();
    }
    let (spent,work,leaked):(i64,i64,bool)=f.store.call(|db|Ok((
        db.query_row("SELECT SUM(spent_micros) FROM spend_daily",[],|r|r.get(0))?,
        db.query_row("SELECT COUNT(*) FROM work",[],|r|r.get(0))?,
        db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE payload LIKE '%CLEARED_VISIBLE_RESULT_MUST_NOT_RETURN%')",[],|r|r.get(0))?,
    ))).unwrap();
    assert_eq!(
        spent, 45,
        "late authoritative billing survives clear and stays idempotent"
    );
    assert_eq!(work, before, "no resurrected work");
    assert!(
        !leaked,
        "late accounting must not republish cleared visible answer text"
    );
    assert_eq!(f.counts().0, 0);
}

#[tokio::test]
async fn unit_review4_premature_or_invalid_ordinal_does_not_fence_a_valid_stream() {
    for ordinal in [2, 99] {
        let f = support::Fixture::new(2, 20_000_000).await;
        let id = f.send("@member0 still streaming").await[0];
        let owner = ExecutorKey::Member(support::nick("member0"));
        let grant = f.claim(id, owner.clone()).await;
        let submit = f.bus.executor_submit(owner);
        let refused = submit
            .submit(ExecutorRequest::StartAttempt {
                work_id: id,
                attempt: ordinal,
                fence: grant.fence,
                input_tokens: Some(10),
            })
            .await;
        assert!(
            matches!(refused, RequestResult::Rejected { .. }),
            "{refused:?}"
        );
        f.store
            .call(move |db| {
                let row = squad_store::work::record(db, id)?.unwrap();
                assert_eq!(row.status, WorkStatus::Running);
                assert_eq!(row.attempt, 1);
                let fence: i64 = db.query_row(
                    "SELECT lease_fence FROM work WHERE work_id=?",
                    [id.to_string()],
                    |r| r.get(0),
                )?;
                assert_eq!(u64::try_from(fence).unwrap(), grant.fence);
                Ok(())
            })
            .unwrap();
        assert!(
            matches!(
                submit.submit(support::reply(&grant)).await,
                RequestResult::Accepted { .. }
            ),
            "the legitimate current grant must still finish"
        );
    }
}
