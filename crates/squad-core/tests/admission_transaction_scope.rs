use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use serde_json::json;
use squad_agents::openrouter::{OpenRouterClient, ProbeRequest};
use squad_core::admission::*;
use squad_store::Store;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

struct Fixture {
    store: Store,
    db: Connection,
    temp: tempfile::TempDir,
}
fn fixture() -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("squad.db");
    let store = Store::open(&path).unwrap();
    let db = Connection::open(&path).unwrap();
    squad_store::schema::configure(&db).unwrap();
    db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES('vendor/model',65536,4096,?,'[]','2026-12-04T00:00:00Z')",[json!({"prompt":"0","completion":"0"}).to_string()]).unwrap();
    Fixture { temp, store, db }
}
fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 1000000,
        confirmation_threshold_micros: 1000000,
        force_review: false,
    }
}
fn contract(f: &Fixture) -> DispatchContract {
    f.store
        .call(|db| {
            Ok(DispatchContract::build_nonstream(
                db,
                NonstreamSpec {
                    job_id: "job".into(),
                    scope: "ping:16".into(),
                    request: ProbeRequest::ping("vendor/model", 16, None).unwrap(),
                },
            )
            .unwrap())
        })
        .unwrap()
}
fn rows(db: &Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}
async fn provider() -> (MockServer, OpenRouterClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id":"transaction-proof"})))
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    (server, client)
}

#[tokio::test]
async fn outer_rollback_removes_job_and_start_and_its_permit_cannot_send() {
    let mut f = fixture();
    let owner = AdmissionOwner::new(f.store.clone(), policy());
    let call = contract(&f);
    let mut run = RunBudget::open(&mut f.db, "run", Some(1000000)).unwrap();
    let tx =
        f.db.transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
    assert!(matches!(
        decide_admission_in(
            &tx,
            &mut run,
            AdmissionRequest::Job(JobContract::build(vec![call.clone()]).unwrap()),
            &policy(),
            None
        ),
        AdmissionDecision::Run(_)
    ));
    let AdmissionDecision::Run(permit) = decide_admission_in(
        &tx,
        &mut run,
        AdmissionRequest::Invocation(call),
        &policy(),
        None,
    ) else {
        panic!("same-transaction funded invocation")
    };
    assert_eq!(rows(&tx, "admission_jobs"), 1);
    assert_eq!(rows(&tx, "admission_starts"), 1);
    tx.rollback().unwrap();
    assert_eq!(rows(&f.db, "admission_jobs"), 0);
    assert_eq!(rows(&f.db, "admission_starts"), 0);
    assert_eq!(rows(&f.db, "spend_daily"), 0);
    assert_eq!(run.remaining(&f.db).unwrap(), Some(1000000));
    let (server, client) = provider().await;
    assert!(matches!(
        permit
            .start_nonstreaming(
                &owner,
                &client,
                CancellationToken::new(),
                Duration::from_secs(2)
            )
            .await,
        Err(ProviderStartError::Transport(
            squad_agents::openrouter::TransportError::AdmissionRefused { .. }
        ))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn outer_commit_publishes_exactly_one_usable_provider_permit() {
    let mut f = fixture();
    let owner = AdmissionOwner::new(f.store.clone(), policy());
    let call = contract(&f);
    let mut run = RunBudget::open(&mut f.db, "run", Some(1000000)).unwrap();
    let tx =
        f.db.transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
    assert!(matches!(
        decide_admission_in(
            &tx,
            &mut run,
            AdmissionRequest::Job(JobContract::build(vec![call.clone()]).unwrap()),
            &policy(),
            None
        ),
        AdmissionDecision::Run(_)
    ));
    let AdmissionDecision::Run(permit) = decide_admission_in(
        &tx,
        &mut run,
        AdmissionRequest::Invocation(call),
        &policy(),
        None,
    ) else {
        panic!("committed funded invocation")
    };
    tx.commit().unwrap();
    let (server, client) = provider().await;
    assert_eq!(
        permit
            .start_nonstreaming(
                &owner,
                &client,
                CancellationToken::new(),
                Duration::from_secs(2)
            )
            .await
            .unwrap()["id"],
        "transaction-proof"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    let consumed: i64 =
        f.db.query_row("SELECT consumed FROM admission_starts", [], |r| r.get(0))
            .unwrap();
    assert_eq!(consumed, 1);
}

#[test]
fn quote_only_on_read_only_connection_changes_no_ledger_or_authority() {
    let mut f = fixture();
    let mut run = RunBudget::open(&mut f.db, "run", Some(1000000)).unwrap();
    let call = contract(&f);
    let expected = JobContract::build(vec![call.clone()]).unwrap();
    let fingerprint = expected.quote().fingerprint().to_owned();
    let request = AdmissionRequest::Job(expected);
    let ro = Connection::open_with_flags(
        f.temp.path().join("squad.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let quoted = quote_only(&ro, &request).unwrap();
    assert_eq!(quoted.fingerprint(), fingerprint);
    for table in [
        "admission_jobs",
        "admission_starts",
        "admission_approvals",
        "spend_daily",
    ] {
        assert_eq!(rows(&f.db, table), 0, "{table}");
    }
    assert_eq!(run.remaining(&f.db).unwrap(), Some(1000000));
    // A preview creates no membership or start capability for a later dispatch.
    assert!(matches!(
        decide_admission(
            &mut f.db,
            &mut run,
            AdmissionRequest::Invocation(call),
            &policy(),
            None
        ),
        AdmissionDecision::Refuse(Refusal::InvalidQuote)
    ));
}

#[test]
fn review_recovery_exposes_only_receipt_identity_and_three_labelled_choices() {
    let recovery = review_recovery("stored-review-id");
    assert_eq!(recovery.details, json!({"receiptId":"stored-review-id"}));
    assert_eq!(recovery.options.len(), 3);
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    assert!(recovery.options[0].selected);
    assert_eq!(
        recovery
            .options
            .iter()
            .map(|option| option.key.as_str())
            .collect::<Vec<_>>(),
        vec!["r", "m", "Esc"]
    );
    for option in &recovery.options {
        assert!(!option.label.trim().is_empty());
    }
    assert!(recovery.options[0].label.contains("recommended"));
    assert!(matches!(
        recovery.options[2].action,
        squad_protocol::RecoveryAction::Cancel
    ));
}
