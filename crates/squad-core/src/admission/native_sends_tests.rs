use super::*;
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy};
use squad_protocol::*;
use tokio_util::sync::CancellationToken;

fn request() -> ChatRequest {
    ChatRequest {
        model: "fixture/native".into(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "one exact generation".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 4096,
        supports_reasoning: false,
        supports_structured_output: false,
        reasoning_effort: ReasoningEffort::Low,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::OrdinaryReply,
    }
}
fn fixture() -> (
    tempfile::TempDir,
    squad_store::Store,
    Connection,
    ExecutionGrant,
) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("squad.db");
    let store = squad_store::Store::open(&path).unwrap();
    let id = EventId::new();
    store
        .commit(
            id,
            "native-fixture".into(),
            id.to_string(),
            move |tx, group| {
                group.push(
                    tx,
                    ProducerEnvelope {
                        base: EnvelopeBase {
                            version: 1,
                            id,
                            room_id: MainRoom::Main,
                            correlation_id: id,
                            causation_id: None,
                            sender: Actor::Me,
                            recipients: vec![Recipient::Member("native".parse().unwrap())],
                            created_at: group.accepted_at,
                        },
                        content: EnvelopePayload::UserMessage(UserMessage {
                            input: UserMessageInput {
                                message_id: id.to_string().parse().unwrap(),
                                text: Text::diagnostic("@native one exact generation"),
                                quote: None,
                                reply_to: None,
                                tournament_entry_tokens: None,
                            },
                            body: "one exact generation".into(),
                            resolved_quotes: vec![],
                            debate_id: None,
                            case_id: None,
                            contest_id: None,
                        }),
                    },
                )?;
                Ok(group.accepted(id))
            },
        )
        .unwrap();
    let grant=store.call(move|db| {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('fixture/native',65536,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]','2026-12-04T00:00:00Z')",[])?;
        let nick:MemberNick="native".parse().unwrap();
        let source=squad_store::events::by_id(db,id)?.unwrap();
        let projection=squad_store::history::attributed(&source,ContextId("native".into()),"fixture",HistoryRole::User,None,"one exact generation".into())?;
        let boundary=squad_store::history::project(db,&projection)?.unwrap();
        let work=Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:Some(id.to_string().parse().unwrap()),kind:WorkKind::Reply,target:Target::Member(nick.clone()),context_id:ContextId("native".into()),trigger_event_id:id,history_through:boundary,attempt:1,debate_id:None,round:None,replay:None,case_id:None,prompt_ref:None,max_output_tokens:Some(16),contest_id:None,step_id:None};
        let binding=ExecutorBinding {model:Text::diagnostic("fixture/native"),effort:ReasoningEffort::Low};
        let tx=db.transaction()?;
        squad_store::work::insert(&tx,&work,&binding,None)?;
        let grant=squad_store::leases::claim(&tx,work.work_id,&ExecutorKey::Member(nick),chrono::Utc::now(),None)?.unwrap();
        tx.commit()?;
        Ok(grant)
    }).unwrap();
    (dir, store, Connection::open(path).unwrap(), grant)
}
#[test]
fn native_physical_grant_borrows_generation_cash_without_second_reservation() {
    let (_dir, _store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let req = request();
    let input = squad_agents::context::estimate_request(&req);
    let tx = db.transaction().unwrap();
    let hold =
        prepare_native_generation_in(&tx, &mut grant, now, &day, Some(input), 1_000_000).unwrap();
    let before = squad_store::accounting::daily(&tx, &day).unwrap();
    let mut run = RunBudget::open_in(&tx, "native-run", Some(hold.amount_micros() as u64)).unwrap();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("current paid generation must fund its exact native send")
    };
    assert_eq!(send.send_ordinal(), 1);
    assert_eq!(squad_store::accounting::daily(&tx, &day).unwrap(), before);
    assert_eq!(run.remaining(&tx).unwrap(), Some(0));
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        tx.query_row(
            "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=? AND work_id IS NULL",
            [grant.work.work_id.to_string()],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    tx.commit().unwrap();
}
#[test]
fn native_review_leaves_generation_known_unsent_and_cannot_create_a_physical_start() {
    let (_dir, _store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let req = request();
    let input = squad_agents::context::estimate_request(&req);
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(&tx, &mut grant, now, &day, Some(input), 1_000_000).unwrap();
    let before = squad_store::accounting::daily(&tx, &day).unwrap();
    let mut run = RunBudget::open_in(&tx, "native-review", Some(1_000_000)).unwrap();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    assert!(matches!(
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None),
        NativeSendDecision::NeedsApproval { .. }
    ));
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(squad_store::accounting::daily(&tx, &day).unwrap(), before);
    assert_eq!(
        tx.query_row("SELECT provider_may_have_started FROM work", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    tx.commit().unwrap();
}

#[test]
fn unimported_generation_cash_is_daily_credit_and_never_caller_ceiling_credit() {
    let (_dir, _store, mut db, mut grant) = fixture();
    let req = request();
    let input = squad_agents::context::estimate_request(&req);
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let tx = db.transaction().unwrap();
    let hold =
        prepare_native_generation_in(&tx, &mut grant, now, &day, Some(input + 100), 1_000_000)
            .unwrap();
    let actual = DispatchContract::build(
        &tx,
        DispatchSpec {
            job_id: "read-only-unit".into(),
            scope: "one".into(),
            request: req.clone(),
        },
    )
    .unwrap()
    .quote()
    .upper_bound_micros();
    assert!(hold.amount_micros() as u64 >= actual);
    let mut run = RunBudget::open_in(&tx, "hard-caller", Some(actual - 1)).unwrap();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    let before = squad_store::accounting::daily(&tx, &day).unwrap();
    assert!(matches!(
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None),
        NativeSendDecision::Refuse(Refusal::CallerCeilingExceeded)
    ));
    assert_eq!(run.remaining(&tx).unwrap(), Some(actual - 1));
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM admission_approvals", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0,
        "hard cap precedes quote review"
    );
    assert_eq!(squad_store::accounting::daily(&tx, &day).unwrap(), before);
    tx.commit().unwrap();
}

#[tokio::test]
async fn three_authenticated_429s_then_success_have_four_start_ids_and_one_logical_attempt() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let input = squad_agents::context::estimate_request(&req);
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        chrono::Utc::now(),
        &day,
        Some(input),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "four-wire", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("funded first wire")
    };
    tx.commit().unwrap();
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let sequence = calls.clone();
    let audit_path = std::path::PathBuf::from(db.path().unwrap());
    let audit_work = grant.work.work_id.to_string();
    let audit_day = day.clone();
    let wire_bound = i64::try_from(send.quote().upper_bound_micros()).unwrap();
    Mock::given(method("POST")).respond_with(move|_:&wiremock::Request| {
        let previous=sequence.fetch_add(1,Ordering::SeqCst);
        if previous>0 {
            // This connection is independent of the owner's writer. A later
            // POST must never arrive before the prior rejection is committed.
            let audit=Connection::open_with_flags(&audit_path,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
            let settled:i64=audit.query_row("SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=1 AND state='settled' AND settled_cost_micros=0 AND outcome_status=429 AND estimated=0 AND generation_no_charge=1",[&audit_work],|r|r.get(0)).unwrap();
            assert_eq!(settled,i64::try_from(previous).unwrap(),"all prior rejections committed before HTTP acceptance");
            assert_eq!(audit.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0)).unwrap(),1);
            let source:i64=audit.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND attempt=1",[&audit_work],|r|r.get(0)).unwrap();
            let physical:i64=audit.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM admission_starts WHERE generation_work_id=? AND generation_attempt=1 AND state IN ('prepared','sending','unknown')",[&audit_work],|r|r.get(0)).unwrap();
            assert!(source+physical<=wire_bound,"source and physical cash cannot stack: {source}+{physical}>{wire_bound}");
            let unknown=squad_store::accounting::daily(&audit,&audit_day).unwrap().unknown_calls;
            assert!(unknown<=1,"only one possibly sent physical call: {unknown}");
        }
        if previous<3 {
            ResponseTemplate::new(429).insert_header("retry-after","0").set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}}))
        } else {
            ResponseTemplate::new(200).insert_header("content-type","text/event-stream").set_body_string("data: {\"id\":\"native-final\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"native-final\",\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":18,\"completion_tokens\":1,\"cost\":0.000001}}\n\ndata: [DONE]\n\n")
        }
    }).mount(&server).await;
    let client = OpenRouterClient::new(
        &format!("{}/late-older-receipt/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let events = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        send.start_provider(&owner, &client, tokio_util::sync::CancellationToken::new())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 4, "{events:?}");
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, StreamEvent::AttemptStarted { .. }))
            .count(),
        1,
        "one logical generation: {events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed { .. })),
        "intermediate zero rejects stay physical: {events:?}"
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, StreamEvent::Complete { attempt: 1 }))
            .count(),
        1
    );
    let rows:Vec<(String,u32,u32,Option<i64>,bool)>=db.prepare("SELECT start_id,generation_attempt,attempt_no,outcome_status,generation_no_charge FROM admission_starts ORDER BY attempt_no").unwrap().query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows.iter()
            .map(|row| row.0.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        4
    );
    assert_eq!(
        rows.iter().map(|row| row.1).collect::<Vec<_>>(),
        [1, 1, 1, 1]
    );
    assert_eq!(
        rows.iter().map(|row| row.2).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert!(rows[..3].iter().all(|row| row.3 == Some(429) && row.4));
    assert!(
        !rows[3].4,
        "real receipt does not become no-generation proof"
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    let (provider, cost): (String, i64) = db
        .query_row(
            "SELECT provider_request_id,settled_cost_micros FROM attempts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(provider, "native-final");
    assert_eq!(cost, 1);
    assert_eq!(
        squad_store::accounting::daily(&db, &day)
            .unwrap()
            .unknown_calls,
        0
    );
    assert_eq!(
        squad_store::accounting::daily(&db, &day)
            .unwrap()
            .spent_micros,
        1
    );

    let late_receipt = ProviderReceipt::from_usage(
        Some("native-earlier"),
        &squad_agents::openrouter::Usage {
            cost: Some(0.000007),
            ..Default::default()
        },
    )
    .unwrap()
    .unwrap();
    settle(&mut db, &rows[0].0, &late_receipt).unwrap();
    assert_eq!(
        squad_store::accounting::daily(&db, &day)
            .unwrap()
            .spent_micros,
        8
    );
    let projected: (i64, String) = db
        .query_row(
            "SELECT reported_cost_micros,provider_request_id FROM attempts",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(projected, (8, "native-final".into()));
    assert_eq!(
        db.query_row("SELECT debited_micros FROM admission_runs", [], |row| row
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        8
    );
}

#[tokio::test]
async fn only_sealed_ordinary_429s_authorize_an_automatic_next_send() {
    use futures::StreamExt;
    use squad_agents::openrouter::OpenRouterClient;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let shared_pool = serde_json::json!({
        "error": {"code": 429, "message": "Provider returned error", "metadata": {
            "limit_source": "upstream_provider_shared_pool",
            "provider_error_code": "tpm_rate_limit_exceeded",
            "provider_name": "Baidu",
            "raw": "Model temporarily rate-limited upstream. Please retry shortly."
        }}
    });
    let mut nested_generation = shared_pool.clone();
    nested_generation["error"]["metadata"]["raw"] =
        serde_json::json!(r#"{"generation_id":"fixture-possibly-started"}"#);
    for (name, status, body, expected_no_charge, expected_state) in [
        (
            "actual-zero",
            429,
            serde_json::json!({"error":{"code":429,"message":"rate limited"},"usage":{"cost":0}}),
            false,
            "settled",
        ),
        (
            "daily",
            429,
            serde_json::json!({"error":{"code":429,"message":"free-models-per-day quota exhausted"}}),
            true,
            "settled",
        ),
        (
            "paid-opaque-429",
            429,
            shared_pool.clone(),
            false,
            "unknown",
        ),
        ("free-opaque-429", 429, shared_pool, true, "settled"),
        (
            "free-generation-429",
            429,
            nested_generation,
            false,
            "unknown",
        ),
        (
            "unknown",
            502,
            serde_json::json!({"error":{"code":502,"message":"upstream interrupted"}}),
            false,
            "unknown",
        ),
    ] {
        let (_dir, store, mut db, mut grant) = fixture();
        if name.starts_with("free-") {
            db.execute(
                "UPDATE catalog SET pricing_json=? WHERE slug='fixture/native'",
                [r#"{"prompt":"0","completion":"0"}"#],
            )
            .unwrap();
            db.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.selectedPriceClass','free')",
                [],
            ).unwrap();
        }
        let req = request();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let policy = AdmissionPolicy {
            daily_limit_micros: 1_000_000,
            confirmation_threshold_micros: 1_000_000,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &day,
            Some(squad_agents::context::estimate_request(&req)),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, name, Some(1_000_000)).unwrap();
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
        else {
            panic!("first native wire")
        };
        tx.commit().unwrap();
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("retry-after", "0")
                    .set_body_json(body),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/{name}/api/v1/", server.uri()), "fixture").unwrap();
        let owner = AdmissionOwner::new(store, policy);
        let events = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            send.start_provider(&owner, &client, tokio_util::sync::CancellationToken::new())
                .collect::<Vec<_>>(),
        )
        .await
        .unwrap();
        owner.flush_cleanup().unwrap();
        let expected_sends = if name == "free-opaque-429" {
            constants::MAX_RATE_LIMIT_SENDS as usize
        } else {
            1
        };
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            expected_sends,
            "{name}: {events:?}"
        );
        let physical = db
            .prepare("SELECT state,generation_no_charge FROM admission_starts")
            .unwrap()
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(
            physical,
            vec![(expected_state.to_owned(), expected_no_charge); expected_sends],
            "{name}: {events:?}"
        );
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        let daily = squad_store::accounting::daily(&db, &day).unwrap();
        assert_eq!(daily.unknown_calls, u32::from(expected_state == "unknown"));
        if name == "paid-opaque-429" {
            assert!(daily.reserved_micros > 0, "paid exposure must stay held");
        }
    }
}

#[path = "native_wait_credit_tests.rs"]
mod wait_credit_tests;

#[test]
fn public_unknown_retains_resend_barrier_after_receipt() {
    let (_dir, _store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&request())),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "public-unknown", None).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, request(), &policy, None)
    else {
        panic!("first send must be admitted")
    };
    let contract = DispatchContract::build(
        &tx,
        DispatchSpec {
            job_id: format!("native:{}:attempt:1", grant.work.work_id),
            scope: "native-generation".into(),
            request: request(),
        },
    )
    .unwrap();
    assert!(matches!(
        gate_start_in(&tx, send.start_id(), &contract, &policy, None, &day),
        Ok(GateDecision::Allowed)
    ));
    tx.commit().unwrap();
    mark_unknown(&mut db, send.start_id(), Some("unknown-first")).unwrap();
    let receipt = ProviderReceipt::from_usage(
        Some("unknown-first"),
        &squad_agents::openrouter::Usage {
            cost: Some(0.000007),
            ..Default::default()
        },
    )
    .unwrap()
    .unwrap();
    settle(&mut db, send.start_id(), &receipt).unwrap();
    assert!(squad_store::accounting::native_failure_unconfirmed(&db, send.start_id()).unwrap());
    let paid = squad_store::accounting::daily(&db, &day).unwrap();
    assert_eq!((paid.spent_micros, paid.unknown_calls), (7, 0));

    let tx = db.transaction().unwrap();
    let mut run = RunBudget::resume_in(&tx, "public-unknown").unwrap();
    assert!(matches!(
        decide_native_send_in(&tx, &mut run, &grant, request(), &policy, None),
        NativeSendDecision::Refuse(_),
    ));
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
}

