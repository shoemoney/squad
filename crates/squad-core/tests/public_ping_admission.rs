#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::Fixture;
use wiremock::ResponseTemplate;

// The generic workflow recorder excludes ping prompts by design.
async fn posts(f: &Fixture) -> Vec<serde_json::Value> {
    f.fake
        .server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|request| request.method == "POST")
        .map(|request| serde_json::from_slice(&request.body).unwrap())
        .collect()
}

async fn ping_room(threshold: u64, free: bool) -> (Fixture, squad_core::room::RoomHandle) {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.ordinary_confirm_micros = threshold;
    if free {
        f.replace_catalog("0", "0").await;
    }
    f.fake
        .completions(vec![
            ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id":"member-ping", "model":"fixture/member0",
                "choices":[{"message":{"content":"ok"},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":5,"completion_tokens":3,"cost":0.000012}
            })),
            ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id":"judge-ping", "model":"fixture/judge",
                "choices":[{"message":{"content":"ok"},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":5,"completion_tokens":3,"cost":0.000012}
            })),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    // A historical startup scan paid for these bindings. Its prior consent
    // cannot approve a later paid diagnostic.
    let writes = f.db().execute(
        "UPDATE startup_resolution SET snapshot_json=json_set(snapshot_json,'$.roomProbeChoices',json(?))
         WHERE id=1",
        [r#"{"member0":{"fixture/member0":true},"judge":{"fixture/judge":true}}"#],
    ).unwrap();
    assert_eq!(writes, 1);
    assert!(posts(&f).await.is_empty());
    (f, room)
}

#[tokio::test]
async fn public_room_ping_request_holds_above_threshold_until_exact_review() {
    let (f, room) = ping_room(0, false).await;
    let result = room.submit(Request::Ping).await;
    assert!(posts(&f).await.is_empty(), "{result:?}");
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    else {
        panic!("expected exact review, got {result:?}");
    };
    assert!(review.quote.upper_bound_micros > 0);
    assert_eq!(
        room.state().await.pending_preflights,
        [PendingPreflight::Question(review.clone())]
    );
    assert!(review.work_ids.is_empty());
    assert_eq!(
        f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
        0
    );
    let confirm = Request::QuestionConfirm {
        request_id: EventId::new(),
        run_id: review.run_id,
        confirm: true,
    };
    let result = room.submit(confirm.clone()).await;
    assert!(matches!(result, RequestResult::Internal(_)), "{result:?}");
    let bodies = posts(&f).await;
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert!(bodies.iter().all(|body| body["stream"] == false));
    assert!(room.state().await.pending_preflights.is_empty());
    room.submit(confirm).await;
    assert_eq!(posts(&f).await.len(), 2);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn forced_ping_is_only_a_cache_option_and_cannot_approve_paid_work() {
    let (f, room) = ping_room(0, false).await;
    let result = room.ping(true).await;
    assert!(posts(&f).await.is_empty(), "{result:?}");
    let error = result.expect_err("direct force must surface the required quote review");
    assert_eq!(error.code, ErrorCode::INVALID_STATE_TRANSITION);
    let state = room.state().await;
    let [PendingPreflight::Question(review)] = state.pending_preflights.as_slice() else {
        panic!("direct Ping must leave an actionable review");
    };
    assert!(error.message.contains(&review.run_id.to_string()));
    assert_eq!(
        f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
        0
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn paid_ping_at_or_below_threshold_runs_without_review() {
    let (f, room) = ping_room(2_000_000, false).await;
    let result = room.submit(Request::Ping).await;
    assert!(matches!(result, RequestResult::Internal(_)), "{result:?}");
    assert_eq!(posts(&f).await.len(), 2);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn free_ping_stays_free_with_zero_confirmation_threshold() {
    let (f, room) = ping_room(0, true).await;
    let result = room.submit(Request::Ping).await;
    assert!(matches!(result, RequestResult::Internal(_)), "{result:?}");
    let bodies = posts(&f).await;
    assert_eq!(bodies.len(), 2, "{result:?}");
    assert!(bodies.iter().all(|body| body["provider"]["max_price"]
        == serde_json::json!({"prompt":0.0,"completion":0.0,"request":0})));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn ping_repriced_at_physical_start_returns_an_approvable_replacement() {
    for (prompt_price, completion_price, increases) in [
        ("0.000004", "0.000008", true),
        ("0.0000005", "0.000001", false),
    ] {
        let (f, room) = ping_room(0, false).await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(original),
            ..
        } = room.submit(Request::Ping).await
        else {
            panic!("expected initial Ping review");
        };
        assert!(posts(&f).await.is_empty());
        // Change the catalog in the permit's prepare transaction. The
        // invocation still carries its original contract into physical Start.
        f.db()
            .execute_batch(&format!(
                "CREATE TRIGGER reprice_ping_at_start AFTER INSERT ON admission_starts
             WHEN NEW.run_id LIKE 'room-ping:%' AND NEW.scope='fixture/judge'
             BEGIN UPDATE catalog SET pricing_json=json_set(pricing_json,
                 '$.prompt','{prompt_price}','$.completion','{completion_price}')
             WHERE slug='fixture/judge'; END;"
            ))
            .unwrap();
        let first = Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: original.run_id,
            confirm: true,
        };
        let response = room.submit(first.clone()).await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Question(replacement),
            ..
        } = response
        else {
            panic!("repriced Ping needs an actionable replacement: {response:?}");
        };
        assert_eq!(replacement.reason, QuestionReviewReason::Changed);
        assert_ne!(replacement.run_id, original.run_id);
        assert_ne!(replacement.receipt_id, original.receipt_id);
        assert_ne!(replacement.quote.fingerprint, original.quote.fingerprint);
        assert_eq!(
            replacement.quote.upper_bound_micros > original.quote.upper_bound_micros,
            increases
        );
        assert_eq!(
            room.state().await.pending_preflights,
            [PendingPreflight::Question(replacement.clone())]
        );
        assert!(posts(&f).await.is_empty());
        assert_eq!(
            f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
            0
        );
        assert_eq!(
            f.db()
                .query_row(
                    "SELECT quote_micros FROM admission_approvals
             WHERE approval_id=? AND accepted=0 AND consumed=0",
                    [&replacement.receipt_id],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            i64::try_from(replacement.quote.upper_bound_micros).unwrap()
        );
        room.submit(first).await;
        assert!(posts(&f).await.is_empty());

        let confirm = Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: replacement.run_id,
            confirm: true,
        };
        let response = room.submit(confirm.clone()).await;
        assert!(
            matches!(response, RequestResult::Internal(_)),
            "{response:?}"
        );
        let bodies = posts(&f).await;
        assert_eq!(bodies.len(), 2);
        assert_eq!(bodies[0]["model"], "fixture/judge");
        assert_eq!(
            bodies[0]["provider"]["max_price"]["prompt"],
            prompt_price.parse::<f64>().unwrap() * 1_000_000.0
        );
        room.submit(confirm).await;
        assert_eq!(posts(&f).await.len(), 2);
        room.shutdown().await.unwrap();
    }
}
