mod support;
use futures::StreamExt;
use serde_json::json;
use squad_agents::openrouter::*;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use support::fake_openrouter as fake;
use tokio_util::sync::CancellationToken;
use wiremock::ResponseTemplate;

fn priced_probe(client: OpenRouterClient, model: &str) -> OpenRouterClient {
    client.with_price_limits(std::collections::BTreeMap::from([(
        model.into(),
        json!({"prompt":0,"completion":0,"request":0}),
    )]))
}
#[tokio::test]
async fn reflected_credentials_never_leave_successful_provider_boundaries() {
    let fake = fake::FakeOpenRouter::start().await;
    let key = "sentinel-key-never-log";
    let mut body = String::new();
    for part in ["prefix sentinel-", "key-never-", "log suffix"] {
        body.push_str(&fake::event(
            json!({"choices": [{"delta": {"content": part}}]}),
        ));
    }
    body.push_str(&fake::event(json!({"id": key, "citations": [{(key): key}], "choices": [{"delta": {}, "finish_reason": "stop"}]})));
    body.push_str("data: [DONE]\n\n");
    fake.completions(vec![
        ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string(body),
    ])
    .await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "prefix [REDACTED] suffix");
    assert!(complete(&events, 1));
    assert!(!format!("{events:?}").contains(key));

    use wiremock::{
        Mock,
        matchers::{method, path},
    };
    let server = wiremock::MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"data": [{(key): {"id": key}}]})),
        )
        .mount(&server)
        .await;
    let catalog = OpenRouterClient::new(&format!("{}/", server.uri()), key)
        .unwrap()
        .fetch_catalog()
        .await
        .unwrap();
    assert!(!catalog.to_string().contains(key));
    assert_eq!(catalog["data"][0]["[REDACTED]"]["id"], "[REDACTED]");
}

#[tokio::test]
async fn ping_deadline_expires_only_when_the_clock_reaches_its_budget() {
    let (peer, _fragments) = fake::FragmentedPeer::controlled().await;
    let client = priced_probe(
        OpenRouterClient::new(&peer.base_url, "fake").unwrap(),
        fake::MODEL,
    );
    tokio::time::pause();
    let task = tokio::spawn(async move {
        client
            .ping(fake::MODEL, 16, None, Duration::from_secs(1))
            .await
    });
    spin_until(|| peer.requests.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    tokio::time::advance(Duration::from_millis(999)).await;
    assert!(
        !task.is_finished(),
        "ping expired before its one-second budget"
    );
    tokio::time::advance(Duration::from_millis(1)).await;
    assert_eq!(task.await.unwrap(), Err(TransportError::Deadline));
    tokio::time::resume();
}

fn request() -> ChatRequest {
    ChatRequest {
        model: fake::MODEL.into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: Some("me".into()),
            content: "hello".into(),
        }],
        visible_ceiling: 2048,
        published_output_limit: 16384,
        supports_reasoning: true,
        supports_structured_output: true,
        reasoning_effort: ReasoningEffort::Medium,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
    }
}
fn rate_request(label: &str) -> ChatRequest {
    let mut req = request();
    // Exercise the compatibility ordinary deadline too. Every raw invocation
    // remains one POST; tournament fixtures select their specific deadline.
    req.policy = ExecutionPolicy::OrdinaryReply;
    req.model = format!("fixture/rate-{label}");
    req
}
fn client(fake: &fake::FakeOpenRouter) -> OpenRouterClient {
    OpenRouterClient::new(&fake.base_url(), "sentinel-key-never-log").unwrap()
}
fn visible(events: &[StreamEvent], target: u8) -> String {
    events
        .iter()
        .filter_map(|e| match e {
            StreamEvent::Delta { attempt, text } if *attempt == target => Some(text.as_str()),
            _ => None,
        })
        .collect()
}
fn complete(events: &[StreamEvent], target: u8) -> bool {
    events.contains(&StreamEvent::Complete { attempt: target })
}

#[tokio::test]
async fn finish_reasons_terminal_usage_identity_and_reasoning_exclusion() {
    for reason in [
        "stop",
        "length",
        "content_filter",
        "tool_calls",
        "provider_specific",
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![fake::streaming("héllo", reason)])
            .await;
        let events = client(&fake)
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert_eq!(visible(&events, 1), "héllo");
        assert!(complete(&events, 1));
        assert!(events.contains(&StreamEvent::Finish {
            attempt: 1,
            reason: reason.into()
        }));
        assert!(events.iter().any(|e| matches!(e, StreamEvent::Metadata { generation_id: Some(id), response_model: Some(model), .. } if id == fake::GENERATION && model == fake::MODEL)));
        assert!(events.iter().any(|e| matches!(e, StreamEvent::Usage { usage, .. } if usage.completion_tokens == Some(17) && usage.cost == Some(0.000045) && usage.completion_tokens_details.as_ref().unwrap().reasoning_tokens == Some(12))));
        assert!(!format!("{events:?}").contains("PRIVATE"));
        let bodies = fake.captured_bodies().await;
        assert_eq!(bodies[0]["model"], fake::MODEL);
        assert_eq!(bodies[0]["max_tokens"], 6144);
        assert_eq!(bodies[0]["reasoning"], json!({"max_tokens": 4096}));
        assert!(
            bodies[0].get("stream_options").is_none(),
            "usage is automatic; do not send deprecated usage switches"
        );
    }
}

#[test]
fn request_reserves_reasoning_clamps_visible_and_rejects_invalid_parameters() {
    let mut req = request();
    req.published_output_limit = 4500;
    // Medium (4,096 reasoning) cannot be funded by 4,500: the body sends and
    // reserves low (1,024), the same effort the quote and reservation use.
    assert_eq!(req.body().unwrap()["max_tokens"], 2048 + 1024);
    assert_eq!(req.body().unwrap()["reasoning"]["max_tokens"], 1024);
    req.published_output_limit = 1024;
    assert_eq!(req.body().unwrap_err(), TransportError::OutputLimit);
    req.published_output_limit = 16384;
    req.supports_reasoning = false;
    assert_eq!(req.body().unwrap()["max_tokens"], 2048);
    assert!(req.body().unwrap().get("reasoning").is_none());
    req.reasoning_explicit = true;
    assert_eq!(
        req.body().unwrap_err(),
        TransportError::UnsupportedReasoning
    );
    req.reasoning_explicit = false;
    // A listed "~" alias is sent as listed; an unqualified name is still invalid.
    req.model = "~fixture/latest".into();
    assert_eq!(req.body().unwrap()["model"], "~fixture/latest");
    req.model = "latest".into();
    assert_eq!(req.body().unwrap_err(), TransportError::InvalidModel);
    req = request();
    for (effort, tokens) in [(ReasoningEffort::Low, 1024), (ReasoningEffort::High, 8192)] {
        req.reasoning_effort = effort;
        assert_eq!(req.body().unwrap()["reasoning"]["max_tokens"], tokens);
    }
}

