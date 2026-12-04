use super::*;
use serde_json::json;
use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient};
use squad_protocol::ReasoningEffort;
#[path = "additional_authority_tests.rs"]
mod additional;
#[path = "admission_kill_tests.rs"]
mod kill;
#[path = "transport_failure_tests.rs"]
mod transport_failures;

fn day() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn decide_admission(
    db: &mut Connection,
    run: &mut RunBudget,
    request: AdmissionRequest,
    policy: &AdmissionPolicy,
    approval: Option<ApprovalToken>,
) -> AdmissionDecision {
    match decide_on_day(db, run, request, policy, approval, &day()) {
        Ok(v) => v,
        Err(e) => AdmissionDecision::Refuse(e),
    }
}
fn initialize(db: &mut Connection, paid: bool) {
    squad_store::schema::migrate(db).unwrap();
    db.execute("INSERT OR REPLACE INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')",[prices(paid)]).unwrap();
}
fn prices(paid: bool) -> String {
    json!({"prompt":if paid {"0.000001"} else {"0"},"completion":"0"}).to_string()
}
struct TestDb {
    db: Connection,
    _temp: tempfile::TempDir,
}
impl std::ops::Deref for TestDb {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.db
    }
}
impl std::ops::DerefMut for TestDb {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.db
    }
}
fn database(paid: bool) -> TestDb {
    let temp = tempfile::tempdir().unwrap();
    let mut db = Connection::open(temp.path().join("squad.db")).unwrap();
    initialize(&mut db, paid);
    TestDb { db, _temp: temp }
}
fn owner(db: &Connection, p: &AdmissionPolicy) -> AdmissionOwner {
    AdmissionOwner::new(
        squad_store::Store::open(db.path().expect("file-backed admission fixture")).unwrap(),
        AdmissionPolicy {
            daily_limit_micros: p.daily_limit_micros,
            confirmation_threshold_micros: p.confirmation_threshold_micros,
            force_review: p.force_review,
        },
    )
}
async fn assert_refused_before_send(
    result: Result<squad_agents::openrouter::EventStream, Refusal>,
    expected: Refusal,
) {
    use futures::StreamExt;
    match result {
        Err(reason) => assert_eq!(reason, expected),
        Ok(stream) => {
            let events = stream.collect::<Vec<_>>().await;
            assert!(events.iter().any(|event|matches!(event,squad_agents::openrouter::StreamEvent::AttemptFailed {error:squad_agents::openrouter::TransportError::AdmissionRefused {message,..},..} if message.contains(expected.message()) || (expected==Refusal::InvalidQuote && message.contains(Refusal::ApprovalRequired.message())))),"{events:?}");
            assert!(
                !events.iter().any(|event| matches!(
                    event,
                    squad_agents::openrouter::StreamEvent::Metadata { .. }
                        | squad_agents::openrouter::StreamEvent::Usage { .. }
                )),
                "a local refusal cannot fabricate provider metadata or usage"
            );
        }
    }
}

