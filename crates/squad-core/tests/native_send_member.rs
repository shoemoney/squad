//! Real MemberExecutor + real bus/readers, with only StartAttempt adapted in tests.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use squad_agents::{
    agents::member::MemberExecutor,
    context::MemberPrompt,
    openrouter::*,
    worker::{self, WorkExecutor},
};
use squad_core::{admission::*, bus::InProcessBus, router::Router};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio_util::sync::CancellationToken;

struct NativeStartSubmit {
    store: squad_store::Store,
    inner: Arc<dyn ExecutorSubmit>,
    grant: Arc<Mutex<ExecutionGrant>>,
    second_starts: Arc<AtomicUsize>,
    account: Arc<Mutex<Vec<UsageRecord>>>,
}
impl ExecutorSubmit for NativeStartSubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if let ExecutorRequest::Account { record, .. } = &request {
                self.account.lock().unwrap().push(record.clone());
            }
            let ExecutorRequest::StartAttempt {
                work_id,
                attempt,
                fence,
                input_tokens,
            } = request
            else {
                return self.inner.submit(request).await;
            };
            if attempt > 1 {
                self.second_starts.fetch_add(1, Ordering::SeqCst);
            }
            let mut grant = self.grant.lock().unwrap().clone();
            let result = self.store.call(move |db| {
                let tx = db.transaction()?;
                if grant.work.work_id != work_id || grant.fence != fence {
                    return Err(squad_store::StoreError::Unavailable);
                }
                squad_store::work::check_fence(
                    &tx,
                    work_id,
                    &grant.owner,
                    grant.work.attempt,
                    grant.fence,
                    grant.epoch,
                    chrono::Utc::now(),
                )?;
                // This is the atomic native transition under test: the Store
                // guard must reject gen2 after unknown gen1 and roll this back.
                if attempt != grant.work.attempt {
                    tx.execute(
                        "UPDATE work SET attempt=? WHERE work_id=? AND attempt=? AND lease_fence=?",
                        rusqlite::params![
                            attempt,
                            work_id.to_string(),
                            grant.work.attempt,
                            i64::try_from(fence)
                                .map_err(|_| squad_store::StoreError::Unavailable)?
                        ],
                    )?;
                    grant.work.attempt = attempt;
                }
                let day = chrono::Local::now().format("%Y-%m-%d").to_string();
                prepare_native_generation_in(
                    &tx,
                    &mut grant,
                    chrono::Utc::now(),
                    &day,
                    input_tokens,
                    20_000_000,
                )?;
                tx.commit()?;
                Ok(grant)
            });
            match result {
                Ok(grant) => {
                    *self.grant.lock().unwrap() = grant.clone();
                    RequestResult::Internal(InternalResult::Started(grant))
                }
                Err(error) => squad_core::router::rejected(EventId::new(), error),
            }
        })
    }
}

#[tokio::test]
async fn native_sender_and_member_executor_keep_unknown_generation_to_one_post() {
    let failure = fake_openrouter::raw_sse(fake_openrouter::event(serde_json::json!({
        "choices": [{"delta": {"content": "partial"}, "finish_reason": null}]
    })));
    check_native_member_failure(failure, false, false, Some(1_000_000)).await;
}

#[tokio::test]
async fn idless_sse_stop_with_no_answer_cannot_authorize_another_generation() {
    let failure = fake_openrouter::raw_sse(format!(
        "{}data: [DONE]\n\n",
        fake_openrouter::event(serde_json::json!({
            "choices": [{"delta": {}, "finish_reason": "stop"}]
        }))
    ));
    check_native_member_failure(failure, false, false, Some(1_000_000)).await;
}

#[tokio::test]
async fn complete_503_permits_next_logical_attempt_while_holding_possible_cost() {
    check_native_member_failure(
        wiremock::ResponseTemplate::new(503),
        true,
        false,
        Some(1_000_000),
    )
    .await;
}

#[tokio::test]
async fn id_then_eof_retries_and_reconciles_both_logical_attempts() {
    check_native_member_failure(fake_openrouter::disconnected(), true, true, Some(1_000_000)).await;
}

#[tokio::test]
async fn id_then_eof_cannot_retry_above_the_run_ceiling() {
    check_native_member_failure(fake_openrouter::disconnected(), false, false, None).await;
}

