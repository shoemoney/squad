#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use std::time::Duration;
use support::{fake_openrouter::*, *};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{body_partial_json, method, path},
};

#[tokio::test]
async fn provider_retries_replace_partial_output_and_reconcile_each_paid_attempt() {
    for (failure, generations) in [
        (rate_limited("0"), 1),
        (
            ResponseTemplate::new(503).set_body_json(serde_json::json!({
                "error": {"code": 503, "message": "Provider unavailable"},
                "usage": {"prompt_tokens": 0, "completion_tokens": 0, "cost": 0}
            })),
            2,
        ),
    ] {
        let f = Fixture::new().await;
        f.fake
            .completions(vec![failure, streaming("replacement", "stop")])
            .await;
        f.fake.generation(GENERATION, serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000025})).await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(f.request("@member0 retry safely")).await;
        f.finals(1).await;
        let events = room.events_after(None, 500).await.unwrap();
        let finals: Vec<_> = events
            .iter()
            .filter_map(|e| {
                if let EnvelopePayload::MessageFinal(m) = &e.content {
                    Some(m)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(finals[0].content, "replacement");
        assert_eq!(finals[0].completed.generation.attempt, generations as u32);
        assert_eq!(f.fake.captured_bodies().await.len(), 2);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), generations);
        assert_eq!(
            f.scalar("SELECT SUM(reported_cost_micros) FROM attempts"),
            f.scalar("SELECT SUM(spent_micros) FROM spend_daily")
        );
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn gateway_failure_holds_possible_charge_and_fences_resubmission() {
    assert_gateway_failure_retains_hold(None).await;
}

#[tokio::test]
async fn identified_gateway_failure_without_usage_surfaces_possible_charge() {
    assert_gateway_failure_retains_hold(Some("gen-gateway-without-usage")).await;
}

async fn assert_gateway_failure_retains_hold(generation_id: Option<&str>) {
    for status in [502, 504, 524, 599] {
        let f = Fixture::new().await;
        let response = ResponseTemplate::new(status).insert_header("retry-after", "0");
        let response = if let Some(id) = generation_id {
            response.set_body_json(serde_json::json!({
                "id": id,
                "error": {"code": status, "message": "Gateway failure"}
            }))
        } else {
            response.set_body_string("Gateway failure")
        };
        f.fake
            .completions(vec![response, streaming("unexpected resend", "stop")])
            .await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(f.request("@member0 check gateway failure"))
            .await;
        f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
            .await;
        let (work_id, raw): (String, String) = f
            .db()
            .query_row(
                "SELECT work_id,error_json FROM work WHERE status='failed'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
        let recovery = error.recovery.as_ref().unwrap();
        assert_eq!(recovery.details["resultUnknown"], true, "HTTP {status}");
        assert_eq!(recovery.details["automaticResubmission"], false);
        assert!(!error.retryable);
        assert!(error.retry_action.is_none());
        assert!(error.text.as_str().contains("possible charge"), "{error:?}");
        let events = room.events_after(None, 500).await.unwrap();
        assert!(events.iter().any(|event| matches!(
            &event.content,
            EnvelopePayload::WorkState(state) if state.error.as_ref() == Some(&error)
        )));
        let held_id: Option<String> = f
            .db()
            .query_row(
                "SELECT provider_request_id FROM admission_starts WHERE state='unknown'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(held_id.as_deref(), generation_id);
        assert!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily") > 0);
        assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
        let retry = room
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
            panic!("HTTP {status}: Retry must request fresh approval: {retry:?}");
        };
        assert_eq!(review.reason, QuestionReviewReason::Requested);
        assert!(review.quote.upper_bound_micros > 0);
        room.shutdown().await.unwrap();
        assert_eq!(f.fake.captured_bodies().await.len(), 1, "HTTP {status}");
    }
}

#[tokio::test]
async fn interrupted_identified_reply_is_not_resent_even_when_billing_settles() {
    let f = Fixture::new().await;
    let (provider, room) =
        reopen_with_interrupted_reply(&f, GENERATION, "@member0 retain a lost accepted result")
            .await;
    let identity: (String, i64, String) = f
        .db()
        .query_row(
            "SELECT work_id,attempt,provider_request_id FROM attempts",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(identity.1, 1);
    assert_eq!(identity.2, GENERATION);
    assert_eq!(provider.count() + f.fake.captured_bodies().await.len(), 1);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0
    );
    assert!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily") > 0);
    let raw: String = f
        .db()
        .query_row(
            "SELECT error_json FROM work WHERE work_id=?",
            [&identity.0],
            |row| row.get(0),
        )
        .unwrap();
    let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
    assert_eq!(error.code, ErrorCode::WORK_CANCELLED);
    let recovery = error.recovery.unwrap();
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    f.fake
        .generation(
            GENERATION,
            serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000025}),
        )
        .await;
    f.wait(|| f.scalar("SELECT SUM(unknown_calls) FROM spend_daily") == 0)
        .await;
    assert_eq!(f.scalar("SELECT SUM(spent_micros) FROM spend_daily"), 25);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0,
        "billing is not answer recovery"
    );
    assert_eq!(
        f.db()
            .query_row(
                "SELECT work_id,attempt,provider_request_id FROM attempts",
                [],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?
                ))
            )
            .unwrap(),
        identity
    );
    assert_eq!(provider.count() + f.fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn two_rate_limit_rejections_recover_without_manual_retry() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![
            rate_limited("0"),
            rate_limited("0"),
            streaming("recovered", "stop"),
        ])
        .await;
    f.fake
        .generation(
            GENERATION,
            serde_json::json!({"tokens_prompt":11,"tokens_completion":17,"total_cost":0.000025}),
        )
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 recover automatically"))
        .await;
    f.finals(1).await;
    let events = room.events_after(None, 500).await.unwrap();
    let completed = events
        .iter()
        .filter_map(|event| match &event.content {
            EnvelopePayload::MessageFinal(message) => Some(message),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].content, "recovered");
    assert_eq!(completed[0].completed.generation.attempt, 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 3);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'"),
        0
    );
    assert_eq!(
        f.scalar("SELECT SUM(reported_cost_micros) FROM attempts"),
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily")
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn exhausted_member_does_not_block_other_member_or_persist_provisional_text() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![streaming("healthy reply", "stop")])
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(body_partial_json(
            serde_json::json!({"model":"fixture/member0"}),
        ))
        .respond_with(ResponseTemplate::new(503))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@all independent progress")).await;
    f.finals(1).await;
    f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
        .await;
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM attempts WHERE target='member0'"),
        1
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM attempts WHERE target='member1'"),
        1
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn real_room_daily_max_exact_message_restart_and_raised_max() {
    let mut f = Fixture::new().await;
    f.config.budget.daily_max_usd = 0.000045;
    f.fake.server.reset().await;
    f.fake.catalog(serde_json::json!({"data":[
        {"id":"fixture/member0","context_length":1000000,"pricing":{"prompt":"0.000000000001","completion":"0.000000000002"}},
        {"id":"fixture/member1","context_length":1000000,"pricing":{"prompt":"0.000000000001","completion":"0.000000000002"}},
        {"id":"fixture/judge","context_length":1000000,"pricing":{"prompt":"0.000000000001","completion":"0.000000000002"}}
    ]})).await;
    f.fake
        .completions(vec![
            streaming("first", "stop"),
            streaming("raised", "stop"),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 paid")).await;
    f.finals(1).await;
    // The refusal scenario needs a full budget on either side of midnight.
    // Verify the real charge first, then seed a separate known next-day balance.
    let db = f.db();
    assert_eq!(
        db.query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        45
    );
    let outstanding: (i64,i64) = db.query_row(
        "SELECT COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily",
        [], |r| Ok((r.get(0)?,r.get(1)?))
    ).unwrap();
    assert_eq!(outstanding, (0, 0));
    let paid_day: String = db
        .query_row(
            "SELECT day FROM spend_daily WHERE spent_micros=45",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let next = chrono::NaiveDate::parse_from_str(&paid_day, "%Y-%m-%d")
        .unwrap()
        .succ_opt()
        .unwrap()
        .to_string();
    db.execute(
        "INSERT INTO spend_daily VALUES (?,45,0,0) ON CONFLICT(day) DO UPDATE SET spent_micros=45",
        [&next],
    )
    .unwrap();
    drop(db);
    let refused = room.submit(f.request("@member0 refused")).await;
    assert!(
        matches!(&refused, RequestResult::Rejected { error,.. }
        if error.code==ErrorCode::DAILY_MAX_REACHED && error.text.as_str().contains("daily limit")),
        "{refused:?}"
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
    f.config.budget.daily_max_usd = 1.;
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(
        f.scalar("SELECT SUM(reported_cost_micros) FROM attempts"),
        45
    );
    assert_eq!(f.scalar("SELECT SUM(spent_micros) FROM spend_daily"), 90);
    f.assert_daily_projection(&room.state().await);
    room.submit(f.request("@member0 raised cap")).await;
    f.finals(2).await;
    assert_eq!(
        f.scalar("SELECT SUM(reported_cost_micros) FROM attempts"),
        90
    );
    assert_eq!(f.scalar("SELECT SUM(spent_micros) FROM spend_daily"), 135);
    f.assert_daily_projection(&room.state().await);
    let before = f.scalar("SELECT SUM(spent_micros) FROM spend_daily");
    room.submit(Request::Clear {
        request_id: EventId::new(),
    })
    .await;
    assert_eq!(
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        before
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn missing_cost_unknown_count_and_current_reservations_survive_restart() {
    let f = Fixture::new().await;
    f.fake.completions(vec![missing_cost()]).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 cost unknown")).await;
    f.finals(1).await;
    let original: (String, i64, i64, i64) = f.db().query_row(
        "SELECT day,spent_micros,reserved_micros,unknown_calls FROM spend_daily WHERE unknown_calls=1",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))
    ).unwrap();
    assert_eq!(original.1, 0);
    assert_eq!(original.3, 1);
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    assert_eq!(f.scalar("SELECT SUM(spent_micros) FROM spend_daily"), 0);
    assert_eq!(
        f.scalar("SELECT SUM(reserved_micros) FROM spend_daily"),
        original.2
    );
    f.assert_daily_projection(&room.state().await);
    room.shutdown().await.unwrap();
    let room = f.open(OpenMode::Interactive).await;
    let restored: (i64, i64, i64) = f
        .db()
        .query_row(
            "SELECT spent_micros,reserved_micros,unknown_calls FROM spend_daily WHERE day=?",
            [&original.0],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(restored, (original.1, original.2, original.3));
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    assert_eq!(f.scalar("SELECT SUM(spent_micros) FROM spend_daily"), 0);
    assert_eq!(
        f.scalar("SELECT SUM(reserved_micros) FROM spend_daily"),
        original.2
    );
    f.assert_daily_projection(&room.state().await);
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn no_wait_and_receipt_replay_resume_once_on_interactive_restart() {
    let f = Fixture::new().await;
    f.fake.completions(vec![streaming("resumed", "stop")]).await;
    let request = f.request("@member0 dormant");
    let room = f.open(OpenMode::OneShot).await;
    let receipt = room.submit_commit_only(request.clone()).await;
    assert!(matches!(
        receipt,
        RequestResult::Accepted {
            cursor: Some(_),
            ..
        }
    ));
    room.shutdown().await.unwrap();
    assert!(f.fake.captured_bodies().await.is_empty());
    let room = f.open(OpenMode::OneShot).await;
    assert_eq!(room.submit_commit_only(request.clone()).await, receipt);
    room.shutdown().await.unwrap();
    assert!(f.fake.captured_bodies().await.is_empty());
    let room = f.open(OpenMode::Interactive).await;
    f.finals(1).await;
    assert_eq!(room.submit(request).await, receipt);
    room.shutdown().await.unwrap();
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
}

#[tokio::test]
async fn targeted_stop_preserves_other_inflight_work_and_blocks_late_result() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![
            delayed(Duration::from_millis(500)),
            delayed(Duration::from_millis(500)),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@all stop only one")).await;
    f.wait(|| f.scalar("SELECT COUNT(*) FROM attempts") == 2)
        .await;
    assert!(matches!(
        room.submit(Request::Stop {
            request_id: EventId::new(),
            target: Some("member0".parse().unwrap())
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    f.finals(1).await;
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work WHERE target='member0' AND status='cancelled'"),
        1
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work WHERE target='member1' AND status='completed'"),
        1
    );
    room.shutdown().await.unwrap();
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final' AND sender='member0'"),
        0
    );
}

#[tokio::test]
async fn credentials_and_provider_reasoning_never_reach_feed_export_debug_or_sqlite() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![streaming("public answer", "stop")])
        .await;
    assert!(!format!("{:?}", f.config).contains(KEY));
    let client = squad_agents::openrouter::OpenRouterClient::new(&f.fake.base_url(), KEY).unwrap();
    assert!(!format!("{client:?}").contains(KEY));
    let room = f.open(OpenMode::Interactive).await;
    let mut feed = room.subscribe();
    room.submit(f.request("@member0 privacy check")).await;
    f.finals(1).await;
    let mut observed = format!("{:?}", room.state().await);
    while let Ok(item) = feed.try_recv() {
        observed.push_str(&format!("{item:?}"));
    }
    observed.push_str(&room.export(ExportScope::Room, None).await.unwrap());
    for forbidden in [KEY, "PRIVATE REASONING", "PRIVATE DETAILS"] {
        assert!(!observed.contains(forbidden));
    }
    for request in f.fake.server.received_requests().await.unwrap() {
        assert!(
            request
                .url
                .host_str()
                .is_some_and(|h| h == "127.0.0.1" || h == "localhost")
        );
        assert!(!String::from_utf8_lossy(&request.body).contains(KEY));
    }
    // Pin SQLite's sidecar lifetime while scanning every persisted file. The
    // writer closes asynchronously, so directory enumeration alone races WAL cleanup.
    let scan_guard = f.db();
    scan_guard
        .execute_batch("BEGIN; SELECT COUNT(*) FROM events;")
        .unwrap();
    room.shutdown().await.unwrap();
    for entry in std::fs::read_dir(&f.config.data_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            let bytes = std::fs::read(path).unwrap();
            for forbidden in [KEY, "PRIVATE REASONING", "PRIVATE DETAILS"] {
                assert!(
                    !bytes
                        .windows(forbidden.len())
                        .any(|w| w == forbidden.as_bytes())
                );
            }
        }
    }
}

#[tokio::test]
async fn ordinary_missing_cost_must_retain_a_positive_priced_reservation() {
    let f = Fixture::new().await;
    f.fake.completions(vec![missing_cost()]).await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 retain uncertain charge"))
        .await;
    f.finals(1).await;
    let state = room.state().await;
    room.shutdown().await.unwrap();
    f.assert_daily_projection(&state);
    assert!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily") > 0);
}
#[tokio::test]
async fn delayed_cancelled_receipt_releases_its_hold_without_another_completion() {
    let f = Fixture::new().await;
    let delayed_id = "gen-late-failed-charge";
    let (provider, room) =
        reopen_with_interrupted_reply(&f, delayed_id, "@member0 recover a disconnected call").await;
    let original: (String, i64, String) = f
        .db()
        .query_row(
            "SELECT work_id,attempt,provider_request_id FROM attempts",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(original.1, 1);
    assert_eq!(original.2, delayed_id);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0
    );
    let raw: String = f
        .db()
        .query_row(
            "SELECT error_json FROM work WHERE work_id=?",
            [&original.0],
            |row| row.get(0),
        )
        .unwrap();
    let failure: ErrorPayload = serde_json::from_str(&raw).unwrap();
    assert_eq!(failure.code, ErrorCode::WORK_CANCELLED);
    let recovery = failure.recovery.unwrap();
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    assert!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily") > 0);
    assert_eq!(provider.count() + f.fake.captured_bodies().await.len(), 1);
    f.fake
        .generation(
            delayed_id,
            serde_json::json!({
                "tokens_prompt": 11, "tokens_completion": 17, "total_cost": 0.014
            }),
        )
        .await;
    f.wait(|| f.scalar("SELECT SUM(unknown_calls) FROM spend_daily") == 0)
        .await;
    assert_eq!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily"), 0);
    assert_eq!(
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        14_000
    );
    let observed: (String, i64, i64, String) = f
        .db()
        .query_row(
            "SELECT a.outcome,a.reported_cost_micros,a.unresolved,s.state
         FROM attempts a JOIN admission_starts s
            ON s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt
         WHERE a.work_id=? AND a.attempt=?",
            rusqlite::params![original.0, original.1],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(observed, ("cancelled".into(), 14_000, 0, "settled".into()));
    assert_eq!(provider.count() + f.fake.captured_bodies().await.len(), 1);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT work_id,attempt,provider_request_id FROM attempts",
                [],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?
                ))
            )
            .unwrap(),
        original
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0
    );
    room.shutdown().await.unwrap();
    assert_eq!(
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        14_000
    );
}

#[tokio::test]
async fn delayed_receipt_survives_clear_and_reopen_with_its_original_attempt() {
    let f = Fixture::new().await;
    let delayed_id = "gen-late-cleared-charge";
    let (provider, room) = reopen_with_interrupted_reply(
        &f,
        delayed_id,
        "@member0 keep the original billing identity",
    )
    .await;
    let original: (String, i64, String) = f
        .db()
        .query_row(
            "SELECT work_id,attempt,provider_request_id FROM attempts",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(original.1, 1);
    assert_eq!(original.2, delayed_id);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts"), 1);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0
    );
    let raw: String = f
        .db()
        .query_row(
            "SELECT error_json FROM work WHERE work_id=?",
            [&original.0],
            |row| row.get(0),
        )
        .unwrap();
    let failure: ErrorPayload = serde_json::from_str(&raw).unwrap();
    assert_eq!(failure.code, ErrorCode::WORK_CANCELLED);
    let recovery = failure.recovery.unwrap();
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    assert!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily") > 0);
    let cleared = room
        .submit(Request::Clear {
            request_id: EventId::new(),
        })
        .await;
    assert!(matches!(cleared, RequestResult::Accepted { .. }));
    room.shutdown().await.unwrap();
    drop(room);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    f.fake
        .generation(
            delayed_id,
            serde_json::json!({
                "tokens_prompt": 11, "tokens_completion": 17, "total_cost": 0.014
            }),
        )
        .await;
    let reopened = f.open(OpenMode::OneShot).await;
    f.wait(|| f.scalar("SELECT SUM(unknown_calls) FROM spend_daily") == 0)
        .await;
    assert_eq!(f.scalar("SELECT SUM(reserved_micros) FROM spend_daily"), 0);
    assert_eq!(
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        14_000
    );
    assert_eq!(provider.count() + f.fake.captured_bodies().await.len(), 1);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT work_id,attempt,provider_request_id FROM attempts",
                [],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?
                ))
            )
            .unwrap(),
        original
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        0
    );
    let visible = reopened.page_events(None, 500).await.unwrap();
    assert!(!serde_json::to_string(&visible).unwrap().contains("partial"));
    assert!(
        !serde_json::to_string(&visible)
            .unwrap()
            .contains("replacement")
    );
    reopened.shutdown().await.unwrap();
    assert_eq!(
        f.scalar("SELECT SUM(spent_micros) FROM spend_daily"),
        14_000
    );
}