#[tokio::test]
async fn actual_http_fragmentation_and_broken_chunked_body() {
    let body = fake::stream_body("café", "stop");
    let peer = fake::FragmentedPeer::start(
        body.as_bytes().chunks(3).map(|c| c.to_vec()).collect(),
        Duration::ZERO,
        false,
    )
    .await;
    let events = OpenRouterClient::new(&peer.base_url, "fake")
        .unwrap()
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "café");
    assert!(complete(&events, 1));
    let body = fake::event(json!({"choices": [{"delta": {"content": "partial"}}]}));
    let peer = fake::FragmentedPeer::start(vec![body.into_bytes()], Duration::ZERO, true).await;
    let events = OpenRouterClient::new(&peer.base_url, "fake")
        .unwrap()
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "partial");
    assert!(!complete(&events, 1));
    assert!(events.iter().any(|e| matches!(
        e,
        StreamEvent::AttemptFailed {
            error: TransportError::Network,
            ..
        }
    )));
}

#[tokio::test]
async fn ordinary_stream_loss_and_terminal_response_both_return_before_another_post() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::disconnected(),
        fake::streaming("replacement", "stop"),
    ])
    .await;
    let mut req = request();
    req.policy = ExecutionPolicy::OrdinaryReply;
    let events = client(&fake)
        .stream(req.clone(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "partial");
    assert_eq!(visible(&events, 2), "");
    assert!(!complete(&events, 1) && !complete(&events, 2));
    assert!(events.iter().any(|event| matches!(
        event,
        StreamEvent::AttemptFailed {
            attempt: 1,
            error: TransportError::Disconnected
        }
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptStarted { attempt: 2, .. }))
    );
    assert_eq!(
        fake.captured_bodies().await.len(),
        1,
        "a possible paid request with no terminal result is never automatically sent again"
    );
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        ResponseTemplate::new(503),
        ResponseTemplate::new(503),
        fake::streaming("third", "stop"),
    ])
    .await;
    let events = client(&fake)
        .stream(req, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(!complete(&events, 2));
    assert_eq!(
        fake.captured_bodies().await.len(),
        1,
        "terminal rejection must be committed by the owner before another physical send"
    );
}

#[tokio::test]
async fn ordinary_failures_preserve_partial_output_without_issuing_another_post() {
    for (first, expected_partial) in [
        (fake::disconnected(), "partial"),
        (ResponseTemplate::new(503), ""),
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![
            first,
            fake::streaming("unauthorized replacement", "stop"),
        ])
        .await;
        let mut req = request();
        req.policy = ExecutionPolicy::OrdinaryReply;
        let events = client(&fake)
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
        );
        assert!(!events.iter().any(|e| matches!(
            e,
            StreamEvent::AttemptStarted { attempt: 2.. } | StreamEvent::Complete { .. }
        )));
        assert_eq!(visible(&events, 2), "");
        assert_eq!(visible(&events, 1), expected_partial);
        assert_eq!(fake.captured_bodies().await.len(), 1);
    }
}

#[tokio::test]
async fn malformed_midstream_errors_and_terminal_4xx_do_not_complete() {
    for response in [
        fake::malformed(),
        fake::provider_error(400),
        ResponseTemplate::new(401),
        raw_midstream_error(),
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![response]).await;
        let events = client(&fake)
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(!complete(&events, 1));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
        );
        assert_eq!(fake.captured_bodies().await.len(), 1);
    }
}
fn raw_midstream_error() -> ResponseTemplate {
    fake::raw_sse(
        fake::event(json!({"choices": [{"delta": {"content": "partial"}}]}))
            + &fake::event(json!({"error": {"code": 503, "message": "sentinel-key-never-log"}})),
    )
}

#[tokio::test]
async fn single_attempt_engine_policy_never_retries() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        ResponseTemplate::new(503),
        fake::streaming("forbidden", "stop"),
    ])
    .await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(!complete(&events, 1));
    assert_eq!(fake.captured_bodies().await.len(), 1);
}

// Keep a runnable task while driving loopback I/O so Tokio's paused clock only
// advances when the test explicitly advances it.
async fn spin_until(mut ready: impl FnMut() -> bool) {
    let wall_deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !ready() {
        assert!(
            std::time::Instant::now() < wall_deadline,
            "loopback response did not arrive"
        );
        tokio::task::yield_now().await;
    }
}

