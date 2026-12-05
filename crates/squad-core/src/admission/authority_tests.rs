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

pub(super) fn queued_policy_fixture() -> (
    tempfile::TempDir,
    squad_store::Store,
    RunPermit,
    AdmissionPolicy,
) {
    let mut db = database(true);
    let p = policy(100_000);
    let mut run = RunBudget::open(&mut db, "queued-policy", Some(100_000)).unwrap();
    drop(funded(&mut db, &mut run, "job", &["scope"], &p));
    let request = AdmissionRequest::Invocation(call(&db, "job", "scope"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded invocation")
    };
    let store = squad_store::Store::open(db.path().unwrap()).unwrap();
    let TestDb { db, _temp } = db;
    drop(db);
    (_temp, store, permit, p)
}

#[test]
fn third_revision_replacement_refuses_prepared_starts_until_explicit_abandonment() {
    for whole_job in [true, false] {
        let mut db = database(true);
        let p = policy(100_000);
        let mut run = RunBudget::open(&mut db, "replacement-run", Some(100_000)).unwrap();
        drop(funded(&mut db, &mut run, "job", &["old", "next"], &p));
        let request = AdmissionRequest::Invocation(call(&db, "job", "old"));
        let AdmissionDecision::Run(prepared) =
            decide_admission(&mut db, &mut run, request, &p, None)
        else {
            panic!("funded original invocation")
        };
        let old_id = prepared.start_id().unwrap().to_owned();
        drop(prepared);
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [json!({"prompt":"0.0000005","completion":"0"}).to_string()],
        )
        .unwrap();
        let replacement = |db: &Connection| {
            if whole_job {
                AdmissionRequest::Job(job(db, "job", &["next"]))
            } else {
                AdmissionRequest::Invocation(call(db, "job", "next"))
            }
        };
        // Explicitly accept the changed quote so this reaches replacement,
        // rather than passing because an unrelated price review stopped it.
        let request = replacement(&db);
        let mut reviewed = policy(100_000);
        reviewed.force_review = true;
        let AdmissionDecision::NeedsApproval { review, .. } =
            decide_admission(&mut db, &mut run, request, &reviewed, None)
        else {
            panic!("changed quote review")
        };
        let token = review.accept(&db).unwrap();
        let approval_id = token.receipt_id().to_owned();
        let before = replacement_money(&db);
        let request = replacement(&db);
        assert!(
            matches!(
                decide_admission(&mut db, &mut run, request, &p, Some(token)),
                AdmissionDecision::Refuse(Refusal::PreparedStartOutstanding)
            ),
            "whole_job={whole_job}"
        );
        assert_eq!(replacement_money(&db), before);
        assert!(
            !db.query_row(
                "SELECT consumed FROM admission_approvals WHERE approval_id=?",
                [&approval_id],
                |r| r.get::<_, bool>(0)
            )
            .unwrap()
        );
        assert!(super::super::abandon_prepared(&mut db, &old_id).unwrap());
        let abandoned = replacement_money(&db);
        assert!(!super::super::abandon_prepared(&mut db, &old_id).unwrap());
        assert_eq!(replacement_money(&db), abandoned, "abandon restores once");
        let request = replacement(&db);
        let token = lookup_approval(&db, &approval_id).unwrap();
        let AdmissionDecision::Run(replacement_permit) =
            decide_admission(&mut db, &mut run, request, &p, Some(token))
        else {
            panic!("replacement must succeed after old prepared start is abandoned")
        };
        drop(replacement_permit);
        super::super::restore_admission(&mut db).unwrap();
        assert_eq!(replacement_money(&db), (0, 0, 0, 0));
    }
}

