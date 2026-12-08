//! Recorded-shape fixtures transcribed from the provider docs; no live calls.
use futures::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};
use squad_agents::openrouter::*;
use std::{
    io::Write,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

const KEY: &str = "planted-provider-key-789";
fn request() -> ChatRequest {
    ChatRequest {
        model: "fixture/model".into(),
        messages: vec![],
        visible_ceiling: 16,
        published_output_limit: 1024,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
    }
}
#[derive(Deserialize)]
struct Case {
    status: u16,
    kind: String,
    recovery: String,
    body: Value,
    headers: std::collections::BTreeMap<String, String>,
}
#[derive(Clone)]
struct Logs(Arc<Mutex<Vec<u8>>>);
impl Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
fn inspect(error: &TransportError, case: &Case, in_flight: bool) {
    let kind = if case.kind == "InFlightBudget" && !in_flight {
        "NoCredits"
    } else {
        &case.kind
    };
    let recovery = if case.kind == "InFlightBudget" && !in_flight {
        "AddCredits"
    } else {
        &case.recovery
    };
    assert_eq!(format!("{:?}", error.failure_kind().unwrap()), kind);
    assert_eq!(format!("{:?}", error.recovery_class()), recovery);
    assert_eq!(error.http_status(), Some(case.status));
    assert_eq!(error.retryable(), recovery == "Retry");
    // Grep every public diagnostic surface and the complete source chain.
    let mut paths = format!(
        "{error}\n{error:?}\n{:?}\n{:?}",
        error.provider_reason(),
        error.provider_raw()
    );
    let mut source = std::error::Error::source(error);
    while let Some(next) = source {
        paths.push_str(&format!("{next}\n{next:?}"));
        source = next.source();
    }
    assert!(!paths.contains(KEY), "credential leaked: {kind}");
    let public = squad_protocol::public_failure::cause(
        squad_protocol::ErrorCode::PROVIDER_ERROR,
        Some(case.status),
        error.failure_kind().unwrap().message(),
    );
    assert!(error.to_string().starts_with(public), "{error}");
    assert!(
        error
            .to_string()
            .contains(&format!("details: HTTP {}", case.status))
    );

    assert!(error.to_string().len() < 1800);
    tracing::error!(error = %error, diagnostic = ?error, "provider rejection");
}
#[tokio::test]
async fn every_documented_error_is_typed_redacted_in_http_json_sse_and_logs() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/openrouter/errors.json")).unwrap();
    let logs = Logs(Arc::new(Mutex::new(Vec::new())));
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let server = MockServer::start().await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    assert!(!format!("{client:?}").contains(KEY));
    for (case_index, case) in cases.iter().enumerate() {
        // Each recorded account scenario has its own endpoint cooldown scope.
        let client =
            OpenRouterClient::new(&format!("{}/case-{case_index}/", server.uri()), KEY).unwrap();
        server.reset().await;
        let mut response = ResponseTemplate::new(case.status).set_body_json(&case.body);
        for (key, value) in &case.headers {
            response = response.insert_header(key.as_str(), value.as_str());
        }
        Mock::given(method("GET"))
            .respond_with(response)
            .mount(&server)
            .await;
        let error = client.fetch_catalog().await.unwrap_err();
        inspect(&error, case, true);
        if case.kind == "FreeQuotaExhausted" {
            let raw: Value = serde_json::from_str(error.provider_raw().unwrap()).unwrap();
            assert_eq!(
                raw.pointer("/error/metadata/quota_reset_ms")
                    .and_then(Value::as_i64),
                Some(1796342400000)
            );
        }
        // HTTP 200 can contain either a top-level or a choice-local error.
        for choice_error in [false, true] {
            let mut body = if choice_error {
                json!({"choices":[{"index":0,"error":case.body["error"],"finish_reason":"error"}]})
            } else {
                case.body.clone()
            };
            body["id"] = json!("gen-error");
            body["usage"] = json!({"prompt_tokens":10,"completion_tokens":1,"cost":0.001});
            server.reset().await;
            Mock::given(method("POST"))
                .respond_with(ResponseTemplate::new(200).set_body_json(&body))
                .mount(&server)
                .await;
            let result = client
                .clone()
                .with_price_limits(std::collections::BTreeMap::from([(
                    format!("fixture/ping-{case_index}-{choice_error}"),
                    json!({"prompt":0,"completion":0,"request":0}),
                )]))
                .ping(
                    &format!("fixture/ping-{case_index}-{choice_error}"),
                    16,
                    None,
                    Duration::from_secs(5),
                )
                .await;
            let receipt = squad_agents::resolver::ProbeAttempt::capture(16, &result);
            assert_eq!(receipt.generation_id.as_deref(), Some("gen-error"));
            assert_eq!(receipt.usage.as_ref().unwrap().cost, Some(0.001));
            inspect(result.as_ref().unwrap_err(), case, false);
            let mut json_request = request();
            json_request.model = format!("fixture/json-stream-{case_index}-{choice_error}");
            let json_events = client
                .stream(json_request, CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            let json_error = json_events
                .iter()
                .find_map(|event| match event {
                    StreamEvent::AttemptFailed { error, .. } => Some(error),
                    _ => None,
                })
                .unwrap();
            inspect(json_error, case, false);
            assert!(json_events.iter().any(
                |event| matches!(event,StreamEvent::Usage {usage,..} if usage.cost==Some(0.001))
            ));
            server.reset().await;
            // Include billing and identity on the error frame: both must survive.
            let mut frame = body;
            frame["id"] = json!("gen-error");
            frame["usage"] = json!({"prompt_tokens": 10,"completion_tokens": 1,"cost": 0.001});
            Mock::given(method("POST"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .insert_header("content-type", "text/event-stream")
                        .set_body_string(format!("data: {frame}\n\ndata: [DONE]\n\n")),
                )
                .mount(&server)
                .await;
            let mut req = request();
            req.model = format!("fixture/stream-{case_index}-{choice_error}");
            let events = client
                .stream(req, CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            let error = events
                .iter()
                .find_map(|event| match event {
                    StreamEvent::AttemptFailed { error, .. } => Some(error),
                    _ => None,
                })
                .unwrap();
            inspect(error, case, false);
            assert!(events.iter().any(
                |event| matches!(event,StreamEvent::Usage {usage,..} if usage.cost==Some(0.001))
            ));
            assert!(events.iter().any(|event| matches!(event,StreamEvent::Metadata {generation_id:Some(id),..} if id=="gen-error")));
            assert!(
                !events
                    .iter()
                    .any(|event| matches!(event, StreamEvent::Complete { .. }))
            );
        }
    }
    let captured = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(captured.contains("provider rejection"));
    assert!(!captured.contains(KEY), "key leaked in trace/error logs");
}

#[tokio::test]
async fn attribution_is_sent_on_catalog_generation_probe_and_stream() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":[]})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"choices":[{"message":{"content":"OK"}}]})),
        )
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    client.fetch_catalog().await.unwrap();
    client.generation("gen-local").await.unwrap();
    let client = client.with_price_limits(
        ["~fixture/latest", "fixture/model"]
            .into_iter()
            .map(|id| (id.into(), json!({"prompt":0,"completion":0,"request":0})))
            .collect(),
    );
    client.probe_alias("~fixture/latest", 16).await.unwrap();
    client
        .ping("fixture/model", 16, None, Duration::from_secs(5))
        .await
        .unwrap();
    let _ = client
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 5);
    for request in requests {
        assert_eq!(
            request.headers.get("http-referer").unwrap(),
            env!("CARGO_PKG_REPOSITORY")
        );
        assert_eq!(request.headers.get("x-openrouter-title").unwrap(), "Squad");
    }
}