async fn collect_while_driving_loopback(
    client: OpenRouterClient,
    request: ChatRequest,
) -> Vec<StreamEvent> {
    let task = tokio::spawn(async move {
        client
            .stream(request, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    spin_until(|| task.is_finished()).await;
    task.await.unwrap()
}

#[tokio::test]
async fn retry_after_seconds_and_date_gate_a_separate_invocation_without_real_sleep() {
    for (header, expected) in [
        ("12".to_owned(), Duration::from_secs(12)),
        ("0".to_owned(), Duration::from_secs(1)),
        (
            "Wed, 21 Oct 2015 07:28:00 GMT".to_owned(),
            Duration::from_secs(1),
        ),
        (
            httpdate::fmt_http_date(std::time::SystemTime::now() + Duration::from_secs(30)),
            Duration::from_secs(30),
        ),
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![
            fake::rate_limited(&header),
            fake::streaming("ok", "stop"),
        ])
        .await;
        let client = client(&fake);
        tokio::time::pause();
        let (send, mut receive) = tokio::sync::mpsc::unbounded_channel();
        let date = httpdate::parse_http_date(&header).ok();
        let dispatched_at = std::time::SystemTime::now();
        let first_client = client.clone();
        let seed = tokio::spawn(async move {
            let events = first_client
                .stream(rate_request("header"), CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            for event in &events {
                if let StreamEvent::RetryAfter { delay } = event {
                    send.send(*delay).unwrap();
                }
            }
            events
        });
        let mut actual = None;
        spin_until(|| {
            actual = receive.try_recv().ok();
            actual.is_some()
        })
        .await;
        let delay = actual.unwrap();
        if let Some(date) = date {
            // HTTP dates have whole-second precision and use the wall clock,
            // which keeps moving while the Tokio clock is paused. Bound the
            // observed delay by the real dispatch/receipt window.
            let minimum = date
                .duration_since(std::time::SystemTime::now())
                .unwrap_or_default()
                .max(Duration::from_secs(1));
            let maximum = date
                .duration_since(dispatched_at)
                .unwrap_or_default()
                .max(Duration::from_secs(1));
            assert!(
                (minimum..=maximum).contains(&delay),
                "date delay {delay:?} outside {minimum:?}..={maximum:?}"
            );
            assert!(!delay.is_zero() && delay <= expected);
        } else {
            assert_eq!(delay, expected);
        }
        spin_until(|| seed.is_finished()).await;
        assert!(
            seed.await
                .unwrap()
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
        );
        let task = tokio::spawn(async move {
            client
                .stream(rate_request("header"), CancellationToken::new())
                .collect::<Vec<_>>()
                .await
        });
        tokio::task::yield_now().await;
        assert_eq!(fake.captured_bodies().await.len(), 1);
        tokio::time::advance(delay - Duration::from_millis(1)).await;
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
        assert_eq!(fake.captured_bodies().await.len(), 1);
        tokio::time::advance(Duration::from_millis(2)).await;
        spin_until(|| task.is_finished()).await;
        let events = task.await.unwrap();
        assert!(complete(&events, 1));
        assert_eq!(fake.captured_bodies().await.len(), 2);
        tokio::time::resume();
    }
}

#[tokio::test]
async fn headerless_rate_limit_returns_one_rejection_and_seeds_shared_cooldown() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        ResponseTemplate::new(429),
        fake::streaming("authorized separate call", "stop"),
    ])
    .await;
    let client = client(&fake);
    tokio::time::pause();
    let events = collect_while_driving_loopback(client.clone(), rate_request("headerless")).await;
    let delay = events
        .iter()
        .find_map(|e| {
            if let StreamEvent::RetryAfter { delay } = e {
                Some(*delay)
            } else {
                None
            }
        })
        .unwrap();
    assert!((4.5..=5.5).contains(&delay.as_secs_f64()));
    assert!(
        events.iter().any(
            |e| matches!(e,StreamEvent::AttemptFailed {attempt:1,error} if error.rate_limited())
        )
    );
    assert_eq!(fake.captured_bodies().await.len(), 1);
    let task = tokio::spawn(async move {
        client
            .stream(rate_request("headerless"), CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    tokio::task::yield_now().await;
    tokio::time::advance(delay - Duration::from_millis(1)).await;
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert_eq!(fake.captured_bodies().await.len(), 1);
    tokio::time::advance(Duration::from_millis(2)).await;
    spin_until(|| task.is_finished()).await;
    assert!(complete(&task.await.unwrap(), 1));
    assert_eq!(fake.captured_bodies().await.len(), 2);
    tokio::time::resume();
}

#[tokio::test]
async fn cancellation_before_dispatch_during_headers_stream_and_retry_wait() {
    let fake = fake::FakeOpenRouter::start().await;
    let token = CancellationToken::new();
    token.cancel();
    let events = client(&fake)
        .stream(request(), token)
        .collect::<Vec<_>>()
        .await;
    assert!(events.contains(&StreamEvent::AttemptFailed {
        attempt: 1,
        error: TransportError::Cancelled
    }));
    assert!(fake.captured_bodies().await.is_empty());
    fake.completions(vec![fake::delayed(Duration::from_secs(60))])
        .await;
    assert_cancelled(client(&fake), request()).await;
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![fake::rate_limited("30")]).await;
    let mut req = rate_request("cancel-existing");
    req.policy = ExecutionPolicy::OrdinaryReply;
    let paced_client = client(&fake);
    let seed = paced_client
        .stream(req.clone(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(
        seed.iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { error, .. } if error.rate_limited()))
    );
    assert_cancelled(paced_client, req).await;
    assert_eq!(fake.captured_bodies().await.len(), 1);
    let body = fake::event(json!({"choices": [{"delta": {"content": "partial"}}]}));
    let peer =
        fake::FragmentedPeer::start(vec![body.into_bytes()], Duration::from_secs(60), false).await;
    assert_cancelled(
        OpenRouterClient::new(&peer.base_url, "fake").unwrap(),
        request(),
    )
    .await;
}
async fn assert_cancelled(client: OpenRouterClient, req: ChatRequest) {
    let token = CancellationToken::new();
    let cancel = token.clone();
    let task = tokio::spawn(async move { client.stream(req, token).collect::<Vec<_>>().await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    cancel.cancel();
    let events = squad_test_support::timeout(
        Duration::from_secs(1),
        "agents_openrouter.rs::assert_cancelled",
        task,
    )
    .await
    .unwrap()
    .unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        StreamEvent::AttemptFailed {
            error: TransportError::Cancelled,
            ..
        }
    )));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, StreamEvent::Complete { .. }))
    );
}

#[tokio::test]
async fn catalog_alias_generation_and_structured_freeform_fixtures() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.catalog(fake::catalog()).await;
    fake.generation(
        fake::GENERATION,
        json!({"total_cost": 0.2, "tokens_prompt": 10}),
    )
    .await;
    fake.completions(vec![
        ResponseTemplate::new(400),
        fake::alias_probe(fake::MODEL),
        fake::structured_judge(json!({"winner": "a"})),
        fake::free_form_case("a free form ruling"),
    ])
    .await;
    let http = reqwest::Client::new();
    let catalog: serde_json::Value = http
        .get(format!("{}models", fake.base_url()))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(catalog["data"][0]["id"], fake::MODEL);
    for cap in [16, 2048] {
        let response = http
            .post(format!("{}chat/completions", fake.base_url()))
            .json(&json!({"model": "~fixture/latest", "max_tokens": cap}))
            .send()
            .await
            .unwrap();
        if cap == 16 {
            assert_eq!(response.status(), 400);
        } else {
            assert_eq!(
                response.json::<serde_json::Value>().await.unwrap()["model"],
                fake::MODEL
            );
        }
    }
    let usage: serde_json::Value = http
        .get(format!(
            "{}generation?id={}",
            fake.base_url(),
            fake::GENERATION
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(usage["data"]["total_cost"], 0.2);
    let mut req = request();
    req.response_format = Some(
        json!({"type": "json_schema", "json_schema": {"name": "verdict", "strict": true, "schema": {"type": "object"}}}),
    );
    let events = client(&fake)
        .stream(req.clone(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "{\"winner\":\"a\"}");
    assert_eq!(
        fake.captured_bodies().await[2]["response_format"],
        req.response_format.unwrap()
    );
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "a free form ruling");
}

#[derive(Clone)]
struct Capture(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[tokio::test(flavor = "current_thread")]
async fn api_key_never_appears_in_debug_errors_or_logs() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![raw_midstream_error()]).await;
    let client = client(&fake);
    assert!(!format!("{client:?}").contains("sentinel-key-never-log"));
    let capture = Capture(Arc::new(Mutex::new(Vec::new())));
    let writer = capture.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let events = client
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(!format!("{events:?}").contains("sentinel-key-never-log"));
    let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
    assert!(
        !logs.contains("sentinel-key-never-log"),
        "credential appeared in captured trace logs"
    );
}

