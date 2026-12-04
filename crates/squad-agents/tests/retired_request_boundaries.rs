use futures::StreamExt;
use squad_agents::{openrouter::*, resolver::normalize_catalog};
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

fn request() -> ChatRequest {
    ChatRequest {
        model: "openrouter/free".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "Reply OK".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 1024,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::OrdinaryReply,
    }
}

#[tokio::test]
async fn retired_health_probe_and_stream_never_form_a_wire_body_or_send() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"choices":[{"message":{"content":"OK"}}]})),
        )
        .expect(0)
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), "fixture-key").unwrap();
    assert!(request().body().is_err(), "a retired wire body was formed");
    let model = normalize_catalog(serde_json::json!({"data":[{"id":"openrouter/free","context_length":1024,"pricing":{"prompt":"0","completion":"0"}}]})).unwrap().remove("openrouter/free").unwrap();
    for result in [
        client.probe_alias(&model.id, 16).await,
        client
            .ping(&model.id, 16, None, Duration::from_secs(1))
            .await,
        client
            .contest_probe(&model, "Reply OK", 16, None, Duration::from_secs(1))
            .await,
    ] {
        assert!(result.unwrap_err().to_string().contains("MODEL_RETIRED"));
    }
    let events = client
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(matches!(
        events.first(),
        Some(StreamEvent::AttemptFailed { attempt: 0, .. })
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn explicit_keep_is_verified_and_scoped_to_one_client() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"openrouter/free","context_length":1024,"pricing":{"prompt":"0","completion":"0"}}]}))).expect(1).mount(&server).await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"choices":[{"message":{"content":"OK"}}]})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let original = OpenRouterClient::new(&format!("{}/", server.uri()), "fixture-key").unwrap();
    let permitted = original
        .clone()
        .with_retired_model_for_run("openrouter/free")
        .await
        .unwrap();
    assert!(original.check_model_retirement("openrouter/free").is_err());
    assert!(request().body().is_err());
    permitted
        .with_price_limits(std::collections::BTreeMap::from([(
            "openrouter/free".into(),
            serde_json::json!({"prompt":0,"completion":0,"request":0}),
        )]))
        .ping("openrouter/free", 16, None, Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn keep_cannot_authorize_a_model_missing_from_fresh_inventory() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[]})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), "fixture-key").unwrap();
    assert!(
        client
            .with_retired_model_for_run("openrouter/free")
            .await
            .unwrap_err()
            .to_string()
            .contains("MODEL_RETIRED")
    );
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method == "GET")
    );
}
