use futures::StreamExt;
use serde_json::json;
use squad_agents::openrouter::{
    ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient, StreamEvent, TransportError,
};
use squad_core::admission::{
    AdmissionDecision, AdmissionOwner, AdmissionPolicy, AdmissionRequest, DispatchContract,
    DispatchSpec, JobContract, RunBudget, RunPermit, decide_admission,
};
use squad_protocol::ReasoningEffort;
use squad_store::Store;
use tokio_util::sync::CancellationToken;

fn policy(limit: u64) -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: limit,
        confirmation_threshold_micros: i64::MAX as u64,
        force_review: false,
    }
}
fn call(db: &rusqlite::Connection) -> DispatchContract {
    DispatchContract::build(
        db,
        DispatchSpec {
            job_id: "late-job".into(),
            scope: "attempt:1".into(),
            request: ChatRequest {
                model: "vendor/model".into(),
                messages: vec![ChatMessage {
                    role: "user".into(),
                    name: None,
                    content: "hello".into(),
                }],
                visible_ceiling: 16,
                published_output_limit: 4096,
                supports_reasoning: false,
                supports_structured_output: false,
                reasoning_effort: ReasoningEffort::Low,
                reasoning_explicit: false,
                response_format: None,
                policy: ExecutionPolicy::OrdinaryReply,
            },
        },
    )
    .unwrap()
}
fn prepared(store: &Store) -> RunPermit {
    store.call(|db| {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')", [json!({"prompt":"0.000001","completion":"0"}).to_string()])?;
        let mut run = RunBudget::open(db, "late-run", Some(1000)).unwrap();
        let p = policy(1000);
        let request = AdmissionRequest::Job(JobContract::build(vec![call(db)]).unwrap());
        let AdmissionDecision::NeedsApproval { review, .. } = decide_admission(db, &mut run, request, &p, None) else { panic!("initial paid quote must ask") };
        let token = review.accept(db).unwrap();
        let request = AdmissionRequest::Job(JobContract::build(vec![call(db)]).unwrap());
        assert!(matches!(decide_admission(db, &mut run, request, &p, Some(token)), AdmissionDecision::Run(_)));
        let request = AdmissionRequest::Invocation(call(db));
        let AdmissionDecision::Run(permit) = decide_admission(db, &mut run, request, &p, None) else { panic!("funded invocation must prepare") };
        Ok(permit)
    }).unwrap()
}
fn assert_abandoned_and_released(store: &Store) {
    store
        .call(|db| {
            let state: String =
                db.query_row("SELECT state FROM admission_starts", [], |r| r.get(0))?;
            assert_eq!(state, "abandoned");
            let remaining: i64 =
                db.query_row("SELECT SUM(reserved_micros) FROM spend_daily", [], |r| {
                    r.get(0)
                })?;
            assert_eq!(remaining, 0);
            let debited: i64 =
                db.query_row("SELECT debited_micros FROM admission_runs", [], |r| {
                    r.get(0)
                })?;
            assert_eq!(debited, 0);
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn unpolled_stream_rechecks_current_owner_policy_ledger_lifecycle_and_catalog() {
    for change in [
        "exhaust daily",
        "lower daily",
        "delete",
        "reprice",
        "missing catalog",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(directory.path().join("squad.db")).unwrap();
        let permit = prepared(&store);
        let owner = AdmissionOwner::new(store.clone(), policy(1000));
        let server = wiremock::MockServer::start().await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let stream = owner.stream(permit, &client, CancellationToken::new());
        match change {
            "exhaust daily" => store
                .call(|db| {
                    db.execute("UPDATE spend_daily SET spent_micros=1000", [])?;
                    Ok(())
                })
                .unwrap(),
            "lower daily" => owner.set_policy(policy(0)),
            "delete" => store
                .call(|db| {
                    squad_store::session_lifecycle::delete(db)?;
                    Ok(())
                })
                .unwrap(),
            "reprice" => store
                .call(|db| {
                    db.execute(
                        "UPDATE catalog SET pricing_json=?",
                        [json!({"prompt":"0.000002","completion":"0"}).to_string()],
                    )?;
                    Ok(())
                })
                .unwrap(),
            "missing catalog" => store
                .call(|db| {
                    db.execute("DELETE FROM catalog", [])?;
                    Ok(())
                })
                .unwrap(),
            _ => unreachable!(),
        }
        let events = stream.collect::<Vec<_>>().await;
        let error = events
            .iter()
            .find_map(|event| match event {
                StreamEvent::AttemptFailed { error, .. } => Some(error),
                _ => None,
            })
            .expect("late refusal must be returned to caller");
        let TransportError::AdmissionRefused { message, .. } = error else {
            panic!("{change}: precise local admission refusal required: {events:?}")
        };
        assert!(!message.is_empty(), "{change}");
        assert!(
            message.contains(" or "),
            "refusal must expose continuation choices: {message}"
        );
        assert_eq!(
            error.http_status(),
            None,
            "local refusal cannot invent provider status"
        );
        assert!(!error.retryable(), "local refusal cannot replay the POST");
        assert!(
            server.received_requests().await.unwrap().is_empty(),
            "{change}"
        );
        assert_abandoned_and_released(&store);
        store.close();
    }
}

#[tokio::test]
async fn dropping_a_completely_unpolled_stream_releases_definitely_unsent_authority() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    drop(owner.stream(permit, &client, CancellationToken::new()));
    owner.flush_cleanup().unwrap();
    assert_abandoned_and_released(&store);
    assert!(server.received_requests().await.unwrap().is_empty());
    store.close();
}

#[tokio::test]
async fn missing_prepared_row_cannot_reach_the_post_boundary() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let stream = owner.stream(permit, &client, CancellationToken::new());
    store
        .call(|db| {
            db.execute("DELETE FROM admission_starts", [])?;
            Ok(())
        })
        .unwrap();
    let events = stream.collect::<Vec<_>>().await;
    assert!(events.iter().any(|e| matches!(
        e,
        StreamEvent::AttemptFailed {
            error: TransportError::AdmissionRefused { .. },
            ..
        }
    )));
    assert!(server.received_requests().await.unwrap().is_empty());
    // Missing ownership evidence must not manufacture a release or a charge.
    store
        .call(|db| {
            let reserved: i64 =
                db.query_row("SELECT SUM(reserved_micros) FROM spend_daily", [], |r| {
                    r.get(0)
                })?;
            assert!(reserved > 0);
            let attempts: i64 = db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?;
            assert_eq!(attempts, 0);
            Ok(())
        })
        .unwrap();
    store.close();
}

#[tokio::test]
async fn a_delayed_stream_moves_its_hold_to_the_actual_sending_day() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(503)
                .set_body_json(json!({"error":{"code":503,"message":"fixture failed after send"}})),
        )
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let stream = owner.stream(permit, &client, CancellationToken::new());
    let yesterday = chrono::Local::now()
        .date_naive()
        .pred_opt()
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    let old = yesterday.clone();
    store.call(move |db| {
        let amount: i64 = db.query_row("SELECT amount_micros FROM admission_starts", [], |r| r.get(0))?;
        db.execute("UPDATE spend_daily SET reserved_micros=reserved_micros-?", [amount])?;
        db.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?,0,?,0)", rusqlite::params![old,amount])?;
        db.execute("UPDATE admission_starts SET day=?", [&old])?;
        Ok(())
    }).unwrap();
    let events = stream.collect::<Vec<_>>().await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    store
        .call(move |db| {
            let (day, state, amount): (String, String, i64) = db.query_row(
                "SELECT day,state,amount_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(day, today);
            assert_eq!(state, "unknown");
            let old = squad_store::accounting::daily(db, &yesterday)?;
            let current = squad_store::accounting::daily(db, &today)?;
            assert_eq!(old.reserved_micros, 0);
            assert_eq!(current.reserved_micros, amount);
            assert_eq!(current.unknown_calls, 1);
            Ok(())
        })
        .unwrap();
    store.close();
}