#[tokio::test]
async fn owned_native_review_can_resume_after_cleanup() {
    use futures::StreamExt;
    use squad_agents::{
        accounting::NativeGenerationSender,
        openrouter::{OpenRouterClient, StreamEvent, TransportError},
    };
    use tokio_util::sync::CancellationToken;
    let (_dir, store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&request())),
        1_000_000,
    )
    .unwrap();
    let run = RunBudget::open_in(&tx, "owned-review", None).unwrap();
    tx.commit().unwrap();
    let owner = AdmissionOwner::new(store, policy.clone());
    let sender: std::sync::Arc<dyn NativeGenerationSender> = owner.native_generation_sender(run);
    let mock = wiremock::MockServer::start().await;
    let client = OpenRouterClient::new(&mock.uri(), "fixture").unwrap();
    let events = sender
        .stream(
            client,
            request(),
            grant.clone(),
            CancellationToken::new(),
            None,
        )
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    assert!(mock.received_requests().await.unwrap().is_empty());
    let id = events
        .iter()
        .find_map(|event| match event {
            StreamEvent::AttemptFailed {
                error: TransportError::AdmissionRefused { receipt_id, .. },
                ..
            } => receipt_id.as_deref(),
            _ => None,
        })
        .expect("review locator");
    let approval = lookup_review(&db, id).unwrap().accept(&db).unwrap();
    let tx = db.transaction().unwrap();
    let mut run = RunBudget::open_in(&tx, "owned-review", None).unwrap();
    let result = decide_native_send_in(&tx, &mut run, &grant, request(), &policy, Some(approval));
    assert!(matches!(result, NativeSendDecision::Run(_)), "{result:?}");
}