#[test]
fn structured_output_requires_catalog_capabilities_and_compatible_provider_routing() {
    let mut model = squad_agents::resolver::Model {
        id: "fixture/model".into(),
        context_length: 8192,
        output_limit: 1024,
        supported_parameters: vec![],
        reasoning_efforts: vec![],
        pricing: json!({"prompt":"0","completion":"0"}),
    };
    let mut req = request();
    req.response_format = Some(
        json!({"type":"json_schema","json_schema":{"name":"answer","strict":true,"schema":{"type":"object","properties":{"answer":{"type":"string"}},"required":["answer"],"additionalProperties":false}}}),
    );
    for parameters in [
        vec![],
        vec!["response_format"],
        vec!["structured_outputs"],
        vec!["response_format", "structured_outputs"],
    ] {
        model.supported_parameters = parameters.into_iter().map(str::to_owned).collect();
        req.supports_structured_output = model.supports_structured_output();
        let body = req.body().unwrap();
        assert_eq!(
            body.get("response_format").is_some(),
            model.supported_parameters.len() == 2
        );
        if model.supports_structured_output() {
            assert_eq!(body["provider"]["require_parameters"], true);
        }
    }
    assert!(model.is_free());
    model.id = "fixture/paid:free".into();
    model.pricing = json!({"prompt":"0.00001","completion":"0"});
    assert!(
        !model.is_free(),
        "suffix must never override published prices"
    );
}