fn policy(limit: u64) -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: limit,
        confirmation_threshold_micros: MAX_AMOUNT,
        force_review: false,
    }
}
fn call(db: &Connection, job: &str, scope: &str) -> DispatchContract {
    DispatchContract::build(
        db,
        DispatchSpec {
            job_id: job.into(),
            scope: scope.into(),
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
fn job(db: &Connection, id: &str, scopes: &[&str]) -> JobContract {
    JobContract::build(scopes.iter().map(|scope| call(db, id, scope)).collect()).unwrap()
}
fn funded(
    db: &mut Connection,
    run: &mut RunBudget,
    id: &str,
    scopes: &[&str],
    p: &AdmissionPolicy,
) -> RunPermit {
    let request = AdmissionRequest::Job(job(db, id, scopes));
    match decide_admission(db, run, request, p, None) {
        AdmissionDecision::Run(permit) => permit,
        AdmissionDecision::NeedsApproval { review, .. } => {
            let token = review.accept(db).unwrap();
            let request = AdmissionRequest::Job(job(db, id, scopes));
            match decide_admission(db, run, request, p, Some(token)) {
                AdmissionDecision::Run(permit) => permit,
                other => panic!("accepted funding did not run: {other:?}"),
            }
        }
        other => panic!("funding refused: {other:?}"),
    }
}
fn count(db: &Connection, table: &str) -> u64 {
    db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| {
        r.get::<_, i64>(0)
    })
    .unwrap() as u64
}

#[test]
fn whole_run_cap_survives_stage_split_and_reopen_without_replenishment() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("room.sqlite");
    let mut db = Connection::open(&path).unwrap();
    initialize(&mut db, true);
    let unit = call(&db, "first", "first").quote().upper_bound_micros();
    let mut run = RunBudget::open(&mut db, "run", Some(unit * 2)).unwrap();
    let p = policy(unit * 10);
    drop(funded(&mut db, &mut run, "first", &["first"], &p));
    assert_eq!(run.remaining(&db).unwrap(), Some(unit));
    drop(run);
    drop(db);
    let mut db = Connection::open(&path).unwrap();
    squad_store::schema::configure(&db).unwrap();
    let mut run = RunBudget::open(&mut db, "run", Some(unit * 2)).unwrap();
    drop(funded(&mut db, &mut run, "second", &["first"], &p));
    assert_eq!(run.remaining(&db).unwrap(), Some(0));
    let request = AdmissionRequest::Job(job(&db, "third", &["first"]));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Refuse(Refusal::CallerCeilingExceeded)
    ));
    assert!(RunBudget::open(&mut db, "run", Some(unit * 3)).is_err());
    assert_eq!(count(&db, "admission_jobs"), 2);
}

#[test]
fn own_hold_transfers_once_without_crediting_a_foreign_job() {
    let mut db = database(true);
    let unit = call(&db, "job", "one").quote().upper_bound_micros();
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(unit * 3);
    drop(funded(&mut db, &mut run, "job", &["one", "two"], &p));
    drop(funded(&mut db, &mut run, "foreign", &["one"], &p));
    let reserved = squad_store::accounting::daily(&db, &day())
        .unwrap()
        .reserved_micros;
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Run(_)
    ));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        reserved
    );
    let remaining: i64 = db
        .query_row(
            "SELECT remaining_micros FROM admission_jobs WHERE job_id='job'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(u64::try_from(remaining).unwrap(), unit);
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Refuse(Refusal::AcceptedQuoteExhausted)
    ));
    let mut foreign_run = RunBudget::open(&mut db, "other-run", None).unwrap();
    let request = AdmissionRequest::Invocation(call(&db, "job", "two"));
    assert!(matches!(
        decide_admission(&mut db, &mut foreign_run, request, &p, None),
        AdmissionDecision::Refuse(Refusal::InvalidQuote)
    ));
    let request = AdmissionRequest::Job(job(&db, "unfunded", &["one"]));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Refuse(Refusal::DailyLimitReached)
    ));
    assert_eq!(count(&db, "admission_starts"), 1);
}

#[test]
fn accepted_review_is_exact_durable_and_consumed_only_once() {
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(1000);
    let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("unknown paid choice must ask")
    };
    assert_eq!(count(&db, "admission_jobs"), 0);
    let approval_id: String = db
        .query_row("SELECT approval_id FROM admission_approvals", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(lookup_approval(&db, &approval_id).is_err());
    let token = review.accept(&db).unwrap();
    let duplicate = lookup_approval(&db, &approval_id).unwrap();
    let request = AdmissionRequest::Job(job(&db, "job", &["two"]));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, Some(token)),
        AdmissionDecision::NeedsApproval {
            reason: ApprovalReason::ChangedQuote,
            ..
        }
    ));
    assert_eq!(count(&db, "admission_jobs"), 0);
    // A rejected different contract does not consume the original acceptance.
    let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, Some(duplicate)),
        AdmissionDecision::Run(_)
    ));
    assert!(lookup_approval(&db, &approval_id).is_err());
    assert_eq!(count(&db, "admission_jobs"), 1);
}

