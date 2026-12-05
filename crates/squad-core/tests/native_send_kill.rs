//! Kill the real owned SQLite writer between each native-send durable write.
use futures::StreamExt;
use rusqlite::{
    Connection, OptionalExtension, TransactionBehavior,
    trace::{TraceEvent, TraceEventCodes},
};
use serde_json::{Value, json};
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient};
use squad_core::admission::*;
use squad_protocol::*;
use squad_store::{Store, accounting};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const DB_ENV: &str = "SQUAD_NATIVE_SEND_KILL_DB";

fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1_000_000,
        confirmation_threshold_micros: 1_000_000,
        force_review: false,
    }
}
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

fn fixture(path: &Path) -> (Store, ExecutionGrant) {
    let store = Store::open(path).unwrap();
    let id = EventId::new();
    store
        .commit(
            id,
            "native-kill-fixture".into(),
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
                                text: Text::new("@native one exact generation").unwrap(),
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
    let grant = store.call(move |db| {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('fixture/native',65536,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]','2026-12-04T00:00:00Z')", [])?;
        let source = squad_store::events::by_id(db, id)?.unwrap();
        let context = ContextId("native".into());
        let projection = squad_store::history::attributed(&source, context.clone(), "native-kill", HistoryRole::User, None, "one exact generation".into())?;
        let boundary = squad_store::history::project(db, &projection)?.unwrap();
        let nick: MemberNick = "native".parse().unwrap();
        let work = Work { work_id: WorkId::new(), message_id: MessageId::new(), in_reply_to_message_id: Some(id.to_string().parse().unwrap()), kind: WorkKind::Reply, target: Target::Member(nick.clone()), context_id: context, trigger_event_id: id, history_through: boundary, attempt: 1, debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None, max_output_tokens: Some(16), contest_id: None, step_id: None };
        let binding = ExecutorBinding { model: Text::diagnostic("fixture/native"), effort: ReasoningEffort::Low };
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        squad_store::work::insert(&tx, &work, &binding, None)?;
        let grant = squad_store::leases::claim(&tx, work.work_id, &ExecutorKey::Member(nick), chrono::Utc::now(), None)?.unwrap();
        tx.commit()?;
        Ok(grant)
    }).unwrap();
    (store, grant)
}

fn prepare(store: &Store, grant: ExecutionGrant) -> ExecutionGrant {
    store
        .call(move |db| {
            let mut grant = grant;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let day = chrono::Local::now().format("%Y-%m-%d").to_string();
            let input = squad_agents::context::estimate_request(&request());
            prepare_native_generation_in(
                &tx,
                &mut grant,
                chrono::Utc::now(),
                &day,
                Some(input),
                1_000_000,
            )?;
            tx.commit()?;
            Ok(grant)
        })
        .unwrap()
}
fn admit(store: &Store, grant: ExecutionGrant) -> NativeSendGrant {
    admit_with(store, grant, policy(), None)
}
fn admit_with(
    store: &Store,
    grant: ExecutionGrant,
    policy: AdmissionPolicy,
    approval: Option<ApprovalToken>,
) -> NativeSendGrant {
    store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
            let decision =
                decide_native_send_in(&tx, &mut run, &grant, request(), &policy, approval);
            let NativeSendDecision::Run(send) = decision else {
                panic!("native admission: {decision:?}")
            };
            tx.commit()?;
            Ok(send)
        })
        .unwrap()
}

fn approve(store: &Store, grant: ExecutionGrant) -> ApprovalToken {
    let review = create_review(store, grant);
    store
        .call(move |db| Ok(review.accept(db).unwrap()))
        .unwrap()
}

fn create_review(store: &Store, grant: ExecutionGrant) -> ReviewQuote {
    store
        .call(move |db| {
            let mut policy = policy();
            policy.confirmation_threshold_micros = 0;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
            let decision = decide_native_send_in(&tx, &mut run, &grant, request(), &policy, None);
            let NativeSendDecision::NeedsApproval { review, .. } = decision else {
                panic!("native admission should require approval: {decision:?}")
            };
            tx.commit()?;
            Ok(review)
        })
        .unwrap()
}

const SAVED_PROVIDER_ID: &str = "native-kill-receipt";

/// Start an offline SSE request and stop polling immediately after its ID
/// reaches the ledger. The caller owns the stream through the targeted writer
/// transaction so its Drop cannot erase the precondition under test.
async fn start_until_id(
    store: &Store,
    send: NativeSendGrant,
) -> (
    AdmissionOwner,
    squad_agents::openrouter::EventStream,
    wiremock::MockServer,
) {
    use squad_agents::openrouter::StreamEvent;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(format!(
                    "data: {}\n\n",
                    json!({"id": SAVED_PROVIDER_ID, "choices":[{"delta":{"content":"partial"}}]})
                )),
        )
        .mount(&server)
        .await;
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut stream = send.start_provider(&owner, &client, CancellationToken::new());
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match stream
                .next()
                .await
                .expect("stream ended before provider metadata")
            {
                StreamEvent::Metadata {
                    generation_id: Some(id),
                    ..
                } => {
                    assert_eq!(id, SAVED_PROVIDER_ID);
                    break;
                }
                StreamEvent::AttemptFailed { error, .. } => panic!("mock start failed: {error:?}"),
                _ => {}
            }
        }
    })
    .await
    .unwrap();
    (owner, stream, server)
}

fn age_prepared_wire(store: &Store, start: String) {
    store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let (day, amount): (String, i64) = tx.query_row(
                "SELECT day,amount_micros FROM admission_starts WHERE start_id=? AND state='prepared'",
                [&start],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let old_day = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
                .unwrap()
                .pred_opt()
                .unwrap()
                .to_string();
            accounting::release_daily(&tx, &day, amount)?;
            tx.execute("INSERT INTO spend_daily VALUES (?,0,?,0)", rusqlite::params![old_day, amount])?;
            tx.execute("UPDATE admission_starts SET day=? WHERE start_id=?", rusqlite::params![old_day,start])?;
            tx.commit()?;
            Ok(())
        })
        .unwrap();
}

#[derive(Default)]
struct TraceState {
    transactions: Vec<Vec<String>>,
    current: Option<usize>,
    writes: usize,
}
fn install_trace(store: &Store, path: &Path) {
    let inventory = path.with_extension("trace.json");
    let target = std::env::var("SQUAD_NATIVE_KILL_TX")
        .ok()
        .map(|s| s.parse::<usize>().unwrap());
    let boundary = std::env::var("SQUAD_NATIVE_KILL_BOUNDARY").unwrap_or_default();
    let deadline_gate = std::env::var("SQUAD_NATIVE_KILL_OP").as_deref() == Ok("deadline_gate");
    let state = Arc::new(Mutex::new(TraceState::default()));
    store
        .call(move |db| {
            db.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT | TraceEventCodes::SQLITE_TRACE_PROFILE,
                Some(move |event: TraceEvent<'_>| {
                    let (sql, profile) = match event {
                        TraceEvent::Stmt(_, sql) => (sql.to_string(), false),
                        TraceEvent::Profile(statement, _) => (statement.sql().into_owned(), true),
                        _ => return,
                    };
                    let sql = sql.trim();
                    let mut state = state.lock().unwrap();
                    if !profile && sql.to_ascii_uppercase().starts_with("BEGIN") {
                        let index = state.transactions.len();
                        state.transactions.push(Vec::new());
                        state.current = Some(index);
                        state.writes = 0;
                    }
                    let Some(index) = state.current else {
                        return;
                    };
                    let commit = sql.eq_ignore_ascii_case("COMMIT");
                    if !profile {
                        let upper = sql.to_ascii_uppercase();
                        let write = ["INSERT ", "UPDATE ", "DELETE ", "REPLACE "]
                            .iter()
                            .any(|p| upper.starts_with(p));
                        if write {
                            state.writes += 1;
                            state.transactions[index].push(sql.to_owned());
                            if target == Some(index)
                                && boundary == format!("write:{}", state.writes)
                            {
                                std::process::exit(73);
                            }
                        }
                        if commit && target == Some(index) && boundary == "before_commit" {
                            std::process::exit(73);
                        }
                    }
                    if profile && commit {
                        std::fs::write(
                            &inventory,
                            serde_json::to_vec(&state.transactions).unwrap(),
                        )
                        .unwrap();
                        if target == Some(index) && boundary == "after_commit" {
                            std::process::exit(73);
                        }
                        if deadline_gate
                            && state.transactions[index].iter().any(|sql| {
                                sql.contains("UPDATE admission_starts SET state='sending'")
                            })
                        {
                            std::thread::sleep(Duration::from_millis(800));
                        }
                        state.current = None;
                    }
                }),
            )?;
            Ok(())
        })
        .unwrap();
}

const OLDER_PROVIDER_ID: &str = "native-kill-corrected-older";
const SUCCESS_COST_MICROS: i64 = 7;
const OLDER_COST_MICROS: i64 = 13;