#[tokio::test]
async fn server_cooldowns_beyond_the_deadline_never_redispatch() {
    for (index, headers) in [
        vec![("retry-after", "600")],
        vec![("x-ratelimit-reset", "4102444800000")],
        vec![("retry-after", "18446744073709551615")],
    ]
    .into_iter()
    .enumerate()
    {
        let server = MockServer::start().await;
        let mut response = ResponseTemplate::new(429)
            .set_body_json(json!({"error":{"code":429,"message":"Rate limit exceeded"}}));
        for (key, value) in headers {
            response = response.insert_header(key, value);
        }
        Mock::given(method("POST"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
        let mut req = request();
        req.model = format!("fixture/long-wait-{index}");
        let events = tokio::time::timeout(
            Duration::from_secs(5),
            client
                .stream(req, CancellationToken::new())
                .collect::<Vec<_>>(),
        )
        .await
        .unwrap();
        assert!(events.iter().any(
            |event| matches!(event,StreamEvent::AttemptFailed {error,..} if error.rate_limited() && error.failure_kind()==Some(ProviderFailureKind::RateLimited))
        ));
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn cancellation_and_drop_close_the_http_stream_at_the_peer() {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };
    for cancel_token in [true, false] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/", listener.local_addr().unwrap());
        let peer = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut received = Vec::new();
            loop {
                let mut buffer = [0; 4096];
                let n = socket.read(&mut buffer).await.unwrap();
                assert_ne!(n, 0);
                received.extend_from_slice(&buffer[..n]);
                if let Some(end) = received.windows(4).position(|v| v == b"\r\n\r\n") {
                    let text = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
                    let length = text
                        .lines()
                        .find_map(|line| {
                            line.strip_prefix("content-length:")
                                .and_then(|v| v.trim().parse::<usize>().ok())
                        })
                        .unwrap();
                    if received.len() >= end + 4 + length {
                        break;
                    }
                }
            }
            socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n").await.unwrap();
            let frame =
                "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"}}]}\n\n";
            socket
                .write_all(format!("{:x}\r\n{frame}\r\n", frame.len()).as_bytes())
                .await
                .unwrap();
            let mut byte = [0];
            // A body dropped without EOF must close/reset the connection.
            match tokio::time::timeout(Duration::from_secs(5), socket.read(&mut byte))
                .await
                .expect("client left a billable stream open")
            {
                Ok(0) | Err(_) => {}
                other => panic!("unexpected data after cancellation: {other:?}"),
            }
        });
        let client = OpenRouterClient::new(&base, KEY).unwrap();
        let cancel = CancellationToken::new();
        let mut stream = client.stream(request(), cancel.clone());
        while !matches!(stream.next().await, Some(StreamEvent::Delta { .. })) {}
        if cancel_token {
            cancel.cancel();
            assert!(matches!(
                stream.next().await,
                Some(StreamEvent::AttemptFailed {
                    error: TransportError::Cancelled,
                    ..
                })
            ));
        }
        // In the token case, verify closure before dropping the outer stream:
        // the transport must be gone before it yields the failure.
        if cancel_token {
            peer.await.unwrap();
            drop(stream);
        } else {
            drop(stream);
            peer.await.unwrap();
        }
    }
}