#[tokio::test]
async fn owner_settles_an_actual_complete_receipt_and_retains_missing_cost_as_unknown() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    for cost in [Some(0.000007), None] {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(directory.path().join("squad.db")).unwrap();
        let permit = prepared(&store);
        let held = permit.quote().upper_bound_micros();
        let owner = AdmissionOwner::new(store.clone(), policy(1000));
        let server = wiremock::MockServer::start().await;
        let frame = json!({
            "id":"gen-owned-receipt", "model":"vendor/model",
            "choices":[{"delta":{"content":"answer"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":1,"completion_tokens":1,"cost":cost}
        });
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                format!("data: {frame}\n\ndata: [DONE]\n\n"),
                "text/event-stream",
            ))
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let events = owner
            .stream(permit, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::Complete { .. })),
            "{events:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        store
            .call(move |db| {
                let (state, id, settled): (String, Option<String>, Option<i64>) = db.query_row(
                    "SELECT state,provider_request_id,settled_cost_micros FROM admission_starts",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?;
                assert_eq!(id.as_deref(), Some("gen-owned-receipt"));
                let day = chrono::Local::now().format("%Y-%m-%d").to_string();
                let daily = squad_store::accounting::daily(db, &day)?;
                let debit: i64 =
                    db.query_row("SELECT debited_micros FROM admission_runs", [], |r| {
                        r.get(0)
                    })?;
                if cost.is_some() {
                    assert_eq!(state, "settled");
                    assert_eq!(settled, Some(7));
                    assert_eq!(
                        (
                            daily.spent_micros,
                            daily.reserved_micros,
                            daily.unknown_calls
                        ),
                        (7, 0, 0)
                    );
                    assert_eq!(debit, 7);
                } else {
                    assert_eq!(state, "unknown");
                    assert_eq!(settled, None);
                    assert_eq!(
                        (
                            daily.spent_micros,
                            daily.reserved_micros,
                            daily.unknown_calls
                        ),
                        (0, held as i64, 1)
                    );
                    assert_eq!(debit, held as i64);
                }
                Ok(())
            })
            .unwrap();
        store.close();
    }
}