#[tokio::test]
async fn cancellation_releases_returned_cash_after_an_older_send_is_billed() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        chrono::Utc::now(),
        &day,
        Some(squad_agents::context::estimate_request(&req)),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "late-cancel", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(first) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("first physical grant");
    };
    let first_id = first.start_id().to_owned();
    tx.commit().unwrap();

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "30")
                .set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}})),
        )
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/late-cancel/api/v1/", server.uri()), "fixture").unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let mut stream =
        first.start_provider(&owner, &client, tokio_util::sync::CancellationToken::new());
    let second_id = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while let Some(event) = stream.next().await {
            if let StreamEvent::ResponseMetadata { fields } = event
                && fields.get(squad_protocol::billing::NATIVE_SEND_ORDINAL_KEY)
                    == Some(&serde_json::json!(2))
            {
                return fields[squad_protocol::billing::NATIVE_SEND_START_ID_KEY]
                    .as_str()
                    .unwrap()
                    .to_owned();
            }
        }
        panic!("second physical grant was not prepared");
    })
    .await
    .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let receipt = ProviderReceipt::from_usage(
        Some("billed-older-send"),
        &squad_agents::openrouter::Usage {
            cost: Some(0.000007),
            ..Default::default()
        },
    )
    .unwrap()
    .unwrap();
    settle(&mut db, &first_id, &receipt).unwrap();
    assert!(abandon_prepared(&mut db, &second_id).unwrap());

    let tx = db.transaction().unwrap();
    let event = tx
        .query_row("SELECT MAX(seq) FROM events", [], |row| row.get(0))
        .unwrap();
    squad_store::work::finish(
        &tx,
        grant.work.work_id,
        WorkStatus::Cancelled,
        Cursor::new(event).unwrap(),
    )
    .unwrap();
    tx.commit().unwrap();

    let check = |db: &Connection| {
        let daily = squad_store::accounting::daily(db, &day).unwrap();
        assert_eq!(daily.spent_micros, 7);
        assert_eq!(daily.reserved_micros, 0);
        assert_eq!(daily.unknown_calls, 0);
        let held: i64 = db
            .query_row(
                "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(held, 0);
    };
    check(&db);
    assert!(restore_admission(&mut db).unwrap().is_empty());
    check(&db);
    drop(stream);
    owner.flush_cleanup().unwrap();
    check(&db);
}

