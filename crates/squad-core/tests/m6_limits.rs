#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::*;

#[tokio::test]
async fn real_room_feed_lag_recovers_whole_commits_after_last_seen_cursor() {
    let f = Fixture::new().await;
    let room = f.open(OpenMode::OneShot).await;
    let mut feed = room.subscribe();
    let set = || Request::SetVars {
        request_id: EventId::new(),
        updates: vec![VariableUpdate {
            name: VariableName::Rounds,
            value: 3,
        }],
    };
    let result = room.submit(set()).await;
    let RequestResult::Accepted { cursor, .. } = result else {
        panic!("variable update must commit: {result:?}")
    };
    // OneShot limits dispatch to invocation-owned work; it still starts member
    // workers, whose idle presence/heartbeats are part of the ephemeral feed.
    // Commit-only updates must not produce deltas or any other feed items.
    let first = loop {
        match feed.recv().await.unwrap() {
            FeedItem::Presence(event) => {
                assert!(matches!(event.content, EnvelopePayload::Presence(_)));
            }
            FeedItem::Committed(event) => {
                assert_eq!(Some(event.commit.seq), cursor);
                assert!(matches!(event.content, EnvelopePayload::VarChange(_)));
                break event;
            }
            other => panic!("unexpected feed item in commit-only mode: {other:?}"),
        }
    };
    for _ in 0..constants::FEED_CAPACITY + 1 {
        assert!(matches!(
            room.submit(set()).await,
            RequestResult::Accepted { .. }
        ));
    }
    assert!(matches!(
        feed.try_recv(),
        Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_))
    ));
    let mut cursor = first.commit.seq;
    let mut count = 0;
    loop {
        let page = room.events_after(Some(cursor), 500).await.unwrap();
        if page.is_empty() {
            break;
        }
        for event in page {
            assert!(event.commit.seq > cursor);
            event.validate().unwrap();
            cursor = event.commit.seq;
            count += 1;
        }
    }
    assert_eq!(count, constants::FEED_CAPACITY + 1);
    for limit in [0, 501, usize::MAX] {
        assert_eq!(
            room.page_events(None, limit).await.unwrap_err().code,
            ErrorCode::INVALID_COMMAND
        );
    }
    room.shutdown().await.unwrap();
}