#[tokio::test]
async fn constant_first_token_and_idle_deadlines() {
    // Establish the delayed HTTP request before pausing the clock. No real wait
    // for a 90-second timer is needed, and no server readiness depends on time.
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![fake::delayed(Duration::from_secs(240))])
        .await;
    let client = client(&fake);
    let task = tokio::spawn(async move {
        client
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    while fake.captured_bodies().await.is_empty() {
        tokio::task::yield_now().await;
    }
    tokio::time::pause();
    tokio::time::advance(Duration::from_millis(
        squad_protocol::constants::REASONING_SILENT_TIMEOUT_MS + 1,
    ))
    .await;
    let events = task.await.unwrap();
    assert!(events.contains(&StreamEvent::AttemptFailed {
        attempt: 1,
        error: TransportError::FirstTokenTimeout { seconds: 180 }
    }));
    tokio::time::resume();

    let body = fake::event(json!({"choices": [{"delta": {"content": "first"}}]}));
    let peer =
        fake::FragmentedPeer::start(vec![body.into_bytes()], Duration::from_secs(60), false).await;
    let client = OpenRouterClient::new(&peer.base_url, "fake").unwrap();
    let mut stream = client.stream(request(), CancellationToken::new());
    while !matches!(stream.next().await.unwrap(), StreamEvent::Delta { .. }) {}
    tokio::time::pause();
    let task = tokio::spawn(async move { stream.collect::<Vec<_>>().await });
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_millis(
        squad_protocol::constants::IDLE_TIMEOUT_MS + 1,
    ))
    .await;
    let events = task.await.unwrap();
    assert!(events.contains(&StreamEvent::AttemptFailed {
        attempt: 1,
        error: TransportError::IdleTimeout
    }));
    tokio::time::resume();
}

#[tokio::test]
async fn missing_usage_is_unknown_and_response_model_is_not_rewritten() {
    let fake = fake::FakeOpenRouter::start().await;
    let body = fake::event(json!({"id": "gen-no-usage", "model": "fixture/different",
        "choices": [{"delta": {"content": "ok"}, "finish_reason": "stop"}]}))
        + "data: [DONE]\n\n";
    fake.completions(vec![fake::raw_sse(body)]).await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(complete(&events, 1));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, StreamEvent::Usage { .. }))
    );
    assert!(events.iter().any(|e| matches!(e, StreamEvent::Metadata { response_model: Some(model), .. } if model == "fixture/different")));
    assert_eq!(fake.captured_bodies().await[0]["model"], fake::MODEL);
}

#[tokio::test]
async fn named_error_events_and_ordinary_terminal_errors_are_not_retried() {
    for response in [
        ResponseTemplate::new(403),
        fake::provider_error(400),
        fake::raw_sse(
            "event: error\ndata: {\"code\":401,\"message\":\"sentinel-key-never-log\"}\n\n",
        ),
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![response, fake::streaming("must not dispatch", "stop")])
            .await;
        let mut req = request();
        req.policy = ExecutionPolicy::OrdinaryReply;
        let events = client(&fake)
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert_eq!(fake.captured_bodies().await.len(), 1);
        assert!(!complete(&events, 1));
        assert!(!format!("{events:?}").contains("sentinel-key-never-log"));
    }
}

#[tokio::test]
async fn reasoning_budget_obeys_openrouter_mutually_exclusive_fields() {
    use wiremock::{
        Mock, Request,
        matchers::{method, path},
    };

    let fake = fake::FakeOpenRouter::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(|request: &Request| {
            let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
            let reasoning = &body["reasoning"];
            if reasoning.get("effort").is_some() && reasoning.get("max_tokens").is_some() {
                ResponseTemplate::new(400).set_body_json(json!({"error": {
                    "code": 400,
                    "message": "Only one of reasoning.effort and reasoning.max_tokens can be specified"
                }}))
            } else {
                fake::streaming("OK", "stop")
            }
        })
        .expect(1)
        .mount(&fake.server)
        .await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(complete(&events, 1), "{events:?}");
    assert_eq!(visible(&events, 1), "OK");
    let bodies = fake.captured_bodies().await;
    assert_eq!(bodies[0]["reasoning"], json!({"max_tokens": 4096}));
    assert_eq!(bodies[0]["max_tokens"], 6144);
}

