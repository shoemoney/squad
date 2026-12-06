//! Native SQL-owner retries: every POST has its own durable prepared identity.
use futures::StreamExt;
use rusqlite::Connection;
use serde_json::{Value, json};
use squad_agents::openrouter::{
    ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient, StreamEvent,
};
use squad_core::admission::*;
use squad_protocol::ReasoningEffort;
use squad_store::Store;
use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::oneshot,
};
use tokio_util::sync::CancellationToken;

const RUN: &str = "durable-wire-run";
const JOB: &str = "durable-wire-job";
const CHILD_MODE: &str = "SQUAD_DURABLE_RETRY_CHILD";

#[tokio::test]
async fn opaque_diagnostics_do_not_hide_a_complete_top_level_receipt() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    let mut nested = json!({"diagnostic":"endpoint routing detail"});
    for _ in 0..20 {
        nested = json!({"detail":nested});
    }
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "id":"gen-top", "usage":{"cost":0.000003},
            "error":{"code":404,
                "message":"No endpoints found that can handle the requested parameters",
                "metadata":{"raw":nested}}
        })))
        .mount(&server)
        .await;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("opaque-diagnostic-receipt.sqlite");
    let (store, mut db) = initialize(&path);
    let single = JobContract::build(vec![
        DispatchContract::build(
            &db,
            DispatchSpec {
                job_id: JOB.into(),
                scope: "wire:1".into(),
                request: request(),
            },
        )
        .unwrap(),
    ])
    .unwrap();
    fund(&mut db, &single);
    let owner = AdmissionOwner::new(store, policy());
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let events = owner
        .stream_job(
            single.funded(&db, RUN).unwrap(),
            &client,
            CancellationToken::new(),
        )
        .unwrap()
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }))
    );
    let saved: (String, bool, Option<i64>, String) = db
        .query_row(
            "SELECT state,estimated,settled_cost_micros,provider_request_id FROM admission_starts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        saved,
        ("settled".into(), false, Some(3), "gen-top".into()),
        "opaque diagnostic detail must not hide a complete top-level billing receipt"
    );
    let daily =
        squad_store::accounting::daily(&db, &chrono::Local::now().format("%Y-%m-%d").to_string())
            .unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (3, 0, 0)
    );
}

#[tokio::test]
async fn incomplete_http_billing_envelope_cannot_settle_zero_or_retry() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    let prefix = json!({"id":"gen-cut","usage":{"cost":0.0},
        "error":{"code":429,"message":"Rate limit exceeded"}})
    .to_string();
    let body = format!("{prefix}{}trailing-data", " ".repeat(16_384));
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "0")
                .insert_header("content-type", "application/json")
                .set_body_string(body),
        )
        .mount(&server)
        .await;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("incomplete-http-billing.sqlite");
    let (store, mut db) = initialize(&path);
    let (plan, bound) = plan(&db, false);
    fund(&mut db, &plan);
    let owner = AdmissionOwner::new(store, policy());
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let events = owner
        .stream_job(
            plan.funded(&db, RUN).unwrap(),
            &client,
            CancellationToken::new(),
        )
        .unwrap()
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "a parsed prefix of an incomplete HTTP envelope cannot authorize another POST"
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }))
    );
    let saved: (String, Option<i64>, Option<String>, String) = db.query_row(
        "SELECT state,settled_cost_micros,receipt_fingerprint,provider_request_id FROM admission_starts", [],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(
        saved,
        ("unknown".into(), None, None, "gen-cut".into()),
        "retain lookup identity without manufacturing a zero receipt from an incomplete body"
    );
    let daily =
        squad_store::accounting::daily(&db, &chrono::Local::now().format("%Y-%m-%d").to_string())
            .unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (0, bound as i64, 1)
    );
}

