//! Real router/runtime regression. Every HTTP request stays on loopback.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::{JoinHandle, JoinSet},
};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
#[allow(dead_code)]
#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

struct StreamingPanel {
    url: String,
    cancelled: Arc<AtomicUsize>,
    started: Arc<AtomicUsize>,
    release_peers: Arc<tokio::sync::Notify>,
    calls: Arc<Mutex<BTreeMap<String, usize>>>,
    requests: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}
impl Drop for StreamingPanel {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn wire_chunk(socket: &mut TcpStream, text: &str) -> std::io::Result<()> {
    socket
        .write_all(format!("{:x}\r\n", text.len()).as_bytes())
        .await?;
    socket.write_all(text.as_bytes()).await?;
    socket.write_all(b"\r\n").await
}
impl StreamingPanel {
    async fn start(upstream: &str, scenario: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/api/v1/", listener.local_addr().unwrap());
        let upstream = upstream
            .strip_prefix("http://")
            .unwrap()
            .split('/')
            .next()
            .unwrap()
            .to_owned();
        let cancelled = Arc::new(AtomicUsize::new(0));
        let started = Arc::new(AtomicUsize::new(0));
        let release_peers = Arc::new(tokio::sync::Notify::new());
        let release = release_peers.clone();
        let failed = cancelled.clone();
        let began = started.clone();
        let barrier = Arc::new(tokio::sync::Barrier::new(3));
        let calls = Arc::new(Mutex::new(BTreeMap::<String, usize>::new()));
        let requests = Arc::new(AtomicUsize::new(0));
        let observed_requests = requests.clone();
        let observed_calls = calls.clone();
        let task = tokio::spawn(async move {
            let mut tasks = JoinSet::new();
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let upstream = upstream.clone();
                let release = release.clone();
                let failed = failed.clone();
                let began = began.clone();
                let barrier = barrier.clone();
                let calls = calls.clone();
                let requests = requests.clone();
                tasks.spawn(async move {
                    let mut bytes=Vec::new();
                    let boundary=loop {
                        let mut buf=[0;4096];
                        let Ok(n)=socket.read(&mut buf).await else {return};
                        if n==0 {return;} bytes.extend_from_slice(&buf[..n]);
                        if let Some(end)=bytes.windows(4).position(|w|w==b"\r\n\r\n") {
                            let headers=String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
                            let size=headers.lines().find_map(|s|s.strip_prefix("content-length:").and_then(|s|s.trim().parse::<usize>().ok())).unwrap_or(0);
                            if bytes.len()>=end+4+size {break end;}
                        }
                    };
                    let body=serde_json::from_slice::<serde_json::Value>(&bytes[boundary+4..]).unwrap_or_default();
                    if body["messages"].is_array() {requests.fetch_add(1,Ordering::SeqCst);}
                    let model=body["model"].as_str().unwrap_or("").to_owned();
                    let entrant=model.starts_with("fixture/member") && body["messages"][0]["role"]=="system";
                    let first=if entrant {let mut counts=calls.lock().unwrap();let n=counts.entry(model.clone()).or_default();*n+=1;*n==1} else {false};
                    if !first && !(entrant && model.ends_with('2')) {
                        let Ok(mut remote)=TcpStream::connect(&upstream).await else {return};
                        let mut head=bytes[..boundary].to_vec();
                        head.extend_from_slice(b"\r\nConnection: close\r\n\r\n");head.extend_from_slice(&bytes[boundary+4..]);
                        if remote.write_all(&head).await.is_ok() {let _=tokio::io::copy(&mut remote,&mut socket).await;}
                        return;
                    }
                    if !first && scenario == "reminder-fallback"
                        && body["messages"].to_string().contains("an acknowledgement is not an answer") {
                        let body = r#"{"error":{"code":400,"message":"Invalid request"}}"#;
                        let head = format!("HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                        let _ = socket.write_all(head.as_bytes()).await;
                        return;
                    }
                    if first && model.ends_with('2') && scenario == "first-http-400" {
                        began.fetch_add(1,Ordering::SeqCst);
                        barrier.wait().await;
                        let body = r#"{"error":{"code":400,"message":"Native first paid seat rejected: invalid bridge request"}}"#;
                        let head = format!("HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                        let _ = socket.write_all(head.as_bytes()).await;
                        return;
                    }
                    if socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.is_err() {return;}
                    let generation = format!("gen-stall-{model}");
                    let metadata=event(serde_json::json!({"id":generation,"model":model,"choices":[{"index":0,"delta":{"content":""},"finish_reason":null}]}));
                    if wire_chunk(&mut socket,&metadata).await.is_err(){return;}
                    if first {
                        began.fetch_add(1,Ordering::SeqCst);
                        barrier.wait().await;
                    }
                    if model.ends_with('2') && scenario == "lost-stream" {
                        let partial=event(serde_json::json!({"choices":[{"index":0,"delta":{"content":"Partial unsaved bridge design"},"finish_reason":null}]}));
                        let _=wire_chunk(&mut socket,&partial).await;
                        // Keep the request in flight until the room shuts down.
                        let mut buffer = [0; 1];
                        let _ = socket.read(&mut buffer).await;
                        return;
                    }
                    if model.ends_with('2') {
                        // Raw answer exactly fits; the truthful cutoff warning then
                        // pushes the router's final entry over its encoded limit.
                        let limit=u64::from(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)*4;
                        let (text, finish) = match scenario {
                            "overbound" => ("x".repeat(limit as usize-2), "length"),
                            "short-length" => ("A short partial plan.".into(), "length"),
                            "empty" | "refusal" => (String::new(), "stop"),
                            "filter" => ("I cannot provide this.".into(), "content_filter"),
                            "refusal-with-content" => ("A complete supported bridge design.".into(), "stop"),
                            "assist-refusal" => ("I cannot assist with this request.".into(), "stop"),
                            "sorry-translation" => ("Sorry.".into(), "stop"),
                            "cant-assist" => ("I can't assist with this request.".into(), "stop"),
                            "plain-refusal" => ("I’m sorry, but I cannot help with that request.".into(), "stop"),
                            "reminder" | "reminder-fallback" => ("Noted".into(), "stop"),
                            _ => panic!("unknown scenario"),
                        };
                        let mut payload=stream_body_chunked_with_identity(&text, finish, 1024, &generation, &model);
                        if scenario == "refusal" {
                            payload = event(serde_json::json!({"choices":[{"index":0,"delta":{"refusal":"I cannot comply"},"finish_reason":"content_filter"}]}));
                            payload.push_str(&event(serde_json::json!({"choices":[],"usage":usage()})));
                            payload.push_str("data: [DONE]\r\n\r\n");
                        }
                        if scenario == "refusal-with-content" {
                            payload = event(serde_json::json!({"choices":[{"index":0,"delta":{"content":text,"refusal":"I cannot comply"},"finish_reason":"stop"}]}));
                            payload.push_str(&event(serde_json::json!({"choices":[],"usage":usage()})));
                            payload.push_str("data: [DONE]\r\n\r\n");
                        }
                        let _=wire_chunk(&mut socket,&payload).await;
                    } else {
                        let begin=event(serde_json::json!({"choices":[{"index":0,"delta":{"content":format!("STREAMING_{model}: ")},"finish_reason":null}]}));
                        if wire_chunk(&mut socket,&begin).await.is_err(){failed.fetch_add(1,Ordering::SeqCst);return;}
                        let mut probe=[0;1];
                        tokio::select! {
                            _=release.notified()=>{},
                            _=tokio::time::sleep(Duration::from_secs(8))=>{},
                            _=socket.read(&mut probe)=>{failed.fetch_add(1,Ordering::SeqCst);return;}
                        }
                        if wire_chunk(&mut socket,&stream_body_chunked_with_identity("A complete supported bridge design.", "stop", 1024, &generation, &model)).await.is_err(){failed.fetch_add(1,Ordering::SeqCst);return;}
                    }
                    let _=socket.write_all(b"0\r\n\r\n").await;
                });
            }
        });
        Self {
            url,
            cancelled,
            started,
            release_peers,
            calls: observed_calls,
            requests: observed_requests,
            task,
        }
    }
}

#[tokio::test]
async fn unit_review4_paid_tournament_lost_stream_keeps_unknown_charge_without_resending_or_cancelling_peers()
 {
    assert_isolated_forfeit("lost-stream").await;
}

#[tokio::test]
async fn paid_tournament_cutoff_forfeit_does_not_cancel_streaming_peers() {
    assert_isolated_forfeit("overbound").await;
}

#[tokio::test]
async fn paid_tournament_short_length_forfeit_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("short-length").await;
}
#[tokio::test]
async fn paid_tournament_empty_forfeit_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("empty").await;
}
#[tokio::test]
async fn paid_tournament_filter_forfeit_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("filter").await;
}
#[tokio::test]
async fn paid_tournament_provider_refusal_forfeit_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("refusal").await;
}
#[tokio::test]
async fn paid_tournament_refusal_flag_with_content_and_stop_forfeits() {
    assert_isolated_forfeit("refusal-with-content").await;
}
#[tokio::test]
async fn paid_tournament_unstructured_refusal_text_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("plain-refusal").await;
}
#[tokio::test]
async fn paid_tournament_noted_answer_is_retained_without_prose_reminder() {
    assert_isolated_forfeit("reminder").await;
}
#[tokio::test]
async fn paid_tournament_short_answer_does_not_buy_unneeded_failing_reminder() {
    assert_isolated_forfeit("reminder-fallback").await;
}

