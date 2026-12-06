mod support;
use support::*;

#[tokio::test]
async fn local_no_wait_result_has_no_cursor_or_ack() {
    let room = FakeRoom::default();
    let (code, output, _) = send(&room, &args("/who", true, true), None).await;
    assert_eq!(code, 0);
    assert!(room.requests.borrow().is_empty());
    insta::assert_snapshot!(normalize(&output), @r#"{"requestId":"01900000-0000-7000-8000-000000000001","result":{"command":"who","state":{"room":"main"}},"schemaVersion":1,"type":"command.result"}"#);
}
