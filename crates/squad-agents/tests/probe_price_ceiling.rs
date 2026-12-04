//! Request-body regressions: fixtures never contact a provider.
use serde_json::{Value, json};
use squad_agents::openrouter::OpenRouterClient;
use std::time::Duration;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

fn catalog_model(id: &str, pricing: Value) -> squad_agents::resolver::Model {
    squad_agents::resolver::Model {
        id: id.into(),
        context_length: 1024,
        output_limit: 128,
        supported_parameters: vec![],
        reasoning_efforts: vec![],
        pricing,
    }
}

async fn captured_probe(model: squad_agents::resolver::Model, bound: Option<Value>) -> Value {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices":[{"message":{"content":"OK"},"finish_reason":"stop"}]
        })))
        .expect(1)
        .mount(&server)
        .await;
    let mut client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    if let Some(ceiling) = bound {
        client = client.with_price_limits(std::collections::BTreeMap::from([(
            model.id.clone(),
            ceiling,
        )]));
    }
    client
        .contest_probe(&model, "Reply OK", 32, None, Duration::from_secs(2))
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    serde_json::from_slice(&requests[0].body).unwrap()
}

#[tokio::test]
async fn paid_contest_probe_carries_catalog_price_ceiling() {
    let body = captured_probe(
        catalog_model(
            "fixture/paid",
            json!({"prompt":"0.00000002","completion":"0.00000020"}),
        ),
        None,
    )
    .await;
    assert_eq!(
        body.pointer("/provider/max_price"),
        Some(&json!({
            "prompt":0.02,"completion":0.20,"request":0
        }))
    );
}

#[tokio::test]
async fn free_contest_probe_carries_zero_provider_price_ceiling() {
    let body = captured_probe(
        catalog_model("fixture/free:free", json!({"prompt":"0","completion":"0"})),
        None,
    )
    .await;
    assert_eq!(
        body.pointer("/provider/max_price"),
        Some(&json!({
            "prompt":0.0,"completion":0.0,"request":0
        }))
    );
}

#[tokio::test]
async fn contest_probe_preserves_a_stricter_bound_quote() {
    let ceiling = json!({"prompt":0.01,"completion":0.1,"request":0});
    let body = captured_probe(
        catalog_model(
            "fixture/frozen",
            json!({"prompt":"0.00000002","completion":"0.00000020"}),
        ),
        Some(ceiling.clone()),
    )
    .await;
    assert_eq!(body.pointer("/provider/max_price"), Some(&ceiling));
}

#[tokio::test]
async fn contest_probe_never_relaxes_a_free_catalog_ceiling() {
    let body = captured_probe(
        catalog_model("fixture/zero", json!({"prompt":"0","completion":"0"})),
        Some(json!({"prompt":1,"completion":1,"request":1})),
    )
    .await;
    assert_eq!(
        body.pointer("/provider/max_price"),
        Some(&json!({"prompt":0.0,"completion":0.0,"request":0}))
    );
}

#[tokio::test]
async fn contest_probe_rejects_missing_or_invalid_prices_before_http() {
    use squad_agents::openrouter::TransportError;
    let server = MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    for pricing in [
        json!({}),
        json!({"prompt":"0","completion":"NaN"}),
        json!({"prompt":"-1","completion":"0"}),
    ] {
        let model = catalog_model("fixture/unpriced", pricing);
        assert_eq!(
            client
                .contest_probe(&model, "Reply OK", 32, None, Duration::from_secs(2))
                .await,
            Err(TransportError::InvalidConfiguration)
        );
    }
    let model = catalog_model("fixture/unbound", json!({"prompt":"0","completion":"0"}));
    let bound = client.with_price_limits(Default::default());
    assert_eq!(
        bound
            .contest_probe(&model, "Reply OK", 32, None, Duration::from_secs(2))
            .await,
        Err(TransportError::InvalidConfiguration)
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}