#[tokio::test]
async fn counting_unknown_as_estimate_cannot_authorize_the_next_wire_attempt() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"id":"rejected-but-potentially-billed",
                "error":{"code":429,"message":"Rate limit exceeded"}})),
        )
        .mount(&server)
        .await;
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("estimated-retry.sqlite");
    let (store, mut db) = initialize(&path);
    let (plan, bound) = plan(&db, false);
    fund(&mut db, &plan);
    let owner = AdmissionOwner::new(store, policy());
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut stream = owner
        .stream_job(
            plan.funded(&db, RUN).unwrap(),
            &client,
            CancellationToken::new(),
        )
        .unwrap();
    loop {
        let event = stream.next().await.expect("first terminal rejection");
        if matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }) {
            break;
        }
    }
    let (id, state, estimated): (String, String, bool) = db
        .query_row(
            "SELECT start_id,state,estimated FROM admission_starts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        state, "unknown",
        "generation ID without cost preserves the first hold"
    );
    assert!(!estimated);
    let settlement = finalize_unknown(
        &mut db,
        &id,
        chrono::Utc::now().timestamp(),
        EstimateDecision::CountReservedEstimate,
    )
    .unwrap();
    assert!(settlement.estimated);
    assert_eq!(settlement.counted_micros, bound);
    let events = stream.collect::<Vec<_>>().await;
    owner.flush_cleanup().unwrap();
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "a conservative estimate is not an actual provider receipt or permission to retry"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptStarted { attempt: 2, .. }))
    );
    let saved: (String, bool, i64, String) = db.query_row(
        "SELECT state,estimated,settled_cost_micros,provider_request_id FROM admission_starts WHERE start_id=?", [&id],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(
        saved,
        (
            "settled".into(),
            true,
            bound as i64,
            "rejected-but-potentially-billed".into()
        )
    );
    let daily =
        squad_store::accounting::daily(&db, &chrono::Local::now().format("%Y-%m-%d").to_string())
            .unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (bound as i64, 0, 0)
    );
}

#[test]
fn dropping_stale_unpolled_job_stream_preserves_replacement_funding() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("stale-job-cleanup.sqlite");
    let (store, mut db) = initialize(&path);
    let (original, _) = plan(&db, true);
    fund(&mut db, &original);
    let owner = AdmissionOwner::new(store, policy());
    let client = OpenRouterClient::new("http://127.0.0.1:1/api/v1/", "fixture-key").unwrap();
    let stale = owner
        .stream_job(
            original.funded(&db, RUN).unwrap(),
            &client,
            CancellationToken::new(),
        )
        .unwrap();
    // No polling means no prepared start exists, so a fresh explicitly
    // accepted whole-job replacement can legitimately replace the old hold.
    let mut changed = request();
    changed.messages[0].content = "Return the separately approved replacement result.".into();
    let replacement = JobContract::build(vec![
        DispatchContract::build(
            &db,
            DispatchSpec {
                job_id: JOB.into(),
                scope: "replacement:1".into(),
                request: changed,
            },
        )
        .unwrap(),
    ])
    .unwrap();
    let bound = replacement.quote().upper_bound_micros() as i64;
    let fingerprint = replacement.quote().fingerprint().to_owned();
    let mut run = RunBudget::open(&mut db, RUN, Some(1000000)).unwrap();
    let mut review_policy = policy();
    review_policy.force_review = true;
    let AdmissionDecision::NeedsApproval { review, .. } = decide_admission(
        &mut db,
        &mut run,
        AdmissionRequest::Job(replacement.clone()),
        &review_policy,
        None,
    ) else {
        panic!("replacement needs exact review")
    };
    let token = review.accept(&db).unwrap();
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Job(replacement),
            &policy(),
            Some(token),
        ),
        AdmissionDecision::Run(_)
    ));
    let snapshot = |db: &Connection| -> (String, i64, i64, i64, i64, i64, i64) {
        db.query_row(
            "SELECT j.fingerprint,j.held_micros,j.remaining_micros,r.debited_micros,d.reserved_micros,d.spent_micros,d.unknown_calls FROM admission_jobs j JOIN admission_runs r ON r.run_id=j.run_id JOIN spend_daily d ON d.day=j.day WHERE j.run_id=? AND j.job_id=?",
            rusqlite::params![RUN, JOB],
            |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)),
        ).unwrap()
    };
    let before = snapshot(&db);
    assert_eq!(before, (fingerprint, bound, bound, bound, bound, 0, 0));
    assert!(bound > 0);
    drop(stale);
    owner.flush_cleanup().unwrap();
    assert_eq!(
        snapshot(&db),
        before,
        "old stream cleanup must not release a replacement's hold"
    );
    let starts: i64 = db
        .query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(starts, 0, "neither job dispatched a request");
}

