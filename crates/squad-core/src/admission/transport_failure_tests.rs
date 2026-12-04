//! Paid, committed permits must never acquire a second HTTP attempt internally.
use super::*;
use futures::StreamExt;
use squad_agents::openrouter::StreamEvent;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn prepared_paid_permit() -> (TestDb, RunBudget, AdmissionPolicy, RunPermit, String) {
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "transport-run", Some(10000)).unwrap();
    let p = policy(10000);
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let request = AdmissionRequest::Job(job(&db, "transport-job", &["attempt:1"]));
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_on_day(&mut db, &mut run, request, &p, None, &today).unwrap()
    else {
        panic!("new paid transport job must request exact approval")
    };
    let token = review.accept(&db).unwrap();
    let request = AdmissionRequest::Job(job(&db, "transport-job", &["attempt:1"]));
    assert!(matches!(
        decide_on_day(&mut db, &mut run, request, &p, Some(token), &today).unwrap(),
        AdmissionDecision::Run(_)
    ));
    let request = AdmissionRequest::Invocation(call(&db, "transport-job", "attempt:1"));
    let AdmissionDecision::Run(permit) =
        decide_on_day(&mut db, &mut run, request, &p, None, &today).unwrap()
    else {
        panic!("funded transport invocation must commit a permit")
    };
    assert!(permit.quote().upper_bound_micros() > 0);
    (db, run, p, permit, today)
}

async fn collect_failure(
    db: &mut Connection,
    p: &AdmissionPolicy,
    permit: RunPermit,
    client: &OpenRouterClient,
) -> Vec<StreamEvent> {
    let stream = permit
        .start_provider(
            &owner(db, p),
            client,
            tokio_util::sync::CancellationToken::new(),
        )
        .unwrap();
    let events = tokio::time::timeout(Duration::from_secs(5), stream.collect::<Vec<_>>())
        .await
        .expect("immediate fixture failure must terminate without retry waiting");
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, StreamEvent::AttemptStarted { attempt: 1 }))
            .count(),
        1,
        "one committed permit starts exactly one transport attempt: {events:?}"
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
            .count(),
        1,
        "failed permit must terminate its one attempt: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(
            e,
            StreamEvent::AttemptStarted { attempt: 2.. }
                | StreamEvent::Complete { .. }
                | StreamEvent::Usage { .. }
        )),
        "fixture provides no completed result or billing receipt: {events:?}"
    );
    events
}

fn assert_no_new_authority_or_receipt(
    db: &mut Connection,
    run: &mut RunBudget,
    p: &AdmissionPolicy,
    day: &str,
    mut before: squad_store::accounting::DailySpend,
) {
    // The actual-send transaction now records one unresolved call, while the
    // money already held at funding remains exactly unchanged.
    before.unknown_calls += 1;
    assert_eq!(
        squad_store::accounting::daily(db, day).unwrap(),
        before,
        "ambiguous transport failure retains the complete existing hold"
    );
    assert_eq!(
        count(db, "attempts"),
        0,
        "transport must not invent a receipt row"
    );
    assert_eq!(count(db, "admission_starts"), 1);
    let consumed: i64 = db
        .query_row("SELECT consumed FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(consumed, 1);
    let request = AdmissionRequest::Invocation(call(db, "transport-job", "attempt:1"));
    assert!(
        matches!(
            decide_on_day(db, run, request, p, None, day).unwrap_err(),
            Refusal::AcceptedQuoteExhausted
        ),
        "failed scope cannot mint another committed start"
    );
    assert_eq!(squad_store::accounting::daily(db, day).unwrap(), before);
}

fn assert_paid_body(body: &[u8]) {
    let value: serde_json::Value = serde_json::from_slice(body).unwrap();
    assert_eq!(value["model"], "vendor/model");
    assert_eq!(value["max_tokens"], 16);
    assert_eq!(
        value["provider"]["max_price"],
        json!({"prompt":1.0,"completion":0.0,"request":0})
    );
}

#[tokio::test]
async fn paid_permit_never_reposts_server_errors_or_upstream_timeouts() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    for (status, retry_after) in [
        (500, false),
        (500, true),
        (502, false),
        (502, true),
        (503, false),
        (503, true),
        (408, false),
        (408, true),
        (504, false),
        (504, true),
        (599, false),
    ] {
        let server = wiremock::MockServer::start().await;
        let mut response = ResponseTemplate::new(status)
            .set_body_json(json!({"error":{"code":status,"message":"upstream fixture failure"}}));
        if retry_after {
            response = response.insert_header("retry-after", "0");
        }
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(response)
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let (mut db, mut run, p, permit, day) = prepared_paid_permit();
        let before = squad_store::accounting::daily(&db, &day).unwrap();
        let events = collect_failure(&mut db, &p, permit, &client).await;
        assert!(
            events.iter().any(|e| matches!(e,
                StreamEvent::AttemptFailed { error, .. } if error.http_status() == Some(status)
            )),
            "status {status}, retry-after={retry_after}: {events:?}"
        );
        assert_no_new_authority_or_receipt(&mut db, &mut run, &p, &day, before);
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            requests.len(),
            1,
            "status {status}, retry-after={retry_after}"
        );
        assert_paid_body(&requests[0].body);
    }
}