#[tokio::test]
async fn owned_final_gate_review_can_resume_after_cleanup() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent, TransportError};
    use tokio_util::sync::CancellationToken;
    let (_dir, store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&request())),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "owned-final-gate-review", None).unwrap();
    let NativeSendDecision::Run(first) =
        decide_native_send_in(&tx, &mut run, &grant, request(), &policy, None)
    else {
        panic!("first grant fits original threshold");
    };
    let first_id = first.start_id().to_owned();
    tx.commit().unwrap();
    let owner = AdmissionOwner::new(store.clone(), policy.clone());
    policy.force_review = true;
    owner.set_policy(policy.clone());
    let mock = wiremock::MockServer::start().await;
    let client = OpenRouterClient::new(&mock.uri(), "fixture").unwrap();
    let events = first
        .start_provider(&owner, &client, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    assert!(mock.received_requests().await.unwrap().is_empty());
    let id = events
        .iter()
        .find_map(|event| match event {
            StreamEvent::AttemptFailed {
                error: TransportError::AdmissionRefused { receipt_id, .. },
                ..
            } => receipt_id.as_deref(),
            _ => None,
        })
        .expect("review locator");
    let state: String = db
        .query_row(
            "SELECT state FROM admission_starts WHERE start_id=?",
            [&first_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(state, "abandoned");
    // A second owner cannot dispose of the paused generation merely because
    // its own mismatched request was refused.
    let competing = AdmissionOwner::new(store, policy.clone());
    let run = RunBudget::open(&mut db, "owned-final-gate-review", None).unwrap();
    let sender = competing.native_generation_sender(run);
    let mut wrong_request = request();
    wrong_request.model = "fixture/not-the-approved-model".into();
    let refusal = sender
        .stream(
            client.clone(),
            wrong_request,
            grant.clone(),
            CancellationToken::new(),
            None,
        )
        .collect::<Vec<_>>()
        .await;
    assert!(
        refusal
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
    );
    competing.flush_cleanup().unwrap();
    assert!(mock.received_requests().await.unwrap().is_empty());
    let approval = lookup_review(&db, id).unwrap().accept(&db).unwrap();
    let tx = db.transaction().unwrap();
    let mut run = RunBudget::open_in(&tx, "owned-final-gate-review", None).unwrap();
    let result = decide_native_send_in(&tx, &mut run, &grant, request(), &policy, Some(approval));
    assert!(matches!(result, NativeSendDecision::Run(_)), "{result:?}");
}

#[tokio::test]
async fn competing_native_senders_share_one_grant_and_one_physical_hold() {
    use futures::StreamExt;
    use squad_agents::{
        accounting::NativeGenerationSender,
        openrouter::{OpenRouterClient, StreamEvent},
    };
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        chrono::Utc::now(),
        &day,
        Some(squad_agents::context::estimate_request(&req)),
        1_000_000,
    )
    .unwrap();
    let run = RunBudget::open_in(&tx, "competing-native", Some(1_000_000)).unwrap();
    tx.commit().unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let sender: std::sync::Arc<dyn NativeGenerationSender> = owner.native_generation_sender(run);
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string("data: {\"id\":\"competing-result\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":18,\"completion_tokens\":1,\"cost\":0.000001}}\n\ndata: [DONE]\n\n")
            .set_delay(std::time::Duration::from_millis(100)))
        .mount(&server).await;
    let client =
        OpenRouterClient::new(&format!("{}/competing/api/v1/", server.uri()), "fixture").unwrap();
    let cancel = CancellationToken::new();
    let pair = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        tokio::join!(
            sender
                .stream(
                    client.clone(),
                    req.clone(),
                    grant.clone(),
                    cancel.clone(),
                    None
                )
                .collect::<Vec<_>>(),
            sender
                .stream(client, req, grant.clone(), cancel, None)
                .collect::<Vec<_>>(),
        )
    })
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    let events = pair.0.iter().chain(&pair.1);
    assert_eq!(
        events
            .clone()
            .filter(|e| matches!(e, StreamEvent::Complete { .. }))
            .count(),
        1,
        "{pair:?}"
    );
    assert_eq!(
        events
            .filter(|e| matches!(e, StreamEvent::AttemptFailed { .. }))
            .count(),
        1,
        "{pair:?}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    let daily = squad_store::accounting::daily(&db, &day).unwrap();
    let only_next_generation: i64 = db
        .query_row(
            "SELECT amount_micros FROM reservations WHERE reservation_id=? AND attempt IS NULL",
            [format!("dispatch:{}", grant.work.work_id)],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(daily.reserved_micros, only_next_generation);
    assert_eq!((daily.spent_micros, daily.unknown_calls), (1, 0));

    // The room's terminal result releases the future logical-generation pool.
    let tx = db.transaction().unwrap();
    let event = tx
        .query_row("SELECT MAX(seq) FROM events", [], |row| row.get(0))
        .unwrap();
    squad_store::work::finish(
        &tx,
        grant.work.work_id,
        WorkStatus::Completed,
        Cursor::new(event).unwrap(),
    )
    .unwrap();
    tx.commit().unwrap();
    assert_eq!(
        squad_store::accounting::daily(&db, &day)
            .unwrap()
            .reserved_micros,
        0
    );
}

#[tokio::test]
async fn second_physical_send_timeout_holds_charge_and_refuses_automatic_resend() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent, TransportError};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::time::Duration;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        chrono::Utc::now(),
        &day,
        Some(squad_agents::context::estimate_request(&req)),
        1_000_000,
    )
    .unwrap();
    let run = RunBudget::open_in(&tx, "second-physical-timeout", Some(1_000_000)).unwrap();
    tx.commit().unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let sender = owner.native_generation_sender(run);
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    Mock::given(method("POST"))
        .respond_with(move |_: &wiremock::Request| {
            if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "0")
                    .set_body_json(
                        serde_json::json!({"error":{"code":429,"message":"rate limited"}}),
                    )
            } else {
                ResponseTemplate::new(503).set_delay(Duration::from_secs(10))
            }
        })
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(
        &format!("{}/second-timeout/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let events = tokio::time::timeout(
        Duration::from_secs(8),
        sender
            .stream(
                client,
                req.clone(),
                grant.clone(),
                CancellationToken::new(),
                Some(tokio::time::Instant::now() + Duration::from_secs(3)),
            )
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(
        events.iter().any(|e| matches!(
            e,
            StreamEvent::AttemptFailed {
                error: error @ TransportError::NativeFailure {
                    disposition: squad_agents::openrouter::NativeFailureDisposition::OutcomeUnknown,
                    cause,
                },
                ..
            } if matches!(cause.as_ref(), TransportError::Deadline | TransportError::FirstTokenTimeout { .. })
                && !error.retryable()
        )),
        "{events:?}"
    );
    let physical = |db: &Connection| {
        db.prepare("SELECT state,generation_no_charge,provider_request_id FROM admission_starts ORDER BY attempt_no")
            .unwrap().query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,bool>(1)?,r.get::<_,Option<String>>(2)?)))
            .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
    };
    assert_eq!(
        physical(&db),
        vec![
            ("settled".into(), true, None),
            ("unknown".into(), false, None)
        ]
    );
    let daily = squad_store::accounting::daily(&db, &day).unwrap();
    assert!(daily.reserved_micros > 0);
    assert_eq!(daily.unknown_calls, 1);
    assert_eq!(daily.spent_micros, 0);
    assert_eq!(restore_admission(&mut db).unwrap().len(), 1);
    assert_eq!(squad_store::accounting::daily(&db, &day).unwrap(), daily);
    let tx = db.transaction().unwrap();
    let policy = owner.policy_snapshot();
    let mut run = RunBudget::open_in(&tx, "second-physical-timeout", Some(1_000_000)).unwrap();
    assert!(matches!(
        decide_native_send_in(&tx, &mut run, &grant, req.clone(), &policy, None),
        NativeSendDecision::Refuse(_)
    ));
    tx.execute(
        "UPDATE work SET attempt=2 WHERE work_id=?",
        [grant.work.work_id.to_string()],
    )
    .unwrap();
    grant.work.attempt = 2;
    assert!(
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &day,
            Some(squad_agents::context::estimate_request(&req)),
            1_000_000,
        )
        .is_err()
    );
}

#[tokio::test]
async fn four_zero_rate_rejections_do_not_authorize_a_fifth_send_or_new_generation() {
    use futures::StreamExt;
    use squad_agents::openrouter::{
        OpenRouterClient, ProviderFailureKind, StreamEvent, TransportError,
    };
    use std::time::Duration;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let input = Some(squad_agents::context::estimate_request(&req));
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(&tx, &mut grant, chrono::Utc::now(), &day, input, 1_000_000)
        .unwrap();
    let mut run = RunBudget::open_in(&tx, "exhausted-native", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req.clone(), &policy, None)
    else {
        panic!("first native send");
    };
    tx.commit().unwrap();
    let owner = AdmissionOwner::new(store, policy.clone());
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "0")
                .set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}})),
        )
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/exhausted/api/v1/", server.uri()), "fixture").unwrap();
    let events = tokio::time::timeout(
        Duration::from_secs(15),
        send.start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::AttemptFailed {
                error: TransportError::Failure {
                    kind: ProviderFailureKind::RateLimited, status: Some(429), message, ..
                }, ..
            } if message.contains("Four provider sends were rejected without a charge."))),
        "{events:?}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
    let zeros:i64 = db.query_row("SELECT COUNT(*) FROM admission_starts WHERE state='settled' AND generation_no_charge=1 AND settled_cost_micros=0",[],|row|row.get(0)).unwrap();
    assert_eq!(zeros, 4);
    let daily = squad_store::accounting::daily(&db, &day).unwrap();
    assert_eq!((daily.spent_micros, daily.unknown_calls), (0, 0));
    let path = db.path().unwrap().to_owned();
    drop(db);
    let mut db = Connection::open(path).unwrap();
    assert!(restore_admission(&mut db).unwrap().is_empty());
    let tx = db.transaction().unwrap();
    let now = chrono::Utc::now();
    assert!(matches!(
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None),
        NativeSendDecision::Refuse(_)
    ));
    squad_store::leases::recover(&tx, true, now).unwrap();
    assert_eq!(
        squad_store::accounting::daily(&tx, &day)
            .unwrap()
            .reserved_micros,
        0
    );
    let record = squad_store::work::record(&tx, grant.work.work_id)
        .unwrap()
        .unwrap();
    assert_eq!(
        record.attempt, 0,
        "four sealed zeros consume no reply attempt"
    );
    assert_eq!(record.status, WorkStatus::Failed);
    assert!(
        squad_store::leases::claim(&tx, grant.work.work_id, &grant.owner, now, None)
            .unwrap()
            .is_none()
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
}