struct CountRecovery(Arc<Mutex<u32>>);
impl ModelRecovery for CountRecovery {
    fn recover(
        &self,
        _client: OpenRouterClient,
        _model: String,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        *self.0.lock().unwrap() += 1;
        Box::pin(async {})
    }
}
#[tokio::test]
async fn openrouters_404_with_a_json_body_still_triggers_alias_repair() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![ResponseTemplate::new(404).set_body_json(
        json!({"error": {"message": "Upstream hiccup", "code": 404}}),
    )])
    .await;
    let calls = Arc::new(Mutex::new(0));
    let events = client(&fake)
        .with_model_recovery(Arc::new(CountRecovery(calls.clone())))
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(events.iter().any(|e| matches!(
        e,
        StreamEvent::AttemptFailed { error, .. } if error.http_status() == Some(404)
    )));
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[tokio::test]
async fn empty_answers_fail_after_usage_with_safe_classification() {
    for (delta, finish, kind) in [
        (json!({"content": ""}), "stop", EmptyResponseKind::NoContent),
        (
            json!({"content": " \n"}),
            "stop",
            EmptyResponseKind::NoContent,
        ),
        (
            json!({"reasoning": "PRIVATE", "reasoning_details": [{"text": "PRIVATE"}]}),
            "stop",
            EmptyResponseKind::ReasoningOnly,
        ),
        (
            json!({"content": null, "reasoning": "PRIVATE"}),
            "length",
            EmptyResponseKind::ReasoningTruncated,
        ),
        (
            json!({"content": null}),
            "length",
            EmptyResponseKind::Truncated,
        ),
        (
            json!({"content": [{"type": "thinking", "thinking": "PRIVATE"}]}),
            "stop",
            EmptyResponseKind::ReasoningOnly,
        ),
        (
            json!({"refusal": "PRIVATE"}),
            "content_filter",
            EmptyResponseKind::Refusal,
        ),
        (
            json!({"tool_calls": [{"function": {"arguments": "PRIVATE"}}]}),
            "tool_calls",
            EmptyResponseKind::ToolCall,
        ),
        (json!({}), "error", EmptyResponseKind::ProviderError),
    ] {
        let fake = fake::FakeOpenRouter::start().await;
        let body = fake::event(
            json!({"id": "gen-empty", "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}),
        ) + &fake::event(
            json!({"choices": [], "usage": {"completion_tokens": 100, "cost": 0.001}}),
        ) + "data: [DONE]\n\n";
        fake.completions(vec![fake::raw_sse(body)]).await;
        let events = client(&fake)
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(!complete(&events, 1));
        assert_eq!(
            events.last(),
            Some(&StreamEvent::AttemptFailed {
                attempt: 1,
                error: TransportError::EmptyResponse(kind)
            })
        );
        assert!(
            events.iter().any(
                |e| matches!(e, StreamEvent::Usage { usage, .. } if usage.cost == Some(0.001))
            )
        );
        assert!(!format!("{events:?}").contains("PRIVATE"));
        assert_eq!(fake.captured_bodies().await.len(), 1);
        assert_eq!(
            TransportError::EmptyResponse(kind).retryable(),
            matches!(
                kind,
                EmptyResponseKind::NoContent
                    | EmptyResponseKind::ReasoningOnly
                    | EmptyResponseKind::Truncated
                    | EmptyResponseKind::ReasoningTruncated
            )
        );
    }
}

#[tokio::test]
async fn typed_content_parts_extract_answer_in_order_without_private_thinking() {
    let fake = fake::FakeOpenRouter::start().await;
    let body =
        fake::event(json!({"choices": [{"index": 1, "delta": {"content": "wrong choice"}}]}))
            + &fake::event(json!({"choices": [{"index": 0, "delta": {"content": [
            {"type": "thinking", "thinking": "PRIVATE"},
            {"type": "text", "text": "Hello "},
            {"type": "reasoning", "text": "PRIVATE"},
            {"type": "output_text", "text": "world"},
            {"type": "unknown", "text": "PRIVATE"}
        ]}, "finish_reason": "stop"}]}))
            + "data: [DONE]\n\n";
    fake.completions(vec![fake::raw_sse(body)]).await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(visible(&events, 1), "Hello world");
    assert!(complete(&events, 1));
    assert!(!format!("{events:?}").contains("PRIVATE"));
}

#[tokio::test]
async fn ordinary_empty_response_retains_billing_usage_without_reposting() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::streaming("", "length"),
        fake::streaming("unauthorized recovered", "stop"),
    ])
    .await;
    let mut req = request();
    req.policy = ExecutionPolicy::OrdinaryReply;
    let events = client(&fake)
        .stream(req, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, StreamEvent::Complete { .. }))
    );
    assert!(
        events.iter().any(
            |e| matches!(e,StreamEvent::Usage {attempt:1,usage} if usage.cost==Some(0.000045))
        )
    );
    assert!(events.iter().any(|e|matches!(e,StreamEvent::AttemptFailed {attempt:1,error} if matches!(error,TransportError::EmptyResponse(_)))));
    assert_eq!(fake.captured_bodies().await.len(), 1);
}

#[tokio::test]
async fn captured_mistral_reasoning_only_stream_is_a_billed_truncation() {
    let response: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/mistral-empty.json")).unwrap();
    assert!(response["choices"][0]["message"]["content"].is_null());
    assert_eq!(response["choices"][0]["finish_reason"], "length");
    assert_eq!(
        response["usage"]["completion_tokens_details"]["reasoning_tokens"],
        511
    );
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![fake::raw_sse(include_str!(
        "fixtures/mistral-empty.sse"
    ))])
    .await;
    let events = client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(visible(&events, 1).is_empty());
    assert!(!complete(&events, 1));
    assert_eq!(
        events.last(),
        Some(&StreamEvent::AttemptFailed {
            attempt: 1,
            error: TransportError::EmptyResponse(EmptyResponseKind::ReasoningTruncated)
        })
    );
    assert!(events.iter().any(|e| matches!(e, StreamEvent::Usage { usage, .. } if usage.cost == Some(0.00142534) && usage.completion_tokens == Some(512))));
    assert!(!format!("{events:?}").contains("SCRUBBED THINKING"));
}

#[tokio::test]
async fn perplexity_uses_prompt_json_and_preserves_citations_and_extensions() {
    let mut req = request();
    req.model = "perplexity/sonar-pro-search".into();
    req.response_format = Some(
        json!({"type":"json_schema","json_schema":{"name":"test","strict":true,"schema":{"type":"object"}}}),
    );
    let body = req.body().unwrap();
    for key in ["response_format", "tools", "tool_choice", "stop"] {
        assert!(body.get(key).is_none(), "unsupported {key}: {body}");
    }
    let fake = fake::FakeOpenRouter::start().await;
    let metadata = json!({"citations":["https://example.com/source"],"search_results":[{"url":"https://example.com/source"}],"provider":"Mistral","system_fingerprint":"fp","service_tier":"default","future_extension":{"value":1}});
    fake.completions(vec![fake::raw_sse(format!(
        "{}{}",
        fake::event(metadata.clone()),
        fake::stream_body("{\"answer\":true}", "stop")
    ))])
    .await;
    let events = client(&fake)
        .stream(req, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(complete(&events, 1));
    assert_eq!(visible(&events, 1), "{\"answer\":true}");
    assert!(events.iter().any(|event| matches!(event, StreamEvent::ResponseMetadata { fields } if serde_json::to_value(fields).unwrap() == json!({"citations":metadata["citations"],"search_results":metadata["search_results"]}))));
}

#[tokio::test]
async fn independent_clients_share_only_the_same_models_cooldown() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::rate_limited("12"),
        fake::streaming("other", "stop"),
        fake::streaming("same", "stop"),
        fake::streaming("same", "stop"),
    ])
    .await;
    let first = client(&fake);
    let second = client(&fake);
    let other = client(&fake);
    let probe = client(&fake);
    tokio::time::pause();
    let (send, mut receive) = tokio::sync::mpsc::unbounded_channel();
    let a = tokio::spawn(async move {
        let mut stream = first.stream(rate_request("shared"), CancellationToken::new());
        let mut events = Vec::new();
        while let Some(event) = stream.next().await {
            if matches!(event, StreamEvent::RetryAfter { .. }) {
                send.send(()).unwrap();
            }
            events.push(event);
        }
        events
    });
    spin_until(|| receive.try_recv().is_ok()).await;
    let b = tokio::spawn(async move {
        second
            .stream(rate_request("shared"), CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    let c = tokio::spawn(async move {
        let mut req = request();
        req.model = "fixture/other-model".into();
        other
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    let d = tokio::spawn(async move {
        priced_probe(probe, "fixture/rate-shared")
            .ping("fixture/rate-shared", 16, None, Duration::from_secs(1))
            .await
    });
    spin_until(|| c.is_finished()).await;
    assert!(complete(&c.await.unwrap(), 1));
    spin_until(|| d.is_finished()).await;
    let busy = d.await.unwrap().unwrap_err();
    assert_eq!(busy.http_status(), Some(429));
    assert!(
        busy.to_string()
            .contains("retry exceeds this call's deadline")
    );
    spin_until(|| a.is_finished()).await;
    let seed = a.await.unwrap();
    assert!(
        seed.iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
    );
    assert!(!b.is_finished());
    assert_eq!(fake.captured_bodies().await.len(), 2);
    tokio::time::advance(Duration::from_millis(12_001)).await;
    spin_until(|| b.is_finished()).await;
    assert!(complete(&b.await.unwrap(), 1));
    assert_eq!(fake.captured_bodies().await.len(), 3);
    assert_eq!(fake.server.received_requests().await.unwrap().len(), 3);
    tokio::time::resume();
}

#[tokio::test]
async fn cancelling_a_rate_limit_wait_returns_without_advancing_time() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::rate_limited("60"),
        fake::streaming("too late", "stop"),
    ])
    .await;
    let client = client(&fake);
    let cancel = CancellationToken::new();
    let task_cancel = cancel.clone();
    tokio::time::pause();
    let seed = collect_while_driving_loopback(client.clone(), rate_request("cancel-paused")).await;
    assert!(
        seed.iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
    );
    let task = tokio::spawn(async move {
        client
            .stream(rate_request("cancel-paused"), task_cancel)
            .collect::<Vec<_>>()
            .await
    });
    tokio::task::yield_now().await;
    let started = tokio::time::Instant::now();
    cancel.cancel();
    spin_until(|| task.is_finished()).await;
    let events = task.await.unwrap();
    assert!(events.iter().any(|event| matches!(
        event,
        StreamEvent::AttemptFailed {
            error: TransportError::Cancelled,
            ..
        }
    )));
    assert_eq!(started.elapsed(), Duration::ZERO);
    assert_eq!(fake.captured_bodies().await.len(), 1);
    tokio::time::resume();
}

#[tokio::test]
async fn rate_limit_after_generation_identity_is_not_replayed() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::raw_sse(format!(
            "{}{}",
            fake::event(json!({"id":"gen-already-started"})),
            fake::event(json!({"error":{"code":429}})),
        )),
        fake::streaming("must not run", "stop"),
    ])
    .await;
    let events = client(&fake)
        .stream(rate_request("started-generation"), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { error, .. } if error.rate_limited()))
    );
    assert_eq!(fake.captured_bodies().await.len(), 1);
}