#[tokio::test]
async fn paid_permit_never_reposts_incomplete_failed_or_malformed_success_streams() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let metadata = "data: {\"id\":\"gen-ambiguous\",\"model\":\"vendor/model\"}\n\n";
    for (label, content_type, suffix) in [
        ("EOF after generation id", "text/event-stream", ""),
        (
            "truncated SSE JSON",
            "text/event-stream",
            "data: {\"choices\":[",
        ),
        (
            "finish without DONE",
            "text/event-stream",
            "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"},\"finish_reason\":\"stop\"}]}\n\n",
        ),
        (
            "DONE without finish",
            "text/event-stream",
            "data: [DONE]\n\n",
        ),
        (
            "provider SSE error",
            "text/event-stream",
            "event: error\ndata: {\"error\":{\"code\":503,\"message\":\"upstream failure\"}}\n\n",
        ),
        (
            "choice-attached SSE error",
            "text/event-stream",
            "data: {\"choices\":[{\"index\":0,\"error\":{\"code\":503,\"message\":\"upstream failure\"}}]}\n\n",
        ),
        (
            "error finish",
            "text/event-stream",
            "data: {\"choices\":[{\"delta\":{\"content\":\"partial\"},\"finish_reason\":\"error\"}]}\n\ndata: [DONE]\n\n",
        ),
        (
            "reasoning truncated",
            "text/event-stream",
            "data: {\"choices\":[{\"delta\":{\"reasoning\":\"private\"},\"finish_reason\":\"length\"}]}\n\ndata: [DONE]\n\n",
        ),
        (
            "reasoning without answer",
            "text/event-stream",
            "data: {\"choices\":[{\"delta\":{\"reasoning\":\"private\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
        ),
        (
            "empty answer",
            "text/event-stream",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
        ),
        (
            "malformed event JSON",
            "text/event-stream",
            "data: invalid-json\n\n",
        ),
        (
            "200 JSON error",
            "application/json",
            "{\"id\":\"gen-ambiguous\",\"model\":\"vendor/model\",\"error\":{\"code\":503,\"message\":\"upstream failure\"}}",
        ),
    ] {
        let server = wiremock::MockServer::start().await;
        let body = if content_type == "application/json" {
            suffix.to_string()
        } else {
            format!("{metadata}{suffix}")
        };
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, content_type))
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let (mut db, mut run, p, permit, day) = prepared_paid_permit();
        let before = squad_store::accounting::daily(&db, &day).unwrap();
        let events = collect_failure(&mut db, &p, permit, &client).await;
        assert!(
            events.iter().any(|e| matches!(e,
                StreamEvent::Metadata { generation_id: Some(id), .. } if id == "gen-ambiguous"
            )),
            "lost recoverable generation id for {label}: {events:?}"
        );
        assert_no_new_authority_or_receipt(&mut db, &mut run, &p, &day, before);
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1, "{label}");
        assert_paid_body(&requests[0].body);
    }
}

/// Read and count a complete accepted POST, then close at the selected HTTP
/// boundary. Unlike a mock responder, this can truncate the response framing.
async fn broken_socket_server(
    response: Vec<u8>,
    reset: bool,
    hold_open: bool,
) -> (
    String,
    Arc<Mutex<Vec<Vec<u8>>>>,
    tokio::task::JoinHandle<()>,
) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}/api/v1/", listener.local_addr().unwrap());
    let captured = Arc::new(Mutex::new(Vec::new()));
    let records = captured.clone();
    let task = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let (header_end, length) = loop {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap();
                if n == 0 {
                    return;
                }
                request.extend_from_slice(&buf[..n]);
                if let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&request[..end]);
                    assert!(headers.starts_with("POST /api/v1/chat/completions HTTP/1.1"));
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().unwrap())
                        })
                        .unwrap();
                    break (end + 4, length);
                }
            };
            while request.len() < header_end + length {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap();
                assert!(n > 0);
                request.extend_from_slice(&buf[..n]);
            }
            records
                .lock()
                .unwrap()
                .push(request[header_end..header_end + length].to_vec());
            socket.write_all(&response).await.unwrap();
            if hold_open {
                std::future::pending::<()>().await;
            } else if reset {
                socket.set_zero_linger().unwrap();
            } else {
                socket.shutdown().await.unwrap();
            }
        }
    });
    (endpoint, captured, task)
}