fn replacement_money(db: &Connection) -> (i64, i64, i64, i64) {
    db.query_row("SELECT COALESCE((SELECT SUM(spent_micros) FROM spend_daily),0),COALESCE((SELECT SUM(reserved_micros) FROM spend_daily),0),COALESCE((SELECT SUM(unknown_calls) FROM spend_daily),0),COALESCE((SELECT SUM(debited_micros) FROM admission_runs),0)", [], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap()
}

#[test]
fn dropped_raw_permit_explicit_abandonment_releases_once() {
    let mut db = database(true);
    let p = policy(100_000);
    let mut run = RunBudget::open(&mut db, "manual-run", Some(100_000)).unwrap();
    drop(funded(&mut db, &mut run, "job", &["scope"], &p));
    let request = AdmissionRequest::Invocation(call(&db, "job", "scope"));
    let AdmissionDecision::Run(permit) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded invocation")
    };
    let id = permit.start_id().unwrap().to_owned();
    let owner = owner(&db, &p);
    let before = replacement_money(&db);
    assert!(before.1 > 0);
    drop(permit);
    owner.flush_cleanup().unwrap();
    assert_eq!(
        replacement_money(&db),
        before,
        "raw permit has no owned cleanup Store"
    );
    assert!(super::super::abandon_prepared(&mut db, &id).unwrap());
    owner.flush_cleanup().unwrap();
    assert_eq!(replacement_money(&db), (0, 0, 0, 0));
    assert!(!super::super::abandon_prepared(&mut db, &id).unwrap());
    owner.flush_cleanup().unwrap();
    assert_eq!(replacement_money(&db), (0, 0, 0, 0));
}

mod replacement_kills {
    use super::*;

    fn request(db: &Connection, whole: bool) -> AdmissionRequest {
        if whole {
            AdmissionRequest::Job(job(db, "job", &["next"]))
        } else {
            AdmissionRequest::Invocation(call(db, "job", "next"))
        }
    }

    fn setup(path: &std::path::Path, whole: bool) {
        let mut db = Connection::open(path).unwrap();
        initialize(&mut db, true);
        let mut run = RunBudget::open(&mut db, "replacement-kill", Some(100_000)).unwrap();
        let p = policy(100_000);
        drop(funded(&mut db, &mut run, "job", &["old", "next"], &p));
        let old = AdmissionRequest::Invocation(call(&db, "job", "old"));
        let AdmissionDecision::Run(old) = decide_admission(&mut db, &mut run, old, &p, None) else {
            panic!("old invocation")
        };
        let id = old.start_id().unwrap().to_owned();
        drop(old);
        super::super::super::abandon_prepared(&mut db, &id).unwrap();
        db.execute(
            "UPDATE catalog SET pricing_json=?",
            [json!({"prompt":"0.0000005","completion":"0"}).to_string()],
        )
        .unwrap();
        let mut p = policy(100_000);
        p.force_review = true;
        let replacement = request(&db, whole);
        let AdmissionDecision::NeedsApproval { review, .. } =
            decide_admission(&mut db, &mut run, replacement, &p, None)
        else {
            panic!("replacement review")
        };
        review.accept(&db).unwrap();
    }

