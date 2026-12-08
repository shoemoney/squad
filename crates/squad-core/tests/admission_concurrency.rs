use rusqlite::Connection;
use serde_json::json;
use squad_agents::openrouter::ProbeRequest;
use squad_core::admission::*;
use std::sync::{Arc, Barrier};

fn open(path: &std::path::Path) -> Connection {
    let db = Connection::open(path).unwrap();
    squad_store::schema::configure(&db).unwrap();
    db
}
fn fixture() -> (tempfile::TempDir, Connection) {
    let temp = tempfile::tempdir().unwrap();
    let mut db = open(&temp.path().join("squad.db"));
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')",[json!({"prompt":"0","completion":"0","request":"0.000001"}).to_string()]).unwrap();
    (temp, db)
}
fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1,
        confirmation_threshold_micros: 1,
        force_review: false,
    }
}
fn job(db: &Connection, id: &str) -> JobContract {
    let call = DispatchContract::build_nonstream(
        db,
        NonstreamSpec {
            job_id: id.into(),
            scope: format!("{id}:probe:16"),
            request: ProbeRequest::ping("vendor/model", 16, None).unwrap(),
        },
    )
    .unwrap();
    assert_eq!(call.quote().upper_bound_micros(), 1);
    JobContract::build(vec![call]).unwrap()
}
fn accept(db: &mut Connection, run: &mut RunBudget, id: &str) -> ApprovalToken {
    let request = AdmissionRequest::Job(job(db, id));
    let AdmissionDecision::NeedsApproval { review, .. } =
        decide_admission(db, run, request, &policy(), None)
    else {
        panic!("new paid job must request exact approval")
    };
    review.accept(db).unwrap()
}
fn ledger(db: &Connection) -> (i64, i64, i64) {
    let debit = db
        .query_row(
            "SELECT debited_micros FROM admission_runs WHERE run_id='shared'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let reserved = db
        .query_row(
            "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let jobs = db
        .query_row("SELECT count(*) FROM admission_jobs", [], |r| r.get(0))
        .unwrap();
    (debit, reserved, jobs)
}

#[test]
fn two_connections_to_the_same_run_cannot_spend_its_last_micro_twice() {
    let (temp, mut db) = fixture();
    let path = temp.path().join("squad.db");
    let mut second = open(&path);
    let mut a = RunBudget::open(&mut db, "shared", Some(1)).unwrap();
    let mut b = RunBudget::open(&mut second, "shared", Some(1)).unwrap();
    let a_token = accept(&mut db, &mut a, "a");
    let b_token = accept(&mut second, &mut b, "b");
    let a_request = AdmissionRequest::Job(job(&db, "a"));
    let b_request = AdmissionRequest::Job(job(&second, "b"));
    let barrier = Arc::new(Barrier::new(2));
    let other = barrier.clone();
    let worker = std::thread::spawn(move || {
        other.wait();
        decide_admission(&mut second, &mut b, b_request, &policy(), Some(b_token))
    });
    barrier.wait();
    let left = decide_admission(&mut db, &mut a, a_request, &policy(), Some(a_token));
    let outcomes = [left, worker.join().unwrap()];
    assert_eq!(
        outcomes
            .iter()
            .filter(|d| matches!(d, AdmissionDecision::Run(_)))
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|d| matches!(
                d,
                AdmissionDecision::Refuse(
                    Refusal::CallerCeilingExceeded | Refusal::DailyLimitReached
                )
            ))
            .count(),
        1
    );
    assert_eq!(ledger(&db), (1, 1, 1));
    assert_eq!(a.remaining(&db).unwrap(), Some(0));
    assert!(matches!(
        RunBudget::open(&mut db, "shared", Some(2)),
        Err(Refusal::CallerCeilingExceeded)
    ));
    assert!(matches!(
        RunBudget::open(&mut db, "shared", None),
        Err(Refusal::CallerCeilingExceeded)
    ));
    assert_eq!(ledger(&db), (1, 1, 1));
    drop(a);
    let reopened = RunBudget::open(&mut db, "shared", Some(1)).unwrap();
    assert_eq!(reopened.remaining(&db).unwrap(), Some(0));
}

#[test]
fn independently_looked_up_same_receipt_can_fund_only_once() {
    let (temp, mut db) = fixture();
    let mut second = open(&temp.path().join("squad.db"));
    let mut a = RunBudget::open(&mut db, "shared", Some(1)).unwrap();
    let mut b = RunBudget::open(&mut second, "shared", Some(1)).unwrap();
    let accepted = accept(&mut db, &mut a, "same-job");
    let receipt = accepted.receipt_id().to_owned();
    let a_token = lookup_approval(&db, &receipt).unwrap();
    let b_token = lookup_approval(&second, &receipt).unwrap();
    drop(accepted);
    let a_request = AdmissionRequest::Job(job(&db, "same-job"));
    let b_request = AdmissionRequest::Job(job(&second, "same-job"));
    let barrier = Arc::new(Barrier::new(2));
    let other = barrier.clone();
    let worker = std::thread::spawn(move || {
        other.wait();
        decide_admission(&mut second, &mut b, b_request, &policy(), Some(b_token))
    });
    barrier.wait();
    let left = decide_admission(&mut db, &mut a, a_request, &policy(), Some(a_token));
    let outcomes = [left, worker.join().unwrap()];
    assert_eq!(
        outcomes
            .iter()
            .filter(|d| matches!(d, AdmissionDecision::Run(_)))
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|d| matches!(
                d,
                AdmissionDecision::Refuse(
                    Refusal::AcceptedQuoteExhausted
                        | Refusal::CallerCeilingExceeded
                        | Refusal::DailyLimitReached
                        | Refusal::InvalidQuote
                )
            ))
            .count(),
        1
    );
    assert_eq!(ledger(&db), (1, 1, 1));
    let consumed: i64 = db
        .query_row(
            "SELECT consumed FROM admission_approvals WHERE approval_id=?",
            [&receipt],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(consumed, 1);
    assert!(lookup_approval(&db, &receipt).is_err());
    let approvals: i64 = db
        .query_row("SELECT count(*) FROM admission_approvals", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        approvals, 1,
        "a receipt race must not create fresh authority"
    );
}