#[test]
fn automatic_funding_is_not_an_explicit_approval_after_the_threshold_is_lowered() {
    let mut db = database(true);
    // This optional legacy table is created by ResolutionPersistence, not a
    // numbered migration; seed its actual durable choice shape here.
    db.execute_batch(
        "CREATE TABLE startup_resolution(id INTEGER PRIMARY KEY,snapshot_json TEXT NOT NULL)",
    )
    .unwrap();
    db.execute(
        "INSERT INTO startup_resolution VALUES(1,?)",
        [json!({"roomProbeChoices":{"member":{"vendor/model":true}}}).to_string()],
    )
    .unwrap();
    let mut run = RunBudget::open(&mut db, "auto", None).unwrap();
    let p = policy(1000);
    let request = AdmissionRequest::Job(job(&db, "job", &["one"]));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Run(_)
    ));
    let mut lower = policy(1000);
    lower.confirmation_threshold_micros = 0;
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &lower, None),
        AdmissionDecision::NeedsApproval {
            reason: ApprovalReason::AboveThreshold,
            ..
        }
    ));
    assert_eq!(count(&db, "admission_starts"), 0);
}

#[test]
fn day_rollover_moves_each_real_hold_without_debiting_run_twice() {
    let mut db = database(true);
    let unit = call(&db, "job", "one").quote().upper_bound_micros();
    let mut run = RunBudget::open(&mut db, "run", Some(unit * 2)).unwrap();
    let p = policy(unit * 2);
    drop(funded(&mut db, &mut run, "job", &["one", "two"], &p));
    let next = policy(unit * 2);
    let next_day = chrono::Local::now()
        .date_naive()
        .succ_opt()
        .unwrap()
        .format("%Y-%m-%d")
        .to_string();
    for (scope, old_remaining, new_reserved) in [("one", unit, unit), ("two", 0, unit * 2)] {
        let request = AdmissionRequest::Invocation(call(&db, "job", scope));
        assert!(matches!(
            decide_on_day(&mut db, &mut run, request, &next, None, &next_day).unwrap(),
            AdmissionDecision::Run(_)
        ));
        assert_eq!(run.remaining(&db).unwrap(), Some(0));
        assert_eq!(
            squad_store::accounting::daily(&db, &day())
                .unwrap()
                .reserved_micros,
            old_remaining as i64
        );
        assert_eq!(
            squad_store::accounting::daily(&db, &next_day)
                .unwrap()
                .reserved_micros,
            new_reserved as i64
        );
    }
    assert_eq!(count(&db, "admission_starts"), 2);
}

#[test]
fn dispatch_reprices_free_to_paid_and_returns_a_durable_fresh_review() {
    let mut db = database(false);
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(1000);
    drop(funded(&mut db, &mut run, "job", &["one"], &p));
    let stale = call(&db, "job", "one");
    db.execute("UPDATE catalog SET pricing_json=?", [prices(true)])
        .unwrap();
    let AdmissionDecision::NeedsApproval { review, reason } = decide_admission(
        &mut db,
        &mut run,
        AdmissionRequest::Invocation(stale),
        &p,
        None,
    ) else {
        panic!("repricing requires approval")
    };
    assert_eq!(reason, ApprovalReason::ChangedQuote);
    assert_eq!(review.quote().price_class(), PriceClass::Paid);
    assert_eq!(count(&db, "admission_starts"), 0);
    // The review must survive the transaction so the advertised action works.
    let token = review.accept(&db).unwrap();
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, Some(token)),
        AdmissionDecision::Run(_)
    ));
    let amount = call(&db, "job", "one").quote().upper_bound_micros();
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        amount as i64
    );
    assert_eq!(count(&db, "admission_starts"), 1);
    let remaining: i64 = db
        .query_row(
            "SELECT remaining_micros FROM admission_jobs WHERE job_id='job'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(remaining, 0);
}