#[tokio::test]
async fn work_receipt_sweeper_preserves_startup_probe_ownership() {
    let mut f = Fixture::new().await;
    // This test exercises a sent alias probe, which must have a held catalog price.
    let models = f
        .config
        .agents
        .iter()
        .map(|a| a.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .chain(std::iter::once("~fixture/member0-alias".into()))
        .map(|id| {
            serde_json::json!({"id":id,"context_length":1000000,
            "top_provider":{"max_completion_tokens":65536},
            "supported_parameters":["reasoning","response_format","structured_outputs"],
            "pricing":{"prompt":"0.000001","completion":"0.000002"}})
        })
        .collect::<Vec<_>>();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":models})))
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    f.config.agents[0].model = "~fixture/member0-alias".into();
    f.fake.completions(vec![streaming("healthy", "stop")]).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .and(body_partial_json(
            serde_json::json!({"model":"~fixture/member0-alias"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id":"gen-unpriced-startup", "model":"fixture/member0",
            "choices":[{"message":{"role":"assistant","content":"ok"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":11,"completion_tokens":17}
        })))
        .with_priority(1)
        .expect(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM attempts WHERE context_id='probe:member0' AND unresolved=1"),
        1
    );
    let result = room
        .submit(f.request("@member1 continue ordinary work"))
        .await;
    assert!(matches!(result, RequestResult::Accepted { .. }));
    f.finals(1).await;
    room.shutdown().await.unwrap();
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM attempts WHERE context_id='probe:member0' AND unresolved=1"),
        1
    );
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
}

#[tokio::test]
async fn identified_live_eof_keeps_the_first_hold_and_uses_one_fresh_attempt() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![
            disconnected(),
            raw_sse(stream_body_chunked_with_identity(
                "bounded replacement",
                "stop",
                100,
                "m6-after-definite-eof",
                "fixture/member0",
            )),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(f.request("@member0 finish after a definite failed stream"))
            .await,
        RequestResult::Accepted { .. }
    ));
    f.finals(1).await;
    let db = f.db();
    let records = db
        .prepare(
            "SELECT a.attempt,a.outcome,s.provider_request_id,s.state,s.amount_micros
         FROM attempts a JOIN admission_starts s
           ON s.generation_work_id=a.work_id AND s.generation_attempt=a.attempt
         ORDER BY a.attempt",
        )
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get::<_, u32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(records.len(), 2);
    let first = &records[0];
    let second = &records[1];
    assert_eq!(
        (
            first.0,
            first.1.as_str(),
            first.2.as_str(),
            first.3.as_str()
        ),
        (1, "failed", GENERATION, "unknown")
    );
    assert!(first.4 > 0);
    assert_eq!(
        (
            second.0,
            second.1.as_str(),
            second.2.as_str(),
            second.3.as_str()
        ),
        (2, "completed", "m6-after-definite-eof", "settled")
    );
    assert_eq!(
        f.scalar("SELECT SUM(reserved_micros) FROM spend_daily"),
        first.4
    );
    assert_eq!(f.scalar("SELECT SUM(unknown_calls) FROM spend_daily"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
    room.shutdown().await.unwrap();
}