    fn snapshot(db: &Connection) -> String {
        let mut output = Vec::new();
        for table in [
            "admission_runs",
            "admission_jobs",
            "admission_approvals",
            "admission_starts",
            "spend_daily",
        ] {
            let mut query = db
                .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
                .unwrap();
            let columns = query.column_count();
            let rows = query
                .query_map([], |row| {
                    Ok((0..columns)
                        .map(|index| format!("{:?}", row.get_ref(index).unwrap()))
                        .collect::<Vec<_>>())
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            output.push((table, rows));
        }
        format!("{output:?}")
    }

    #[test]
    fn replacement_writer_child() {
        let Ok(path) = std::env::var("SQUAD_REPLACEMENT_KILL_DB") else {
            return;
        };
        let whole = std::env::var("SQUAD_REPLACEMENT_WHOLE").unwrap() == "true";
        let mut db = Connection::open(path).unwrap();
        let mut run = RunBudget::open(&mut db, "replacement-kill", Some(100_000)).unwrap();
        let approval: String = db
            .query_row(
                "SELECT approval_id FROM admission_approvals WHERE accepted=1 AND consumed=0",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let token = lookup_approval(&db, &approval).unwrap();
        let replacement = request(&db, whole);
        assert!(matches!(
            decide_admission(
                &mut db,
                &mut run,
                replacement,
                &policy(100_000),
                Some(token)
            ),
            AdmissionDecision::Run(_)
        ));
        panic!("replacement checkpoint was not reached")
    }

    #[test]
    fn replacement_kills_preserve_atomic_money_after_old_start_abandonment() {
        for (whole, stages) in [
            (
                false,
                vec![
                    "admission.invocation_release",
                    "admission.invocation_reserve",
                    "admission.invocation_debit",
                    "admission.invocation_job",
                    "admission.job_remaining",
                    "admission.start",
                    "admission.before_commit",
                    "admission.after_commit",
                ],
            ),
            (
                true,
                vec![
                    "admission.funding_release",
                    "admission.funding_delete",
                    "admission.funding_reserve",
                    "admission.funding_debit",
                    "admission.funding_job",
                    "admission.before_commit",
                    "admission.after_commit",
                ],
            ),
        ] {
            for stage in stages {
                let temp = tempfile::tempdir().unwrap();
                let path = temp.path().join("replacement.sqlite");
                setup(&path, whole);
                let db = Connection::open(&path).unwrap();
                let before = snapshot(&db);
                drop(db);
                let output = std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "admission::authority::tests::replacement_kills::replacement_writer_child",
                        "--exact",
                        "--nocapture",
                    ])
                    .env("SQUAD_REPLACEMENT_KILL_DB", &path)
                    .env("SQUAD_REPLACEMENT_WHOLE", whole.to_string())
                    .env("SQUAD_ADMISSION_KILL_AT", stage)
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(73),
                    "whole={whole}/{stage}: {} {}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                let mut db = Connection::open(&path).unwrap();
                if stage != "admission.after_commit" {
                    assert_eq!(
                        snapshot(&db),
                        before,
                        "partial replacement whole={whole}/{stage}"
                    );
                } else {
                    let bound = call(&db, "job", "next").quote().upper_bound_micros() as i64;
                    assert_eq!(replacement_money(&db), (0, bound, 0, bound));
                    let (remaining, held): (i64, i64) = db
                        .query_row(
                            "SELECT remaining_micros,held_micros FROM admission_jobs",
                            [],
                            |r| Ok((r.get(0)?, r.get(1)?)),
                        )
                        .unwrap();
                    assert_eq!(
                        (remaining, held),
                        if whole { (bound, bound) } else { (0, 0) }
                    );
                }
                assert!(
                    super::super::super::restore_admission(&mut db)
                        .unwrap()
                        .is_empty()
                );
                assert_eq!(replacement_money(&db), (0, 0, 0, 0));
                let recovered = snapshot(&db);
                assert!(
                    super::super::super::restore_admission(&mut db)
                        .unwrap()
                        .is_empty()
                );
                assert_eq!(snapshot(&db), recovered, "second recovery is idempotent");
            }
        }
    }
}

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
    let original = call(&db, "job", "one");
    let request = AdmissionRequest::Invocation(original.clone());
    let AdmissionDecision::Run(first) = decide_admission(&mut db, &mut run, request, &p, None)
    else {
        panic!("funded first invocation")
    };
    // This case preserves a consumed, possibly sent share. An unsent prepared
    // share must instead be explicitly abandoned before replacement.
    assert!(matches!(
        send_gate(&mut db, first.start_id().unwrap(), &original, &p, None).unwrap(),
        GateDecision::Allowed
    ));
    drop(first);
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
    let consumed_id = permit.id.clone();
    let frozen_contract = permit.contract.clone().unwrap();
    let mut stream = permit
        .start_provider(
            &owner(&db, &p),
            &client,
            tokio_util::sync::CancellationToken::new(),
        )
        .unwrap();
    while stream.next().await.is_some() {}
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    assert!(matches!(
        send_gate(&mut db, &consumed_id, &frozen_contract, &p, None).unwrap(),
        GateDecision::Refused {
            reason: Refusal::PermitConsumed,
            receipt_id: None
        }
    ));
    assert_eq!(
        Refusal::PermitConsumed.public_code(),
        squad_protocol::ErrorCode::STALE_WORK_ATTEMPT
    );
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
            (0, before.unknown_calls),
            "an authentic terminal rejection without billing evidence settles its own hold before any new admission"
        );
        assert!(before.reserved_micros > 0);
        assert_eq!(after.spent_micros, before.spent_micros);
        let saved: (String, i64) = db
            .query_row(
                "SELECT state,outcome_status FROM admission_starts",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(saved, ("settled".into(), i64::from(status)));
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

#[test]
fn oversized_receipt_blocks_funded_followup_at_admission() {
    oversized_receipt_blocks_funded_followup(false);
}

#[test]
fn oversized_receipt_blocks_prepared_followup_at_send() {
    oversized_receipt_blocks_funded_followup(true);
}

fn oversized_receipt_blocks_funded_followup(already_prepared: bool) {
    let mut db = database(true);
    let p = policy(100_000);
    let first = call(&db, "catalog-proof", "first");
    let second = call(&db, "catalog-proof", "second");
    let a = first.quote().upper_bound_micros();
    let b = second.quote().upper_bound_micros();
    assert!(b >= 2);
    let cap = a + b;
    let actual = a + b / 2;
    let mut run = RunBudget::open(&mut db, "catalog-proof", Some(cap)).unwrap();
    drop(funded(
        &mut db,
        &mut run,
        "catalog-proof",
        &["first", "second"],
        &p,
    ));
    let AdmissionDecision::Run(sent) = decide_admission(
        &mut db,
        &mut run,
        AdmissionRequest::Invocation(first.clone()),
        &p,
        None,
    ) else {
        panic!("first call admitted")
    };
    let first_id = sent.start_id().unwrap();
    assert!(matches!(
        send_gate(&mut db, first_id, &first, &p, None),
        Ok(GateDecision::Allowed)
    ));
    let earlier_permit = if already_prepared {
        let AdmissionDecision::Run(permit) = decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(second.clone()),
            &p,
            None,
        ) else {
            panic!("second call fits before the first receipt")
        };
        Some(permit)
    } else {
        None
    };
    let receipt = ProviderReceipt::from_usage(
        Some("catalog-first"),
        &squad_agents::openrouter::Usage {
            cost: Some(actual as f64 / 1e6),
            ..Default::default()
        },
    )
    .unwrap()
    .unwrap();
    settle(&mut db, first_id, &receipt).unwrap();
    assert_eq!(run.remaining(&db).unwrap(), Some(0));
    if let Some(prepared) = earlier_permit {
        let id = prepared.start_id().unwrap();
        assert!(
            matches!(
                send_gate(&mut db, id, &second, &p, None),
                Ok(GateDecision::Refused {
                    reason: Refusal::CallerCeilingExceeded,
                    ..
                })
            ),
            "prepared continuation must be refused at the POST gate"
        );
        assert!(
            !abandon_prepared(&mut db, id).unwrap(),
            "gate already released the unsent hold"
        );
    } else {
        assert!(
            matches!(
                decide_admission(
                    &mut db,
                    &mut run,
                    AdmissionRequest::Invocation(second),
                    &p,
                    None
                ),
                AdmissionDecision::Refuse(Refusal::CallerCeilingExceeded)
            ),
            "unused funded scope must still fit after an oversized receipt"
        );
        abandon_job(&mut db, "catalog-proof", "catalog-proof").unwrap();
    }
    assert_eq!(run.remaining(&db).unwrap(), Some(cap - actual));
    assert_eq!(
        squad_store::accounting::daily(&db, &day())
            .unwrap()
            .spent_micros,
        actual as i64
    );
}