#[test]
fn complete_job_sum_checks_signed_ledger_overflow() {
    let db = database(true);
    db.execute(
        "UPDATE catalog SET pricing_json=?",
        [json!({"prompt":"10000000000","completion":"0"}).to_string()],
    )
    .unwrap();
    let calls = (0..44)
        .map(|i| call(&db, "large", &format!("attempt:{i}")))
        .collect();
    assert!(matches!(
        JobContract::build(calls),
        Err(Refusal::AmountOverflow)
    ));
}

#[test]
fn accepting_changed_attempt_replaces_future_membership_and_preserves_consumed_budget() {
    let mut db = database(true);
    let unit = call(&db, "job", "one").quote().upper_bound_micros();
    let mut run = RunBudget::open(&mut db, "run", Some(unit * 3)).unwrap();
    let p = policy(unit * 10);
    drop(funded(
        &mut db,
        &mut run,
        "job",
        &["one", "two", "three"],
        &p,
    ));
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Run(_)
    ));
    let changed = || {
        let mut c = call(&db, "job", "two").into_request();
        c.messages[0].content = "world".into();
        DispatchContract::build(
            &db,
            DispatchSpec {
                job_id: "job".into(),
                scope: "two".into(),
                request: c,
            },
        )
        .unwrap()
    };
    let request = AdmissionRequest::Invocation(changed());
    let retry = changed();
    let revised_policy = policy(unit * 2);
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_admission(&mut db, &mut run, request, &revised_policy, None)
    else {
        panic!("same-cost prompt change must ask")
    };
    let token = review.accept(&db).unwrap();
    assert!(matches!(
        decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(retry),
            &revised_policy,
            Some(token)
        ),
        AdmissionDecision::Run(_)
    ));
    assert_eq!(run.remaining(&db).unwrap(), Some(unit));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        (unit * 2) as i64
    );
    let request = AdmissionRequest::Invocation(call(&db, "job", "three"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::NeedsApproval { .. }
    ));
    assert_eq!(count(&db, "admission_starts"), 2);
}

#[tokio::test]
async fn committed_invocation_dispatches_exact_frozen_rate_ceiling_once() {
    use futures::StreamExt;
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{body_partial_json, method, path},
    };
    let server = wiremock::MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
        .and(body_partial_json(json!({"model":"vendor/model","max_tokens":16,"provider":{"max_price":{"prompt":1.0,"completion":0.0,"request":0}}})))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({"error":{"message":"fixture stop","code":400}})))
        .expect(1).mount(&server).await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(1000);
    let funding = funded(&mut db, &mut run, "job", &["one"], &p);
    assert!(matches!(
        funding.start_provider(
            &owner(&db, &p),
            &client,
            tokio_util::sync::CancellationToken::new()
        ),
        Err(Refusal::InvalidQuote)
    ));
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded invocation")
    };
    let mut stream = permit
        .start_provider(
            &owner(&db, &p),
            &client,
            tokio_util::sync::CancellationToken::new(),
        )
        .unwrap();
    while stream.next().await.is_some() {}
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    assert!(matches!(
        decide_admission(&mut db, &mut run, request, &p, None),
        AdmissionDecision::Refuse(Refusal::AcceptedQuoteExhausted)
    ));
    assert_eq!(count(&db, "admission_starts"), 1);
}