#[tokio::test]
async fn constructing_a_lazy_stream_inside_the_owning_store_transaction_never_reenters_writer() {
    use squad_core::admission::decide_admission_in;
    use std::time::Duration;
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(503)
                .set_body_json(json!({"error":{"code":503,"message":"fixture stop"}})),
        )
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let worker_store = store.clone();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    // A plain worker thread plus bounded receive catches same-actor recursion
    // without leaving Tokio's blocking-pool shutdown waiting on the deadlock.
    let worker = std::thread::spawn(move || {
        let stream = worker_store.call(move |db| {
            db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')",[json!({"prompt":"0.000001","completion":"0"}).to_string()])?;
            let mut run = RunBudget::open(db,"inside-transaction",Some(1000)).unwrap();
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let p = policy(1000);
            let request = AdmissionRequest::Job(JobContract::build(vec![call(&tx)]).unwrap());
            let AdmissionDecision::NeedsApproval { review, .. } = decide_admission_in(&tx,&mut run,request,&p,None) else { panic!("initial exact review") };
            let token = review.accept(&tx).unwrap();
            let request = AdmissionRequest::Job(JobContract::build(vec![call(&tx)]).unwrap());
            assert!(matches!(decide_admission_in(&tx,&mut run,request,&p,Some(token)),AdmissionDecision::Run(_)));
            let request = AdmissionRequest::Invocation(call(&tx));
            let AdmissionDecision::Run(permit) = decide_admission_in(&tx,&mut run,request,&p,None) else { panic!("invocation in existing transaction") };
            let stream = owner.stream(permit,&client,CancellationToken::new());
            let (state,unknown):(String,i64) = tx.query_row("SELECT s.state,d.unknown_calls FROM admission_starts s JOIN spend_daily d ON d.day=s.day",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
            assert_eq!((state.as_str(),unknown),("prepared",0),"constructing stream must not mark sending or begin provider work");
            tx.commit()?;
            Ok(stream)
        });
        sender.send(stream).unwrap();
    });
    let stream = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("stream construction inside writer must not call Store::call recursively")
        .unwrap();
    worker.join().unwrap();
    assert!(
        server.received_requests().await.unwrap().is_empty(),
        "unpolled stream cannot POST before its admission commit"
    );
    let events = stream.collect::<Vec<_>>().await;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
    );
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        1,
        "committed returned stream may send only after it is polled outside writer"
    );
    store.close();
}