#[tokio::test]
async fn encoded_provider_billing_evidence_never_becomes_zero_or_authorizes_retry() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let evidence = json!({"id":"nested-billed-generation","usage":{"cost":0.01}}).to_string();
    let mut deeply_nested = json!({"id":"deep-billed-generation","usage":{"cost":0.01}});
    for _ in 0..20 {
        deeply_nested = json!({"nested":deeply_nested});
    }
    for raw in [
        evidence.clone(),
        serde_json::to_string(&evidence).unwrap(),
        "{\"id\":\"truncated-generation\",\"usage\":".into(),
        deeply_nested.to_string(),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({
                "error":{"code":404,
                    "message":"No endpoints found that can handle the requested parameters",
                    "metadata":{"raw":raw}}
            })))
            .mount(&server)
            .await;
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("encoded-evidence.sqlite");
        let (store, mut db) = initialize(&path);
        let (plan, bound) = plan(&db, true);
        fund(&mut db, &plan);
        let owner = AdmissionOwner::new(store, policy());
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let events = owner
            .stream_job(
                plan.funded(&db, RUN).unwrap(),
                &client,
                CancellationToken::new(),
            )
            .unwrap()
            .collect::<Vec<_>>()
            .await;
        owner.flush_cleanup().unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }))
        );
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            1,
            "nested billing evidence cannot authorize a second POST"
        );
        let (state, settled): (String, Option<i64>) = db
            .query_row(
                "SELECT state,settled_cost_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(state, "unknown");
        assert_eq!(
            settled, None,
            "nested evidence cannot become a synthetic zero receipt"
        );
        let daily = squad_store::accounting::daily(
            &db,
            &chrono::Local::now().format("%Y-%m-%d").to_string(),
        )
        .unwrap();
        assert_eq!(daily.reserved_micros, bound as i64);
        assert_eq!(daily.unknown_calls, 1);
        assert_eq!(daily.spent_micros, 0);
    }
}
/// A 404 whose body is clipped or not JSON is not proof that nothing was billed.
#[tokio::test]
async fn clipped_or_malformed_404_bodies_stay_unknown_and_are_never_resent() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let clipped = format!(
        "{{\"id\":\"gen-clipped\",\"error\":{{\"code\":404,\"message\":\"No endpoints found that can handle the requested parameters\",\"metadata\":{{\"raw\":\"{}",
        "x".repeat(20_000)
    );
    for body in [
        clipped,
        "<html>404 Not Found".to_owned(),
        "{\"error\":{\"code\":404,\"message\":\"No endpoints found".to_owned(),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(404)
                    .insert_header("content-type", "application/json")
                    .set_body_string(body),
            )
            .mount(&server)
            .await;
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("clipped-404.sqlite");
        let (store, mut db) = initialize(&path);
        let (plan, bound) = plan(&db, true);
        fund(&mut db, &plan);
        let owner = AdmissionOwner::new(store, policy());
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let events = owner
            .stream_job(
                plan.funded(&db, RUN).unwrap(),
                &client,
                CancellationToken::new(),
            )
            .unwrap()
            .collect::<Vec<_>>()
            .await;
        owner.flush_cleanup().unwrap();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }))
        );
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            1,
            "an unreadable 404 body cannot authorize a second POST"
        );
        let (state, settled): (String, Option<i64>) = db
            .query_row(
                "SELECT state,settled_cost_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(state, "unknown");
        assert_eq!(
            settled, None,
            "no synthetic zero receipt from a clipped body"
        );
        let daily = squad_store::accounting::daily(
            &db,
            &chrono::Local::now().format("%Y-%m-%d").to_string(),
        )
        .unwrap();
        assert_eq!(daily.reserved_micros, bound as i64);
        assert_eq!(daily.unknown_calls, 1);
        assert_eq!(daily.spent_micros, 0);
    }
}
struct KillChild(std::process::Child);
impl Drop for KillChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1000000,
        confirmation_threshold_micros: 1000000,
        force_review: false,
    }
}
fn open(path: &Path) -> Connection {
    let db = Connection::open(path).unwrap();
    squad_store::schema::configure(&db).unwrap();
    db
}
fn initialize(path: &Path) -> (Store, Connection) {
    let store = Store::open(path).unwrap();
    let db = open(path);
    db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[\"reasoning\",\"response_format\",\"structured_outputs\"]','2026-12-04T00:00:00Z')",[json!({"prompt":"0.000001","completion":"0.000002"}).to_string()]).unwrap();
    (store, db)
}
fn request() -> ChatRequest {
    ChatRequest {
        model: "vendor/model".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "Return a bounded result.".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 4096,
        supports_reasoning: true,
        supports_structured_output: true,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: Some(
            json!({"type":"json_schema","json_schema":{"name":"proof","strict":true,"schema":{"type":"object","properties":{"answer":{"type":"string"}},"required":["answer"],"additionalProperties":false}}}),
        ),
        policy: ExecutionPolicy::OrdinaryReply,
    }
}
fn plan(db: &Connection, optional_repair: bool) -> (JobContract, u64) {
    let first = DispatchContract::build(
        db,
        DispatchSpec {
            job_id: JOB.into(),
            scope: "wire:1".into(),
            request: request(),
        },
    )
    .unwrap();
    let second = if optional_repair {
        first
            .clone()
            .without_optional_parameters(db, "wire:2")
            .unwrap()
    } else {
        DispatchContract::build(
            db,
            DispatchSpec {
                job_id: JOB.into(),
                scope: "wire:2".into(),
                request: request(),
            },
        )
        .unwrap()
    };
    let second_bound = second.quote().upper_bound_micros();
    (
        JobContract::build(vec![first, second]).unwrap(),
        second_bound,
    )
}
fn fund(db: &mut Connection, plan: &JobContract) {
    let mut run = RunBudget::open(db, RUN, Some(1000000)).unwrap();
    let AdmissionDecision::NeedsApproval { review, .. } = decide_admission(
        db,
        &mut run,
        AdmissionRequest::Job(plan.clone()),
        &policy(),
        None,
    ) else {
        panic!("paid complete job needs review")
    };
    let token = review.accept(db).unwrap();
    assert!(matches!(
        decide_admission(
            db,
            &mut run,
            AdmissionRequest::Job(plan.clone()),
            &policy(),
            Some(token)
        ),
        AdmissionDecision::Run(_)
    ));
}
async fn read_body(socket: &mut TcpStream) -> Value {
    let mut bytes = vec![];
    loop {
        let mut chunk = [0; 4096];
        let n = socket.read(&mut chunk).await.unwrap();
        assert!(n > 0, "provider socket closed before complete request");
        bytes.extend_from_slice(&chunk[..n]);
        if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
            let size = headers
                .lines()
                .find_map(|line| {
                    line.strip_prefix("content-length:")
                        .and_then(|n| n.trim().parse::<usize>().ok())
                })
                .unwrap();
            if bytes.len() >= end + 4 + size {
                return serde_json::from_slice(&bytes[end + 4..end + 4 + size]).unwrap();
            }
        }
    }
}
struct Peer {
    base: String,
    hits: Arc<AtomicUsize>,
    bodies: Arc<Mutex<Vec<Value>>>,
    second: oneshot::Receiver<()>,
    release: Option<oneshot::Sender<()>>,
    task: tokio::task::JoinHandle<()>,
}
impl Peer {
    async fn start(status: u16) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/api/v1/", listener.local_addr().unwrap());
        let hits = Arc::new(AtomicUsize::new(0));
        let bodies = Arc::new(Mutex::new(vec![]));
        let counted = hits.clone();
        let captured = bodies.clone();
        let (second_send, second) = oneshot::channel();
        let (release, wait) = oneshot::channel();
        let task = tokio::spawn(async move {
            let (mut first, _) = listener.accept().await.unwrap();
            let body = read_body(&mut first).await;
            captured.lock().unwrap().push(body);
            counted.fetch_add(1, Ordering::SeqCst);
            let message = if status == 404 {
                "No endpoints found that can handle the requested parameters."
            } else {
                "Rate limit exceeded"
            };
            let body = json!({"error":{"code":status,"message":message}}).to_string();
            let response = format!(
                "HTTP/1.1 {status} Fixture Rejection\r\nRetry-After: 0\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            first.write_all(response.as_bytes()).await.unwrap();
            drop(first);
            let (mut next, _) = listener.accept().await.unwrap();
            let body = read_body(&mut next).await;
            captured.lock().unwrap().push(body);
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = second_send.send(());
            if wait.await.is_err() {
                return;
            }
            let body = "data: {\"id\":\"durable-second\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1,\"cost\":0.0}}\n\ndata: [DONE]\n\n";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = next.write_all(response.as_bytes()).await;
            // A replay after an unknown restart remains observable, not hidden
            // by closing the listener at the second accepted socket.
            while let Ok((mut extra, _)) = listener.accept().await {
                let _ = read_body(&mut extra).await;
                counted.fetch_add(1, Ordering::SeqCst);
                let _=extra.write_all(b"HTTP/1.1 500 Unexpected Replay\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            }
        });
        Self {
            base,
            hits,
            bodies,
            second,
            release: Some(release),
            task,
        }
    }
    async fn wait_second(&mut self) {
        tokio::time::timeout(Duration::from_secs(5), &mut self.second)
            .await
            .expect("second POST was not accepted within five seconds")
            .unwrap();
    }
}
impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}
fn assert_prior_committed(db: &Connection, status: u16, second_bound: u64, second_state: &str) {
    let mut query=db.prepare("SELECT start_id,scope,state,settled_cost_micros,outcome_status,outcome_reason,outcome_at,attempt_no FROM admission_starts ORDER BY attempt_no").unwrap();
    let rows = query
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, i64>(7)?,
            ))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].0, rows[1].0);
    assert_eq!(
        (
            rows[0].1.as_str(),
            rows[0].2.as_str(),
            rows[0].3,
            rows[0].4,
            rows[0].7
        ),
        ("wire:1", "settled", Some(0), Some(i64::from(status)), 1)
    );
    assert!(rows[0].5.as_ref().is_some_and(|s| !s.is_empty()));
    assert!(
        rows[0]
            .6
            .as_ref()
            .is_some_and(|s| chrono::DateTime::parse_from_rfc3339(s).is_ok())
    );
    assert_eq!(
        (rows[1].1.as_str(), rows[1].2.as_str(), rows[1].7),
        ("wire:2", second_state, 2)
    );
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let daily = squad_store::accounting::daily(db, &day).unwrap();
    assert_eq!(
        (
            daily.spent_micros,
            daily.reserved_micros,
            daily.unknown_calls
        ),
        (0, second_bound as i64, 1)
    );
}