async fn check_native_member_failure(
    failure: wiremock::ResponseTemplate,
    can_retry: bool,
    lookup: bool,
    run_cap: Option<u64>,
) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("squad.db");
    let store = squad_store::Store::open(&path).unwrap();
    let nick: MemberNick = "native".parse().unwrap();
    let binding = ExecutorBinding {
        model: Text::diagnostic(fake_openrouter::MODEL),
        effort: ReasoningEffort::Low,
    };
    store.call(|db| {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES (?,65536,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)",rusqlite::params![fake_openrouter::MODEL,chrono::Utc::now().to_rfc3339()])?;Ok(())
    }).unwrap();
    let router = Router::new(
        store.clone(),
        vec![nick.clone()],
        BTreeMap::from([(nick.to_string(), binding)]),
        20_000_000,
    )
    .unwrap();
    let bus = InProcessBus::start(router).unwrap();
    let meta = parser::SubmissionMeta::default();
    let context = parser::ParseContext {
        roster: vec![nick.clone()],
        ..Default::default()
    };
    let parsed = parse(
        "@native Keep an ambiguous provider result unresolved",
        &meta,
        &context,
    )
    .unwrap();
    assert!(matches!(
        bus.send(Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap())
            .await,
        RequestResult::Accepted { .. }
    ));
    let work: WorkId = store
        .call(|db| {
            Ok(db
                .query_row("SELECT work_id FROM work", [], |r| r.get::<_, String>(0))?
                .parse()
                .unwrap())
        })
        .unwrap();
    let owner_key = ExecutorKey::Member(nick.clone());
    let ingress = bus.executor_submit(owner_key.clone());
    let RequestResult::Internal(InternalResult::Claimed(grant)) = ingress
        .submit(ExecutorRequest::Claim { work_id: work })
        .await
    else {
        panic!("real bus lease")
    };
    let starts = Arc::new(AtomicUsize::new(0));
    let accounts = Arc::new(Mutex::new(Vec::new()));
    let submit = Arc::new(NativeStartSubmit {
        store: store.clone(),
        inner: ingress,
        grant: Arc::new(Mutex::new(grant.clone())),
        second_starts: starts.clone(),
        account: accounts.clone(),
    });
    let reader = Arc::new(squad_store::readers::ScopedReaders::new(
        store.clone(),
        owner_key.clone(),
        grant.epoch,
    ));
    let pack = Arc::new(squad_core::prompts::PromptPack::from_override_dir(None).unwrap());
    let cancel = CancellationToken::new();
    let context = AgentContext {
        executor: owner_key.clone(),
        mailbox: bus.register(owner_key),
        history: reader.clone(),
        work: reader,
        submit,
        render: pack.clone(),
        cancel: cancel.clone(),
    };
    let fake = fake_openrouter::FakeOpenRouter::start().await;
    fake.completions(vec![
        failure,
        fake_openrouter::raw_sse(
            fake_openrouter::stream_body("replacement", "stop")
                .replace(fake_openrouter::GENERATION, "second-generation"),
        ),
    ])
    .await;
    if lookup {
        fake.generation(
            fake_openrouter::GENERATION,
            serde_json::json!({
                "tokens_prompt": 11, "tokens_completion": 17, "total_cost": 0.000025,
            }),
        )
        .await;
    }
    let mut db = rusqlite::Connection::open(&path).unwrap();
    let owner = AdmissionOwner::new(
        store.clone(),
        AdmissionPolicy {
            daily_limit_micros: 20_000_000,
            confirmation_threshold_micros: 10_000_000,
            force_review: false,
        },
    );
    let client = OpenRouterClient::new(&fake.base_url(), "native-loopback-test-key").unwrap();
    let mut executor = MemberExecutor {
        client,
        request: ChatRequest {
            model: fake_openrouter::MODEL.into(),
            messages: vec![],
            visible_ceiling: 100,
            published_output_limit: 4096,
            supports_reasoning: false,
            supports_structured_output: false,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::OrdinaryReply,
        },
        prompt: MemberPrompt {
            // Ordinary MemberPrompt uses the raw room.system template, as
            // runtime::prompt does; prompt_ref() is for compositions only.
            system: PromptRef {
                template_id: Text::diagnostic("room.system"),
                pack_version: Text::diagnostic(pack.version()),
                template_hash: Text::diagnostic(
                    squad_store::commit::digest(&pack.template("room.system").unwrap()).unwrap(),
                ),
            },
            roster: vec![nick],
            user_name: "human".into(),
            persona: String::new(),
        },
        context_length: 65536,
    };
    let estimate = executor.estimate_input(&context, &grant).await;
    let grant = worker::start_attempt_sized(&context, &grant, grant.work.attempt, estimate)
        .await
        .unwrap();
    let cap = if let Some(cap) = run_cap {
        cap
    } else {
        let hold =
            squad_store::accounting::GenerationHold::load(&db, &grant, chrono::Utc::now()).unwrap();
        hold.amount_micros().try_into().unwrap()
    };
    let run = RunBudget::open(&mut db, "member-unknown-run", Some(cap)).unwrap();
    executor.client = executor
        .client
        .with_native_generation_sender(owner.native_generation_sender(run));
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        executor.execute(&context, grant, cancel),
    )
    .await
    .unwrap();
    owner.flush_cleanup().unwrap();
    assert_eq!(result.is_ok(), can_retry, "{result:?}");
    assert_eq!(
        fake.captured_bodies().await.len(),
        if can_retry { 2 } else { 1 }
    );
    let expected_attempts = if can_retry || run_cap.is_none() { 2 } else { 1 };
    assert_eq!(
        db.query_row("SELECT count(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        expected_attempts,
    );
    assert_eq!(
        starts.load(Ordering::SeqCst),
        if expected_attempts == 2 { 1 } else { 0 }
    );
    if !can_retry {
        let error: String = db
            .query_row("SELECT error_json FROM work", [], |row| row.get(0))
            .unwrap();
        let error: ErrorPayload = serde_json::from_str(&error).unwrap();
        assert!(
            error.text.as_str().contains(if run_cap.is_none() {
                "hard spending ceiling"
            } else {
                "provider outcome is unknown"
            }),
            "{error:?}"
        );
        assert!(error.recovery.is_some());
    }
    let (state, cost): (String, Option<i64>) = db
        .query_row(
            "SELECT state,settled_cost_micros FROM admission_starts WHERE generation_attempt=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        (state.as_str(), cost),
        if lookup {
            ("settled", Some(25))
        } else {
            ("unknown", None)
        }
    );
    if can_retry {
        let second: (String, Option<i64>) = db
            .query_row(
                "SELECT state,settled_cost_micros FROM admission_starts WHERE generation_attempt=2",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(second.0, "settled");
        assert!(second.1.is_some());
    }
    if lookup || run_cap.is_none() {
        let accounts = accounts.lock().unwrap();
        let first = accounts
            .iter()
            .find(|record| record.attempt == 1 && record.ended_at.is_some())
            .unwrap();
        assert!(first.provider_metadata.get("resultUnknown").is_none());
        assert!(
            first
                .provider_metadata
                .get("providerTerminalResponse")
                .is_some()
        );
    }
    if !can_retry && run_cap.is_some() {
        let accounts = accounts.lock().unwrap();
        let terminal = accounts
            .iter()
            .find(|record| record.ended_at.is_some())
            .unwrap();
        assert_eq!(
            terminal.provider_metadata.get("resultUnknown"),
            Some(&serde_json::json!(true))
        );
        assert!(
            terminal
                .provider_metadata
                .get("providerTerminalResponse")
                .is_none()
        );
    }
    if !can_retry {
        let logical = db
            .query_row(
                "SELECT unresolved,reported_cost_micros FROM attempts WHERE attempt=1",
                [],
                |row| Ok((row.get::<_, bool>(0)?, row.get::<_, Option<i64>>(1)?)),
            )
            .unwrap();
        assert_eq!(logical, (true, None));
        let physical = db.query_row(
            "SELECT attempt_no,generation_no_charge FROM admission_starts WHERE generation_attempt=1",
            [],
            |row| Ok((row.get::<_, u32>(0)?, row.get::<_, bool>(1)?)),
        ).unwrap();
        assert_eq!(physical, (1, false));
    }
    let (reserved, accounted, unknown, unresolved): (i64,i64,i64,i64) = db.query_row(
        "SELECT COALESCE(SUM(reserved_micros),0),
                (SELECT COALESCE(SUM(amount_micros),0) FROM reservations) +
                (SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs) +
                (SELECT COALESCE(SUM(amount_micros),0) FROM admission_starts WHERE state IN ('prepared','sending','unknown')),
                COALESCE(SUM(unknown_calls),0),
                (SELECT COUNT(*) FROM admission_starts WHERE state='unknown')
         FROM spend_daily",
        [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
    ).unwrap();
    assert_eq!(
        reserved, accounted,
        "all outstanding holds counted exactly once"
    );
    assert_eq!(unknown, unresolved);
}
