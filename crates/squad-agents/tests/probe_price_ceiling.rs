//! Request-body regressions: fixtures never contact a provider.
use serde_json::{Value, json};
use squad_agents::openrouter::OpenRouterClient;
use std::time::Duration;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

async fn captured_probe(model: &str) -> Value {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices":[{"message":{"content":"OK"},"finish_reason":"stop"}]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    client
        .contest_probe(model, "Reply OK", 32, None, Duration::from_secs(2))
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    serde_json::from_slice(&requests[0].body).unwrap()
}

#[tokio::test]
async fn paid_contest_probe_carries_catalog_price_ceiling() {
    let body = captured_probe("fixture/paid").await;
    assert_eq!(
        body.pointer("/provider/max_price"),
        Some(&json!({
            "prompt":0.02,"completion":0.20,"request":0
        }))
    );
}

#[tokio::test]
async fn free_contest_probe_carries_zero_provider_price_ceiling() {
    let body = captured_probe("fixture/free:free").await;
    assert_eq!(
        body.pointer("/provider/max_price"),
        Some(&json!({
            "prompt":0,"completion":0,"request":0
        }))
    );
}