#[tokio::test]
async fn provider_start_is_lazy_releases_dropped_work_and_stale_rates_send_nothing() {
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(1000);
    let dispatch_owner = owner(&db, &p);
    let unit = call(&db, "job", "one").quote().upper_bound_micros() as i64;
    drop(funded(&mut db, &mut run, "job", &["one", "two"], &p));
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded invocation")
    };
    let stream = permit
        .start_provider(
            &dispatch_owner,
            &client,
            tokio_util::sync::CancellationToken::new(),
        )
        .unwrap();
    let first_id: String = db
        .query_row(
            "SELECT start_id FROM admission_starts WHERE scope='one'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let prepared: (String, i64) = db
        .query_row(
            "SELECT state,consumed FROM admission_starts WHERE scope='one'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(prepared, ("prepared".into(), 0));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        unit * 2
    );
    drop(stream);
    dispatch_owner.flush_cleanup().unwrap();
    let abandoned: (String, i64) = db
        .query_row(
            "SELECT state,consumed FROM admission_starts WHERE start_id=?",
            [&first_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(abandoned, ("abandoned".into(), 0));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        unit
    );
    let request = AdmissionRequest::Invocation(call(&db, "job", "one"));
    let AdmissionDecision::Run(retry) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("definitely unsent scope may obtain fresh authority")
    };
    let new_id: String = db
        .query_row(
            "SELECT start_id FROM admission_starts WHERE scope='one' AND state='prepared'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_ne!(new_id, first_id);
    // The job still owns one unit for its other unused scope. Cash inside the
    // same exact job is fungible; reuse it rather than stacking another hold.
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        unit
    );
    drop(
        retry
            .start_provider(
                &dispatch_owner,
                &client,
                tokio_util::sync::CancellationToken::new(),
            )
            .unwrap(),
    );
    dispatch_owner.flush_cleanup().unwrap();
    let request = AdmissionRequest::Invocation(call(&db, "job", "two"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("second funded invocation")
    };
    db.execute(
        "UPDATE catalog SET pricing_json=?",
        [json!({"prompt":"0.000002","completion":"0"}).to_string()],
    )
    .unwrap();
    assert_refused_before_send(
        permit.start_provider(
            &dispatch_owner,
            &client,
            tokio_util::sync::CancellationToken::new(),
        ),
        Refusal::InvalidQuote,
    )
    .await;
    let state: (String, i64) = db
        .query_row(
            "SELECT state,consumed FROM admission_starts WHERE scope='two'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(state, ("abandoned".into(), 0));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        0
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn concurrent_funding_connections_share_one_daily_ceiling() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("room.sqlite");
    let mut db = Connection::open(&path).unwrap();
    initialize(&mut db, true);
    db.execute(
        "UPDATE catalog SET pricing_json=?",
        [json!({"prompt":"0","completion":"0","request":"0.000001"}).to_string()],
    )
    .unwrap();
    let unit = call(&db, "job", "one").quote().upper_bound_micros();
    assert_eq!(
        unit, 1,
        "the two writers compete for exactly one microdollar"
    );
    let mut a = RunBudget::open(&mut db, "a", None).unwrap();
    let mut b = RunBudget::open(&mut db, "b", None).unwrap();
    let request_a = AdmissionRequest::Job(job(&db, "a", &["one"]));
    let request_b = AdmissionRequest::Job(job(&db, "b", &["one"]));
    let p = policy(unit);
    let AdmissionDecision::NeedsApproval {
        review: a_review, ..
    } = decide_admission(&mut db, &mut a, request_a, &p, None)
    else {
        panic!("a review")
    };
    let AdmissionDecision::NeedsApproval {
        review: b_review, ..
    } = decide_admission(&mut db, &mut b, request_b, &p, None)
    else {
        panic!("b review")
    };
    let a_token = a_review.accept(&db).unwrap();
    let b_token = b_review.accept(&db).unwrap();
    let request_a = AdmissionRequest::Job(job(&db, "a", &["one"]));
    let request_b = AdmissionRequest::Job(job(&db, "b", &["one"]));
    let mut other = Connection::open(&path).unwrap();
    squad_store::schema::configure(&other).unwrap();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let other_barrier = barrier.clone();
    let worker = std::thread::spawn(move || {
        other_barrier.wait();
        decide_admission(&mut other, &mut b, request_b, &policy(unit), Some(b_token))
    });
    barrier.wait();
    let left = decide_admission(&mut db, &mut a, request_a, &p, Some(a_token));
    let right = worker.join().unwrap();
    let outcomes = [left, right];
    assert_eq!(
        outcomes
            .iter()
            .filter(|v| matches!(v, AdmissionDecision::Run(_)))
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|v| matches!(v, AdmissionDecision::Refuse(Refusal::DailyLimitReached)))
            .count(),
        1
    );
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .reserved_micros,
        unit as i64
    );
}

