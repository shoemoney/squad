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
    assert!(
        result.is_err(),
        "direct force must surface the required quote review"
    );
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
