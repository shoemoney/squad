#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};
use wiremock::ResponseTemplate;

async fn paid_room(threshold: u64) -> (Fixture, squad_core::room::RoomHandle) {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.ordinary_confirm_micros = threshold;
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
    assert!(f.fake.captured_bodies().await.is_empty());
    (f, room)
}

#[tokio::test]
async fn public_room_ping_request_holds_above_threshold_until_exact_review() {
    let (f, room) = paid_room(0).await;
    let result = room.submit(Request::Ping).await;
    assert!(f.fake.captured_bodies().await.is_empty(), "{result:?}");
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    else {
        panic!("expected exact review, got {result:?}");
    };
    assert!(review.quote.upper_bound_micros > 0);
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
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 2, "{bodies:?}");
    assert!(bodies.iter().all(|body| body["stream"] == false));
    room.submit(confirm).await;
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn forced_ping_is_only_a_cache_option_and_cannot_approve_paid_work() {
    let (f, room) = paid_room(0).await;
    let result = room.ping(true).await;
    assert!(f.fake.captured_bodies().await.is_empty(), "{result:?}");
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
    let (f, room) = paid_room(2_000_000).await;
    let result = room.submit(Request::Ping).await;
    assert!(matches!(result, RequestResult::Internal(_)), "{result:?}");
    assert_eq!(f.fake.captured_bodies().await.len(), 2);
    room.shutdown().await.unwrap();
}