#[derive(Clone, Copy)]
enum WireResponse {
    Unavailable,
    IdThenEof,
    ZeroRejection,
    Success,
}
impl WireResponse {
    fn response(self) -> wiremock::ResponseTemplate {
        use wiremock::ResponseTemplate;
        match self {
            Self::Unavailable => ResponseTemplate::new(503).insert_header("retry-after", "30"),
            Self::IdThenEof => ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(format!(
                    "data: {}\n\n",
                    json!({"id":SAVED_PROVIDER_ID,"choices":[{"delta":{"content":"partial"},"finish_reason":null}]})
                )),
            Self::ZeroRejection => ResponseTemplate::new(429)
                .insert_header("retry-after", "0")
                .set_body_json(json!({"error":{"code":429,"message":"rate limited"}})),
            Self::Success => ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string(format!(
                    "data: {}\n\ndata: [DONE]\n\n",
                    json!({
                        "id":SAVED_PROVIDER_ID,
                        "choices":[{"delta":{"content":"done"},"finish_reason":"stop"}],
                        "usage":{"prompt_tokens":18,"completion_tokens":1,"cost":0.000007},
                    })
                )),
        }
    }
}

async fn run_wire_script(store: &Store, send: NativeSendGrant, script: Vec<WireResponse>) {
    use squad_agents::openrouter::StreamEvent;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use wiremock::{Mock, MockServer, matchers::method};
    let server = MockServer::start().await;
    let seen = Arc::new(AtomicUsize::new(0));
    let calls = seen.clone();
    let expected = script.len();
    let complete = matches!(script.last(), Some(WireResponse::Success));
    Mock::given(method("POST"))
        .respond_with(move |_: &wiremock::Request| {
            script[calls.fetch_add(1, Ordering::SeqCst)].response()
        })
        .mount(&server)
        .await;
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client =
        OpenRouterClient::new(&format!("{}/row22/api/v1/", server.uri()), "fixture-key").unwrap();
    let stream = send.start_provider(&owner, &client, CancellationToken::new());
    let events = tokio::time::timeout(Duration::from_secs(10), stream.collect::<Vec<_>>())
        .await
        .unwrap();
    owner.flush_cleanup().unwrap();
    assert_eq!(seen.load(Ordering::SeqCst), expected, "{events:?}");
    assert_eq!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::Complete { .. })),
        complete,
        "{events:?}"
    );
}

fn account_receipt(store: &Store, grant: &ExecutionGrant, outcome: UsageOutcome) {
    let now = chrono::Utc::now();
    let usage = UsageRecord {
        provider_metadata: Default::default(),
        work_id: grant.work.work_id,
        attempt: grant.work.attempt,
        target: grant.work.target.clone(),
        context_id: grant.work.context_id.clone(),
        provider_request_id: Some(SAVED_PROVIDER_ID.into()),
        model: grant.binding.model.clone(),
        started_at: now,
        ended_at: Some(now),
        outcome,
        usage: Some(Usage {
            input_tokens: 18,
            output_tokens: 1,
            cost_usd: Some(SUCCESS_COST_MICROS as f64 / 1e6),
        }),
        estimated_cost_usd: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
        response_model: None,
        day: chrono::Local::now().format("%Y-%m-%d").to_string(),
    };
    let outcome = squad_core::router::executor::account(
        store,
        grant.owner.clone(),
        grant.epoch,
        usage,
        1_000_000,
    )
    .unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{:?}",
        outcome.result
    );
}

fn commit_result(store: &Store, grant: ExecutionGrant) {
    let Target::Member(nick) = grant.work.target.clone() else {
        panic!("fixture member");
    };
    let bindings = std::collections::BTreeMap::from([(nick.to_string(), grant.binding.clone())]);
    let mut router =
        squad_core::router::Router::new(store.clone(), vec![nick], bindings, 1_000_000).unwrap();
    let output = EnvelopePayload::AgentReply(Completion {
        completed: CompletedGeneration {
            generation: GenerationIdentity {
                message_id: grant.work.message_id,
                work_id: grant.work.work_id,
                trigger_event_id: grant.work.trigger_event_id,
                attempt: grant.work.attempt,
            },
            model: grant.binding.model,
            finish_reason: FinishReason::Stop,
            usage: Some(Usage {
                input_tokens: 999,
                output_tokens: 999,
                cost_usd: Some(0.75),
            }),
        },
        in_reply_to_message_id: grant.work.in_reply_to_message_id.unwrap(),
        content: "native result observed".into(),
    });
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Result {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                output,
            })),
            Some(grant.owner),
        )
        .unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{:?}",
        outcome.result
    );
}

