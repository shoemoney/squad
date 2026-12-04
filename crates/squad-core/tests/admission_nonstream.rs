use rusqlite::Connection;
use serde_json::{Value, json};
use squad_agents::openrouter::{OpenRouterClient, ProbeRequest, TransportError};
use squad_core::admission::*;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

struct Fixture {
    store: squad_store::Store,
    db: Connection,
    _temp: tempfile::TempDir,
}
impl std::ops::Deref for Fixture {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.db
    }
}
impl std::ops::DerefMut for Fixture {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.db
    }
}
fn database(paid: bool) -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("squad.db");
    let store = squad_store::Store::open(&path).unwrap();
    let db = Connection::open(&path).unwrap();
    squad_store::schema::configure(&db).unwrap();
    for model in ["vendor/model", "~vendor/model"] {
        db.execute("INSERT INTO catalog(slug,context_length,max_output,pricing_json,supported_params_json,fetched_at) VALUES(?,65536,4096,?,'[]','2026-12-04T00:00:00Z')",rusqlite::params![model,json!({"prompt":if paid {"0.000001"}else{"0"},"completion":if paid {"0.000002"}else{"0"}}).to_string()]).unwrap();
    }
    Fixture {
        _temp: temp,
        store,
        db,
    }
}

fn policy() -> AdmissionPolicy {
    AdmissionPolicy {
        daily_limit_micros: 10000000,
        confirmation_threshold_micros: 10000000,
        force_review: false,
    }
}
fn request(kind: &str) -> ProbeRequest {
    match kind {
        "ping" => ProbeRequest::ping("vendor/model", 16, None),
        "contest" => ProbeRequest::contest("vendor/model", "Reply with a bounded proof.", 16, None),
        "alias16" => ProbeRequest::alias("~vendor/model", 16, None),
        "alias2048" => ProbeRequest::alias("~vendor/model", 2048, None),
        _ => panic!("unknown fixture kind"),
    }
    .unwrap()
}
fn contract(db: &Fixture, kind: &str) -> DispatchContract {
    let kind = kind.to_owned();
    db.store
        .call(move |connection| {
            Ok(DispatchContract::build_nonstream(
                connection,
                NonstreamSpec {
                    job_id: "probe".into(),
                    scope: kind.clone(),
                    request: request(&kind),
                },
            )
            .unwrap())
        })
        .unwrap()
}

fn permit(db: &mut Connection, run: &mut RunBudget, contract: DispatchContract) -> RunPermit {
    let job = || AdmissionRequest::Job(JobContract::build(vec![contract.clone()]).unwrap());
    match decide_admission(db, run, job(), &policy(), None) {
        AdmissionDecision::Run(_) => {}
        AdmissionDecision::NeedsApproval { review, .. } => {
            let token = review.accept(db).unwrap();
            assert!(matches!(
                decide_admission(db, run, job(), &policy(), Some(token)),
                AdmissionDecision::Run(_)
            ));
        }
        other => panic!("funding failed: {other:?}"),
    }
    match decide_admission(
        db,
        run,
        AdmissionRequest::Invocation(contract),
        &policy(),
        None,
    ) {
        AdmissionDecision::Run(permit) => permit,
        other => panic!("invocation failed: {other:?}"),
    }
}
async fn server() -> (MockServer, OpenRouterClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"id":"fixture-id","choices":[{"message":{"content":"OK"}}]})),
        )
        .mount(&server)
        .await;
    let client =
        OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
    (server, client)
}

#[tokio::test]
async fn paid_and_free_ping_contest_and_alias_requests_use_exact_admitted_body() {
    for paid in [false, true] {
        for kind in ["ping", "contest", "alias16", "alias2048"] {
            let (server, client) = server().await;
            let mut db = database(paid);
            let contract = contract(&db, kind);
            let expected = contract.request_body().clone();
            assert!(!contract.is_streaming());
            assert_eq!(expected["stream"], false);
            assert_eq!(
                expected["max_tokens"],
                if kind == "alias2048" { 2048 } else { 16 }
            );
            assert_eq!(
                contract.quote().price_class(),
                if paid {
                    PriceClass::Paid
                } else {
                    PriceClass::Free
                }
            );
            let mut run = RunBudget::open(&mut db, "run", Some(10000000)).unwrap();
            let permit = permit(&mut db, &mut run, contract);
            let owner = AdmissionOwner::new(db.store.clone(), policy());
            let reply = permit
                .start_nonstreaming(
                    &owner,
                    &client,
                    CancellationToken::new(),
                    Duration::from_secs(2),
                )
                .await
                .unwrap();
            assert_eq!(reply["id"], "fixture-id");
            let requests = server.received_requests().await.unwrap();
            assert_eq!(requests.len(), 1, "{kind} paid={paid}");
            let actual: Value = serde_json::from_slice(&requests[0].body).unwrap();
            assert_eq!(actual, expected);
            if !paid {
                assert_eq!(
                    actual["provider"]["max_price"],
                    json!({"prompt":0.0,"completion":0.0,"request":0})
                );
            }
        }
    }
}

