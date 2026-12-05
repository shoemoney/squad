#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};
use wiremock::ResponseTemplate;

async fn above_threshold_paid_room() -> (Fixture, squad_core::room::RoomHandle) {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.ordinary_confirm_micros = 0;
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
    let (f, room) = above_threshold_paid_room().await;
    let result = room.submit(Request::Ping).await;
    assert!(f.fake.captured_bodies().await.is_empty(), "{result:?}");
    assert!(
        matches!(result, RequestResult::PendingConfirmation { .. }),
        "{result:?}"
    );
    assert_eq!(
        f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
        0
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn forced_ping_is_only_a_cache_option_and_cannot_approve_paid_work() {
    let (f, room) = above_threshold_paid_room().await;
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