#[tokio::test]
async fn in_flight_budget_requires_a_separate_invocation_after_server_delay() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(402)
        .insert_header("retry-after","2").set_body_json(json!({"error":{"code":402,"message":"In-flight spending budget exhausted","metadata":{"limit_source":"openrouter_in_flight_budget"}}})))
        .up_to_n_times(1).mount(&server).await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).insert_header("content-type","text/event-stream")
        .set_body_string("data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"OK\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1,\"cost\":0.000001}}\n\ndata: [DONE]\n\n")).with_priority(10).mount(&server).await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    let mut req = request();
    req.model = "fixture/in-flight-budget".into();
    // Even the compatibility ordinary policy returns after one physical POST.
    // A separately issued invocation must still honor its predecessor's delay.
    req.policy = ExecutionPolicy::OrdinaryReply;
    tokio::time::pause();
    let seed_client = client.clone();
    let seed_request = req.clone();
    let seed_task = tokio::spawn(async move {
        seed_client
            .stream(seed_request, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    let seed_deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !seed_task.is_finished() {
        assert!(std::time::Instant::now() < seed_deadline);
        tokio::task::yield_now().await;
    }
    let seed = seed_task.await.unwrap();
    assert!(
        seed.iter()
            .any(|e| matches!(e,StreamEvent::RetryAfter {delay} if *delay==Duration::from_secs(2)))
    );
    assert!(seed.iter().any(|e|matches!(e,StreamEvent::AttemptFailed {attempt:1,error} if error.failure_kind()==Some(ProviderFailureKind::InFlightBudget))));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let task = tokio::spawn(async move {
        client
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_millis(1999)).await;
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    tokio::time::advance(Duration::from_millis(2)).await;
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !task.is_finished() {
        assert!(std::time::Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
    let events = task.await.unwrap();
    assert!(events.contains(&StreamEvent::Complete { attempt: 1 }));
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
    tokio::time::resume();
}

#[tokio::test]
async fn catalog_and_generation_lookups_honor_metadata_cooldowns() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "600")
                .set_body_json(
                    json!({"error":{"code":429,"message":"Too many metadata requests"}}),
                ),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/metadata-cooldown/", server.uri()), KEY).unwrap();
    assert_eq!(
        client.fetch_catalog().await.unwrap_err().failure_kind(),
        Some(ProviderFailureKind::RateLimited)
    );
    assert_eq!(
        client.fetch_catalog().await.unwrap_err().failure_kind(),
        Some(ProviderFailureKind::RateLimited)
    );
    assert_eq!(
        client
            .generation("gen-delayed")
            .await
            .unwrap_err()
            .failure_kind(),
        Some(ProviderFailureKind::RateLimited)
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn credentials_echoed_in_error_frame_metadata_never_reach_events() {
    let server = MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/metadata-redaction/", server.uri()), KEY).unwrap();
    for echoed in [KEY.to_owned(), KEY.replacen('-', "\u{1}-", 1)] {
        let frame = json!({"id":format!("gen-{echoed}"),"model":format!("fixture/{echoed}"),
        "citations":[format!("https://example.invalid/{echoed}")],
        "search_results":[{"url":format!("https://example.invalid/{echoed}")}],
        "usage":{"prompt_tokens":1,"completion_tokens":1,"cost":0.001},
        "error":{"code":401,"message":format!("Invalid credential {echoed}")}});
        for sse in [false, true] {
            server.reset().await;
            let response = if sse {
                ResponseTemplate::new(200)
                    .insert_header("content-type", "text/event-stream")
                    .set_body_string(format!("data: {frame}\n\ndata: [DONE]\n\n"))
            } else {
                ResponseTemplate::new(200).set_body_json(&frame)
            };
            Mock::given(method("POST"))
                .respond_with(response)
                .mount(&server)
                .await;
            let events = client
                .stream(request(), CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            assert!(!format!("{events:?}").contains(KEY));
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e,StreamEvent::Usage {usage,..} if usage.cost==Some(0.001)))
            );
            assert!(events.iter().any(|e|matches!(e,StreamEvent::Metadata {generation_id:Some(id),..} if id=="gen-[REDACTED]")));
            assert!(events.iter().any(|e|matches!(e,StreamEvent::AttemptFailed {error,..} if error.failure_kind()==Some(ProviderFailureKind::BadKey))));
        }
    }
}

#[tokio::test]
async fn streaming_json_without_error_redacts_metadata_before_rejecting_the_envelope() {
    let server = MockServer::start().await;
    let frame = json!({"id":format!("gen-{KEY}"),"model":format!("fixture/{KEY}"),
        "usage":{"prompt_tokens":1,"completion_tokens":1,"cost":0.001}});
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(frame))
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    let events = client
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(!format!("{events:?}").contains(KEY));
    assert!(
        events
            .iter()
            .any(|event| matches!(event,StreamEvent::Usage {usage,..} if usage.cost==Some(0.001)))
    );
    assert!(events.iter().any(|event|matches!(event,StreamEvent::Metadata {generation_id:Some(id),response_model:Some(model),..} if id=="gen-[REDACTED]" && model=="fixture/[REDACTED]")));
    assert!(events.iter().any(|event| matches!(
        event,
        StreamEvent::AttemptFailed {
            error: TransportError::MalformedEvent,
            ..
        }
    )));
}

#[tokio::test]
async fn parameter_routing_refusal_preserves_required_schema_without_reposting() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    Mock::given(method("POST")).respond_with(move |_: &wiremock::Request| {
        counter.fetch_add(1, Ordering::SeqCst);
        ResponseTemplate::new(404).set_body_json(json!({"error":{"code":404,"message":"No endpoints found that can handle the requested parameters."}}))
    }).mount(&server).await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    let mut req = request();
    req.supports_reasoning = true;
    req.policy = ExecutionPolicy::OrdinaryReply;
    req.published_output_limit = 16384;
    req.supports_structured_output = true;
    req.response_format = Some(
        json!({"type":"json_schema","json_schema":{"name":"fixture","strict":true,"schema":{"type":"object"}}}),
    );
    let events: Vec<_> = client.stream(req, CancellationToken::new()).collect().await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let requests = server.received_requests().await.unwrap();
    let first: Value = serde_json::from_slice(&requests[0].body).unwrap();
    assert!(first.get("reasoning").is_some());
    assert!(first.get("response_format").is_some());
    assert_eq!(first["provider"]["require_parameters"], true);
    assert!(events.iter().any(|event| matches!(event,StreamEvent::AttemptFailed{error,..} if error.failure_kind()==Some(ProviderFailureKind::UnsupportedParameters))));
}

#[tokio::test]
async fn explicit_role_parameters_are_preserved_when_no_safe_retry_exists() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(404).set_body_json(json!({"error":{"code":404,"message":"No endpoints found that can handle the requested parameters."}}))).expect(1).mount(&server).await;
    let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
    let mut req = request();
    req.supports_reasoning = true;
    req.reasoning_explicit = true;
    req.published_output_limit = 16384;
    let events: Vec<_> = client.stream(req, CancellationToken::new()).collect().await;
    let failure = events
        .iter()
        .find_map(|event| match event {
            StreamEvent::AttemptFailed { error, .. } => Some(error),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        failure.failure_kind(),
        Some(ProviderFailureKind::UnsupportedParameters)
    );
    assert!(!failure.to_string().contains("missing or retired"));
    assert_eq!(
        failure.recovery_class(),
        squad_agents::openrouter::RecoveryClass::SwitchModel
    );
    assert!(
        serde_json::from_slice::<Value>(&server.received_requests().await.unwrap()[0].body)
            .unwrap()
            .get("reasoning")
            .is_some()
    );
}

