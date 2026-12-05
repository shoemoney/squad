#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};

#[tokio::test]
async fn user_retry_executes_new_work_without_repeating_the_human_message() {
    let fixture = Fixture::new().await;
    let refused = wiremock::ResponseTemplate::new(503).set_body_json(serde_json::json!({
        "error": {"code": 503, "message": "Provider unavailable"},
        "usage": {"cost": 0}
    }));
    fixture
        .fake
        .completions(vec![
            refused.clone(),
            refused,
            streaming("recovered answer", "stop"),
        ])
        .await;
    let room = fixture.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(fixture.request("@member0 UNIQUE_RETRY_QUESTION"))
            .await,
        RequestResult::Accepted { .. }
    ));
    let original: WorkId = fixture
        .db()
        .query_row("SELECT work_id FROM work", [], |r| r.get::<_, String>(0))
        .unwrap()
        .parse()
        .unwrap();
    fixture
        .wait(|| fixture.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
        .await;
    let retry = Request::Retry {
        request_id: EventId::new(),
        work_id: original,
    };
    let receipt = room.submit(retry.clone()).await;
    assert!(matches!(receipt, RequestResult::Accepted { .. }));
    assert_eq!(room.submit(retry).await, receipt);
    fixture.finals(1).await;
    assert_eq!(
        fixture.scalar("SELECT COUNT(*) FROM events WHERE kind='user.message'"),
        1
    );
    assert_eq!(fixture.scalar("SELECT COUNT(*) FROM work"), 2);
    let calls = fixture.fake.captured_bodies().await;
    assert_eq!(calls.len(), 3);
    for request in calls {
        assert_eq!(
            request.to_string().matches("UNIQUE_RETRY_QUESTION").count(),
            1
        );
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_manual_retry_cannot_replay_a_rejected_request_unchanged() {
    let f = Fixture::new().await;
    f.fake
        .completions(vec![
            http_provider_error(400),
            streaming("MUST NOT RUN", "stop"),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(f.request("@member0 Fix this request")).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
        .await;
    let raw: String = f
        .db()
        .query_row("SELECT work_id FROM work", [], |r| r.get(0))
        .unwrap();
    let RequestResult::Rejected { error, .. } = room
        .submit(Request::Retry {
            request_id: EventId::new(),
            work_id: raw.parse().unwrap(),
        })
        .await
    else {
        panic!("unchanged retry must be refused")
    };
    assert_eq!(error.code, ErrorCode::INVALID_COMMAND);
    assert!(error.text.as_str().contains("HTTP 400"));
    assert!(error.recovery.unwrap().options.iter().any(|o| o.selected));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn explicit_retry_preserves_free_choice_and_accepted_quote() {
    let f = Fixture::new().await;
    f.replace_catalog("0", "0").await;
    f.fake
        .completions(vec![provider_error(503), provider_error(503)])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(f.request("@member0 original free choice"))
            .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
        .await;
    let (original, class): (String, String) = f
        .db()
        .query_row(
            "SELECT work_id,json_extract(scheduling_meta,'$.selectedPriceClass') FROM work",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(class, "free");
    assert!(!f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
    drop(room);

    f.replace_catalog("0.000001", "0.000002").await;
    let room = f.open(OpenMode::Interactive).await;
    let before = f.fake.captured_bodies().await.len();
    let result = room
        .submit(Request::Retry {
            request_id: EventId::new(),
            work_id: original.parse().unwrap(),
        })
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    else {
        panic!("{result:?}")
    };
    assert_eq!(review.reason, QuestionReviewReason::PriceClassChange);
    assert!(review.quote.upper_bound_micros > 0);
    assert!(review.work_ids.is_empty());
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 1);
    assert_eq!(f.fake.captured_bodies().await.len(), before);
    room.shutdown().await.unwrap();
}
