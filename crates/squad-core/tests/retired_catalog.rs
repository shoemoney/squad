#[path = "room_support.rs"]
mod support;
use squad_core::room::RoomHandle;
use squad_protocol::{ErrorCode, OpenMode};
use support::*;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

async fn retired_route(ping: bool, resumed: bool) {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[
            {"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}},
            {"id":"test/model","context_length":1000000,"pricing":{"prompt":"0.000001","completion":"0.000002"}}
        ]}))).mount(&server).await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let mut saved = config(root.path());
    saved.agents[0].model = "openrouter/free".into();
    saved.ping.enabled = ping;
    // Resume restores the same saved selection before core opens the room.
    let restored = if resumed { saved.clone() } else { saved };
    let error = match RoomHandle::open_with_launcher(
        restored,
        "main",
        OpenMode::OneShot,
        client(&server),
        &Launcher::default(),
    )
    .await
    {
        Ok(_) => panic!("retired selection silently admitted"),
        Err(error) => error,
    };
    assert_eq!(error.code, ErrorCode::MODEL_UNAVAILABLE);
    for expected in [
        "MODEL_RETIRED",
        "retired from the built-in list",
        "no provider endpoints",
        "Pick a replacement (recommended",
        "Keep using it for this run",
        "Cancel",
    ] {
        assert!(
            error.message.contains(expected),
            "missing {expected}: {}",
            error.message
        );
    }
}

#[tokio::test]
async fn saved_setting_retirement_is_disclosed_before_checks() {
    retired_route(true, false).await;
}
#[tokio::test]
async fn resumed_selection_retirement_is_disclosed() {
    retired_route(true, true).await;
}
#[tokio::test]
async fn skipped_health_checks_cannot_bypass_retirement() {
    retired_route(false, false).await;
}