#[tokio::test]
async fn paid_permit_never_reposts_after_request_acceptance_or_response_framing_loss() {
    for (label, response, expect_id) in [
        ("connection closed after whole request", Vec::new(), false),
        ("connection closed inside headers", b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Len".to_vec(), false),
        ("connection closed after headers", b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: 1024\r\nConnection: close\r\n\r\n".to_vec(), false),
        ("body disconnected after generation id", b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: 1024\r\nConnection: close\r\n\r\ndata: {\"id\":\"gen-socket-loss\"}\n\n".to_vec(), true),
        ("invalid SSE UTF8", b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: \xff\n\n".to_vec(), false),
    ] {
        let (endpoint, captured, task) = broken_socket_server(response, false, false).await;
        let client = OpenRouterClient::new(&endpoint, "fixture-key").unwrap();
        let (mut db, mut run, p, permit, day) = prepared_paid_permit();
        let before = squad_store::accounting::daily(&db, &day).unwrap();
        let events = collect_failure(&mut db, &p, permit, &client).await;
        if expect_id {
            assert!(events.iter().any(|e| matches!(e,
                StreamEvent::Metadata { generation_id: Some(id), .. } if id == "gen-socket-loss"
            )), "{label}: {events:?}");
        }
        assert_no_new_authority_or_receipt(&mut db, &mut run, &p, &day, before);
        let requests = captured.lock().unwrap().clone();
        assert_eq!(requests.len(), 1, "{label}");
        assert_paid_body(&requests[0]);
        drop(requests);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
    }
}

#[tokio::test]
async fn paid_permit_never_reposts_after_actual_tcp_reset() {
    for response in [
        Vec::new(),
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: 1024\r\n\r\n"
            .to_vec(),
    ] {
        let (endpoint, captured, task) = broken_socket_server(response, true, false).await;
        let client = OpenRouterClient::new(&endpoint, "fixture-key").unwrap();
        let (mut db, mut run, p, permit, day) = prepared_paid_permit();
        let before = squad_store::accounting::daily(&db, &day).unwrap();
        collect_failure(&mut db, &p, permit, &client).await;
        assert_no_new_authority_or_receipt(&mut db, &mut run, &p, &day, before);
        let requests = captured.lock().unwrap().clone();
        assert_eq!(
            requests.len(),
            1,
            "TCP RST after accepted POST must not replay"
        );
        assert_paid_body(&requests[0]);
        drop(requests);
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
    }
}

#[tokio::test]
async fn paid_permit_first_output_and_idle_timeouts_do_not_repost() {
    use squad_agents::openrouter::TransportError;
    for after_activity in [false, true] {
        let response = if after_activity {
            b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\ndata: {\"id\":\"gen-timeout\"}\n\n".to_vec()
        } else {
            Vec::new()
        };
        let (endpoint, captured, server_task) = broken_socket_server(response, false, true).await;
        let client = OpenRouterClient::new(&endpoint, "fixture-key").unwrap();
        let (mut db, mut run, p, permit, day) = prepared_paid_permit();
        let before = squad_store::accounting::daily(&db, &day).unwrap();
        let mut stream = permit
            .start_provider(
                &owner(&db, &p),
                &client,
                tokio_util::sync::CancellationToken::new(),
            )
            .unwrap();
        let mut initial_events = Vec::new();
        let collector = if after_activity {
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    let event = stream.next().await.unwrap();
                    let has_id = matches!(&event, StreamEvent::Metadata { generation_id: Some(id), .. } if id == "gen-timeout");
                    initial_events.push(event);
                    if has_id { break; }
                }
            }).await.expect("receive real HTTP body before pausing timers");
            tokio::spawn(async move { stream.collect::<Vec<_>>().await })
        } else {
            tokio::spawn(async move { stream.collect::<Vec<_>>().await })
        };
        // Wait for actual request acceptance while real time is still running.
        tokio::time::timeout(Duration::from_secs(5), async {
            while captured.lock().unwrap().is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        tokio::time::pause();
        tokio::task::yield_now().await;
        let millis = if after_activity {
            squad_protocol::constants::IDLE_TIMEOUT_MS
        } else {
            squad_protocol::constants::FIRST_TOKEN_TIMEOUT_MS
        };
        tokio::time::advance(Duration::from_millis(millis + 1)).await;
        let events = collector.await.unwrap();
        tokio::time::resume();
        initial_events.extend(events);
        assert_eq!(
            initial_events
                .iter()
                .filter(|e| matches!(e, StreamEvent::AttemptStarted { .. }))
                .count(),
            1
        );
        assert!(
            initial_events.iter().any(|e| matches!(e,
                StreamEvent::AttemptFailed { attempt: 1, error } if if after_activity {
                    matches!(error, TransportError::IdleTimeout)
                } else {
                    matches!(error, TransportError::FirstTokenTimeout { .. })
                }
            )),
            "{initial_events:?}"
        );
        assert!(
            !initial_events
                .iter()
                .any(|e| matches!(e, StreamEvent::Usage { .. } | StreamEvent::Complete { .. }))
        );
        assert_no_new_authority_or_receipt(&mut db, &mut run, &p, &day, before);
        let requests = captured.lock().unwrap().clone();
        assert_eq!(requests.len(), 1, "timed out permit must not replay");
        assert_paid_body(&requests[0]);
        drop(requests);
        server_task.abort();
        assert!(server_task.await.unwrap_err().is_cancelled());
    }
}