#[tokio::test]
async fn prior_rejection_is_committed_before_next_real_store_post() {
    for (status, optional) in [(429, false), (404, true)] {
        let temp = tempfile::tempdir().unwrap();
        let (store, mut db) = initialize(&temp.path().join("squad.db"));
        let (plan, second_bound) = plan(&db, optional);
        fund(&mut db, &plan);
        let job = plan.funded(&db, RUN).unwrap();
        let owner = AdmissionOwner::new(store.clone(), policy());
        let mut peer = Peer::start(status).await;
        let client = OpenRouterClient::new(&peer.base, "fixture-key").unwrap();
        let task = tokio::spawn(async move {
            owner
                .stream_job(job, &client, CancellationToken::new())
                .unwrap()
                .collect::<Vec<_>>()
                .await
        });
        peer.wait_second().await;
        assert_prior_committed(&db, status, second_bound, "sending");
        assert_eq!(peer.hits.load(Ordering::SeqCst), 2);
        {
            let bodies = peer.bodies.lock().unwrap();
            assert!(bodies[0].get("reasoning").is_some());
            assert_eq!(bodies[1].get("reasoning").is_none(), optional);
            for key in [
                "max_tokens",
                "response_format",
                "provider",
                "plugins",
                "messages",
                "model",
            ] {
                assert_eq!(
                    bodies[0][key], bodies[1][key],
                    "only optional hints may change: {key}"
                );
            }
            assert_eq!(bodies[0]["provider"]["require_parameters"], true);
            assert_eq!(bodies[0]["max_tokens"], 1040);
        }
        peer.release.take().unwrap().send(()).unwrap();
        let events = tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .unwrap()
            .unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { attempt: 1, .. }))
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::Complete { attempt: 2 }))
        );
        assert_eq!(peer.hits.load(Ordering::SeqCst), 2);
    }
}