#[tokio::test]
async fn approved_quota_paid_seat_uses_saved_receipt_without_second_review() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    for scenario in ["approved", "changed-mapping", "late-cost", "unit-cap"] {
        let (_dir, store, mut db, original) = fixture();
        let work = original.work.work_id;
        let contest = ContestId::new();
        let plan = PlanId::new();
        let receipt = EventId::new();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let now = chrono::Utc::now();
        let policy = AdmissionPolicy {
            daily_limit_micros: 1_000_000,
            confirmation_threshold_micros: 0,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        tx.execute(
        "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES (?,'tournament',1,1,'{}',1,?,?)",
        params![contest.to_string(),plan.to_string(),serde_json::json!({"base":{"settings":{"remainingBudgetCapMicros":1000}}}).to_string()],
    ).unwrap();
        let mapping = serde_json::json!({"fixture/native:free":"fixture/native"});
        tx.execute(
            "INSERT INTO contest_private_maps VALUES (?,'quota.paid',?)",
            params![contest.to_string(), mapping.to_string()],
        )
        .unwrap();
        tx.execute("INSERT INTO contest_private_maps VALUES (?,?,?)",params![
        contest.to_string(),format!("quota.paid.quote:{receipt}"),
        serde_json::json!({"quoteId":receipt,"contestId":contest,"epoch":1,"mapping":mapping,"amountMicros":1000,"unitMicros":250,"used":true}).to_string(),
    ]).unwrap();
        squad_store::accounting::reserve(&tx, &format!("plan:{plan}"), None, &day, 1000, 1_000_000)
            .unwrap();
        tx.execute(
            "UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",
            params![
                plan.to_string(),
                contest.to_string(),
                format!("plan:{plan}")
            ],
        )
        .unwrap();
        tx.execute("UPDATE work SET status='queued',attempt=0,lease_until=NULL,lease_owner=NULL,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?,'$.binding.model','fixture/native:free','$.selectedPriceClass','free','$.planId',?,'$.attemptReservationMicros',250) WHERE work_id=?",
        params![contest.to_string(),contest.to_string(),plan.to_string(),work.to_string()]).unwrap();
        let mut grant = squad_store::leases::claim(&tx, work, &original.owner, now, None)
            .unwrap()
            .unwrap();
        let req = request();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&req)),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "already-approved-quota-contest", None).unwrap();
        let decision = decide_native_send_in(&tx, &mut run, &grant, req, &policy, None);
        let NativeSendDecision::Run(send) = decision else {
            panic!("saved contest approval must admit the mapped seat: {decision:?}")
        };
        assert_eq!(grant.binding.model.as_str(), "fixture/native");
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM admission_approvals", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        let stored_receipt: String = tx.query_row(
        "SELECT json_extract(scheduling_meta,'$.nativeGenerations.\"1\".quotaPaidReceiptId') FROM work WHERE work_id=?",
        [work.to_string()], |row| row.get(0),
    ).unwrap();
        assert_eq!(stored_receipt, receipt.to_string());
        tx.commit().unwrap();
        if scenario == "changed-mapping" {
            db.execute(
            "UPDATE contest_private_maps SET map_json='{}' WHERE contest_id=? AND scope_key='quota.paid'",
            [contest.to_string()],
        ).unwrap();
        } else if scenario == "unit-cap" {
            let bound = i64::try_from(send.quote().upper_bound_micros()).unwrap();
            assert!(bound > 1 && bound < 250);
            db.execute(
                "UPDATE contest_private_maps SET map_json=json_set(map_json,'$.unitMicros',?)
                 WHERE contest_id=? AND scope_key=?",
                params![
                    bound - 1,
                    contest.to_string(),
                    format!("quota.paid.quote:{receipt}")
                ],
            )
            .unwrap();
            db.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.quotaPaidApproval.unitMicros',?)
                 WHERE work_id=?",
                params![bound - 1, work.to_string()],
            ).unwrap();
        } else if scenario == "late-cost" {
            db.execute(
            "INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved,contest_id,reported_cost_micros,settled_cost_micros)
             VALUES (?,1,1,'payer','payer','fixture/native',?,?,'completed',0,?,950,950)",
            params![WorkId::new().to_string(),day,now.to_rfc3339(),contest.to_string()],
        ).unwrap();
        }
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)
        .insert_header("content-type","text/event-stream")
        .set_body_string("data: {\"id\":\"quota-mapped-seat\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000001}}\n\ndata: [DONE]\n\n"))
        .mount(&server).await;
        let client =
            OpenRouterClient::new(&format!("{}/quota-paid/api/v1/", server.uri()), "fixture")
                .unwrap();
        let owner = AdmissionOwner::new(store, policy);
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        if scenario != "approved" {
            assert!(
                server.received_requests().await.unwrap().is_empty(),
                "{scenario}: {events:?}"
            );
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, StreamEvent::AttemptFailed { .. })),
                "{events:?}"
            );
            if scenario == "changed-mapping" {
                assert!(
                    events.iter().any(|event| matches!(
                        event,
                        StreamEvent::AttemptFailed {
                            error: squad_agents::openrouter::TransportError::AdmissionRefused {
                                code: ErrorCode::CONTEST_PLAN_STALE, message, ..
                            },
                            ..
                        } if message.contains("No provider call was started")
                    )),
                    "{events:?}"
                );
            }
            if matches!(scenario, "late-cost" | "unit-cap") {
                assert!(events.iter().any(|event| matches!(
                    event,
                    StreamEvent::AttemptFailed {
                        error: squad_agents::openrouter::TransportError::ContestApprovalExceeded { message },
                        ..
                    } if message.contains("No provider call was started") && !message.contains("provider charged")
                )), "{events:?}");
            }
            continue;
        }
        assert!(
            events
                .iter()
                .any(|event| matches!(event, StreamEvent::Complete { .. })),
            "{events:?}"
        );
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        let body: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
        assert_eq!(body["model"], "fixture/native");
    }
}