#[tokio::test]
async fn stale_prices_exhausted_daily_limit_and_cancel_send_no_nonstream_request() {
    for failure in ["repriced", "daily exhausted", "cancelled", "invalid price"] {
        let (server, client) = server().await;
        let mut db = database(true);
        let contract = contract(&db, "ping");
        let mut run = RunBudget::open(&mut db, "run", Some(10000000)).unwrap();
        let permit = permit(&mut db, &mut run, contract);
        let owner = AdmissionOwner::new(db.store.clone(), policy());
        let cancel = CancellationToken::new();
        match failure {
            "repriced" => {
                db.execute(
                    "UPDATE catalog SET pricing_json=?",
                    [json!({"prompt":"0.000003","completion":"0.000002"}).to_string()],
                )
                .unwrap();
            }
            "daily exhausted" => {
                db.execute("UPDATE spend_daily SET spent_micros=10000000", [])
                    .unwrap();
            }
            "cancelled" => cancel.cancel(),
            "invalid price" => {
                db.execute("UPDATE catalog SET pricing_json='{}'", [])
                    .unwrap();
            }
            _ => unreachable!(),
        }
        let error = permit
            .start_nonstreaming(&owner, &client, cancel, Duration::from_secs(2))
            .await
            .unwrap_err();
        match (failure, error) {
            ("cancelled", ProviderStartError::Transport(TransportError::Cancelled)) => {}
            (
                "repriced",
                ProviderStartError::Transport(TransportError::AdmissionRefused {
                    message,
                    receipt_id: Some(receipt),
                }),
            ) => {
                assert!(
                    message.contains("quote") || message.contains("review"),
                    "{message}"
                );
                let pending:i64=db.query_row("SELECT count(*) FROM admission_approvals WHERE approval_id=? AND accepted=0 AND consumed=0",[receipt],|r|r.get(0)).unwrap();
                assert_eq!(
                    pending, 1,
                    "repricing must expose a durable fresh-review action"
                );
            }
            (
                "daily exhausted",
                ProviderStartError::Transport(TransportError::AdmissionRefused {
                    message,
                    receipt_id: None,
                }),
            ) => {
                assert!(
                    message.contains(Refusal::DailyLimitReached.message()),
                    "{message}"
                );
            }
            (
                "invalid price",
                ProviderStartError::Transport(TransportError::AdmissionRefused {
                    receipt_id: None,
                    ..
                }),
            ) => {}
            (failure, other) => panic!("{failure}: wrong financial/transport routing: {other:?}"),
        }
        assert!(server.received_requests().await.unwrap().is_empty());
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let daily = squad_store::accounting::daily(&db, &today).unwrap();
        assert_eq!(
            daily.reserved_micros, 0,
            "definitely unsent work releases its hold"
        );
        assert_eq!(daily.unknown_calls, 0);
        assert_eq!(
            daily.spent_micros,
            if failure == "daily exhausted" {
                10000000
            } else {
                0
            }
        );
        assert_eq!(run.remaining(&db).unwrap(), Some(10000000));
        let state: (String, i64) = db
            .query_row("SELECT state,consumed FROM admission_starts", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(state, ("abandoned".into(), 0));
    }
}

#[test]
fn larger_alias_probe_requires_fresh_durable_review() {
    let mut db = database(true);
    let mut run = RunBudget::open(&mut db, "run", Some(10000000)).unwrap();
    let small = contract(&db, "alias16");
    drop(permit(&mut db, &mut run, small));
    let large = AdmissionRequest::Invocation(contract(&db, "alias2048"));
    let AdmissionDecision::NeedsApproval { review, reason } =
        decide_admission(&mut db, &mut run, large, &policy(), None)
    else {
        panic!("2048 is a separate larger invocation")
    };
    assert_eq!(reason, ApprovalReason::ChangedQuote);
    assert!(review.accept(&db).is_ok());
}

#[tokio::test]
async fn provider_rejections_keep_transport_identity_and_never_resend() {
    for status in [400, 402, 404, 429] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("retry-after", "0")
                    .set_body_json(json!({"error":{"code":status,"message":"fixture refusal"}})),
            )
            .mount(&server)
            .await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap();
        let mut db = database(true);
        let contract = contract(&db, "ping");
        let mut run = RunBudget::open(&mut db, "run", None).unwrap();
        let permit = permit(&mut db, &mut run, contract);
        let owner = AdmissionOwner::new(db.store.clone(), policy());
        let error = permit
            .start_nonstreaming(
                &owner,
                &client,
                CancellationToken::new(),
                Duration::from_secs(2),
            )
            .await
            .unwrap_err();
        let ProviderStartError::Transport(error) = error else {
            panic!("provider rejection became a local admission refusal")
        };
        assert!(
            matches!(error,TransportError::Failure {status:Some(actual),..} if actual==status),
            "{status}: {error:?}"
        );
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}
