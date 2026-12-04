#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};

#[tokio::test]
async fn regen_preserves_free_predecessor_choice_after_catalog_refresh() {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.debate_confirm_usd = 0.0;
    f.replace_catalog("0", "0").await;
    f.fake
        .completions(vec![
            streaming("original free answer", "stop"),
            streaming("MUST NOT RUN AS PAID", "stop"),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 preserve the free regeneration choice"))
        .await;
    f.finals(1).await;
    let class: String = f
        .db()
        .query_row(
            "SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(class, "free");
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
    drop(room);

    f.replace_catalog("0.000001", "0.000002").await;
    let room = f.open(OpenMode::Interactive).await;
    let calls = f.fake.captured_bodies().await.len();
    let result = room
        .submit(Request::Regen {
            request_id: EventId::new(),
            message_id: None,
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
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'"),
        1
    );
    assert_eq!(f.fake.captured_bodies().await.len(), calls);
    room.shutdown().await.unwrap();
}