#[tokio::test]
async fn direct_native_cutoff_cannot_be_widened_by_the_saved_deadline() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    let (_dir, store, mut db, mut grant) = fixture();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    tx.execute(
        "UPDATE work SET execution_deadline=?",
        [(now + chrono::Duration::seconds(60)).to_rfc3339()],
    )
    .unwrap();
    let req = request();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&req)),
        1_000_000,
    )
    .unwrap();
    grant.deadline = Some(now - chrono::Duration::milliseconds(1));
    let mut run = RunBudget::open_in(&tx, "direct-shorter-cutoff", None).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("a prepared grant is checked again at polling")
    };
    let id = send.start_id().to_owned();
    tx.commit().unwrap();
    let server = wiremock::MockServer::start().await;
    let client = OpenRouterClient::new(
        &format!("{}/direct-cutoff/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let events = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        send.start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::AttemptFailed { .. })),
        "{events:?}"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    let state: String = db
        .query_row(
            "SELECT state FROM admission_starts WHERE start_id=?",
            [id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(state, "abandoned");
}

#[tokio::test]
async fn competing_admission_cannot_take_the_gap_after_a_committed_zero() {
    use futures::StreamExt;
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use std::{sync::mpsc, time::Duration};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&req)),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "native-custody", None).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req.clone(), &policy, None)
    else {
        panic!("first grant")
    };
    tx.commit().unwrap();

    let (zero_is_durable, pause) = mpsc::sync_channel(0);
    let (competed, resume) = mpsc::sync_channel(0);
    let tripped = std::sync::atomic::AtomicBool::new(false);
    let saw_zero = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering::SeqCst;
    store
        .call(move |db| {
            db.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT | TraceEventCodes::SQLITE_TRACE_PROFILE,
                Some(move |event: TraceEvent<'_>| match event {
                    TraceEvent::Stmt(_, sql) if sql.contains("SET generation_no_charge=1") => {
                        saw_zero.store(true, SeqCst);
                    }
                    TraceEvent::Profile(statement, _)
                        if statement.sql().eq_ignore_ascii_case("COMMIT")
                            && saw_zero.swap(false, SeqCst)
                            && !tripped.swap(true, SeqCst) =>
                    {
                        zero_is_durable.send(()).unwrap();
                        resume.recv_timeout(Duration::from_secs(5)).unwrap();
                    }
                    _ => (),
                }),
            )?;
            Ok(())
        })
        .unwrap();
    let path = std::path::PathBuf::from(db.path().unwrap());
    let competing = std::thread::spawn(move || {
        pause.recv_timeout(Duration::from_secs(10)).unwrap();
        let mut competing_db = Connection::open(path).unwrap();
        let tx = competing_db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let runs: i64 = tx.query_row("SELECT COUNT(*) FROM admission_starts WHERE state='settled' AND generation_no_charge=1",[],|row|row.get(0)).unwrap();
        assert_eq!(runs, 1);
        let outcome = decide_native_send_in(&tx, &mut run, &grant, req, &policy, None);
        // Keep the source unmodified even on a regression, so the winner can
        // independently show that the normal second send still works.
        tx.rollback().unwrap();
        competed.send(()).unwrap();
        matches!(outcome, NativeSendDecision::Refuse(_))
    });
    let server = MockServer::start().await;
    let counter = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    Mock::given(method("POST")).respond_with(move |_: &wiremock::Request| {
        if counter.fetch_add(1,SeqCst)==0 {
            ResponseTemplate::new(429).insert_header("retry-after","0").set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}}))
        } else {
            ResponseTemplate::new(200).insert_header("content-type","text/event-stream")
                .set_body_string("data: {\"id\":\"custody-winner\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000001}}\n\ndata: [DONE]\n\n")
        }
    }).mount(&server).await;
    let client = OpenRouterClient::new(
        &format!("{}/between-scopes/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let owner = AdmissionOwner::new(
        store,
        AdmissionPolicy {
            daily_limit_micros: 1_000_000,
            confirmation_threshold_micros: 1_000_000,
            force_review: false,
        },
    );
    let events = tokio::time::timeout(
        Duration::from_secs(15),
        send.start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    assert!(
        competing.join().unwrap(),
        "only the live physical owner can advance the sequence"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, StreamEvent::Complete { .. })),
        "{events:?}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn admitted_native_grant_sends_at_either_side_of_the_room_threshold() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    for threshold in [0, 1_000_000] {
        let (_dir, store, mut db, mut grant) = fixture();
        let now = chrono::Utc::now();
        let day = now
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        let request = request();
        let mut policy = AdmissionPolicy {
            confirmation_threshold_micros: 1_000_000,
            daily_limit_micros: 1_000_000,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        let mut run = RunBudget::open_in(&tx, "threshold-grant", None).unwrap();
        assert!(matches!(
            decide_native_send_in(&tx, &mut run, &grant, request.clone(), &policy, None),
            NativeSendDecision::Refuse(Refusal::StaleWork)
        ));
        prepare_native_generation_in(
            &tx,
            &mut grant,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&request)),
            1_000_000,
        )
        .unwrap();
        let mut wrong = grant.clone();
        wrong.fence += 1;
        assert!(matches!(
            decide_native_send_in(&tx, &mut run, &wrong, request.clone(), &policy, None),
            NativeSendDecision::Refuse(Refusal::StaleWork)
        ));
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, request, &policy, None)
        else {
            panic!("logical quote fits")
        };
        tx.commit().unwrap();

        policy.confirmation_threshold_micros = threshold;
        let owner = AdmissionOwner::new(store, policy);
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)
            .insert_header("content-type","text/event-stream")
            .set_body_string("data: {\"id\":\"threshold\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000001}}\n\ndata: [DONE]\n\n"))
            .mount(&server).await;
        let client = OpenRouterClient::new(&server.uri(), "fixture").unwrap();
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|event| matches!(event, StreamEvent::Complete { .. })),
            "{events:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[test]
fn admitted_native_grant_cannot_bypass_class_changes_or_lowered_daily_limits() {
    let free = r#"{"prompt":"0","completion":"0"}"#;
    let paid = r#"{"prompt":"0.000001","completion":"0.000002"}"#;

    for reprice in [false, true] {
        let (_dir, _store, mut db, mut grant) = fixture();
        if reprice {
            db.execute("UPDATE catalog SET pricing_json=?", [free])
                .unwrap();
            db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.selectedPriceClass','free')", []).unwrap();
        }
        let now = chrono::Utc::now();
        let day = now
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d")
            .to_string();
        let request = request();
        let mut policy = AdmissionPolicy {
            confirmation_threshold_micros: 1_000_000,
            daily_limit_micros: 1_000_000,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&request)),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "threshold-still-bounded", None).unwrap();
        let contract = DispatchContract::build(
            &tx,
            DispatchSpec {
                request: request.clone(),
                job_id: format!(
                    "native:{}:attempt:{}",
                    grant.work.work_id, grant.work.attempt
                ),
                scope: "native-generation".into(),
            },
        )
        .unwrap();
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, request, &policy, None)
        else {
            panic!("initial quote fits")
        };
        tx.commit().unwrap();

        policy.confirmation_threshold_micros = 0;
        if reprice {
            db.execute("UPDATE catalog SET pricing_json=?", [paid])
                .unwrap();
            assert!(matches!(
                send_gate(&mut db, send.start_id(), &contract, &policy, None).unwrap(),
                GateDecision::Refused {
                    reason: Refusal::ApprovalRequired,
                    receipt_id: Some(_)
                },
            ));
        } else {
            policy.daily_limit_micros = 0;
            assert!(matches!(
                send_gate(&mut db, send.start_id(), &contract, &policy, None).unwrap(),
                GateDecision::Refused {
                    reason: Refusal::DailyLimitReached,
                    receipt_id: None
                },
            ));
        }
        let state: String = db
            .query_row(
                "SELECT state FROM admission_starts WHERE start_id=?",
                [send.start_id()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(state, "abandoned");
    }
}

#[tokio::test]
async fn native_send_uses_the_injected_start_day_for_admission_and_settlement() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    const LIMIT: i64 = 1_000_000;
    let today = chrono::Local::now().date_naive();
    let yesterday = today.pred_opt().unwrap().to_string();
    let today = today.to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: LIMIT as u64,
        confirmation_threshold_micros: LIMIT as u64,
        force_review: false,
    };
    for exhausted_at in ["today", "prepare", "gate"] {
        let (_dir, store, mut db, mut grant) = fixture();
        let req = request();
        let tx = db.transaction().unwrap();
        // This is the same day argument which the router injects into Start.
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &yesterday,
            Some(squad_agents::context::estimate_request(&req)),
            LIMIT,
        )
        .unwrap();
        tx.execute(
            "INSERT INTO spend_daily VALUES (?, ?, 0, 0)",
            rusqlite::params![today, LIMIT],
        )
        .unwrap();
        if exhausted_at == "prepare" {
            tx.execute(
                "UPDATE spend_daily SET spent_micros=? WHERE day=?",
                rusqlite::params![LIMIT, yesterday],
            )
            .unwrap();
        }
        let mut run = RunBudget::open_in(&tx, "pinned-billing-day", None).unwrap();
        let decision = decide_native_send_in(&tx, &mut run, &grant, req, &policy, None);
        if exhausted_at == "prepare" {
            assert!(
                matches!(
                    decision,
                    NativeSendDecision::Refuse(Refusal::DailyLimitReached)
                ),
                "{decision:?}"
            );
            continue;
        }
        let NativeSendDecision::Run(send) = decision else {
            panic!("yesterday's funded hold must be used for native admission: {decision:?}");
        };
        let saved: String = tx
            .query_row(
                "SELECT day FROM admission_starts WHERE start_id=?",
                [send.start_id()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(saved, yesterday);
        if exhausted_at == "gate" {
            tx.execute(
                "UPDATE spend_daily SET spent_micros=? WHERE day=?",
                rusqlite::params![LIMIT, yesterday],
            )
            .unwrap();
        }
        tx.commit().unwrap();
        let mock = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string("data: {\"id\":\"pinned-day\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000007}}\n\ndata: [DONE]\n\n"))
            .mount(&mock).await;
        let client = OpenRouterClient::new(&format!("{}/api/v1/", mock.uri()), "fixture").unwrap();
        let gate_day = yesterday.clone();
        let owner =
            AdmissionOwner::new(store, policy.clone()).with_billing_day(move || gate_day.clone());
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        owner.flush_cleanup().unwrap();
        let actual_posts = mock.received_requests().await.unwrap().len();
        let yesterday_spend = squad_store::accounting::daily(&db, &yesterday).unwrap();
        let today_spend = squad_store::accounting::daily(&db, &today).unwrap();
        assert_eq!(
            (today_spend.spent_micros, today_spend.reserved_micros),
            (LIMIT, 0)
        );
        if exhausted_at == "gate" {
            assert_eq!(actual_posts, 0);
            assert_eq!(yesterday_spend.spent_micros, LIMIT);
            assert!(events.iter().any(|event| matches!(event,
                StreamEvent::AttemptFailed { error: squad_agents::openrouter::TransportError::AdmissionRefused { message, .. }, .. }
                    if message.contains("daily limit")
            )), "{events:?}");
        } else {
            assert_eq!(actual_posts, 1, "{events:?}");
            assert_eq!(yesterday_spend.spent_micros, 7);
        }
    }
}