#[tokio::test]
async fn failure_record_write_error_prevents_the_second_post() {
    let temp = tempfile::tempdir().unwrap();
    let (store, mut db) = initialize(&temp.path().join("squad.db"));
    let (plan, _) = plan(&db, false);
    fund(&mut db, &plan);
    let job = plan.funded(&db, RUN).unwrap();
    db.execute_batch("CREATE TRIGGER refuse_retry_outcome BEFORE UPDATE OF outcome_status ON admission_starts WHEN NEW.outcome_status IS NOT NULL BEGIN SELECT RAISE(ABORT,'fixture outcome persistence failed'); END;").unwrap();
    let owner = AdmissionOwner::new(store.clone(), policy());
    let peer = Peer::start(429).await;
    let client = OpenRouterClient::new(&peer.base, "fixture-key").unwrap();
    let events = tokio::time::timeout(
        Duration::from_secs(5),
        owner
            .stream_job(job, &client, CancellationToken::new())
            .unwrap()
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
    );
    assert_eq!(peer.hits.load(Ordering::SeqCst), 1);
    let starts: i64 = db
        .query_row("SELECT count(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        starts, 1,
        "failure persistence cannot advance the logical job"
    );
}

#[tokio::test]
async fn changed_price_or_daily_policy_after_committed_failure_blocks_next_post() {
    for change in ["price", "daily"] {
        let temp = tempfile::tempdir().unwrap();
        let (store, mut db) = initialize(&temp.path().join("squad.db"));
        let (plan, _) = plan(&db, false);
        fund(&mut db, &plan);
        let job = plan.funded(&db, RUN).unwrap();
        let owner = AdmissionOwner::new(store.clone(), policy());
        let peer = Peer::start(429).await;
        let client = OpenRouterClient::new(&peer.base, "fixture-key").unwrap();
        let mut stream = owner
            .stream_job(job, &client, CancellationToken::new())
            .unwrap();
        loop {
            let event = tokio::time::timeout(Duration::from_secs(5), stream.next())
                .await
                .unwrap()
                .expect("first rejection event");
            if matches!(event, StreamEvent::AttemptFailed { attempt: 1, .. }) {
                break;
            }
        }
        let saved: (String, Option<i64>) = db
            .query_row(
                "SELECT state,outcome_status FROM admission_starts WHERE scope='wire:1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(saved, ("settled".into(), Some(429)));
        if change == "price" {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [json!({"prompt":"0.000003","completion":"0.000004"}).to_string()],
            )
            .unwrap();
        } else {
            owner.set_policy(AdmissionPolicy {
                daily_limit_micros: 0,
                ..policy()
            });
        }
        let rest = tokio::time::timeout(Duration::from_secs(5), stream.collect::<Vec<_>>())
            .await
            .unwrap();
        assert!(
            rest.iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
        );
        assert_eq!(
            peer.hits.load(Ordering::SeqCst),
            1,
            "{change}: no second POST after policy changed"
        );
    }
}