#[tokio::test]
async fn nonstreaming_start_preserves_typed_daily_and_quote_refusals_without_post() {
    use squad_agents::openrouter::ProbeRequest;
    use std::time::Duration;
    use tokio_util::sync::CancellationToken;

    for (expected, cleanup_fault) in [
        (Refusal::DailyLimitReached, false),
        (Refusal::ApprovalRequired, false),
        (Refusal::DailyLimitReached, true),
    ] {
        let mut db = database(true);
        let policy = policy(100_000);
        let contract = DispatchContract::build_nonstream(
            &db,
            NonstreamSpec {
                job_id: "ping-review9".into(),
                scope: "vendor/model".into(),
                request: ProbeRequest::ping("vendor/model", 16, None).unwrap(),
            },
        )
        .unwrap();
        let mut run = RunBudget::open(&mut db, "ping-review9", Some(100_000)).unwrap();
        let request = || AdmissionRequest::Job(JobContract::build(vec![contract.clone()]).unwrap());
        let funding = match decide_admission(&mut db, &mut run, request(), &policy, None) {
            AdmissionDecision::Run(permit) => permit,
            AdmissionDecision::NeedsApproval { review, .. } => {
                let token = review.accept(&db).unwrap();
                match decide_admission(&mut db, &mut run, request(), &policy, Some(token)) {
                    AdmissionDecision::Run(permit) => permit,
                    AdmissionDecision::Refuse(reason) => panic!("funding refused: {reason:?}"),
                    AdmissionDecision::NeedsApproval { reason, .. } => {
                        panic!("funding needs a second review: {reason:?}")
                    }
                }
            }
            AdmissionDecision::Refuse(reason) => panic!("funding refused: {reason:?}"),
        };
        drop(funding);
        let AdmissionDecision::Run(permit) = decide_admission(
            &mut db,
            &mut run,
            AdmissionRequest::Invocation(contract),
            &policy,
            None,
        ) else {
            panic!("expected invocation permit");
        };
        if expected == Refusal::ApprovalRequired {
            db.execute("UPDATE catalog SET pricing_json=?", [prices(false)])
                .unwrap();
        }
        let owner = owner(&db, &policy);
        if expected == Refusal::DailyLimitReached {
            owner.set_policy(AdmissionPolicy {
                daily_limit_micros: 0,
                ..policy
            });
        }
        let before = squad_store::accounting::daily(&db, &day()).unwrap();
        if cleanup_fault {
            db.execute_batch(
                "CREATE TRIGGER reject_refused_permit_cleanup
                 BEFORE UPDATE OF state ON admission_starts WHEN NEW.state='abandoned'
                 BEGIN SELECT RAISE(ABORT, 'fixture failed abandonment'); END;",
            )
            .unwrap();
        }
        let server = wiremock::MockServer::start().await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let result = permit
            .start_nonstreaming(
                &owner,
                &client,
                CancellationToken::new(),
                Duration::from_secs(5),
            )
            .await;
        match (expected, result) {
            (
                Refusal::DailyLimitReached,
                Err(ProviderStartError::Admission(Refusal::DailyLimitReached)),
            ) => {}
            (
                Refusal::ApprovalRequired,
                Err(ProviderStartError::AdmissionReview { receipt_id }),
            ) => {
                assert_eq!(db.query_row(
                    "SELECT COUNT(*) FROM admission_approvals WHERE approval_id=? AND accepted=0 AND consumed=0",
                    [receipt_id], |row| row.get::<_, u32>(0),
                ).unwrap(), 1);
            }
            (expected, actual) => panic!("expected {expected:?}, got {actual:?}"),
        }
        if cleanup_fault {
            assert_eq!(squad_store::accounting::daily(&db, &day()).unwrap(), before);
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM admission_starts WHERE state='prepared'",
                    [],
                    |row| row.get::<_, u32>(0),
                )
                .unwrap(),
                1
            );
        }
        owner.flush_cleanup().unwrap();
        assert!(server.received_requests().await.unwrap().is_empty());
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM admission_starts WHERE sent_at IS NOT NULL",
                [],
                |row| row.get::<_, u32>(0)
            )
            .unwrap(),
            0
        );
    }
}