fn assert_search_off(body: &serde_json::Value) {
    assert!(
        !body["model"]
            .as_str()
            .unwrap()
            .split(':')
            .any(|v| v == "online")
    );
    assert_eq!(body["plugins"], json!([{"id":"web","enabled":false}]));
    if let Some(provider) = body.get("provider") {
        assert!(
            provider
                .as_object()
                .unwrap()
                .keys()
                .all(|key| key == "max_price"),
            "provider search controls: {body}"
        );
    }
    for field in [
        "web_search_options",
        "tools",
        "tool_choice",
        "search_parameters",
        "x_search",
        "modalities",
        "audio",
    ] {
        assert!(body.get(field).is_none(), "{field}: {body}");
    }
}

#[tokio::test]
async fn every_request_disables_optional_search_including_account_defaults() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![fake::streaming("hello", "stop")])
        .await;
    client(&fake)
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_search_off(&fake.captured_bodies().await[0]);
    let mut req = request();
    req.model.push_str(":online");
    assert_eq!(req.body().unwrap_err(), TransportError::InvalidModel);

    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        ResponseTemplate::new(200).set_body_json(
            json!({"model":fake::MODEL,"choices":[{"message":{"content":"OK"}}]}),
        );
        2
    ])
    .await;
    priced_probe(client(&fake), fake::MODEL)
        .ping(fake::MODEL, 16, None, Duration::from_secs(5))
        .await
        .unwrap();
    priced_probe(client(&fake), "~fixture/alias")
        .probe_alias("~fixture/alias", 16)
        .await
        .unwrap();
    let requests = fake.server.received_requests().await.unwrap();
    let posts: Vec<_> = requests.iter().filter(|r| r.method == "POST").collect();
    assert_eq!(posts.len(), 2);
    for post in posts {
        assert_search_off(&serde_json::from_slice::<serde_json::Value>(&post.body).unwrap());
    }
}

#[tokio::test]
async fn judge_503_is_final_and_not_retried_by_rate_limit_policy() {
    for response in [ResponseTemplate::new(503), fake::provider_error(503)] {
        let fake = fake::FakeOpenRouter::start().await;
        fake.completions(vec![response, fake::streaming("unexpected retry", "stop")])
            .await;
        let mut req = request();
        req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::FinalJudge);
        let events = client(&fake)
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(events.iter().any(|e| matches!(e,
            StreamEvent::AttemptFailed { error, .. } if error.http_status() == Some(503)
        )));
        assert!(!events.iter().any(|e| matches!(
            e,
            StreamEvent::RetryAfter { .. } | StreamEvent::Complete { .. }
        )));
        assert_eq!(fake.captured_bodies().await.len(), 1);
    }
}

#[tokio::test]
async fn cooldown_past_authorized_deadline_fails_without_waiting_or_retrying() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::rate_limited("60"),
        fake::streaming("unexpected", "stop"),
    ])
    .await;
    let client = client(&fake);
    tokio::time::pause();
    let seed = collect_while_driving_loopback(client.clone(), rate_request("deadline")).await;
    assert!(
        seed.iter().any(
            |e| matches!(e,StreamEvent::AttemptFailed {attempt:1,error} if error.rate_limited())
        )
    );
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    let task = tokio::spawn(async move {
        client
            .stream_until(
                rate_request("deadline"),
                CancellationToken::new(),
                Some(deadline),
            )
            .collect::<Vec<_>>()
            .await
    });
    let start = tokio::time::Instant::now();
    spin_until(|| task.is_finished()).await;
    let events = task.await.unwrap();
    assert!(events.iter().any(|e| matches!(e, StreamEvent::AttemptFailed { error, .. } if error.rate_limited() && error.to_string().contains("provider asked for 60 s"))));
    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(fake.captured_bodies().await.len(), 1);
    tokio::time::resume();
}