#[tokio::test]
async fn saving_a_raw_rejection_to_a_file_never_authorizes_another_post() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for (label, status, message, metadata, reasoning) in [
        (
            "canonical parameter filter",
            404,
            "No endpoints support this parameter combination",
            json!({"failed_routing_step":"Filter by Parameters"}),
            true,
        ),
        (
            "parameter combination",
            404,
            "No endpoints found that can handle the requested parameters.",
            json!({}),
            true,
        ),
        ("rate limit", 429, "Rate limit exceeded", json!({}), false),
        (
            "in-flight",
            402,
            "In-flight spending budget exhausted",
            json!({"limit_source":"openrouter_in_flight_budget"}),
            false,
        ),
    ] {
        let server = MockServer::start().await;
        let posts = Arc::new(AtomicUsize::new(0));
        let recorded = Arc::new(AtomicUsize::new(0));
        let observed_posts = posts.clone();
        let observed_recorded = recorded.clone();
        Mock::given(method("POST")).respond_with(move |_: &wiremock::Request| {
            let number = observed_posts.fetch_add(1,Ordering::SeqCst)+1;
            if number == 1 {
                ResponseTemplate::new(status).insert_header("retry-after","0")
                    .set_body_json(json!({"id":"gen-first-rejected","usage":{"cost":0.000003},"error":{"code":status,"message":message,"metadata":metadata}}))
            } else {
                assert_eq!(observed_recorded.load(Ordering::SeqCst),1,
                    "a second actual POST cannot precede saving rejection1");
                ResponseTemplate::new(200).set_body_raw(
                    "data: {\"id\":\"gen-second\",\"choices\":[{\"delta\":{\"content\":\"OK\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000007}}\n\ndata: [DONE]\n\n",
                    "text/event-stream")
            }
        }).mount(&server).await;
        let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
        let mut req = request();
        req.policy = ExecutionPolicy::OrdinaryReply;
        req.supports_reasoning = reasoning;
        req.published_output_limit = 16384;
        let mut stream = client.stream(req, CancellationToken::new());
        let mut events = Vec::new();
        let mut persisted = tempfile::tempfile().unwrap();
        while let Some(event) = stream.next().await {
            if let StreamEvent::AttemptFailed { attempt, error } = &event {
                assert_eq!(*attempt, 1, "{label}");
                assert_eq!(
                    posts.load(Ordering::SeqCst),
                    1,
                    "failure must be yielded before the next POST"
                );
                let raw: Value =
                    serde_json::from_str(error.provider_raw().expect("retain rejection evidence"))
                        .unwrap();
                assert_eq!(raw["id"], "gen-first-rejected");
                assert_eq!(raw["usage"]["cost"], 0.000003);
                serde_json::to_writer(&mut persisted,&json!({"attempt":attempt,"status":error.http_status(),"reason":error.to_string(),"receipt":raw})).unwrap();
                persisted.sync_all().unwrap();
                recorded.store(1, Ordering::SeqCst);
            }
            events.push(event);
        }
        let sequence: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                StreamEvent::AttemptStarted { attempt } => Some(("start", *attempt)),
                StreamEvent::AttemptFailed { attempt, .. } => Some(("failed", *attempt)),
                StreamEvent::Complete { attempt } => Some(("complete", *attempt)),
                _ => None,
            })
            .collect();
        assert_eq!(sequence, [("start", 1), ("failed", 1)], "{label}");
        assert!(!events.iter().any(|e| matches!(
            e,
            StreamEvent::AttemptStarted { attempt: 2.. } | StreamEvent::Complete { .. }
        )));
        assert_eq!(posts.load(Ordering::SeqCst), 1);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn raw_transport_requires_new_owned_authority_for_every_second_post() {
    for status in [400, 404, 429, 500, 502, 503, 504, 524, 599] {
        let server = MockServer::start().await;
        let message = match status {
            400 => "Unsupported parameter: reasoning",
            404 => "No endpoints found that can handle the requested parameters.",
            _ => "upstream rejected",
        };
        let mut body = json!({"error":{"code":status,"message":message}});
        if status >= 500 {
            body["id"] = json!("gen-gateway-without-usage");
        }
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("retry-after", "0")
                    .set_body_json(body),
            )
            .mount(&server)
            .await;
        let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY).unwrap();
        let mut req = request();
        req.policy = ExecutionPolicy::OrdinaryReply;
        req.supports_reasoning = true;
        req.published_output_limit = 16384;
        let events = client
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            1,
            "status {status}"
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, StreamEvent::AttemptStarted { .. }))
                .count(),
            1
        );
        assert!(events.iter().any(|e|matches!(e,StreamEvent::AttemptFailed{attempt:1,error} if error.http_status()==Some(status))));
        if status >= 500 {
            assert!(events.iter().any(|event| matches!(event,
                StreamEvent::AttemptFailed {error, ..}
                    if !error.retryable()
                        && matches!(error.native_failure(), Some((squad_agents::openrouter::NativeFailureDisposition::OutcomeUnknown, _)))
                        && error.to_string().contains("possible charge")
            )));
            assert!(
                !events
                    .iter()
                    .any(|event| matches!(event, StreamEvent::RetryAfter { .. }))
            );
        }
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, StreamEvent::Complete { .. }))
        );
    }
}

