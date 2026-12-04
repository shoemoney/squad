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
}
impl ExecutorSubmit for NativeStartSubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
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
    let submit = Arc::new(NativeStartSubmit {
        store: store.clone(),
        inner: ingress,
        grant: Arc::new(Mutex::new(grant.clone())),
        second_starts: starts.clone(),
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
        fake_openrouter::disconnected(),
        fake_openrouter::streaming("MUST NOT BUY A SECOND GENERATION", "stop"),
    ])
    .await;
    let mut db = rusqlite::Connection::open(&path).unwrap();
    let run = RunBudget::open(&mut db, "member-unknown-run", Some(1_000_000)).unwrap();
    let owner = AdmissionOwner::new(
        store.clone(),
        AdmissionPolicy {
            daily_limit_micros: 20_000_000,
            confirmation_threshold_micros: 10_000_000,
            force_review: false,
        },
    );
    let client = OpenRouterClient::new(&fake.base_url(), "fixture")
        .unwrap()
        .with_native_generation_sender(owner.native_generation_sender(run));
    let executor = MemberExecutor {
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
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        executor.execute(&context, grant, cancel),
    )
    .await
    .unwrap();
    assert!(
        result.is_err(),
        "an ambiguous generation cannot be silently regenerated"
    );
    owner.flush_cleanup().unwrap();
    assert_eq!(
        starts.load(Ordering::SeqCst),
        1,
        "actual MemberExecutor tried logical gen2, whose transaction must refuse"
    );
    assert_eq!(fake.captured_bodies().await.len(), 1, "one real POST");
    assert_eq!(
        db.query_row("SELECT count(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        db.query_row("SELECT attempt FROM work", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        1,
        "gen2 ordinal update rolled back"
    );
    assert_eq!(db.query_row("SELECT count(*) FROM admission_starts WHERE state='unknown' AND generation_attempt=1 AND attempt_no=1 AND generation_no_charge=0",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT count(*) FROM attempts WHERE attempt=1 AND unresolved=1 AND reported_cost_micros IS NULL",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(
        db.query_row(
            "SELECT COALESCE(SUM(unknown_calls),0) FROM spend_daily",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
}