#[tokio::test]
async fn terminal_failures_settle_real_receipt_cost_without_turning_failure_into_completion() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    for failure in ["HTTP error", "200 JSON error", "SSE error", "SSE EOF"] {
        for cost in [Some(0.000007), None] {
            let directory = tempfile::tempdir().unwrap();
            let store = Store::open(directory.path().join("squad.db")).unwrap();
            let permit = prepared(&store);
            let held = permit.quote().upper_bound_micros();
            let owner = AdmissionOwner::new(store.clone(), policy(1000));
            let server = wiremock::MockServer::start().await;
            let mut payload =
                json!({"id":"gen-failed-receipt","model":"vendor/model","usage":{"cost":cost}});
            if failure != "SSE EOF" {
                payload["error"] =
                    json!({"code":503,"message":"upstream failure with billing evidence"});
            }
            let response = match failure {
                "HTTP error" => ResponseTemplate::new(503).set_body_json(payload),
                "200 JSON error" => ResponseTemplate::new(200).set_body_json(payload),
                "SSE error" | "SSE EOF" => ResponseTemplate::new(200)
                    .set_body_raw(format!("data: {payload}\n\n"), "text/event-stream"),
                _ => unreachable!(),
            };
            Mock::given(method("POST"))
                .and(path("/api/v1/chat/completions"))
                .respond_with(response)
                .mount(&server)
                .await;
            let client =
                OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
            let events = owner
                .stream(permit, &client, CancellationToken::new())
                .collect::<Vec<_>>()
                .await;
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, StreamEvent::AttemptFailed { .. })),
                "{failure}: {events:?}"
            );
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, StreamEvent::Complete { .. })),
                "billing settlement cannot claim generation completed: {failure}"
            );
            assert!(
                !events.iter().any(|e| matches!(
                    e,
                    StreamEvent::AttemptFailed {
                        error: TransportError::AdmissionRefused { .. }
                            | TransportError::AccountingFailed { .. },
                        ..
                    }
                )),
                "fixture should preserve actual provider/transport failure: {events:?}"
            );
            assert_eq!(server.received_requests().await.unwrap().len(), 1);
            store.call(move |db| {
                let (state,id,settled):(String,Option<String>,Option<i64>) = db.query_row("SELECT state,provider_request_id,settled_cost_micros FROM admission_starts",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
                assert_eq!(id.as_deref(),Some("gen-failed-receipt"));
                let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                let daily = squad_store::accounting::daily(db,&today)?;
                let debit:i64 = db.query_row("SELECT debited_micros FROM admission_runs",[],|r|r.get(0))?;
                if cost.is_some() {
                    assert_eq!((state.as_str(),settled),("settled",Some(7)));
                    assert_eq!((daily.spent_micros,daily.reserved_micros,daily.unknown_calls,debit),(7,0,0,7));
                } else {
                    assert_eq!((state.as_str(),settled),("unknown",None));
                    assert_eq!((daily.spent_micros,daily.reserved_micros,daily.unknown_calls,debit),(0,held as i64,1,held as i64));
                }
                Ok(())
            }).unwrap();
            store.close();
        }
    }
}

