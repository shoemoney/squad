use super::*;

#[tokio::test]
async fn native_tournament_wait_credit_is_generation_cumulative_across_physical_429s() {
    use futures::StreamExt;
    use squad_agents::openrouter::{DeadlineClass, OpenRouterClient, StreamEvent};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let (_dir, store, mut db, mut grant) = fixture();
    let mut req = request();
    // This is the transport profile, independent of the smaller actual wire
    // output bound in this paid-generation ledger fixture.
    req.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
        visible_tokens: 4096,
    });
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
    let mut run = RunBudget::open_in(&tx, "tournament-credit", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("paid profile first wire")
    };
    tx.commit().unwrap();
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let sequence = calls.clone();
    Mock::given(method("POST")).respond_with(move|_:&wiremock::Request| {
        if sequence.fetch_add(1,Ordering::SeqCst)<2 {
            ResponseTemplate::new(429).insert_header("retry-after","1").set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}}))
        } else {
            ResponseTemplate::new(200).insert_header("content-type","text/event-stream").set_body_string("data: {\"id\":\"credit-final\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"credit-final\",\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":18,\"completion_tokens\":1,\"cost\":0.000001}}\n\ndata: [DONE]\n\n")
        }
    }).mount(&server).await;
    let client = OpenRouterClient::new(
        &format!("{}/cumulative-credit/api/v1/", server.uri()),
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
    assert_eq!(calls.load(Ordering::SeqCst), 3, "{events:?}");
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::Complete { attempt: 1 })),
        "{events:?}"
    );
    let waits = events
        .iter()
        .filter_map(|event| match event {
            StreamEvent::RateLimitWait { elapsed_ms } => Some(*elapsed_ms),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        waits.len() >= 4,
        "both separate shared cooldowns report progress: {waits:?}"
    );
    assert!(
        waits.windows(2).all(|pair| pair[0] <= pair[1]),
        "generation-cumulative credit must never reset between physical scopes: {waits:?}"
    );
    assert!(
        waits.last().is_some_and(|total| *total >= 1500),
        "both real one-second waits count once: {waits:?}"
    );
    assert!(
        waits
            .last()
            .is_some_and(|total| *total <= squad_protocol::constants::TOURNAMENT_WAIT_CREDIT_MS),
        "one shared credit budget: {waits:?}"
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        3
    );
}

#[tokio::test]
async fn native_physical_sends_keep_five_fifteen_fortyfive_fallback_pacing() {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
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
    let mut run = RunBudget::open_in(&tx, "fallback-pacing", Some(1_000_000)).unwrap();
    let NativeSendDecision::Run(send) =
        decide_native_send_in(&tx, &mut run, &grant, req, &policy, None)
    else {
        panic!("paid first physical send")
    };
    tx.commit().unwrap();
    let server = MockServer::start().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let sequence = calls.clone();
    Mock::given(method("POST")).respond_with(move|_:&wiremock::Request| {
        if sequence.fetch_add(1,Ordering::SeqCst)<3 {
            // Deliberately no Retry-After: this exercises fallback ordinal pacing.
            ResponseTemplate::new(429).set_body_json(serde_json::json!({"error":{"code":429,"message":"rate limited"}}))
        } else {
            ResponseTemplate::new(200).insert_header("content-type","text/event-stream").set_body_string("data: {\"id\":\"fallback-final\",\"choices\":[{\"delta\":{\"content\":\"done\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"fallback-final\",\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":18,\"completion_tokens\":1,\"cost\":0.000001}}\n\ndata: [DONE]\n\n")
        }
    }).mount(&server).await;
    let client = OpenRouterClient::new(
        &format!("{}/fallback-pacing/api/v1/", server.uri()),
        "fixture",
    )
    .unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let mut stream =
        send.start_provider(&owner, &client, tokio_util::sync::CancellationToken::new());
    let mut delays = Vec::new();
    let mut complete = false;
    while let Some(event) = tokio::time::timeout(std::time::Duration::from_secs(5), stream.next())
        .await
        .unwrap()
    {
        match event {
            StreamEvent::RetryAfter { delay } => {
                delays.push(delay);
                // Pause only after the response was received, then resume before
                // polling more real socket I/O; no 65-second wall-clock sleep.
                tokio::time::pause();
                tokio::time::advance(delay + std::time::Duration::from_millis(1)).await;
                tokio::time::resume();
            }
            StreamEvent::Complete { attempt: 1 } => complete = true,
            StreamEvent::AttemptFailed { error, .. } => {
                panic!("unexpected terminal failure: {error:?}")
            }
            _ => (),
        }
    }
    drop(stream);
    owner.flush_cleanup().unwrap();
    assert!(complete);
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    assert_eq!(delays.len(), 3);
    for (delay, (low, high)) in delays
        .iter()
        .zip([(4500, 5500), (13500, 16500), (40500, 49500)])
    {
        assert!(
            (low..=high).contains(&delay.as_millis()),
            "fallback delays must preserve per-generation retry ordinals 5/15/45 seconds with ten-percent jitter: {delays:?}"
        );
    }
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_starts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        4
    );
}