#[tokio::test]
async fn prepared_native_send_checks_the_new_day_at_the_http_gate() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent, TransportError};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    for today_full in [true, false] {
        let (_dir, store, mut db, mut grant) = fixture();
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(429).set_body_json(serde_json::json!({
                "error": {"code": 429}
            })))
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let yesterday = "2026-12-03";
        let today = "2026-12-04";
        let max = 1_000_000;
        let policy = AdmissionPolicy {
            daily_limit_micros: max as u64,
            confirmation_threshold_micros: max as u64,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        let req = request();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            yesterday,
            Some(squad_agents::context::estimate_request(&req)),
            max,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "midnight-send", None).unwrap();
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
        else {
            panic!("yesterday's send must prepare");
        };
        let id = send.start_id().to_string();
        tx.commit().unwrap();

        let busy_day = if today_full { today } else { yesterday };
        db.execute(
            "INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls)
             VALUES (?, ?, 0, 0)
             ON CONFLICT(day) DO UPDATE SET spent_micros=excluded.spent_micros",
            params![busy_day, max],
        )
        .unwrap();
        let owner = AdmissionOwner::new(store, policy).with_billing_day(move || today.into());
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        if today_full {
            assert!(
                events.iter().any(|event| matches!(
                    event,
                    StreamEvent::AttemptFailed {
                        error: TransportError::AdmissionRefused {
                            code: ErrorCode::DAILY_MAX_REACHED,
                            ..
                        },
                        ..
                    }
                )),
                "{events:?}"
            );
        }
        let (day, sent): (String, bool) = db
            .query_row(
                "SELECT day,sent_at IS NOT NULL FROM admission_starts WHERE start_id=?",
                [&id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            (day.as_str(), sent),
            if today_full {
                (yesterday, false)
            } else {
                (today, true)
            }
        );
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            usize::from(!today_full)
        );
        if today_full {
            let new_day = squad_store::accounting::daily(&db, today).unwrap();
            assert_eq!(
                (
                    new_day.spent_micros,
                    new_day.reserved_micros,
                    new_day.unknown_calls
                ),
                (max, 0, 0)
            );
        }
    }
}

#[tokio::test]
async fn native_post_accounting_write_fault_still_reports_typed_unknown() {
    use futures::StreamExt;
    use squad_agents::openrouter::{NativeFailureDisposition, OpenRouterClient, StreamEvent};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    for fault in [
        "BEFORE UPDATE OF provider_request_id ON admission_starts WHEN NEW.provider_request_id IS NOT NULL",
        "BEFORE UPDATE OF state ON admission_starts WHEN OLD.state='sending' AND NEW.state IN ('settled','unknown')",
    ] {
        let (dir, store, mut db, mut grant) = fixture();
        let request = request();
        let day = chrono::Local::now().date_naive().to_string();
        let max = 1_000_000;
        let tx = db.transaction().unwrap();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &day,
            Some(squad_agents::context::estimate_request(&request)),
            max,
        )
        .unwrap();
        let run = RunBudget::open_in(&tx, "native-accounting-fault", Some(max as u64)).unwrap();
        tx.execute_batch(&format!(
            "CREATE TRIGGER test_native_write_failure {fault}
             BEGIN SELECT RAISE(ABORT,'fixture accounting fault'); END;"
        ))
        .unwrap();
        tx.commit().unwrap();

        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string("data: {\"id\":\"sent-once\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000007}}\n\ndata: [DONE]\n\n"))
            .mount(&server).await;
        let owner = AdmissionOwner::new(
            store,
            AdmissionPolicy {
                daily_limit_micros: max as u64,
                confirmation_threshold_micros: max as u64,
                force_review: false,
            },
        );
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
        let sender = owner.native_generation_sender(run);
        let work_id = grant.work.work_id;
        let events = sender
            .stream(client, request, grant, CancellationToken::new(), None)
            .collect::<Vec<_>>()
            .await;
        assert!(events.iter().any(|event| matches!(event, StreamEvent::AttemptFailed {error,..}
            if error.native_failure().is_some_and(|(disposition, _)| disposition == NativeFailureDisposition::OutcomeUnknown))), "{fault}: {events:?}");
        owner.flush_cleanup().unwrap();
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        let exposure: (i64, i64) = db
            .query_row(
                "SELECT COUNT(*),COALESCE(SUM(amount_micros),0) FROM admission_starts
             WHERE sent_at IS NOT NULL AND state IN ('sending','unknown')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(exposure.0, 1);
        assert!(exposure.1 > 0);
        let unstarted: i64 = db.query_row(
            "SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=? AND unresolved=0",
            [work_id.to_string()], |row| row.get(0),
        ).unwrap();
        let daily = squad_store::accounting::daily(&db, &day).unwrap();
        assert_eq!(
            (
                daily.spent_micros,
                daily.reserved_micros,
                daily.unknown_calls
            ),
            (0, exposure.1 + unstarted, 1),
            "{fault}"
        );

        // The interrupted write never authorizes replay. Once the writer can
        // commit again, normal reopen releases the unstarted remainder only.
        db.execute_batch("DROP TRIGGER test_native_write_failure")
            .unwrap();
        drop(sender);
        drop(owner);
        drop(db);
        let reopened = squad_store::Store::open(dir.path().join("squad.db")).unwrap();
        let recovered = crate::router::recovery::recover_on_open(&reopened).unwrap();
        assert!(
            recovered
                .eligible
                .iter()
                .all(|entry| entry.work_id != work_id)
        );
        let day_after = day.clone();
        reopened
            .call(move |db| {
                let daily = squad_store::accounting::daily(db, &day_after)?;
                assert_eq!(
                    (
                        daily.spent_micros,
                        daily.reserved_micros,
                        daily.unknown_calls
                    ),
                    (0, exposure.1, 1)
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn native_final_start_separates_stale_work_and_unreadable_accounting() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent, TransportError};

    for (mutation, expected) in [
        ("late-predecessor-receipt", ErrorCode::STALE_WORK_ATTEMPT),
        (
            "UPDATE work SET status='cancelled',runnable=0,lease_fence=lease_fence+1",
            ErrorCode::STALE_WORK_ATTEMPT,
        ),
        (
            "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.nativeGenerations.1.owner',json('null'))",
            ErrorCode::INTERNAL_ERROR,
        ),
    ] {
        let (_dir, store, mut db, mut grant) = fixture();
        let request = request();
        let day = chrono::Local::now().date_naive().to_string();
        let policy = AdmissionPolicy {
            daily_limit_micros: 1_000_000,
            confirmation_threshold_micros: 1_000_000,
            force_review: false,
        };
        let tx = db.transaction().unwrap();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &day,
            Some(squad_agents::context::estimate_request(&request)),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "typed-final-refusal", None).unwrap();
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, request, &policy, None)
        else {
            panic!("prepared control must admit before the saved state changes");
        };
        let start = send.start_id().to_owned();
        tx.commit().unwrap();
        if mutation == "late-predecessor-receipt" {
            db.execute(
                "UPDATE admission_starts SET attempt_no=2 WHERE start_id=?",
                [&start],
            )
            .unwrap();
            db.execute(
                "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,day,
                    state,prepared_at,sent_at,generation_work_id,generation_attempt,generation_no_charge,
                    settled_cost_micros,attempt_no,outcome_status,outcome_reason)
                 SELECT 'older-429',run_id,job_id,'earlier-physical-scope',fingerprint,amount_micros,day,
                    'settled',prepared_at,prepared_at,generation_work_id,generation_attempt,1,0,1,429,'RateLimited'
                 FROM admission_starts WHERE start_id=?",
                [&start],
            ).unwrap();
            let late = ProviderReceipt::from_usage(
                Some("older-billed-id"),
                &squad_agents::openrouter::Usage {
                    cost: Some(0.000007),
                    ..Default::default()
                },
            )
            .unwrap()
            .unwrap();
            assert!(settle(&mut db, "older-429", &late).unwrap().changed);
            assert_eq!(
                squad_store::accounting::daily(&db, &day)
                    .unwrap()
                    .spent_micros,
                7
            );
        } else {
            db.execute(mutation, []).unwrap();
        }

        let server = wiremock::MockServer::start().await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
        let owner = AdmissionOwner::new(store, policy);
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|event| matches!(event, StreamEvent::AttemptFailed {
            error: TransportError::AdmissionRefused {code, ..}, ..
        } if *code == expected)),
            "{mutation}: {events:?}"
        );
        assert!(server.received_requests().await.unwrap().is_empty());
        assert!(
            db.query_row(
                "SELECT sent_at IS NULL FROM admission_starts WHERE start_id=?",
                [&start],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
        );
        assert_eq!(
            squad_store::accounting::daily(&db, &day)
                .unwrap()
                .unknown_calls,
            0
        );
    }
}