#[tokio::test]
async fn durable_retry_child_process() {
    if std::env::var_os(CHILD_MODE).is_none() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var_os("SQUAD_DURABLE_RETRY_DB").unwrap());
    let base = std::env::var("SQUAD_DURABLE_RETRY_URL").unwrap();
    let store = Store::open(&path).unwrap();
    let db = open(&path);
    let (plan, _) = plan(&db, false);
    let job = plan.funded(&db, RUN).unwrap();
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client = OpenRouterClient::new(&base, "fixture-key").unwrap();
    let _ = owner
        .stream_job(job, &client, CancellationToken::new())
        .unwrap()
        .collect::<Vec<_>>()
        .await;
    panic!("child must remain in the second accepted request until killed");
}

#[tokio::test]
async fn killing_after_second_accept_preserves_prior_outcome_and_unknown_hold_without_replay() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("squad.db");
    let (store, mut db) = initialize(&path);
    let (saved_plan, second_bound) = plan(&db, false);
    fund(&mut db, &saved_plan);
    store.close();
    drop(store);
    drop(db);
    let mut peer = Peer::start(429).await;
    let mut child = KillChild(
        std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "durable_retry_child_process", "--nocapture"])
            .env(CHILD_MODE, "1")
            .env("SQUAD_DURABLE_RETRY_DB", &path)
            .env("SQUAD_DURABLE_RETRY_URL", &peer.base)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap(),
    );
    if tokio::time::timeout(Duration::from_secs(5), &mut peer.second)
        .await
        .is_err()
    {
        panic!("child did not reach accepted second POST within five seconds");
    }
    let before_kill = open(&path);
    assert_prior_committed(&before_kill, 429, second_bound, "sending");
    drop(before_kill);
    child.0.kill().unwrap();
    let status = child.0.wait().unwrap();
    assert!(!status.success());
    let store = Store::open(&path).unwrap();
    let mut db = open(&path);
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(recovery[0].reserved_micros, second_bound);
    assert_prior_committed(&db, 429, second_bound, "unknown");
    peer.release.take().unwrap().send(()).unwrap();
    let (rebuilt, _) = plan(&db, false);
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client = OpenRouterClient::new(&peer.base, "fixture-key").unwrap();
    if let Ok(job) = rebuilt.funded(&db, RUN)
        && let Ok(stream) = owner.stream_job(job, &client, CancellationToken::new())
    {
        let events = tokio::time::timeout(Duration::from_secs(5), stream.collect::<Vec<_>>())
            .await
            .unwrap();
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, StreamEvent::Complete { .. }))
        );
    }
    assert_eq!(
        peer.hits.load(Ordering::SeqCst),
        2,
        "reopened unknown work must not silently send a third POST"
    );
    assert_prior_committed(&db, 429, second_bound, "unknown");
}