#[tokio::test]
async fn tournament_cooldown_uses_the_extended_generation_deadline() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::rate_limited("60"),
        fake::streaming("answer", "stop"),
    ])
    .await;
    let client = client(&fake);
    let mut req = rate_request("tournament-extended");
    // A separately admitted failed invocation establishes the shared cooldown.
    // The tournament invocation below has authority for only its own one send.
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
    tokio::time::pause();
    let seed_client = client.clone();
    let seed_request = req.clone();
    let seed = tokio::spawn(async move {
        seed_client
            .stream(seed_request, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    spin_until(|| seed.is_finished()).await;
    let seed = seed.await.unwrap();
    assert!(seed.iter().any(|event| matches!(event, StreamEvent::AttemptFailed { attempt:1,error } if error.rate_limited())));
    assert_eq!(fake.captured_bodies().await.len(), 1);
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
        visible_tokens: 8192,
    });
    let start = tokio::time::Instant::now();
    let (send, mut receive) = tokio::sync::mpsc::unbounded_channel();
    let task = tokio::spawn(async move {
        let mut stream = client.stream_until(
            req,
            CancellationToken::new(),
            Some(start + Duration::from_secs(30)),
        );
        let mut events = vec![];
        while let Some(event) = stream.next().await {
            if let StreamEvent::RateLimitWait { elapsed_ms } = event {
                send.send(elapsed_ms).unwrap();
            }
            events.push(event);
        }
        events
    });
    spin_until(|| receive.try_recv().is_ok() || task.is_finished()).await;
    assert!(
        !task.is_finished(),
        "the cooldown fits after bounded credit"
    );
    let mut credited = 0;
    for step in 1..=6 {
        tokio::time::advance(Duration::from_millis(10_001)).await;
        spin_until(|| {
            while let Ok(value) = receive.try_recv() {
                credited = credited.max(value);
            }
            credited >= step * 10_000 || task.is_finished()
        })
        .await;
        if step < 6 {
            assert!(!task.is_finished());
        }
    }
    spin_until(|| task.is_finished()).await;
    let events = task.await.unwrap();
    assert!(complete(&events, 1), "{events:?}");
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, StreamEvent::AttemptStarted { .. }))
            .count(),
        1
    );
    assert!((60_000..61_000).contains(&credited));
    assert!(start.elapsed() < Duration::from_secs(61));
    assert_eq!(fake.captured_bodies().await.len(), 2);
    tokio::time::resume();
}

#[tokio::test]
async fn tournament_cooldown_beyond_the_bounded_credit_fails_at_once() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![
        fake::rate_limited("240"),
        fake::streaming("unexpected", "stop"),
    ])
    .await;
    let client = client(&fake);
    let mut req = rate_request("tournament-bounded-credit");
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
    tokio::time::pause();
    let seed_client = client.clone();
    let seed_request = req.clone();
    let seed = tokio::spawn(async move {
        seed_client
            .stream(seed_request, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    spin_until(|| seed.is_finished()).await;
    let seed = seed.await.unwrap();
    assert!(seed.iter().any(|event|matches!(event,StreamEvent::AttemptFailed { attempt:1,error } if error.rate_limited())));
    assert_eq!(fake.captured_bodies().await.len(), 1);
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
        visible_tokens: 8192,
    });
    let start = tokio::time::Instant::now();
    let task = tokio::spawn(async move {
        let mut stream = client.stream_until(
            req,
            CancellationToken::new(),
            Some(start + Duration::from_secs(10)),
        );
        let mut events = vec![];
        while let Some(event) = stream.next().await {
            events.push(event);
        }
        events
    });
    spin_until(|| task.is_finished()).await;
    let events = task.await.unwrap();
    assert!(
        !events.iter().any(|event| matches!(
            event,
            StreamEvent::RateLimitWait { .. } | StreamEvent::AttemptStarted { .. }
        )),
        "a240s cooldown exceeds10s generation plus180s maximum credit before any wait or send"
    );
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "must fail at once, without consuming the remaining generation time"
    );
    assert!(events.iter().any(|event| matches!(event, StreamEvent::AttemptFailed { error, .. } if error.rate_limited() && error.to_string().contains("retry exceeds this call's deadline"))));
    assert!(!complete(&events, 1));
    assert_eq!(fake.server.received_requests().await.unwrap().len(), 1);
    tokio::time::resume();
}

#[tokio::test]
async fn thinking_and_keepalives_count_as_activity_until_the_answer() {
    for (seconds, comments, reasoning, class) in [
        (
            200,
            false,
            true,
            DeadlineClass::TournamentEntry {
                visible_tokens: 8192,
            },
        ),
        (
            200,
            true,
            true,
            DeadlineClass::TournamentEntry {
                visible_tokens: 4096,
            },
        ),
        (120, false, true, DeadlineClass::Ordinary),
        (120, false, false, DeadlineClass::Ordinary),
    ] {
        let thinking = if comments {
            ": provider is working\n\n".to_owned()
        } else {
            fake::event(json!({"choices":[{"delta":{"reasoning":"PRIVATE thinking"}}]}))
        };
        let answer = fake::event(
            json!({"choices":[{"delta":{"content":"finished"},"finish_reason":"stop"}]}),
        ) + "data: [DONE]\n\n";
        let (peer, fragments) = fake::FragmentedPeer::controlled().await;
        fragments.send(thinking.clone().into_bytes()).unwrap();
        let client = OpenRouterClient::new(&peer.base_url, "fake").unwrap();
        let mut req = request();
        req.policy = ExecutionPolicy::SingleAttempt(class);
        req.supports_reasoning = reasoning;
        let (send, mut receive) = tokio::sync::mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            let mut stream = client.stream(req, CancellationToken::new());
            let mut events = vec![];
            while let Some(event) = stream.next().await {
                if matches!(event, StreamEvent::Activity) {
                    send.send(()).unwrap();
                }
                events.push(event);
            }
            events
        });
        spin_until(|| receive.try_recv().is_ok()).await;
        tokio::time::pause();
        // Keep the runtime busy while loopback I/O catches up so automatic clock
        // advancement cannot skip directly to an inactivity deadline.
        for step in 1..=seconds / 10 {
            while receive.try_recv().is_ok() {}
            tokio::time::advance(Duration::from_secs(10)).await;
            assert!(!task.is_finished());
            let fragment = if step == seconds / 10 {
                &answer
            } else {
                &thinking
            };
            fragments.send(fragment.as_bytes().to_vec()).unwrap();
            spin_until(|| receive.try_recv().is_ok() || task.is_finished()).await;
        }
        spin_until(|| task.is_finished()).await;
        let events = task.await.unwrap();
        assert!(
            complete(&events, 1),
            "{seconds}s, comments={comments}: {events:?}"
        );
        assert_eq!(visible(&events, 1), "finished");
        assert!(!format!("{events:?}").contains("PRIVATE"));
        assert_eq!(peer.requests.load(std::sync::atomic::Ordering::SeqCst), 1);
        tokio::time::resume();
    }
}