#[tokio::test]
async fn identified_in_band_failures_keep_the_typed_definite_disposition() {
    use futures::StreamExt;
    use squad_agents::openrouter::{
        NativeFailureDisposition, OpenRouterClient, StreamEvent, TransportError,
    };
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    for status in [503, 429] {
        let (_dir, store, mut db, mut grant) = fixture();
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let policy = AdmissionPolicy {
            daily_limit_micros: 1_000_000,
            confirmation_threshold_micros: 1_000_000,
            force_review: false,
        };
        let req = request();
        let tx = db.transaction().unwrap();
        prepare_native_generation_in(
            &tx,
            &mut grant,
            chrono::Utc::now(),
            &day,
            Some(squad_agents::context::estimate_request(&req)),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "identified-error", None).unwrap();
        let NativeSendDecision::Run(send) =
            decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
        else {
            panic!("first send must be funded")
        };
        let start = send.start_id().to_owned();
        let amount = send.quote().upper_bound_micros() as i64;
        tx.commit().unwrap();
        let partial = serde_json::json!({
            "id":"identified-error", "choices":[{"delta":{"content":"Partial answer"}}]
        });
        let embedded = serde_json::json!({"error":{"code":status,"message":"Fixture failure"}});
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "text/event-stream")
                    .set_body_string(format!(
                        "data: {partial}\n\nevent: error\ndata: {embedded}\n\n"
                    )),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
        let owner = AdmissionOwner::new(store, policy);
        let events = send
            .start_provider(&owner, &client, CancellationToken::new())
            .collect::<Vec<_>>()
            .await;
        owner.flush_cleanup().unwrap();
        assert!(events.iter().any(|event| matches!(event,
            StreamEvent::AttemptFailed {error, ..}
                if matches!(error.native_failure(), Some((NativeFailureDisposition::DefiniteFailure,
                    TransportError::Failure {status: Some(code), ..})) if *code == status)
        )), "{events:?}");
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        let wire: (String, String, Option<u16>, i64) = db
            .query_row(
                "SELECT state,provider_request_id,outcome_status,amount_micros
             FROM admission_starts WHERE start_id=?",
                [&start],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();
        assert_eq!(
            wire,
            ("unknown".into(), "identified-error".into(), None, amount)
        );
        assert!(amount > 0);
    }
}
/// Send one funded native generation to a server that answers with the given reply.
async fn one_refused_wire(
    reply: wiremock::ResponseTemplate,
) -> (
    Vec<squad_agents::openrouter::StreamEvent>,
    Connection,
    String,
    usize,
) {
    use futures::StreamExt;
    use squad_agents::openrouter::OpenRouterClient;
    use wiremock::{Mock, MockServer, matchers::method};
    let (_dir, store, mut db, mut grant) = fixture();
    let req = request();
    let input = squad_agents::context::estimate_request(&req);
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    };
    let tx = db.transaction().unwrap();
    prepare_native_generation_in(
        &tx,
        &mut grant,
        chrono::Utc::now(),
        &day,
        Some(input),
        1_000_000,
    )
    .unwrap();
    let mut run = RunBudget::open_in(&tx, "routing-404", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("funded first wire")
    };
    tx.commit().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(reply)
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let events = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        send.start_provider(&owner, &client, tokio_util::sync::CancellationToken::new())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    let posts = server.received_requests().await.unwrap().len();
    // Keep the temp dir alive through the caller by leaking it into the connection path.
    std::mem::forget(_dir);
    (events, db, day, posts)
}
fn routing_404() -> wiremock::ResponseTemplate {
    wiremock::ResponseTemplate::new(404).set_body_json(serde_json::json!({"error":{
        "code":404,
        "message":"No endpoints found that can handle the requested parameters. To learn more about provider routing, visit: https://openrouter.ai/docs/provider-routing"}}))
}
#[tokio::test]
async fn a_404_routing_refusal_settles_at_zero_without_a_resend_or_unknown_cost() {
    let (events, db, day, posts) = one_refused_wire(routing_404()).await;
    assert_eq!(posts, 1, "a routing refusal is not resent: {events:?}");
    assert!(
        events.iter().any(|e| matches!(
            e,
            squad_agents::openrouter::StreamEvent::AttemptFailed { .. }
        )),
        "{events:?}"
    );
    let (state, cost, estimated, status): (String, Option<i64>, bool, Option<i64>) = db
        .query_row(
            "SELECT state,settled_cost_micros,estimated,outcome_status FROM admission_starts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (state.as_str(), cost, estimated, status),
        ("settled", Some(0), false, Some(404))
    );
    let unresolved: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(unresolved),0) FROM attempts",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unresolved, 0);
    let daily = squad_store::accounting::daily(&db, &day).unwrap();
    assert_eq!((daily.unknown_calls, daily.spent_micros), (0, 0));
}
#[tokio::test]
async fn a_404_that_carries_a_generation_id_or_usage_keeps_its_evidence() {
    let message = "No endpoints found that can handle the requested parameters.";
    // Provider evidence keeps today's handling: an identified or priced 404 is
    // never turned into a free refusal.
    for (body, state, cost) in [
        (
            serde_json::json!({"error":{"code":404,"message":message,"metadata":{"generation_id":"gen-real"}}}),
            "unknown",
            None,
        ),
        (
            serde_json::json!({"id":"gen-real","error":{"code":404,"message":message}}),
            "unknown",
            None,
        ),
        (
            serde_json::json!({"error":{"code":404,"message":message},"usage":{"cost":0.01}}),
            "settled",
            Some(10_000),
        ),
    ] {
        let reply = wiremock::ResponseTemplate::new(404).set_body_json(body.clone());
        let (_events, db, _day, posts) = one_refused_wire(reply).await;
        assert_eq!(posts, 1);
        let saved: (String, Option<i64>) = db
            .query_row(
                "SELECT state,settled_cost_micros FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(saved, (state.to_owned(), cost), "{body}");
    }
}