fn apply_older_receipt(store: &Store, id: String) {
    store
        .call(move |db| {
            let receipt = ProviderReceipt::from_usage(
                Some(OLDER_PROVIDER_ID),
                &squad_agents::openrouter::Usage {
                    cost: Some(OLDER_COST_MICROS as f64 / 1e6),
                    ..Default::default()
                },
            )
            .unwrap()
            .unwrap();
            assert!(settle(db, &id, &receipt).unwrap().changed);
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn native_send_writer_kill_child() {
    let Some(path) = std::env::var_os(DB_ENV) else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let operation = std::env::var("SQUAD_NATIVE_KILL_OP").unwrap();
    let (store, mut grant) = fixture(&path);
    if operation == "mapped_claim" {
        let work = grant.work.work_id;
        let owner = grant.owner;
        store.call(move |db| {
            let contest = ContestId::new();
            let receipt = EventId::new();
            let mapping = json!({"fixture/native:free":"fixture/native"});
            db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'tournament',1,1,'{}',1)",[contest.to_string()])?;
            db.execute("INSERT INTO contest_private_maps VALUES (?,'quota.paid',?)",rusqlite::params![contest.to_string(),mapping.to_string()])?;
            db.execute("INSERT INTO contest_private_maps VALUES (?,?,?)",rusqlite::params![contest.to_string(),format!("quota.paid.quote:{receipt}"),
                json!({"quoteId":receipt,"contestId":contest,"epoch":1,"mapping":mapping,"amountMicros":1000,"unitMicros":250,"used":true}).to_string()])?;
            db.execute("UPDATE work SET status='queued',attempt=0,lease_until=NULL,lease_owner=NULL,contest_id=?,
                scheduling_meta=json_set(scheduling_meta,'$.work.contestId',?,'$.binding.model','fixture/native:free','$.selectedPriceClass','free') WHERE work_id=?",
                rusqlite::params![contest.to_string(),contest.to_string(),work.to_string()])?;
            Ok(())
        }).unwrap();
        install_trace(&store, &path);
        store
            .call(move |db| {
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let grant =
                    squad_store::leases::claim(&tx, work, &owner, chrono::Utc::now(), None)?
                        .unwrap();
                assert_eq!(grant.binding.model.as_str(), "fixture/native");
                tx.commit()?;
                Ok(())
            })
            .unwrap();
        assert!(std::env::var("SQUAD_NATIVE_KILL_TX").is_err());
        return;
    }
    let mut send = None;
    if operation != "prepare" {
        grant = prepare(&store, grant);
    }
    if operation == "deadline_gate" {
        grant.deadline = Some(chrono::Utc::now() + chrono::Duration::milliseconds(500));
    }
    if !matches!(
        operation.as_str(),
        "prepare" | "admit" | "admit_approved" | "review_save" | "review_accept"
    ) {
        send = Some(admit(&store, grant.clone()));
    }
    std::fs::write(
        path.with_extension("grant.json"),
        serde_json::to_vec(&grant).unwrap(),
    )
    .unwrap();
    let approval = if operation == "admit_approved" {
        Some(approve(&store, grant.clone()))
    } else {
        None
    };
    if operation == "send_rollover" {
        age_prepared_wire(&store, send.as_ref().unwrap().start_id().to_owned());
    }
    let live = if matches!(
        operation.as_str(),
        "mark_unknown" | "restore_sending" | "finalize_estimate"
    ) {
        let grant = send.take().unwrap();
        let id = grant.start_id().to_owned();
        let (owner, stream, server) = start_until_id(&store, grant).await;
        if operation == "finalize_estimate" {
            let id = id.clone();
            store
                .call(move |db| {
                    mark_unknown(db, &id, None).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        Some((id, owner, stream, server))
    } else {
        None
    };
    let pending_review =
        (operation == "review_accept").then(|| create_review(&store, grant.clone()));
    if operation == "fourth_zero_recover" {
        run_wire_script(
            &store,
            send.take().unwrap(),
            vec![
                WireResponse::ZeroRejection,
                WireResponse::ZeroRejection,
                WireResponse::ZeroRejection,
                WireResponse::ZeroRejection,
            ],
        )
        .await;
    }
    let older = match operation.as_str() {
        "account_delayed" => {
            run_wire_script(&store, send.take().unwrap(), vec![WireResponse::IdThenEof]).await;
            None
        }
        "account_recorded" | "result" => {
            run_wire_script(&store, send.take().unwrap(), vec![WireResponse::Success]).await;
            if operation == "result" {
                account_receipt(&store, &grant, UsageOutcome::Completed);
            }
            None
        }
        "older_correction" => {
            let first = send.take().unwrap();
            let id = first.start_id().to_owned();
            run_wire_script(
                &store,
                first,
                vec![WireResponse::ZeroRejection, WireResponse::Success],
            )
            .await;
            account_receipt(&store, &grant, UsageOutcome::Completed);
            Some(id)
        }
        _ => None,
    };
    install_trace(&store, &path);
    match operation.as_str() {
        "prepare" => {
            prepare(&store, grant);
        }
        "fourth_zero_recover" => {
            store
                .call(|db| {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    squad_store::leases::recover(&tx, true, chrono::Utc::now())?;
                    tx.commit()?;
                    Ok(())
                })
                .unwrap();
        }
        "review_save" => {
            create_review(&store, grant);
        }
        "review_accept" => {
            store
                .call(move |db| {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    pending_review.unwrap().accept(&tx).unwrap();
                    tx.commit()?;
                    Ok(())
                })
                .unwrap();
        }
        "admit" => {
            drop(admit(&store, grant));
        }
        "admit_approved" => {
            let mut policy = policy();
            policy.confirmation_threshold_micros = 0;
            drop(admit_with(&store, grant, policy, approval));
        }
        "mark_unknown" | "restore_sending" | "finalize_estimate" => {
            let (id, owner, stream, _server) = live.unwrap();
            store
                .call(move |db| {
                    match operation.as_str() {
                        "mark_unknown" => mark_unknown(db, &id, None).unwrap(),
                        "restore_sending" => {
                            let unknown = restore_admission(db).unwrap();
                            assert_eq!(unknown.len(), 1);
                            assert_eq!(unknown[0].start_id, id);
                        }
                        "finalize_estimate" => {
                            let finalized = finalize_unknown(
                                db,
                                &id,
                                chrono::Utc::now().timestamp(),
                                EstimateDecision::CountReservedEstimate,
                            )
                            .unwrap();
                            assert!(finalized.changed && finalized.estimated);
                        }
                        _ => unreachable!(),
                    }
                    Ok(())
                })
                .unwrap();
            // Keep transport parked until the selected writer has committed.
            // The trace identifies that transaction ahead of Drop cleanup.
            drop(stream);
            owner.flush_cleanup().unwrap();
        }
        "terminal_503" => {
            run_wire_script(&store, send.unwrap(), vec![WireResponse::Unavailable]).await;
        }
        "terminal_id_eof" => {
            run_wire_script(&store, send.unwrap(), vec![WireResponse::IdThenEof]).await;
        }
        "later_zero" => {
            run_wire_script(
                &store,
                send.unwrap(),
                vec![
                    WireResponse::ZeroRejection,
                    WireResponse::ZeroRejection,
                    WireResponse::Success,
                ],
            )
            .await;
        }
        "older_correction" => apply_older_receipt(&store, older.unwrap()),
        "account_delayed" => account_receipt(&store, &grant, UsageOutcome::Failed),
        "account_recorded" => account_receipt(&store, &grant, UsageOutcome::Completed),
        "result" => commit_result(&store, grant),
        "abandon" => {
            let id = send.unwrap().start_id().to_owned();
            store
                .call(move |db| {
                    abandon_prepared(db, &id).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        "restore" => {
            store
                .call(|db| {
                    restore_admission(db).unwrap();
                    Ok(())
                })
                .unwrap();
        }
        "send" | "send_rollover" | "deadline_gate" | "id" | "zero" | "receipt" => {
            use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
            let server = MockServer::start().await;
            let response = if operation == "zero" {
                ResponseTemplate::new(429).insert_header("retry-after", "0").set_body_json(json!({"error":{"code":429,"message":"Rate limit exceeded","metadata":{"limit_source":"upstream_provider_shared_pool"}}}))
            } else {
                ResponseTemplate::new(200).insert_header("content-type", "text/event-stream").set_body_string("data: {\"id\":\"native-kill-receipt\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000007}}\n\ndata: [DONE]\n\n")
            };
            Mock::given(method("POST"))
                .respond_with(response)
                .mount(&server)
                .await;
            let owner = AdmissionOwner::new(store.clone(), policy());
            let client =
                OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
            let stream = send
                .unwrap()
                .start_provider(&owner, &client, CancellationToken::new());
            tokio::time::timeout(Duration::from_secs(10), stream.collect::<Vec<_>>())
                .await
                .unwrap();
            owner.flush_cleanup().unwrap();
            if operation == "deadline_gate" {
                assert!(server.received_requests().await.unwrap().is_empty());
                let db = Connection::open(&path).unwrap();
                let state: String = db
                    .query_row("SELECT state FROM admission_starts", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(state, "abandoned");
            }
        }
        _ => panic!("unknown operation {operation}"),
    }
    store
        .call(|db| {
            db.trace_v2(TraceEventCodes::empty(), None::<fn(TraceEvent<'_>)>)?;
            Ok(())
        })
        .unwrap();
    store.close();
    assert!(
        std::env::var("SQUAD_NATIVE_KILL_TX").is_err(),
        "requested SQL boundary was not reached"
    );
}

fn launch(path: &Path, operation: &str, target: Option<(usize, &str)>) -> std::process::Output {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "native_send_writer_kill_child", "--nocapture"])
        .env(DB_ENV, path)
        .env("SQUAD_NATIVE_KILL_OP", operation);
    if let Some((transaction, boundary)) = target {
        cmd.env("SQUAD_NATIVE_KILL_TX", transaction.to_string())
            .env("SQUAD_NATIVE_KILL_BOUNDARY", boundary);
    }
    cmd.output().unwrap()
}
fn select_transaction(operation: &str, transactions: &[Vec<String>]) -> usize {
    let needle = match operation {
        "prepare" => "INSERT INTO attempts(",
        "admit" => "INSERT INTO admission_jobs(",
        "admit_approved" => "UPDATE admission_approvals SET consumed=1",
        "send" | "send_rollover" => "UPDATE admission_starts SET state='sending'",
        "id" => "UPDATE admission_starts SET provider_request_id=",
        "mark_unknown" | "restore_sending" => "UPDATE admission_starts SET state='unknown'",
        "finalize_estimate" => "UPDATE admission_starts SET state='settled'",
        "zero" | "later_zero" => "UPDATE admission_starts SET outcome_status=",
        "terminal_503" | "terminal_id_eof" => "UPDATE admission_starts SET state='unknown'",
        "receipt" | "older_correction" => "receipt_fingerprint=COALESCE",
        "account_delayed" | "account_recorded" => {
            "UPDATE attempts SET outcome=?,ended_at=?,usage_json=COALESCE"
        }
        "result" => "UPDATE work SET status=?1,runnable=0",
        "abandon" | "restore" => "state='abandoned'",
        _ => unreachable!(),
    };
    transactions
        .iter()
        .enumerate()
        .filter(|(_, statements)| statements.iter().any(|sql| sql.contains(needle)))
        .nth(usize::from(operation == "later_zero"))
        .map(|(index, _)| index)
        .unwrap_or_else(|| panic!("{operation}: no target SQL {needle:?} in {transactions:?}"))
}
fn snapshot(db: &Connection) -> Value {
    let mut tables = serde_json::Map::new();
    for table in [
        "spend_daily",
        "admission_runs",
        "admission_jobs",
        "admission_starts",
        "attempts",
        "reservations",
        "work",
    ] {
        let mut query = db
            .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
            .unwrap();
        let columns = query.column_count();
        let rows = query
            .query_map([], |row| {
                Ok((0..columns)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect::<Vec<_>>())
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        tables.insert(table.into(), json!(rows));
    }
    Value::Object(tables)
}

fn assert_hold_invariant(db: &Connection) {
    followup::assert_reservations_match(db);
}

fn verify_terminal_boundaries(db: &Connection, operation: &str, committed: bool) {
    #[allow(clippy::type_complexity)]
    let read_physical = |ordinal| -> (String, Option<String>, Option<i64>, i64, bool) {
        db.query_row(
            "SELECT state,provider_request_id,settled_cost_micros,amount_micros,generation_no_charge
             FROM admission_starts WHERE attempt_no=?",
            [ordinal],
            |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
        ).unwrap()
    };
    let logical = || -> (String, Option<String>, Option<i64>, bool) {
        db.query_row(
            "SELECT outcome,provider_request_id,reported_cost_micros,unresolved FROM attempts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap()
    };
    let daily = || -> (i64, i64, i64) {
        db.query_row(
            "SELECT SUM(spent_micros),SUM(reserved_micros),SUM(unknown_calls) FROM spend_daily",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    };
    let debit = || {
        db.query_row("SELECT debited_micros FROM admission_runs", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap()
    };
    match operation {
        "terminal_503" | "terminal_id_eof" => {
            let (state, id, cost, bound, no_charge) = read_physical(1);
            assert_eq!(state, if committed { "unknown" } else { "sending" });
            assert_eq!(
                id.as_deref(),
                (operation == "terminal_id_eof").then_some(SAVED_PROVIDER_ID)
            );
            assert_eq!((cost, no_charge), (None, false));
            let (outcome, _, recorded, unresolved) = logical();
            assert_eq!(
                outcome,
                if committed && operation == "terminal_id_eof" {
                    "failed"
                } else {
                    "unknown"
                }
            );
            assert_eq!((recorded, unresolved), (None, true));
            if committed {
                let failure: String = db.query_row(
                    r#"SELECT json_extract(scheduling_meta,'$.nativeGenerations."1".failureOutcome') FROM work"#,
                    [], |r| r.get(0),
                ).unwrap();
                assert_eq!(
                    failure,
                    if operation == "terminal_503" {
                        "unconfirmed"
                    } else {
                        "definite"
                    }
                );
            }
            if operation == "terminal_503" {
                let pacing: Option<i64> = db.query_row(
                    r#"SELECT json_extract(scheduling_meta,'$.nativeRetryNotBeforeMs."1"') FROM work"#,
                    [], |r| r.get(0),
                ).unwrap();
                assert!(pacing.is_none());
            }
            assert!(daily().1 >= bound);
            assert_eq!((daily().0, daily().2, debit()), (0, 1, bound));
        }
        "later_zero" => {
            let first = read_physical(1);
            let (state, id, cost, bound, no_charge) = read_physical(2);
            assert_eq!(
                (first.0.as_str(), first.2, first.4),
                ("settled", Some(0), true)
            );
            assert_eq!(
                (state.as_str(), id, cost, no_charge),
                (
                    if committed { "settled" } else { "sending" },
                    None,
                    committed.then_some(0),
                    committed
                )
            );
            let (source,): (i64,) = db
                .query_row(
                    "SELECT amount_micros FROM reservations WHERE attempt=1",
                    [],
                    |r| Ok((r.get(0)?,)),
                )
                .unwrap();
            // The second terminal transaction moves its whole bound back to
            // the source row. The unpaid quote and unused follow-up stay held.
            assert_eq!(
                (daily().0, daily().2, debit()),
                (0, i64::from(!committed), if committed { 0 } else { bound })
            );
            if committed {
                assert!(source >= bound);
            }
            assert_eq!(logical().3, !committed);
        }
        "older_correction" => {
            let first = read_physical(1);
            let second = read_physical(2);
            let expected = SUCCESS_COST_MICROS + if committed { OLDER_COST_MICROS } else { 0 };
            assert_eq!(
                (first.0.as_str(), first.1.as_deref(), first.2, first.4),
                (
                    "settled",
                    committed.then_some(OLDER_PROVIDER_ID),
                    Some(if committed { OLDER_COST_MICROS } else { 0 }),
                    !committed
                )
            );
            assert_eq!(
                (second.0.as_str(), second.1.as_deref(), second.2, second.4),
                (
                    "settled",
                    Some(SAVED_PROVIDER_ID),
                    Some(SUCCESS_COST_MICROS),
                    false
                )
            );
            let (outcome, id, cost, unresolved) = logical();
            assert_eq!(
                (outcome.as_str(), id.as_deref(), cost, unresolved),
                ("completed", Some(SAVED_PROVIDER_ID), Some(expected), false)
            );
            assert_eq!((daily().0, daily().2, debit()), (expected, 0, expected));
        }
        "account_delayed" | "account_recorded" | "result" => {
            let prior_receipt = operation != "account_delayed";
            let already_accounted = operation == "result";
            let phys_settled = prior_receipt || committed;
            let expected_cost = phys_settled.then_some(SUCCESS_COST_MICROS);
            let (state, id, cost, bound, no_charge) = read_physical(1);
            assert_eq!(
                (state.as_str(), id.as_deref(), cost, no_charge),
                (
                    if phys_settled { "settled" } else { "unknown" },
                    Some(SAVED_PROVIDER_ID),
                    expected_cost,
                    false
                )
            );
            let (outcome, logical_id, logical_cost, unresolved) = logical();
            let expected_outcome = if operation == "account_delayed" {
                "failed"
            } else if already_accounted || committed {
                "completed"
            } else {
                // The real send guard commits billing, then the worker
                // publishes the durable completion through Account.
                "unknown"
            };
            assert_eq!(
                (
                    outcome.as_str(),
                    logical_id.as_deref(),
                    logical_cost,
                    unresolved
                ),
                (
                    expected_outcome,
                    Some(SAVED_PROVIDER_ID),
                    expected_cost,
                    !phys_settled
                )
            );
            assert_eq!(
                (daily().0, daily().2, debit()),
                (
                    expected_cost.unwrap_or(0),
                    i64::from(!phys_settled),
                    expected_cost.unwrap_or(bound)
                )
            );
            let usage_event_count: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='usage.record'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            let reply_event_count: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='message.final'",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            let status: String = db
                .query_row("SELECT status FROM work", [], |r| r.get(0))
                .unwrap();
            assert_eq!(
                usage_event_count,
                i64::from(already_accounted) + i64::from(committed)
            );
            assert_eq!(reply_event_count, i64::from(already_accounted && committed));
            assert_eq!(
                status,
                if already_accounted && committed {
                    "completed"
                } else {
                    "running"
                }
            );
            if usage_event_count > 0 {
                let usage: f64 = db.query_row(
                    "SELECT json_extract(payload,'$.usage.costUsd') FROM events WHERE kind='usage.record' ORDER BY seq DESC LIMIT 1",
                    [], |r| r.get(0),
                ).unwrap();
                assert_eq!(
                    accounting::reported_micros(usage).unwrap(),
                    SUCCESS_COST_MICROS
                );
            }
        }
        _ => {}
    }
}

fn verify_recovery(path: &Path, operation: &str, boundary: &str) {
    let mut db = Connection::open(path).unwrap();
    assert_eq!(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    let attempts: i64 = db
        .query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
        .unwrap();
    assert!(
        attempts <= 1,
        "{operation}/{boundary}: physical sends cannot create another logical generation"
    );
    let before_rows: i64 = db
        .query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_hold_invariant(&db);
    let after_commit = boundary == "after_commit";
    verify_terminal_boundaries(&db, operation, after_commit);
    let exact_wire = if matches!(
        operation,
        "send_rollover" | "id" | "mark_unknown" | "restore_sending" | "finalize_estimate"
    ) {
        let wire: (String, String, i64, Option<String>, Option<i64>, bool) = db.query_row(
            "SELECT state,day,amount_micros,provider_request_id,settled_cost_micros,estimated FROM admission_starts",
            [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)),
        ).unwrap();
        let (state, day, amount, id, cost, estimated) = &wire;
        assert_eq!(
            db.query_row("SELECT debited_micros FROM admission_runs", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            *amount,
            "{operation}/{boundary}: one counted amount before recovery"
        );
        match operation {
            "send_rollover" => {
                let today = chrono::Local::now().date_naive();
                let yesterday = today.pred_opt().unwrap().to_string();
                assert_eq!(
                    day,
                    &if after_commit {
                        today.to_string()
                    } else {
                        yesterday.clone()
                    }
                );
                assert_eq!(state, if after_commit { "sending" } else { "prepared" });
                let old = accounting::daily(&db, &yesterday).unwrap();
                assert_eq!(
                    (old.spent_micros, old.reserved_micros, old.unknown_calls),
                    (0, if after_commit { 0 } else { *amount }, 0)
                );
                let current = accounting::daily(&db, &today.to_string()).unwrap();
                assert_eq!(current.unknown_calls, u32::from(after_commit));
            }
            "id" => {
                assert_eq!(state, "sending");
                assert_eq!(id.as_deref(), after_commit.then_some(SAVED_PROVIDER_ID));
            }
            "mark_unknown" | "restore_sending" => {
                assert_eq!(state, if after_commit { "unknown" } else { "sending" });
                assert_eq!(id.as_deref(), Some(SAVED_PROVIDER_ID));
            }
            "finalize_estimate" => {
                assert_eq!(state, if after_commit { "settled" } else { "unknown" });
                assert_eq!(id.as_deref(), Some(SAVED_PROVIDER_ID));
                assert_eq!(*cost, after_commit.then_some(*amount));
                assert_eq!(*estimated, after_commit);
            }
            _ => unreachable!(),
        }
        Some(wire)
    } else {
        None
    };
    let check_approval = |db: &Connection| {
        if operation == "admit_approved" {
            let (accepted, consumed, quote): (bool, bool, i64) = db
                .query_row(
                    "SELECT accepted,consumed,quote_micros FROM admission_approvals",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .unwrap();
            assert_eq!((accepted, consumed), (true, after_commit));
            assert_eq!(before_rows, i64::from(after_commit));
            if after_commit {
                let matches: i64 = db
                    .query_row(
                        "SELECT COUNT(*) FROM admission_starts s JOIN admission_approvals a
                       ON s.run_id=a.run_id AND s.job_id=a.job_id AND s.fingerprint=a.fingerprint
                     WHERE s.approved=1 AND s.amount_micros=?",
                        [quote],
                        |r| r.get(0),
                    )
                    .unwrap();
                assert_eq!(matches, 1, "exactly the accepted quote was transferred");
            }
        }
    };
    check_approval(&db);
    let recovery = restore_admission(&mut db).unwrap();
    assert_hold_invariant(&db);
    let first = snapshot(&db);
    let second_recovery = restore_admission(&mut db).unwrap();
    check_approval(&db);
    if let Some((state, _, amount, id, _, _)) = exact_wire {
        if matches!(state.as_str(), "sending" | "unknown") {
            assert_eq!(recovery.len(), 1);
            assert_eq!(recovery[0].reserved_micros, amount as u64);
            assert_eq!(recovery[0].provider_request_id, id);
        } else if state == "settled" {
            assert!(recovery.is_empty());
            let daily =
                accounting::daily(&db, &chrono::Local::now().date_naive().to_string()).unwrap();
            assert_eq!(daily.spent_micros, amount);
            assert_eq!(daily.unknown_calls, 0);
            assert_eq!(
                db.query_row("SELECT debited_micros FROM admission_runs", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                amount
            );
        } else {
            assert!(recovery.is_empty());
        }
    }
    assert_eq!(
        snapshot(&db),
        first,
        "{operation}/{boundary}: recovery cannot return or spend cash twice"
    );
    assert_eq!(
        recovery
            .iter()
            .map(|r| (&r.start_id, r.reserved_micros))
            .collect::<Vec<_>>(),
        second_recovery
            .iter()
            .map(|r| (&r.start_id, r.reserved_micros))
            .collect::<Vec<_>>()
    );
    let after_rows: i64 = db
        .query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(before_rows, after_rows, "reopen cannot admit another POST");
    let (spent, reserved, unknown): (i64, i64, i64) = db.query_row("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    let (physical_unknown, unknown_cash): (i64, i64) = db.query_row("SELECT COUNT(*),COALESCE(SUM(amount_micros),0) FROM admission_starts WHERE state='unknown'", [], |r| Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!(
        unknown, physical_unknown,
        "{operation}/{boundary}: one unknown per physical send"
    );
    assert_eq!(unknown, recovery.len() as i64);
    assert!(reserved >= unknown_cash && spent >= 0);
    let known_held: i64 = db.query_row(
        "SELECT (SELECT COALESCE(SUM(amount_micros),0) FROM reservations)+(SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs)",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(
        reserved,
        known_held + unknown_cash,
        "{operation}/{boundary}: every cash hold has exactly one owner"
    );
    let settled: i64 = db
        .query_row(
            "SELECT COALESCE(SUM(settled_cost_micros),0) FROM admission_starts",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        spent, settled,
        "{operation}/{boundary}: physical receipts are counted once"
    );
    let invalid: i64 = db.query_row("SELECT COUNT(*) FROM admission_starts WHERE state NOT IN ('abandoned','unknown','settled')", [], |r|r.get(0)).unwrap();
    assert_eq!(invalid, 0);
    if matches!(
        operation,
        "admit" | "admit_approved" | "abandon" | "restore"
    ) {
        assert_eq!(
            unknown, 0,
            "prepared physical shares cannot become provider exposure"
        );
        let returned: i64 = db.query_row(
            "SELECT COUNT(*) FROM admission_starts s JOIN reservations r ON r.work_id=s.generation_work_id AND r.attempt=s.generation_attempt WHERE s.state='abandoned' AND r.amount_micros=s.amount_micros",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(
            returned, before_rows,
            "each prepared physical share returns its exact source cash once"
        );
    }
    if operation == "prepare" && boundary != "after_commit" {
        assert_eq!(
            (attempts, spent, reserved, unknown),
            (0, 0, 0, 0),
            "partial generation preparation must roll back every cash write"
        );
    }
    if matches!(operation, "zero" | "receipt") && boundary != "after_commit" {
        assert_eq!(
            unknown, 1,
            "uncommitted provider evidence cannot release the accepted physical request"
        );
    }
    if operation == "send" && boundary == "after_commit" {
        assert_eq!(
            unknown, 1,
            "a committed send gate remains unknown even before HTTP dispatch"
        );
    }
    if matches!(operation, "zero" | "later_zero") && boundary == "after_commit" {
        assert_eq!((spent, unknown), (0, 0));
    }
    if operation == "receipt" && boundary == "after_commit" {
        assert_eq!((spent, unknown), (7, 0));
        let logical: (Option<i64>, bool) = db
            .query_row(
                "SELECT settled_cost_micros,unresolved FROM attempts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(logical, (Some(7), false));
    }
    if physical_unknown > 0 {
        let grant: ExecutionGrant =
            serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap())
                .unwrap();
        assert!(
            accounting::GenerationHold::load(&db, &grant, chrono::Utc::now()).is_err(),
            "a recovered unknown cannot fund a replacement physical send"
        );
    }
}

#[test]
fn every_native_send_write_is_atomic_across_real_process_termination() {
    let mut total = 0;
    for operation in [
        "prepare",
        "admit",
        "admit_approved",
        "send",
        "send_rollover",
        "id",
        "zero",
        "abandon",
        "restore",
        "mark_unknown",
        "restore_sending",
        "finalize_estimate",
        "receipt",
        "terminal_503",
        "terminal_id_eof",
        "later_zero",
        "older_correction",
        "account_delayed",
        "account_recorded",
        "result",
    ] {
        let baseline = tempfile::tempdir().unwrap();
        let path = baseline.path().join("baseline.sqlite");
        let result = launch(&path, operation, None);
        assert!(
            result.status.success(),
            "baseline {operation}: {} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let transactions: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = select_transaction(operation, &transactions);
        let writes = transactions[target].len();
        assert!(writes > 0);
        let mut boundaries: Vec<_> = (1..=writes).map(|n| format!("write:{n}")).collect();
        boundaries.extend(["before_commit".into(), "after_commit".into()]);
        for boundary in boundaries {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("native-send.sqlite");
            let output = launch(&path, operation, Some((target, &boundary)));
            assert_eq!(
                output.status.code(),
                Some(73),
                "{operation}/{boundary}: {} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            verify_recovery(&path, operation, &boundary);
            total += 1;
        }
        println!(
            "NATIVE_SEND_KILL_COVERAGE operation={operation} writes={writes} checkpoints={}",
            writes + 2
        );
    }
    println!("NATIVE_SEND_KILL_TOTAL checkpoints={total}");
}

#[test]
fn mapped_lease_and_gateway_failure_recover_atomically() {
    for (operation, needle) in [
        ("mapped_claim", "'$.quotaPaidApproval'"),
        (
            "terminal_503",
            "UPDATE admission_starts SET state='unknown'",
        ),
    ] {
        let base = tempfile::tempdir().unwrap();
        let path = base.path().join("operation.sqlite");
        let result = launch(&path, operation, None);
        assert!(result.status.success(), "{operation}: {result:?}");
        let trace: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = trace
            .iter()
            .position(|writes| writes.iter().any(|sql| sql.contains(needle)))
            .unwrap();
        for cut in (1..=trace[target].len())
            .map(|n| format!("write:{n}"))
            .chain(["before_commit".into(), "after_commit".into()])
        {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("operation.sqlite");
            let result = launch(&path, operation, Some((target, &cut)));
            assert_eq!(
                result.status.code(),
                Some(73),
                "{operation}/{cut}: {result:?}"
            );
            if operation == "terminal_503" {
                verify_recovery(&path, operation, &cut);
                continue;
            }
            for _ in 0..2 {
                let db = Connection::open(&path).unwrap();
                let (status, model, class, receipt): (String, String, String, Option<String>) = db
                    .query_row(
                        "SELECT status,json_extract(scheduling_meta,'$.binding.model'),
                     json_extract(scheduling_meta,'$.selectedPriceClass'),
                     json_extract(scheduling_meta,'$.quotaPaidApproval.receiptId') FROM work",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )
                    .unwrap();
                if cut == "after_commit" {
                    assert_eq!(
                        (status.as_str(), model.as_str(), class.as_str()),
                        ("running", "fixture/native", "paid")
                    );
                    let saved: String = db.query_row(
                        "SELECT json_extract(map_json,'$.quoteId') FROM contest_private_maps WHERE scope_key GLOB 'quota.paid.quote:*'",
                        [], |r|r.get(0),
                    ).unwrap();
                    assert_eq!(receipt.as_deref(), Some(saved.as_str()));
                } else {
                    assert_eq!(
                        (status.as_str(), model.as_str(), class.as_str(), receipt),
                        ("queued", "fixture/native:free", "free", None)
                    );
                }
                assert_hold_invariant(&db);
            }
        }
    }
}

#[test]
fn fourth_zero_terminal_recovery_is_atomic_across_writer_cuts() {
    let base = tempfile::tempdir().unwrap();
    let path = base.path().join("recover.sqlite");
    let operation = "fourth_zero_recover";
    let baseline = launch(&path, operation, None);
    assert!(baseline.status.success(), "{baseline:?}");
    let trace: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let target = trace
        .iter()
        .position(|writes| {
            writes
                .iter()
                .any(|sql| sql.contains("UPDATE work SET attempt=attempt-1,status='failed'"))
        })
        .unwrap();
    for cut in (1..=trace[target].len())
        .map(|n| format!("write:{n}"))
        .chain(["before_commit".into(), "after_commit".into()])
    {
        let isolated = tempfile::tempdir().unwrap();
        let path = isolated.path().join("recover.sqlite");
        let result = launch(&path, operation, Some((target, &cut)));
        assert_eq!(result.status.code(), Some(73), "{cut}: {result:?}");
        let mut db = Connection::open(&path).unwrap();
        if cut != "after_commit" {
            let status: String = db
                .query_row("SELECT status FROM work", [], |r| r.get(0))
                .unwrap();
            assert_eq!(status, "running");
        }
        for _ in 0..2 {
            let tx = db.transaction().unwrap();
            squad_store::leases::recover(&tx, true, chrono::Utc::now()).unwrap();
            tx.commit().unwrap();
            assert_hold_invariant(&db);
            let state: (String, i64, i64, i64) = db.query_row(
                "SELECT status,attempt,(SELECT COUNT(*) FROM admission_starts WHERE generation_no_charge=1),
                 (SELECT SUM(reserved_micros) FROM spend_daily) FROM work",
                [], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
            ).unwrap();
            assert_eq!(state, ("failed".into(), 0, 4, 0));
        }
    }
}

#[test]
fn process_death_between_gate_commit_and_deadline_cleanup_keeps_possible_charge() {
    let baseline = tempfile::tempdir().unwrap();
    let path = baseline.path().join("deadline.sqlite");
    let output = launch(&path, "deadline_gate", None);
    assert!(output.status.success(), "{output:?}");
    let trace: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let target = select_transaction("send", &trace);
    let interrupted = tempfile::tempdir().unwrap();
    let path = interrupted.path().join("deadline.sqlite");
    let killed = launch(&path, "deadline_gate", Some((target, "after_commit")));
    assert_eq!(killed.status.code(), Some(73), "{killed:?}");
    verify_recovery(&path, "send", "after_commit");
}

#[test]
fn deadline_proof_cleanup_is_atomic_across_each_writer_cut() {
    let baseline = tempfile::tempdir().unwrap();
    let path = baseline.path().join("deadline-cleanup.sqlite");
    let output = launch(&path, "deadline_gate", None);
    assert!(output.status.success(), "{output:?}");
    let trace: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let target = select_transaction("abandon", &trace);
    let cuts = (1..=trace[target].len())
        .map(|index| format!("write:{index}"))
        .chain(["before_commit".into(), "after_commit".into()]);
    for cut in cuts {
        let isolated = tempfile::tempdir().unwrap();
        let path = isolated.path().join("deadline-cleanup.sqlite");
        let output = launch(&path, "deadline_gate", Some((target, &cut)));
        assert_eq!(output.status.code(), Some(73), "{cut}: {output:?}");
        let committed = cut == "after_commit";
        for _ in 0..2 {
            let mut db = Connection::open(&path).unwrap();
            restore_admission(&mut db).unwrap();
            assert_hold_invariant(&db);
            let (state, bound, reserved, unknown): (String, i64, i64, i64) = db
                .query_row(
                    "SELECT state,amount_micros,(SELECT SUM(reserved_micros) FROM spend_daily),
                     (SELECT SUM(unknown_calls) FROM spend_daily) FROM admission_starts",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .unwrap();
            assert_eq!(state, if committed { "abandoned" } else { "unknown" });
            assert_eq!(unknown, i64::from(!committed));
            if !committed {
                assert!(reserved >= bound);
            }
        }
    }
}

#[test]
fn review_save_and_accept_are_distinct_atomic_writer_transactions() {
    for (operation, needle) in [
        ("review_save", "INSERT INTO admission_approvals"),
        ("review_accept", "UPDATE admission_approvals SET accepted=1"),
    ] {
        let baseline = tempfile::tempdir().unwrap();
        let path = baseline.path().join("review.sqlite");
        let output = launch(&path, operation, None);
        assert!(output.status.success(), "{output:?}");
        let trace: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = trace
            .iter()
            .position(|writes| writes.iter().any(|sql| sql.contains(needle)))
            .unwrap();
        let cuts = (1..=trace[target].len())
            .map(|index| format!("write:{index}"))
            .chain(["before_commit".into(), "after_commit".into()]);
        for cut in cuts {
            let isolated = tempfile::tempdir().unwrap();
            let path = isolated.path().join("review.sqlite");
            let output = launch(&path, operation, Some((target, &cut)));
            assert_eq!(
                output.status.code(),
                Some(73),
                "{operation}/{cut}: {output:?}"
            );
            for _ in 0..2 {
                let mut db = Connection::open(&path).unwrap();
                let approved = operation == "review_accept" && cut == "after_commit";
                let exists = operation == "review_accept" || cut == "after_commit";
                let row: Option<(String, bool, bool)> = db
                    .query_row(
                        "SELECT approval_id,accepted,consumed FROM admission_approvals",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .optional()
                    .unwrap();
                assert_eq!(row.is_some(), exists);
                if let Some((id, accepted, consumed)) = row {
                    assert_eq!((accepted, consumed), (approved, false));
                    if accepted {
                        lookup_approval(&db, &id).unwrap();
                    } else {
                        lookup_review(&db, &id).unwrap();
                    }
                }
                assert!(restore_admission(&mut db).unwrap().is_empty());
                assert_hold_invariant(&db);
                assert_eq!(
                    db.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
                        .get::<_, i64>(0))
                        .unwrap(),
                    0
                );
            }
        }
    }
}

#[test]
fn provider_id_committed_before_process_death_never_authorizes_retry() {
    let baseline = tempfile::tempdir().unwrap();
    let path = baseline.path().join("id-baseline.sqlite");
    assert!(launch(&path, "receipt", None).status.success());
    let transactions: Vec<Vec<String>> =
        serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap()).unwrap();
    let metadata = transactions
        .iter()
        .position(|writes| {
            writes
                .iter()
                .any(|sql| sql.starts_with("UPDATE admission_starts SET provider_request_id="))
        })
        .expect("provider ID is durable before the receipt");

    let interrupted = tempfile::tempdir().unwrap();
    let path = interrupted.path().join("id-kill.sqlite");
    assert_eq!(
        launch(&path, "receipt", Some((metadata, "after_commit")))
            .status
            .code(),
        Some(73)
    );
    let original: ExecutionGrant =
        serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap()).unwrap();
    let mut db = Connection::open(&path).unwrap();
    let recovery = restore_admission(&mut db).unwrap();
    assert_eq!(recovery.len(), 1);
    assert_eq!(
        recovery[0].provider_request_id.as_deref(),
        Some("native-kill-receipt")
    );
    assert_eq!(recovery[0].recommended, RecoveryChoice::Reconcile);
    assert_eq!(recovery[0].choices.len(), 3);
    assert_hold_invariant(&db);
    let start = &recovery[0];
    {
        let tx = db.transaction().unwrap();
        squad_store::leases::recover(&tx, true, chrono::Utc::now()).unwrap();
        let (spent, reserved, unknown): (i64, i64, i64) = tx
            .query_row(
                "SELECT SUM(spent_micros), SUM(reserved_micros), SUM(unknown_calls) FROM spend_daily",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            (spent, reserved, unknown),
            (0, start.reserved_micros as i64, 1)
        );
        assert_hold_invariant(&tx);
        tx.commit().unwrap();
    }
    let estimated = finalize_unknown(
        &mut db,
        &start.start_id,
        chrono::Utc::now().timestamp(),
        EstimateDecision::CountReservedEstimate,
    )
    .unwrap();
    assert!(estimated.estimated);
    assert_eq!(estimated.counted_micros, start.reserved_micros);
    drop(db);

    for _ in 0..2 {
        let mut db = Connection::open(&path).unwrap();
        assert!(restore_admission(&mut db).unwrap().is_empty());
        assert_hold_invariant(&db);
        let tx = db.transaction().unwrap();
        let now = chrono::Utc::now();
        squad_store::leases::recover(&tx, true, now).unwrap();
        assert!(
            squad_store::leases::claim(&tx, original.work.work_id, &original.owner, now, None)
                .unwrap()
                .is_none()
        );
        let parked = squad_store::work::record(&tx, original.work.work_id)
            .unwrap()
            .unwrap();
        assert_eq!((parked.status, parked.attempt), (WorkStatus::Failed, 1));
        assert!(
            parked
                .error
                .unwrap()
                .recovery
                .unwrap()
                .options
                .iter()
                .any(|option| option.selected)
        );
        let (unknown_result, spend, reserved, physical, logical): (bool, i64, i64, i64, i64) = tx
            .query_row(
                "SELECT json_extract(scheduling_meta,'$.resultUnknown'),
             (SELECT SUM(spent_micros) FROM spend_daily),
             (SELECT SUM(reserved_micros) FROM spend_daily),
             (SELECT COUNT(*) FROM admission_starts),
             (SELECT COUNT(*) FROM attempts) FROM work WHERE work_id=?",
                [original.work.work_id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
        assert_eq!(
            (unknown_result, spend, reserved, physical, logical),
            (true, start.reserved_micros as i64, 0, 1, 1)
        );
        tx.commit().unwrap();
    }
}

#[test]
fn expired_prepared_native_send_preserves_logical_attempt_in_either_recovery_order() {
    for leases_first in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("expired.sqlite");
        let baseline = launch(&path, "admit", None);
        assert!(baseline.status.success());
        let transactions: Vec<Vec<String>> =
            serde_json::from_slice(&std::fs::read(path.with_extension("trace.json")).unwrap())
                .unwrap();
        let target = select_transaction("admit", &transactions);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("expired.sqlite");
        let killed = launch(&path, "admit", Some((target, "after_commit")));
        assert_eq!(killed.status.code(), Some(73));
        let original: ExecutionGrant =
            serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap())
                .unwrap();
        let mut db = Connection::open(&path).unwrap();
        let now = chrono::Utc::now();
        db.execute(
            "UPDATE work SET lease_until=?",
            [(now - chrono::Duration::seconds(1)).to_rfc3339()],
        )
        .unwrap();
        let tx = db.transaction().unwrap();
        if leases_first {
            squad_store::leases::recover(&tx, true, now).unwrap();
        }
        assert!(restore_admission_in(&tx).unwrap().is_empty());
        if !leases_first {
            squad_store::leases::recover(&tx, true, now).unwrap();
        }
        let mut reclaimed =
            squad_store::leases::claim(&tx, original.work.work_id, &original.owner, now, None)
                .unwrap()
                .expect("known-unsent work is reclaimable");
        assert_eq!(reclaimed.work.attempt, 1, "leases first: {leases_first}");
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        prepare_native_generation_in(
            &tx,
            &mut reclaimed,
            now,
            &day,
            Some(squad_agents::context::estimate_request(&request())),
            1_000_000,
        )
        .unwrap();
        let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
        let decision = decide_native_send_in(&tx, &mut run, &reclaimed, request(), &policy(), None);
        let NativeSendDecision::Run(send) = decision else {
            panic!("{decision:?}")
        };
        assert_eq!(send.send_ordinal(), 1);
    }
}

#[path = "native_send_kill/followup.rs"]
mod followup;
#[path = "native_send_kill/pacing.rs"]
mod pacing;
#[path = "native_send_kill/question_cuts.rs"]
mod question_cuts;

fn captured_native_receipt(
    grant: &ExecutionGrant,
    provider_id: &str,
    physical_id: Option<&str>,
    amount: i64,
) -> UsageRecord {
    let now = chrono::Utc::now();
    let mut provider_metadata = std::collections::BTreeMap::new();
    if let Some(id) = physical_id {
        provider_metadata.insert(billing::NATIVE_SEND_START_ID_KEY.into(), json!(id));
    }
    UsageRecord {
        provider_metadata,
        work_id: grant.work.work_id,
        attempt: grant.work.attempt,
        target: grant.work.target.clone(),
        context_id: grant.work.context_id.clone(),
        provider_request_id: Some(provider_id.into()),
        model: grant.binding.model.clone(),
        started_at: now,
        ended_at: Some(now),
        outcome: UsageOutcome::Failed,
        usage: Some(Usage {
            input_tokens: 18,
            output_tokens: 1,
            cost_usd: Some(amount as f64 / 1e6),
        }),
        estimated_cost_usd: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
        response_model: None,
        day: chrono::Local::now().format("%Y-%m-%d").to_string(),
    }
}

#[tokio::test]
async fn executor_account_corrects_a_finalized_native_estimate_once() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("estimated-native-account.sqlite");
    let (store, grant) = fixture(&path);
    let grant = prepare(&store, grant);
    let send = admit(&store, grant.clone());
    let start = send.start_id().to_owned();
    run_wire_script(&store, send, vec![WireResponse::IdThenEof]).await;
    let estimated = store
        .call({
            let start = start.clone();
            move |db| {
                Ok(finalize_unknown(
                    db,
                    &start,
                    chrono::Utc::now().timestamp(),
                    EstimateDecision::CountReservedEstimate,
                )
                .unwrap())
            }
        })
        .unwrap();
    assert!(estimated.estimated);
    assert!(estimated.counted_micros > 7);
    for expected_notices in [1, 0] {
        let outcome = squad_core::router::executor::account(
            &store,
            grant.owner.clone(),
            grant.epoch,
            captured_native_receipt(&grant, SAVED_PROVIDER_ID, None, 7),
            1_000_000,
        )
        .unwrap();
        assert_eq!(
            outcome
                .events
                .iter()
                .filter(|event| matches!(
                    &event.content,
                    EnvelopePayload::SystemNotice(notice)
                        if notice.code.as_str() == billing::COST_CORRECTION_NOTICE_CODE
                ))
                .count(),
            expected_notices,
        );
    }
    let db = Connection::open(&path).unwrap();
    let (state, cost, estimated): (String, i64, bool) = db
        .query_row(
            "SELECT state,settled_cost_micros,estimated FROM admission_starts WHERE start_id=?",
            [start],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((state.as_str(), cost, estimated), ("settled", 7, false));
    assert_eq!(
        db.query_row("SELECT debited_micros FROM admission_runs", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        7
    );
    assert_hold_invariant(&db);
}

#[tokio::test]
async fn executor_account_uses_the_older_physical_day_without_replacing_latest_identity() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("historical-native-account.sqlite");
    let (store, grant) = fixture(&path);
    let grant = prepare(&store, grant);
    let send = admit(&store, grant.clone());
    let older = send.start_id().to_owned();
    run_wire_script(
        &store,
        send,
        vec![WireResponse::ZeroRejection, WireResponse::Success],
    )
    .await;
    apply_older_receipt(&store, older.clone());
    let (older_day, latest_day) = store
        .call({
            let older = older.clone();
            move |db| {
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let (day, amount): (String, i64) = tx.query_row(
                    "SELECT day,settled_cost_micros FROM admission_starts WHERE start_id=?",
                    [&older],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                let yesterday = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
                    .unwrap()
                    .pred_opt()
                    .unwrap()
                    .to_string();
                // Simulate the first send being billed on yesterday's side of
                // midnight while the newest logical projection stays on today.
                tx.execute(
                    "UPDATE admission_starts SET day=? WHERE start_id=?",
                    rusqlite::params![yesterday, older],
                )?;
                tx.execute(
                    "UPDATE spend_daily SET spent_micros=spent_micros-? WHERE day=?",
                    rusqlite::params![amount, day],
                )?;
                tx.execute(
                    "INSERT INTO spend_daily VALUES (?, ?,0,0)",
                    rusqlite::params![yesterday, amount],
                )?;
                tx.commit()?;
                Ok((yesterday, day))
            }
        })
        .unwrap();
    let correction_cost = OLDER_COST_MICROS + 4;
    let wrong = squad_core::router::executor::account(
        &store,
        grant.owner.clone(),
        grant.epoch,
        captured_native_receipt(&grant, SAVED_PROVIDER_ID, Some(&older), correction_cost),
        1_000_000,
    );
    assert!(
        wrong.is_err(),
        "explicit source cannot override a different generation ID"
    );

    squad_core::router::executor::account(
        &store,
        grant.owner.clone(),
        grant.epoch,
        captured_native_receipt(&grant, OLDER_PROVIDER_ID, Some(&older), correction_cost),
        1_000_000,
    )
    .unwrap();

    let db = Connection::open(&path).unwrap();
    assert_eq!(
        accounting::daily(&db, &older_day).unwrap().spent_micros,
        correction_cost
    );
    assert_eq!(
        accounting::daily(&db, &latest_day).unwrap().spent_micros,
        SUCCESS_COST_MICROS
    );
    let (logical, newest): (i64, String) = db
        .query_row(
            "SELECT reported_cost_micros,provider_request_id FROM attempts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(logical, correction_cost + SUCCESS_COST_MICROS);
    assert_eq!(newest, SAVED_PROVIDER_ID);
    assert_eq!(
        db.query_row("SELECT debited_micros FROM admission_runs", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        logical
    );
    assert_hold_invariant(&db);
    drop(db);

    store
        .call(move |db| {
            db.execute(
                "UPDATE admission_starts SET provider_request_id=? WHERE start_id<>?",
                rusqlite::params![OLDER_PROVIDER_ID, older],
            )?;
            Ok(())
        })
        .unwrap();
    let ambiguous = squad_core::router::executor::account(
        &store,
        grant.owner.clone(),
        grant.epoch,
        captured_native_receipt(&grant, OLDER_PROVIDER_ID, None, correction_cost + 1),
        1_000_000,
    );
    assert!(
        ambiguous.is_err(),
        "two matching physical generation IDs must refuse"
    );
}
#[tokio::test]
async fn failed_debate_keeps_a_real_closing_wire_until_duplicate_late_account_settles() {
    legacy_debate_closing_wire(false).await;
}

#[tokio::test]
async fn historical_debate_late_overbill_restores_cap_without_new_admission() {
    legacy_debate_closing_wire(true).await;
}

async fn legacy_debate_closing_wire(legacy_late_overbill: bool) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::Notify;

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("debate-late-account.sqlite");
    let (store, initial) = fixture(&path);
    let contest = ContestId::new();
    let plan = PlanId::new();
    let pool = format!("plan:{plan}");
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let seed = EventId::new();
    store
        .commit(seed, "debate-closing-fixture".into(), seed.to_string(), {
            let day = day.clone();
            let pool = pool.clone();
            move |tx, group| {
                let state = DebateState {
                    debate_id: contest,
                    state: DebateStatus::Judging,
                    debaters: ["native".parse().unwrap(), "peer".parse().unwrap()],
                    round: 2,
                    total_rounds: 2,
                    judge_model: "fixture/native".into(),
                    judge_requested: true,
                    state_version: 1,
                    terminal_reason: None,
                    case_id: None,
                    case_ids: vec![],
                };
                squad_core::router::debates::save(tx, group, seed, &state, None)?;
                let quote = DebatePreflight {
                    judge_only: false,
                    debate_id: contest,
                    plan_id: plan,
                    expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
                    estimate: DebateEstimate {
                        estimated_usd: 0.25,
                        reserved_usd: 0.5,
                        remaining_usd: 0.5,
                        model_calls: 8,
                    },
                    judge_model: Some("fixture/native".into()),
                    warning: None,
                    confirmation_required: true,
                    debaters: state.debaters.clone(),
                    rounds: 2,
                    judge_requested: true,
                    opening_round_required: true,
                };
                tx.execute(
                    "UPDATE contests SET plan_id=?,plan_json=? WHERE contest_id=?",
                    rusqlite::params![
                        plan.to_string(),
                        serde_json::to_string(&quote)?,
                        contest.to_string()
                    ],
                )?;
                let confirmation = group.push(
                    tx,
                    ProducerEnvelope {
                        base: EnvelopeBase {
                            version: 1,
                            id: EventId::new(),
                            room_id: MainRoom::Main,
                            correlation_id: seed,
                            causation_id: Some(seed),
                            sender: Actor::System,
                            recipients: vec![Recipient::Me],
                            created_at: group.accepted_at,
                        },
                        content: EnvelopePayload::DebatePreflightResult(DebatePreflightResult {
                            debate_id: contest,
                            plan_id: plan,
                            status: PreflightStatus::Confirmed,
                            confirmation: Some(Confirmation::Explicit),
                            error: None,
                        }),
                    },
                )?;
                squad_store::contests::associate(tx, contest, ContestKind::Debate, confirmation)?;
                accounting::reserve(tx, &pool, None, &day, 500_000, 1_000_000)?;
                tx.execute(
                    "UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",
                    rusqlite::params![plan.to_string(), contest.to_string(), pool],
                )?;
                Ok(group.accepted(seed))
            }
        })
        .unwrap();
    let grant = store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut work = initial.work.clone();
            work.work_id = WorkId::new();
            work.message_id = MessageId::new();
            work.kind = WorkKind::DebateTurn;
            work.debate_id = Some(contest);
            work.contest_id = Some(contest);
            work.round = Some(2);
            work.in_reply_to_message_id = None;
            work.max_output_tokens = Some(16);
            tx.execute(
                "UPDATE work SET status='cancelled',runnable=0 WHERE work_id=?",
                [initial.work.work_id.to_string()],
            )?;
            squad_store::work::insert(&tx, &work, &initial.binding, None)?;
            tx.execute(
                "UPDATE work SET scheduling_meta=json_set(scheduling_meta,
                     '$.selectedPriceClass','paid','$.selectedPriceModel',?,'$.planId',?)
                 WHERE work_id=?",
                rusqlite::params![
                    initial.binding.model.as_str(),
                    plan.to_string(),
                    work.work_id.to_string()
                ],
            )?;
            let grant = squad_store::leases::claim(
                &tx,
                work.work_id,
                &initial.owner,
                chrono::Utc::now(),
                None,
            )?
            .unwrap();
            tx.commit()?;
            Ok(grant)
        })
        .unwrap();
    let grant = prepare(&store, grant);
    let send = admit(&store, grant.clone());
    store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT json_extract(plan_json,'$.settings.remainingBudgetCapMicros')
                     FROM contests WHERE contest_id=? AND plan_id=?",
                    rusqlite::params![contest.to_string(), plan.to_string()],
                    |row| row.get::<_, i64>(0),
                )?,
                500_000,
                "the saved explicit legacy Debate quote restores its exact cap before the wire"
            );
            Ok(())
        })
        .unwrap();
    let start_id = send.start_id().to_owned();
    if legacy_late_overbill {
        // Reconstruct the predecessor's persisted closing wire with no cap.
        store.call(move |db| {
            assert_eq!(db.execute(
                "UPDATE contests SET plan_json=json_remove(plan_json,'$.settings.remainingBudgetCapMicros') WHERE contest_id=?",
                [contest.to_string()],
            )?, 1);
            Ok(())
        }).unwrap();
    }
    let charge = if legacy_late_overbill { 500_011 } else { 11 };
    let wire = send.quote().upper_bound_micros() as i64;

    // Expose the ID first, then retain the HTTP response until terminal
    // teardown and its exact wire-only ledger assertion have committed.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/api/v1/", listener.local_addr().unwrap());
    let release = Arc::new(Notify::new());
    let permit_finish = release.clone();
    let served = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut received = Vec::new();
        loop {
            let mut buffer = [0; 4096];
            let size = socket.read(&mut buffer).await.unwrap();
            assert!(size > 0);
            received.extend_from_slice(&buffer[..size]);
            if let Some(boundary) = received.windows(4).position(|part| part == b"\r\n\r\n") {
                let head = String::from_utf8_lossy(&received[..boundary]).to_ascii_lowercase();
                let length = head
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix("content-length:")
                            .and_then(|value| value.trim().parse::<usize>().ok())
                    })
                    .unwrap();
                if received.len() >= boundary + 4 + length {
                    break;
                }
            }
        }
        socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").await.unwrap();
        let first = format!(
            "data: {}\n\n",
            json!({"id":"late-closing-wire","model":"fixture/native",
            "choices":[{"index":0,"delta":{"content":"Saved ID before terminal judge failure"},"finish_reason":null}]})
        );
        socket
            .write_all(format!("{:x}\r\n{first}\r\n", first.len()).as_bytes())
            .await
            .unwrap();
        socket.flush().await.unwrap();
        permit_finish.notified().await;
        let last = format!(
            "data: {}\n\ndata: [DONE]\n\n",
            json!({"id":"late-closing-wire","model":"fixture/native",
            "choices":[{"index":0,"delta":{"content":" completed"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":18,"completion_tokens":1,"cost":charge as f64 / 1_000_000.0}})
        );
        socket
            .write_all(format!("{:x}\r\n{last}\r\n0\r\n\r\n", last.len()).as_bytes())
            .await
            .unwrap();
    });
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client = OpenRouterClient::new(&url, "fixture-key").unwrap();
    let stream = send.start_provider(&owner, &client, CancellationToken::new());
    let finish = tokio::spawn(async move { stream.collect::<Vec<_>>().await });
    let until = tokio::time::Instant::now() + Duration::from_secs(2);
    loop {
        let id_saved = store.call({
            let start_id = start_id.clone();
            move |db| Ok(db.query_row(
                "SELECT state='sending' AND provider_request_id IS 'late-closing-wire' FROM admission_starts WHERE start_id=?",
                [start_id], |row| row.get::<_,bool>(0),
            )?)
        }).unwrap();
        if id_saved {
            break;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "the ID must be durable before teardown"
        );
        tokio::task::yield_now().await;
    }
    let terminal = EventId::new();
    store
        .commit(
            terminal,
            "debate-late-account".into(),
            terminal.to_string(),
            move |tx, group| {
                squad_core::router::debates::transition(
                    tx,
                    group,
                    terminal,
                    ContestTransitionSubmission {
                        contest_id: contest,
                        kind: ContestKind::Debate,
                        expected_state_version: 1,
                        transition: ContestTransition::Debate(DebateTransition::FinalJudgingFailed),
                    },
                )?;
                Ok(group.accepted(terminal))
            },
        )
        .unwrap();
    store
        .call({
            let day = day.clone();
            let pool = pool.clone();
            let start_id = start_id.clone();
            move |db| {
                assert_eq!(
                    db.query_row(
                        "SELECT amount_micros FROM reservations WHERE reservation_id=?",
                        [pool],
                        |row| row.get::<_, i64>(0)
                    )?,
                    0
                );
                let daily = accounting::daily(db, &day)?;
                assert_eq!(
                    (
                        daily.spent_micros,
                        daily.reserved_micros,
                        daily.unknown_calls
                    ),
                    (0, wire, 1)
                );
                assert_eq!(
                    db.query_row(
                        "SELECT state FROM admission_starts WHERE start_id=?",
                        [start_id],
                        |row| row.get::<_, String>(0)
                    )?,
                    "sending"
                );
                Ok(())
            }
        })
        .unwrap();
    release.notify_one();
    served.await.unwrap();
    let events = finish.await.unwrap();
    assert!(
        events.iter().any(|event| matches!(
            event,
            squad_agents::openrouter::StreamEvent::Complete { .. }
        )),
        "{events:?}"
    );
    let mut record = captured_native_receipt(&grant, "late-closing-wire", Some(&start_id), charge);
    record.outcome = UsageOutcome::Completed;
    record.debate_id = Some(contest);
    record.contest_id = Some(contest);
    for _ in 0..2 {
        squad_core::router::executor::account(
            &store,
            grant.owner.clone(),
            grant.epoch,
            record.clone(),
            1_000_000,
        )
        .unwrap();
    }
    store
        .call(move |db| {
            let daily = accounting::daily(db, &day)?;
            assert_eq!(
                (
                    daily.spent_micros,
                    daily.reserved_micros,
                    daily.unknown_calls
                ),
                (charge, 0, 0)
            );
            assert!(!db.query_row(
                "SELECT EXISTS(SELECT 1 FROM reservations WHERE reservation_id=?)",
                [pool],
                |row| row.get::<_, bool>(0)
            )?);
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM admission_starts WHERE generation_work_id=?",
                    [grant.work.work_id.to_string()],
                    |row| row.get::<_, i64>(0)
                )?,
                1
            );
            assert_eq!(
                db.query_row(
                    "SELECT reported_cost_micros FROM attempts WHERE work_id=? AND attempt=1",
                    [grant.work.work_id.to_string()],
                    |row| row.get::<_, i64>(0)
                )?,
                charge
            );
            if legacy_late_overbill {
                let latch: (i64, i64, String) = db.query_row(
                    "SELECT json_extract(map_json,'$.approvedMicros'),json_extract(map_json,'$.exposureMicros'),json_extract(map_json,'$.startId')
                     FROM contest_private_maps WHERE contest_id=? AND scope_key='billing.approval.exceeded'",
                    [contest.to_string()], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
                )?;
                assert_eq!(latch, (500_000, charge, start_id));
            }
            Ok(())
        })
        .unwrap();
}