#[tokio::test]
async fn dropping_before_a_terminal_event_keeps_partial_usage_unknown_and_id_durable() {
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let held = permit.quote().upper_bound_micros();
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            "data: {\"id\":\"gen-active\"}\n\ndata: {\"usage\":{\"cost\":0.000007}}\n\n",
            "text/event-stream",
        ))
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut stream = owner.stream(permit, &client, CancellationToken::new());
    loop {
        let event = stream.next().await.expect("fixture usage frame before EOF");
        if matches!(event, StreamEvent::Usage { .. }) {
            break;
        }
        assert!(!matches!(
            event,
            StreamEvent::Complete { .. } | StreamEvent::AttemptFailed { .. }
        ));
    }
    store
        .call(|db| {
            let (state, id, settled): (String, Option<String>, Option<i64>) = db.query_row(
                "SELECT state,provider_request_id,settled_cost_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(
                (state.as_str(), id.as_deref(), settled),
                ("sending", Some("gen-active"), None)
            );
            Ok(())
        })
        .unwrap();
    drop(stream);
    owner.flush_cleanup().unwrap();
    store
        .call(move |db| {
            let (state, id, settled): (String, Option<String>, Option<i64>) = db.query_row(
                "SELECT state,provider_request_id,settled_cost_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(
                (state.as_str(), id.as_deref(), settled),
                ("unknown", Some("gen-active"), None)
            );
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let daily = squad_store::accounting::daily(db, &today)?;
            assert_eq!(
                (
                    daily.spent_micros,
                    daily.reserved_micros,
                    daily.unknown_calls
                ),
                (0, held as i64, 1)
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    store.close();
}

#[tokio::test]
async fn proven_connection_refusal_releases_authority_and_allows_a_fresh_prepared_start() {
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}/api/v1/", listener.local_addr().unwrap());
    // This listener has never accepted a request and is closed before polling.
    drop(listener);
    let client = OpenRouterClient::new(&endpoint, "fixture-key").unwrap();
    let events = owner
        .stream(permit, &client, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, StreamEvent::AttemptStarted { .. }))
            .count(),
        1
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            StreamEvent::AttemptFailed {
                error: error @ TransportError::RequestNotSent,
                ..
            } if error.retryable()
        )),
        "{events:?}"
    );
    assert_abandoned_and_released(&store);
    store.call(|db| {
        let (unknown,spent):(i64,i64) = db.query_row("SELECT SUM(unknown_calls),SUM(spent_micros) FROM spend_daily",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
        assert_eq!((unknown,spent),(0,0),"proven unsent cannot become an unknown bill or invented receipt");
        let receipt_count:i64 = db.query_row("SELECT COUNT(*) FROM admission_starts WHERE provider_request_id IS NOT NULL OR settled_cost_micros IS NOT NULL",[],|r|r.get(0))?;
        assert_eq!(receipt_count,0);
        Ok(())
    }).unwrap();
    let next = store
        .call(|db| {
            let mut run = RunBudget::open(db, "late-run", Some(1000)).unwrap();
            let request = AdmissionRequest::Invocation(call(db));
            let AdmissionDecision::Run(permit) =
                decide_admission(db, &mut run, request, &policy(1000), None)
            else {
                panic!("definitely unsent abandonment must allow fresh prepared authority")
            };
            Ok(permit)
        })
        .unwrap();
    drop(owner.stream(next, &client, CancellationToken::new()));
    owner.flush_cleanup().unwrap();
    store.close();
}

#[tokio::test]
async fn dropping_an_unpolled_stream_inside_the_writer_transaction_defers_cleanup_until_commit() {
    use std::time::Duration;
    let directory = tempfile::tempdir().unwrap();
    let store = Store::open(directory.path().join("squad.db")).unwrap();
    let permit = prepared(&store);
    let owner = AdmissionOwner::new(store.clone(), policy(1000));
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let worker_store = store.clone();
    let worker_owner = owner.clone();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let worker = std::thread::spawn(move || {
        let result = worker_store.call(move |db| {
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            drop(worker_owner.stream(permit, &client, CancellationToken::new()));
            let state: String =
                tx.query_row("SELECT state FROM admission_starts", [], |r| r.get(0))?;
            assert_eq!(
                state, "prepared",
                "drop must enqueue cleanup, never recurse into actor"
            );
            tx.commit()?;
            Ok(())
        });
        sender.send(result).unwrap();
    });
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("drop inside writer must not deadlock")
        .unwrap();
    worker.join().unwrap();
    owner.flush_cleanup().unwrap();
    assert_abandoned_and_released(&store);
    assert!(server.received_requests().await.unwrap().is_empty());
    store.close();
}
