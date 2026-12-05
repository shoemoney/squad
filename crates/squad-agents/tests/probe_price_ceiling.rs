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

#[tokio::test]
async fn every_nonstream_model_request_preserves_paid_and_free_price_bounds() {
    let mut missing = Vec::new();
    for free in [false, true] {
        for path in ["ping", "contest", "alias16", "alias2048"] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_json(json!({"choices":[{"message":{"content":"OK"}}]})),
                )
                .expect(1)
                .mount(&server)
                .await;
            let id = if path.starts_with("alias") {
                "~fixture/latest"
            } else {
                "fixture/check"
            };
            let pricing = if free {
                json!({"prompt":"0","completion":"0"})
            } else {
                json!({"prompt":"0.00000002","completion":"0.00000020"})
            };
            let model = catalog_model(id, pricing.clone());
            let ceiling = squad_protocol::provider_price_ceiling(&pricing).unwrap();
            let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture")
                .unwrap()
                .with_price_limits(std::collections::BTreeMap::from([(
                    id.into(),
                    ceiling.clone(),
                )]))
                .with_price_limits(std::collections::BTreeMap::from([(
                    id.into(),
                    json!({"prompt":1,"completion":1,"request":1}),
                )]));
            match path {
                "ping" => {
                    client
                        .ping_with_cancel(
                            id,
                            32,
                            None,
                            Duration::from_secs(2),
                            &tokio_util::sync::CancellationToken::new(),
                        )
                        .await
                        .unwrap();
                }
                "contest" => {
                    client
                        .contest_probe(&model, "OK", 32, None, Duration::from_secs(2))
                        .await
                        .unwrap();
                }
                "alias16" => {
                    client.probe_alias(id, 16).await.unwrap();
                }
                _ => {
                    client
                        .probe_alias_with_reasoning(id, 2048, Some("low"))
                        .await
                        .unwrap();
                }
            }
            let requests = server.received_requests().await.unwrap();
            let body: Value = serde_json::from_slice(&requests[0].body).unwrap();
            if body.pointer("/provider/max_price") != Some(&ceiling) {
                missing.push(format!(
                    "{path}, free={free}: {:?}",
                    body.pointer("/provider/max_price")
                ));
            }
        }
    }
    assert!(missing.is_empty(), "Missing ceilings: {missing:?}");
}

#[tokio::test]
async fn unbounded_nonstream_checks_fail_before_http() {
    use squad_agents::openrouter::TransportError;
    let server = MockServer::start().await;
    let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
    for bound in [
        None,
        Some(json!({})),
        Some(json!({"prompt":-1,"completion":0,"request":0})),
    ] {
        let checked = if let Some(ceiling) = bound {
            client
                .clone()
                .with_price_limits(std::collections::BTreeMap::from([
                    ("fixture/check".into(), ceiling.clone()),
                    ("~fixture/latest".into(), ceiling),
                ]))
        } else {
            client.clone()
        };
        assert_eq!(
            checked
                .ping("fixture/check", 16, None, Duration::from_secs(2))
                .await,
            Err(TransportError::InvalidConfiguration)
        );
        for tokens in [16, 2048] {
            assert_eq!(
                checked.probe_alias("~fixture/latest", tokens).await,
                Err(TransportError::InvalidConfiguration)
            );
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn price_filtered_nonstream_404_preserves_model_and_cap_with_labelled_recovery() {
    use squad_agents::openrouter::ProviderFailureKind;
    for path in ["ping", "contest", "alias"] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(404)
                    .set_body_json(json!({"error":{"code":404,"message":"No endpoints found"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let id = if path == "alias" {
            "~fixture/latest"
        } else {
            "fixture/check"
        };
        let ceiling = json!({"prompt":0.02,"completion":0.2,"request":0});
        let client = OpenRouterClient::new(&format!("{}/", server.uri()), "fixture")
            .unwrap()
            .with_price_limits(std::collections::BTreeMap::from([(
                id.into(),
                ceiling.clone(),
            )]));
        let error = match path {
            "ping" => client
                .ping(id, 32, None, Duration::from_secs(2))
                .await
                .unwrap_err(),
            "contest" => client
                .contest_probe(
                    &catalog_model(id, json!({"prompt":"0.00000002","completion":"0.0000002"})),
                    "OK",
                    32,
                    None,
                    Duration::from_secs(2),
                )
                .await
                .unwrap_err(),
            _ => client.probe_alias(id, 16).await.unwrap_err(),
        };
        assert_ne!(
            error.failure_kind(),
            Some(ProviderFailureKind::ModelUnavailable),
            "{path}: {error}"
        );
        assert!(!error.retryable());
        let text = error.to_string();
        for expected in [
            "No provider within the selected price",
            "Retry",
            "cheaper",
            "refresh",
            "cancel",
        ] {
            assert!(
                text.contains(expected),
                "{path}: missing {expected}: {text}"
            );
        }
        for invented_key in ["[1]", "[2]", "[3]", "[Esc]"] {
            assert!(
                !text.contains(invented_key),
                "transport advice must not invent UI bindings: {text}"
            );
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        let body: Value = serde_json::from_slice(&requests[0].body).unwrap();
        assert_eq!(body.pointer("/provider/max_price"), Some(&ceiling));
    }
}