#[tokio::test]
async fn only_real_http_rejections_produce_sealed_http_proof() {
    struct Recorder(Arc<Mutex<Vec<HttpRejectionProof>>>);
    impl ProviderAdmission for Recorder {
        fn before_send(&self, _: &Value) -> Result<(), TransportError> {
            Ok(())
        }
        fn observe_http_rejection(&self, proof: &HttpRejectionProof) -> Result<(), TransportError> {
            self.0.lock().unwrap().push(proof.clone());
            Ok(())
        }
    }
    for origin in ["HTTP", "200 JSON", "200 SSE"] {
        let server = MockServer::start().await;
        let payload = json!({"id":"gen-rejected","usage":{"cost":0.000003},"error":{"code":429,"message":format!("rejected {KEY}"),"metadata":{"_squad_http_status":429}}});
        let response = match origin {
            "HTTP" => ResponseTemplate::new(429).set_body_json(payload),
            "200 JSON" => ResponseTemplate::new(200).set_body_json(payload),
            "200 SSE" => ResponseTemplate::new(200)
                .set_body_raw(format!("data: {payload}\n\n"), "text/event-stream"),
            _ => unreachable!(),
        };
        Mock::given(method("POST"))
            .respond_with(response)
            .mount(&server)
            .await;
        let proofs = Arc::new(Mutex::new(Vec::new()));
        let client = OpenRouterClient::new(&format!("{}/", server.uri()), KEY)
            .unwrap()
            .with_admission_gate(Arc::new(Recorder(proofs.clone())));
        let events = client
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
        );
        {
            let proofs = proofs.lock().unwrap();
            if origin == "HTTP" {
                assert_eq!(proofs.len(), 1);
                assert_eq!(proofs[0].status(), 429);
                assert_eq!(proofs[0].body()["id"], "gen-rejected");
                assert_eq!(proofs[0].body()["usage"]["cost"], 0.000003);
                assert!(!format!("{:?}", proofs[0]).contains(KEY));
            } else {
                assert!(
                    proofs.is_empty(),
                    "in-band error fields cannot manufacture HTTP proof: {origin}"
                );
            }
        }
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}
