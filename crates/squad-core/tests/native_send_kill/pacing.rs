//! Cross-process pacing recovery with authenticated HTTP 429 responses.
use super::*;
use squad_agents::openrouter::{DeadlineClass, StreamEvent};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

fn tournament_request() -> ChatRequest {
    let mut request = request();
    request.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
        visible_tokens: 4096,
    });
    request
}

fn paced_admit(store: &Store, grant: ExecutionGrant) -> NativeSendGrant {
    store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let mut run = RunBudget::open_in(&tx, "native-kill-run", Some(1_000_000)).unwrap();
            let decision =
                decide_native_send_in(&tx, &mut run, &grant, tournament_request(), &policy(), None);
            let NativeSendDecision::Run(send) = decision else {
                panic!("native admission: {decision:?}");
            };
            tx.commit()?;
            Ok(send)
        })
        .unwrap()
}

const PACING_DEFINITE_DB: &str = "SQUAD_NATIVE_PACING_DEFINITE_KILL_DB";

#[tokio::test]
async fn pacing_definite_rejection_child() {
    use squad_agents::openrouter::TransportError;

    let Some(path) = std::env::var_os(PACING_DEFINITE_DB).map(std::path::PathBuf::from) else {
        return;
    };
    let (store, grant) = fixture(&path);
    let grant = prepare(&store, grant);
    let first = paced_admit(&store, grant.clone());
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(408)
                .insert_header("retry-after", "30")
                .set_body_json(serde_json::json!({"id": "gen-pacing-definite"})),
        )
        .mount(&server)
        .await;
    let owner = AdmissionOwner::new(store.clone(), policy());
    let client = OpenRouterClient::new(
        &format!("{}/pacing-definite-child/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let mut stream = first.start_provider(&owner, &client, CancellationToken::new());
    tokio::time::timeout(Duration::from_secs(10), async {
        while let Some(event) = stream.next().await {
            if let StreamEvent::AttemptFailed { error, .. } = event {
                assert!(matches!(
                    error,
                    TransportError::Failure {
                        status: Some(408),
                        ..
                    }
                ));
                assert_eq!(server.received_requests().await.unwrap().len(), 1);
                let conn = Connection::open(&path).unwrap();
                let (state, zero, logical): (String, bool, String) = conn
                    .query_row(
                        "SELECT s.state,s.generation_no_charge,a.outcome
                     FROM admission_starts s JOIN attempts a
                       ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )
                    .unwrap();
                assert_eq!(
                    (state.as_str(), zero, logical.as_str()),
                    ("unknown", false, "failed")
                );
                assert_hold_invariant(&conn);
                std::fs::write(
                    path.with_extension("grant.json"),
                    serde_json::to_vec(&grant).unwrap(),
                )
                .unwrap();
                std::process::exit(73);
            }
        }
        panic!("the first generation must record a definite HTTP 408");
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn pacing_reopen_inherits_definite_rejection_retry_after_in_next_generation() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("pacing-definite.sqlite");
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "pacing::pacing_definite_rejection_child",
            "--nocapture",
        ])
        .env(PACING_DEFINITE_DB, &path)
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(73),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let original: ExecutionGrant =
        serde_json::from_slice(&std::fs::read(path.with_extension("grant.json")).unwrap()).unwrap();
    let store = Store::open(&path).unwrap();
    let reclaimed = store
        .call(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let pending = restore_admission_in(&tx).unwrap();
            assert_eq!(pending.len(), 1, "408 retains its possible charge");
            let now = chrono::Utc::now();
            squad_store::leases::recover(&tx, true, now)?;
            let grant =
                squad_store::leases::claim(&tx, original.work.work_id, &original.owner, now, None)?
                    .unwrap();
            assert_eq!(
                grant.work.attempt, 2,
                "408 consumed the first logical attempt"
            );
            tx.commit()?;
            Ok(grant)
        })
        .unwrap();
    let grant = prepare(&store, reclaimed);
    let next = paced_admit(&store, grant.clone());
    assert_eq!(next.send_ordinal(), 1);
    let conn = Connection::open(&path).unwrap();
    let until = accounting::native_pacing_state(&conn, &grant)
        .unwrap()
        .retry_not_before_ms
        .expect("new generation must inherit the definite rejection cooldown");
    let remaining =
        Duration::from_millis(until.saturating_sub(chrono::Utc::now().timestamp_millis()) as u64);
    assert!(remaining > Duration::from_secs(2));
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/event-stream")
                .set_body_string("data: {\"id\":\"after-408-reopen\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":\"stop\"}],\"usage\":{\"cost\":0.000001}}\n\ndata: [DONE]\n\n"),
        )
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(
        &format!("{}/pacing-definite-parent/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let owner = AdmissionOwner::new(store, policy());
    tokio::time::pause();
    let mut stream = next.start_provider(&owner, &client, CancellationToken::new());
    assert!(matches!(
        stream.next().await,
        Some(StreamEvent::ResponseMetadata { .. })
    ));
    assert!(matches!(
        stream.next().await,
        Some(StreamEvent::RateLimitWait { elapsed_ms: 0 })
    ));
    tokio::time::advance(Duration::from_secs(2)).await;
    assert!(
        tokio::time::timeout(Duration::from_millis(100), stream.next())
            .await
            .is_err(),
        "reopening during Retry-After cannot send immediately",
    );
    assert!(server.received_requests().await.unwrap().is_empty());
    tokio::time::advance(remaining + Duration::from_secs(1)).await;
    tokio::time::resume();
    let events = tokio::time::timeout(Duration::from_secs(8), stream.collect::<Vec<_>>())
        .await
        .unwrap();
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::Complete { .. })),
        "{events:?}"
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    owner.flush_cleanup().unwrap();
    assert_eq!(unknown_recovery(&conn).unwrap().len(), 1);
    assert_hold_invariant(&conn);
}