#[tokio::test]
async fn paid_tournament_unstructured_assist_text_retains_usage_and_streaming_peers() {
    assert_isolated_forfeit("assist-refusal").await;
}
#[tokio::test]
async fn paid_tournament_first_http_rejection_retains_cause_unknown_charge_and_streaming_peers() {
    assert_isolated_forfeit("first-http-400").await;
}

#[tokio::test]
async fn unit_review4_paid_tournament_sorry_translation_is_kept_without_structured_refusal() {
    assert_isolated_forfeit("sorry-translation").await;
}
#[tokio::test]
async fn unit_review4_paid_tournament_cant_assist_text_is_kept_without_structured_refusal() {
    assert_isolated_forfeit("cant-assist").await;
}

async fn assert_isolated_forfeit(scenario: &'static str) {
    let f = Fixture::new().await;
    let panel = StreamingPanel::start(&f.fake.base_url(), scenario).await;
    let room = RoomHandle::open_with_client(
        f.config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&panel.url, "fake-key").unwrap(),
    )
    .await
    .unwrap();
    assert!(matches!(
        room.submit(request(
            &f.config,
            if scenario == "sorry-translation" { "@member0 @member1 @member2 @judge $tournament Translate désolé into English; give only the word" } else { "@member0 @member1 @member2 @judge $tournament Design a bridge" }
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    let expected_forfeit = !matches!(
        scenario,
        "sorry-translation"
            | "cant-assist"
            | "plain-refusal"
            | "assist-refusal"
            | "reminder"
            | "reminder-fallback"
    );
    let expected_status = if expected_forfeit {
        "forfeit"
    } else {
        "completed"
    };
    let mut forfeited_with_streaming_peers = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    let room = if scenario == "lost-stream" {
        loop {
            let saved_id: bool = f
                .db()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM admission_starts s JOIN work w
                  ON s.generation_work_id=w.work_id WHERE w.target='member2'
                    AND s.state='sending' AND s.provider_request_id='gen-stall-fixture/member2'
                    AND s.sent_at IS NOT NULL)",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            if saved_id && panel.started.load(Ordering::SeqCst) == 3 {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "missing saved in-flight ID"
            );
            tokio::task::yield_now().await;
        }
        loop {
            panel.release_peers.notify_waiters();
            let completed: i64 = f
                .db()
                .query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='tournament.entry'
                  AND json_extract(payload,'$.entrant') IN ('member0','member1')
                  AND json_extract(payload,'$.outcome.status')='completed'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            if completed == 2 {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "peers did not complete before interruption"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(panel.cancelled.load(Ordering::SeqCst), 0);
        room.shutdown().await.unwrap();
        drop(room);
        RoomHandle::open_with_client(
            f.config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&panel.url, "fake-key").unwrap(),
        )
        .await
        .unwrap()
    } else {
        room
    };
    while tokio::time::Instant::now() < deadline
        && f.count("tournament.champion") == 0
        && panel.cancelled.load(Ordering::SeqCst) == 0
    {
        forfeited_with_streaming_peers |= f.db().query_row(
            "SELECT EXISTS(SELECT 1 FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2' AND json_extract(payload,'$.outcome.status')=?1) AND (SELECT COUNT(*) FROM work WHERE target IN ('member0','member1') AND status='running')=2",
            [expected_status], |r| r.get::<_, bool>(0),
        ).unwrap();
        if forfeited_with_streaming_peers {
            panel.release_peers.notify_waiters();
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        panel.started.load(Ordering::SeqCst),
        3,
        "all three providers must have started"
    );
    assert_eq!(
        panel.cancelled.load(Ordering::SeqCst),
        0,
        "one length cutoff must not cancel either streaming peer"
    );
    assert_eq!(
        f.count("tournament.champion"),
        1,
        "the remaining accepted answers must finish the tournament"
    );
    let db = f.db();
    let forfeits:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2' AND json_extract(payload,'$.outcome.status')='forfeit'",[],|r|r.get(0)).unwrap();
    assert_eq!(
        forfeits,
        i64::from(expected_forfeit),
        "structured-only admission outcome must commit"
    );
    if !expected_forfeit {
        let content: String = db.query_row("SELECT json_extract(payload,'$.outcome.content') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get(0)).unwrap();
        assert!(
            !content.is_empty(),
            "unstructured paid text remains readable"
        );
    }
    assert!(
        scenario == "lost-stream" || forfeited_with_streaming_peers,
        "{scenario}: forfeit must settle while both peers still run"
    );
    if scenario == "filter" {
        let reason:String=db.query_row("SELECT json_extract(payload,'$.outcome.text') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get(0)).unwrap();
        assert!(
            reason.contains("the provider filtered the content"),
            "{reason}"
        );
        assert!(!reason.contains("this model declined to answer"));
    }
    if matches!(scenario, "refusal-with-content") {
        let reason:String=db.query_row("SELECT json_extract(payload,'$.outcome.text') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get(0)).unwrap();
        assert!(reason.contains("this model declined to answer"), "{reason}");
        let original = if scenario == "assist-refusal" {
            "I cannot assist with this request."
        } else if scenario == "plain-refusal" {
            "I’m sorry, but I cannot help with that request."
        } else {
            "A complete supported bridge design."
        };
        assert!(
            reason.contains(original),
            "the original paid answer remains readable: {reason}"
        );
    }
    let projected: i64 = db.query_row(
        "SELECT COUNT(*) FROM history WHERE projection_key='tournament.entry' AND origin_event_id IN (SELECT id FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2')",
        [], |r| r.get(0),
    ).unwrap();
    if expected_forfeit {
        assert_eq!(
            projected, 0,
            "{scenario}: unusable answer must not enter history"
        );
    } else {
        assert!(
            projected > 0,
            "{scenario}: accepted raw answer remains readable in history"
        );
    }
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    if scenario == "first-http-400" {
        let reason: String = db.query_row("SELECT json_extract(payload,'$.outcome.text') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get(0)).unwrap();
        assert!(
            reason.contains("its provider rejected the request")
                && !reason.contains("Native first paid seat rejected"),
            "{reason}"
        );
        let error: String = db
            .query_row(
                "SELECT error_json FROM work WHERE target='member2' AND kind='reply'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let error: ErrorPayload = serde_json::from_str(&error).unwrap();
        assert_eq!(error.provider_status, Some(400));
        assert!(!error.retryable);
        assert_eq!(
            error.provider_message.as_deref(),
            Some("The request was rejected. Edit it before trying again")
        );
        assert_eq!(panel.calls.lock().unwrap().get("fixture/member2"), Some(&1));
    }
    if scenario == "lost-stream" {
        let error: String = db
            .query_row(
                "SELECT error_json FROM work WHERE target='member2' AND kind='reply'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let error: ErrorPayload = serde_json::from_str(&error).unwrap();
        assert_eq!(error.code, ErrorCode::WORK_CANCELLED);
        assert!(!error.retryable);
        assert!(
            error
                .recovery
                .as_ref()
                .is_some_and(|r| r.details["resultUnknown"] == true),
            "{error:?}"
        );
        let reason:String=db.query_row("SELECT json_extract(payload,'$.outcome.text') FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get(0)).unwrap();
        assert!(
            reason.contains("it was stopped"),
            "retain the lost-stream cause: {reason}"
        );
        assert_eq!(
            error.provider_message.as_deref(),
            Some(
                "The provider operation was cancelled; already started calls may remain billable."
            ),
            "retain public stream outcome and charge uncertainty: {error:?}"
        );
        assert_eq!(panel.calls.lock().unwrap().get("fixture/member2"), Some(&1));
        assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='message.final' AND json_extract(payload,'$.generation.workId') IN (SELECT work_id FROM work WHERE target='member2')",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    }
    let expected_unknown = i64::from(matches!(scenario, "first-http-400" | "lost-stream"));
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        expected_unknown
    );
    let reserved: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |r| r.get(0),
        )
        .unwrap();
    if expected_unknown == 0 {
        assert_eq!(reserved, 0);
    } else {
        assert!(
            reserved > 0,
            "unreceipted provider failure retains its conservative hold"
        );
    }
    let (calls, cost): (i64, i64) = db.query_row(
        "SELECT COUNT(*), COALESCE(SUM(reported_cost_micros),0) FROM attempts WHERE work_id IN (SELECT work_id FROM work WHERE target='member2')",
        [], |r| Ok((r.get(0)?, r.get(1)?)),
    ).unwrap();
    let expected_calls = if !expected_forfeit {
        let admitted_seats: i64 = db.query_row(
            "SELECT COUNT(*) FROM work WHERE target='member2' AND kind='reply' AND status='completed'",
            [], |r| r.get(0),
        ).unwrap();
        assert!(
            (1..=2).contains(&admitted_seats),
            "one or two admitted rounds, not a repeated provider call: {admitted_seats}"
        );
        let max_calls_per_seat: i64 = db.query_row(
            "SELECT COALESCE(MAX(calls),0) FROM (SELECT COUNT(*) calls FROM attempts WHERE work_id IN (SELECT work_id FROM work WHERE target='member2' AND kind='reply') GROUP BY work_id)",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            max_calls_per_seat, 1,
            "each accepted seat buys only its one admitted provider call"
        );
        admitted_seats
    } else if matches!(scenario, "empty" | "refusal") {
        2
    } else {
        1
    };
    assert_eq!(
        calls, expected_calls,
        "{scenario}: bounded provider attempts"
    );
    let expected_cost = if matches!(scenario, "first-http-400" | "lost-stream") {
        0
    } else {
        45 * expected_calls
    };
    assert_eq!(
        cost, expected_cost,
        "{scenario}: retain every original provider receipt"
    );
    f.assert_ledger();
    if expected_unknown > 0 && !matches!(scenario, "first-http-400" | "lost-stream") {
        let finalized = squad_store::accounting::finalize_lost_ids(
            &db,
            chrono::Utc::now() + chrono::Duration::minutes(6),
        )
        .unwrap();
        assert_eq!(finalized.len(), 1);
        let (spent, settled, unknown, held): (i64,i64,i64,i64) = db.query_row("SELECT (SELECT SUM(spent_micros) FROM spend_daily),(SELECT SUM(settled_cost_micros) FROM attempts),(SELECT SUM(unknown_calls) FROM spend_daily),(SELECT SUM(reserved_micros) FROM spend_daily)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
        assert_eq!(spent, settled);
        assert_eq!((unknown, held), (0, 0));
    }
    room.shutdown().await.unwrap();
    if matches!(scenario, "first-http-400" | "lost-stream") {
        let calls_before = panel.calls.lock().unwrap().clone();
        let requests_before = panel.requests.load(Ordering::SeqCst);
        let attempts_before: i64 = db
            .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
            .unwrap();
        let ledger_before: (i64, i64, i64) = db
            .query_row(
                "SELECT SUM(spent_micros),SUM(unknown_calls),SUM(reserved_micros) FROM spend_daily",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        let reopened = RoomHandle::open_with_client(
            f.config.clone(),
            "main",
            OpenMode::Interactive,
            OpenRouterClient::new(&panel.url, "fake-key").unwrap(),
        )
        .await
        .unwrap();
        tokio::time::sleep(Duration::from_millis(150)).await;
        reopened.shutdown().await.unwrap();
        assert_eq!(
            panel.requests.load(Ordering::SeqCst),
            requests_before,
            "reopen must not make any model request"
        );
        assert_eq!(
            *panel.calls.lock().unwrap(),
            calls_before,
            "reopen must not resend the rejected seat"
        );
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            attempts_before
        );
        assert_eq!(
            db.query_row(
                "SELECT SUM(spent_micros),SUM(unknown_calls),SUM(reserved_micros) FROM spend_daily",
                [],
                |r| Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?
                ))
            )
            .unwrap(),
            ledger_before
        );
        assert_eq!(f.count("tournament.champion"), 1);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member2'",[],|r|r.get::<_,i64>(0)).unwrap(),1);
        f.assert_ledger();
    }
}