#[tokio::test]
async fn silent_tournament_fails_at_90_seconds_and_names_that_limit() {
    let fake = fake::FakeOpenRouter::start().await;
    fake.completions(vec![fake::delayed(Duration::from_secs(240))])
        .await;
    let client = client(&fake);
    let mut req = request();
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
        visible_tokens: 8192,
    });
    let task = tokio::spawn(async move {
        client
            .stream(req, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    while fake.captured_bodies().await.is_empty() {
        tokio::task::yield_now().await;
    }
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(89)).await;
    assert!(!task.is_finished());
    tokio::time::advance(Duration::from_secs(2)).await;
    let events = task.await.unwrap();
    assert!(events.contains(&StreamEvent::AttemptFailed {
        attempt: 1,
        error: TransportError::FirstTokenTimeout { seconds: 90 }
    }));
    assert_eq!(
        TransportError::FirstTokenTimeout { seconds: 90 }.to_string(),
        "The provider produced no output for 90 seconds."
    );
    assert_eq!(fake.captured_bodies().await.len(), 1);
    tokio::time::resume();
}

#[tokio::test]
async fn catalog_reasoning_reply_can_think_silently_for_120_seconds() {
    let (peer, fragments) = fake::FragmentedPeer::controlled().await;
    let client = OpenRouterClient::new(&peer.base_url, "fake").unwrap();
    let task = tokio::spawn(async move {
        client
            .stream(request(), CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    spin_until(|| peer.requests.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(120)).await;
    assert!(!task.is_finished());
    let answer =
        fake::event(json!({"choices":[{"delta":{"content":"answer"},"finish_reason":"stop"}]}))
            + "data: [DONE]\n\n";
    fragments.send(answer.into_bytes()).unwrap();
    spin_until(|| task.is_finished()).await;
    let events = task.await.unwrap();
    assert!(complete(&events, 1), "{events:?}");
    tokio::time::resume();
}

#[test]
fn footer_values_are_the_enforced_policy_and_fit_80_columns() {
    for (class, reasoning, seconds) in [
        (DeadlineClass::Ordinary, false, 300),
        (DeadlineClass::Ordinary, true, 300),
        (
            DeadlineClass::TournamentEntry {
                visible_tokens: 8192,
            },
            true,
            600,
        ),
        (
            DeadlineClass::TournamentEntry {
                visible_tokens: 4096,
            },
            true,
            300,
        ),
        (DeadlineClass::TournamentJudge, false, 120),
    ] {
        let footer = class.footer(reasoning);
        assert_eq!(class.duration().as_secs(), seconds);
        assert!(
            footer
                .lines()
                .next()
                .unwrap()
                .contains(&format!("{} min", seconds / 60))
        );
        assert!(footer.contains(&format!(
            "first visible output within {} s",
            class.first_output_ms() / 1000
        )));
        assert!(footer.contains(&format!(
            "stop after {} s of silence",
            class.silent_ms(reasoning) / 1000
        )));
        assert!(footer.contains(&format!(
            "stop after {} s without provider activity",
            squad_protocol::constants::IDLE_TIMEOUT_MS / 1000
        )));
        if matches!(class, DeadlineClass::TournamentEntry { .. }) {
            assert!(footer.contains(&format!(
                "cooldown can add up to {} s",
                squad_protocol::constants::TOURNAMENT_WAIT_CREDIT_MS / 1000
            )));
        }
        assert!(
            format!(
                "Working 13:00 · {} · /stop cancels",
                footer.lines().next().unwrap()
            )
            .chars()
            .count()
                <= 80
        );
        assert!(!footer.contains('≤'));
    }
}

#[tokio::test]
async fn rejected_requests_keep_nested_provider_reason_and_never_replay_http_or_sse() {
    for status in [400, 404, 413, 422] {
        for sse in [false, true] {
            let fake = fake::FakeOpenRouter::start().await;
            let payload = json!({"error":{"code":status,"message":"Provider returned error","metadata":{"provider_name":"FixtureCloud","raw":json!({"error":{"message":"prompt too long for this provider (limit 64,000 tokens) sentinel-key-never-log"}}).to_string()}}});
            let response = if sse {
                ResponseTemplate::new(200)
                    .insert_header("Content-Type", "text/event-stream")
                    .set_body_string(format!("data: {payload}\n\n"))
            } else {
                ResponseTemplate::new(status).set_body_json(payload)
            };
            fake.completions(vec![response, fake::streaming("MUST NOT RUN", "stop")])
                .await;
            let mut req = request();
            req.policy = ExecutionPolicy::OrdinaryReply;
            let events = client(&fake)
                .stream(req, CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            let failure = events
                .iter()
                .find_map(|e| {
                    if let StreamEvent::AttemptFailed { error, .. } = e {
                        Some(error)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(failure.http_status(), Some(status));
            assert!(!failure.retryable());
            assert!(failure.size_rejected());
            assert!(
                failure
                    .provider_reason()
                    .unwrap()
                    .starts_with("prompt too long for this provider")
            );
            assert!(failure.provider_raw().unwrap().contains("FixtureCloud"));
            assert!(
                !failure
                    .provider_raw()
                    .unwrap()
                    .contains("sentinel-key-never-log")
            );
            assert_eq!(fake.captured_bodies().await.len(), 1);
        }
    }
}

#[tokio::test]
async fn non_ascii_configured_credentials_are_redacted_from_successful_streams_and_json() {
    let fake = fake::FakeOpenRouter::start().await;
    let key = "fixture-sésame-🔑";
    let client = OpenRouterClient::new(&fake.base_url(), key).unwrap();
    let (prefix, suffix) = key.split_once('-').unwrap();
    let mut body =
        fake::event(json!({"choices":[{"delta":{"content":format!("prefix {prefix}-")}}]}));
    body.push_str(&fake::event(
        json!({"choices":[{"delta":{"content":format!("{suffix} suffix")}}]}),
    ));
    body.push_str(&fake::event(
        json!({"id":key,"citations":[{(key):key}],"choices":[{"delta":{},"finish_reason":"stop"}]}),
    ));
    body.push_str("data: [DONE]\n\n");
    fake.completions(vec![
        ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string(body),
    ])
    .await;
    let events = client
        .stream(request(), CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(complete(&events, 1));
    assert_eq!(visible(&events, 1), "prefix [REDACTED] suffix");
    assert!(!format!("{events:?}").contains(key));
    let json_fake = fake::FakeOpenRouter::start().await;
    json_fake
        .completions(vec![ResponseTemplate::new(200).set_body_json(
            json!({"id":key,"choices":[{"message":{"content":key}}]}),
        )])
        .await;
    let json_client = priced_probe(
        OpenRouterClient::new(&json_fake.base_url(), key).unwrap(),
        "~fixture/alias",
    );
    let value = json_client.probe_alias("~fixture/alias", 16).await.unwrap();
    assert!(!value.to_string().contains(key));
    assert_eq!(value["id"], "[REDACTED]");
    assert_eq!(value["choices"][0]["message"]["content"], "[REDACTED]");
}