#[tokio::test]
async fn paid_sixteen_token_probe_does_not_cover_a_later_2048_token_probe() {
    use futures::StreamExt;
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{body_partial_json, method, path},
    };
    for restriction in ["fresh review", "caller cap", "daily cap"] {
        let server = wiremock::MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .and(body_partial_json(
                json!({"model":"vendor/model","max_tokens":16}),
            ))
            .respond_with(
                ResponseTemplate::new(400)
                    .set_body_json(json!({"error":{"message":"fixture stop","code":400}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let mut db = database(true);
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [json!({"prompt":"0.000001","completion":"0.000001"}).to_string()],
        )
        .unwrap();
        let small = call(&db, "probe", "probe:16");
        let unit = small.quote().upper_bound_micros();
        let mut run = RunBudget::open(
            &mut db,
            "run",
            Some(if restriction == "caller cap" {
                unit
            } else {
                10000
            }),
        )
        .unwrap();
        let p = policy(if restriction == "daily cap" {
            unit
        } else {
            10000
        });
        drop(funded(&mut db, &mut run, "probe", &["probe:16"], &p));
        let AdmissionDecision::Run(permit) = decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(small),
            &p,
            None,
        ) else {
            panic!("first probe must fit")
        };
        let mut stream = permit
            .start_provider(
                &owner(&db, &p),
                &client,
                tokio_util::sync::CancellationToken::new(),
            )
            .unwrap();
        while stream.next().await.is_some() {}
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
        let mut request = call(&db, "probe", "probe:2048").into_request();
        request.visible_ceiling = 2048;
        let large = DispatchContract::build(
            &db,
            DispatchSpec {
                job_id: "probe".into(),
                scope: "probe:2048".into(),
                request,
            },
        )
        .unwrap();
        assert!(large.quote().upper_bound_micros() > unit);
        let decision = decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(large),
            &p,
            None,
        );
        match (restriction, decision) {
            ("fresh review", AdmissionDecision::NeedsApproval { review, reason }) => {
                assert_eq!(reason, ApprovalReason::ChangedQuote);
                // A returned review must provide a working durable next action.
                let token = review.accept(&db).unwrap();
                assert!(lookup_approval(&db, token.receipt_id()).is_ok());
            }
            ("caller cap", AdmissionDecision::Refuse(Refusal::CallerCeilingExceeded)) => {}
            ("daily cap", AdmissionDecision::Refuse(Refusal::DailyLimitReached)) => {}
            (restriction, other) => {
                panic!("{restriction}: unexpected larger-probe admission: {other:?}")
            }
        }
        assert_eq!(count(&db, "admission_starts"), 1);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn actual_session_delete_retires_retained_approval_and_precommitted_provider_start() {
    let server = wiremock::MockServer::start().await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "run", None).unwrap();
    let p = policy(10000);
    drop(funded(&mut db, &mut run, "active", &["one"], &p));
    let request = AdmissionRequest::Invocation(call(&db, "active", "one"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded provider start")
    };
    let request = AdmissionRequest::Job(job(&db, "pending", &["one"]));
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("pending paid approval")
    };
    let token = review.accept(&db).unwrap();
    let receipt = token.receipt_id().to_string();
    let stale_request = AdmissionRequest::Job(job(&db, "pending", &["one"]));
    let dispatch_owner = owner(&db, &p);
    squad_store::session_lifecycle::delete(&mut db).unwrap();
    let accepted_unused:i64=db.query_row("SELECT count(*) FROM admission_approvals WHERE approval_id=? AND accepted=1 AND consumed=0",[&receipt],|r|r.get(0)).unwrap();
    assert_eq!(
        accepted_unused, 1,
        "deletion must retain billing authority as audit evidence"
    );
    assert!(matches!(
        lookup_approval(&db, &receipt),
        Err(Refusal::SessionRetired)
    ));
    assert!(matches!(
        decide_admission(&mut db, &mut run, stale_request, &p, Some(token)),
        AdmissionDecision::Refuse(Refusal::SessionRetired)
    ));
    assert_refused_before_send(
        permit.start_provider(
            &dispatch_owner,
            &client,
            tokio_util::sync::CancellationToken::new(),
        ),
        Refusal::SessionRetired,
    )
    .await;
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn native_paid_permit_sends_once_for_optional_routing_rate_and_inflight_rejections() {
    use futures::StreamExt;
    use squad_agents::openrouter::{DeadlineClass, StreamEvent};
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };
    for (status, message, metadata) in [
        (400, "Unsupported parameter: reasoning", json!({})),
        (
            404,
            "No endpoints found that can handle the requested parameters.",
            json!({}),
        ),
        (429, "Rate limit exceeded", json!({})),
        (
            402,
            "In-flight spending budget exhausted",
            json!({"limit_source":"openrouter_in_flight_budget"}),
        ),
    ] {
        let server = wiremock::MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("retry-after", "0")
                    .set_body_json(
                        json!({"error":{"code":status,"message":message,"metadata":metadata}}),
                    ),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let mut db = database(true);
        db.execute(
            "UPDATE catalog SET supported_params_json='[\"reasoning\"]'",
            [],
        )
        .unwrap();
        let invocation = |db: &Connection| {
            DispatchContract::build(
                db,
                DispatchSpec {
                    job_id: "paid-rejection".into(),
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
                        supports_reasoning: true,
                        supports_structured_output: false,
                        reasoning_effort: ReasoningEffort::Low,
                        reasoning_explicit: false,
                        response_format: None,
                        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
                    },
                },
            )
            .unwrap()
        };
        let mut run = RunBudget::open(&mut db, "run", Some(10000)).unwrap();
        let p = policy(10000);
        let request = AdmissionRequest::Job(JobContract::build(vec![invocation(&db)]).unwrap());
        let AdmissionDecision::NeedsApproval { review, .. } =
            decide_admission(&mut db, &mut run, request, &p, None)
        else {
            panic!("new paid job must ask")
        };
        let token = review.accept(&db).unwrap();
        let request = AdmissionRequest::Job(JobContract::build(vec![invocation(&db)]).unwrap());
        let AdmissionDecision::Run(funding) =
            decide_admission(&mut db, &mut run, request, &p, Some(token))
        else {
            panic!("accepted paid job must fund")
        };
        assert!(funding.quote().upper_bound_micros() > 0);
        let request = AdmissionRequest::Invocation(invocation(&db));
        let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
        else {
            panic!("funded invocation must start")
        };
        let before = squad_store::accounting::daily(&db, &day()).unwrap();
        let events = permit
            .start_provider(
                &owner(&db, &p),
                &client,
                tokio_util::sync::CancellationToken::new(),
            )
            .unwrap()
            .collect::<Vec<_>>()
            .await;
        assert!(
            events
                .iter()
                .any(|e| matches!(e, StreamEvent::AttemptFailed { .. })),
            "status {status}"
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, StreamEvent::Usage { .. } | StreamEvent::Metadata { .. })),
            "fixture has no receipt or generation id"
        );
        let after = squad_store::accounting::daily(&db, &day()).unwrap();
        assert_eq!(
            (after.reserved_micros, after.unknown_calls),
            (before.reserved_micros, before.unknown_calls + 1),
            "no-receipt rejection must retain its hold and record the unresolved sent call"
        );
        let requests = server.received_requests().await.unwrap();
        let first: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
        assert!(
            first.get("reasoning").is_some(),
            "optional-parameter refusal must exercise a reasoning-bearing request"
        );
        assert_eq!(
            requests.len(),
            1,
            "one native paid permit must send only one POST for status {status}"
        );
        assert_eq!(count(&db, "admission_starts"), 1);
    }
}
