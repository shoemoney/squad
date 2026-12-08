//! Daily quota on the native second-answer path must remain resumable.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
    },
    time::Duration,
};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
#[allow(dead_code)]
#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

fn accepted_entries(f: &Fixture) -> Vec<(i64, String)> {
    f.db().prepare("SELECT seq,payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.round')=1 ORDER BY seq")
        .unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<Result<_,_>>().unwrap()
}
fn private_material(f: &Fixture) -> Vec<(String, String)> {
    f.db().prepare("SELECT scope_key,map_json FROM contest_private_maps WHERE scope_key NOT LIKE 'quota.%' ORDER BY scope_key")
        .unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<Result<_,_>>().unwrap()
}

#[tokio::test]
async fn native_reminder_daily_quota_pauses_without_entry_and_resumes_saved_tournament() {
    reminder_quota_pause(false, false, false).await;
}

#[tokio::test]
async fn native_reminder_uppercase_daily_metadata_pauses_without_fallback_entry() {
    reminder_quota_pause(true, false, false).await;
}

#[tokio::test]
async fn native_reminder_uppercase_daily_header_only_reset_is_saved_exactly() {
    reminder_quota_pause(false, true, false).await;
}

#[tokio::test]
async fn unit_review4_native_reminder_allowance_identity_only_in_http_headers_pauses_exactly() {
    reminder_quota_pause(false, true, true).await;
}

async fn reminder_quota_pause(uppercase_metadata: bool, header_only: bool, header_identity: bool) {
    let mut f = Fixture::new().await;
    f.config.ping.enabled = false;
    f.fake.server.reset().await;
    let models = f.config.agents.iter().map(|a| a.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .map(|id| serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0","completion":"0"}})).collect::<Vec<_>>();
    f.fake.catalog(serde_json::json!({"data":models})).await;
    let resumed = Arc::new(AtomicBool::new(false));
    let target_calls = Arc::new(AtomicUsize::new(0));
    let provider_reset = Arc::new(AtomicI64::new(0));
    let reset_seen = provider_reset.clone();
    let allow = resumed.clone();
    let calls = target_calls.clone();
    Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
        .respond_with(move |r: &HttpRequest| {
            let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
            let entry_task = body["messages"].as_array().unwrap().iter().any(|message| message["content"].as_str().is_some_and(|text| text.starts_with("Tournament entry task: round 1.")));
            if body["model"] == "fixture/member0" && entry_task {
                let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
                if !allow.load(Ordering::SeqCst) {
                    if call == 1 {
                        // Structured encoded-byte overflow, never answer wording,
                        // permits this already-admitted shorter-answer repair.
                        let oversized = "x".repeat(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS as usize * 4 + 1);
                        return raw_sse(stream_body_chunked(&oversized, "stop", 1024));
                    }
                    let reset = (chrono::Utc::now() + if header_only { chrono::Duration::hours(12) } else { chrono::Duration::seconds(3) }).timestamp_millis();
                    reset_seen.store(reset, Ordering::SeqCst);
                    if header_identity {
                        return ResponseTemplate::new(429)
                            .insert_header("x-ratelimit-limit-source", "OPENROUTER_FREE_TIER_DAILY")
                            .insert_header("x-ratelimit-remaining", "0")
                            .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                            .set_body_json(serde_json::json!({"error":{"code":429,"message":"Rate limit exceeded"}}));
                    }
                    if header_only {
                        return ResponseTemplate::new(429)
                            .insert_header("x-ratelimit-reset", reset.to_string().as_str())
                            .set_body_json(serde_json::json!({"error":{"code":429,"message":"FREE-MODELS-PER-DAY"}}));
                    }
                    return ResponseTemplate::new(429).set_body_json(serde_json::json!({"error":{"code":429,"message":if uppercase_metadata { "Rate limit exceeded" } else { "Rate limit exceeded: free-models-per-day-high-balance." },"metadata":{"limit_source":if uppercase_metadata { "OPENROUTER_FREE_TIER_DAILY" } else { "openrouter_free_tier_daily" },"headers":{"X-RateLimit-Remaining":"0","X-RateLimit-Reset":reset.to_string()}}}}))
                        .set_delay(Duration::from_millis(100));
                }
            }
            Answers.respond(r)
        }).mount(&f.fake.server).await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    // Wait for either the correct durable pause or the buggy completed fallback.
    f.wait(|| {
        f.db().query_row("SELECT EXISTS(SELECT 1 FROM events WHERE json_extract(payload,'$.code')='FREE_QUOTA_EXHAUSTED') OR EXISTS(SELECT 1 FROM work WHERE target='member0' AND kind='reply' AND round=1 AND status='completed')", [], |r| r.get(0)).unwrap()
    }).await;
    assert!(
        squad_store::free_quota::active(&f.db(), chrono::Utc::now())
            .unwrap()
            .is_some(),
        "the reminder's daily refusal must reach Failed and commit a resumable quota pause, not a fallback TournamentEntry; calls={}, work={:?}",
        target_calls.load(Ordering::SeqCst),
        f.db()
            .prepare("SELECT status,attempt,error_json FROM work WHERE target='member0'")
            .unwrap()
            .query_map([], |r| Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, Option<String>>(2)?
            )))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    );
    assert_eq!(
        target_calls.load(Ordering::SeqCst),
        2,
        "one initial answer and one reminder; no transport retry"
    );
    f.wait(|| accepted_entries(&f).len() == 2).await;
    let entries = accepted_entries(&f);
    for (_, raw) in &entries {
        let entry: TournamentEntry = serde_json::from_str(raw).unwrap();
        assert_ne!(
            entry.entrant.as_str(),
            "member0",
            "paused seat must not complete or forfeit"
        );
        assert!(matches!(entry.outcome, DebateTurnOutcome::Completed { .. }));
    }
    assert_eq!(f.count("tournament.champion"), 0);
    let db = f.db();
    let (old, replacement, history, context): (String, String, Option<i64>, String) = db.query_row(
        "SELECT work_id,json_extract(scheduling_meta,'$.replacedBy'),history_through,context_id FROM work WHERE target='member0' AND kind='reply' AND round=1 AND status='failed'",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap();
    let queued: (String, Option<i64>, String) = db
        .query_row(
            "SELECT status,history_through,context_id FROM work WHERE work_id=?",
            [&replacement],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(queued, ("queued".into(), history, context));
    let attempts: Vec<(i64, String)> = db
        .prepare("SELECT attempt,outcome FROM attempts WHERE work_id=? ORDER BY attempt")
        .unwrap()
        .query_map([&old], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        attempts,
        vec![(1, "completed".into()), (2, "failed".into())]
    );
    if header_only {
        let reset = squad_store::free_quota::active(&db, chrono::Utc::now())
            .unwrap()
            .unwrap();
        assert_eq!(
            reset.timestamp_millis(),
            provider_reset.load(Ordering::SeqCst),
            "the durable quota barrier must retain the original twelve-hour HTTP reset independently of body metadata"
        );
        room.shutdown().await.unwrap();
        return;
    }
    let material = private_material(&f);
    assert!(!material.is_empty());
    f.assert_ledger();
    room.shutdown().await.unwrap();
    // Reopening before reset must retain the queue and accepted evidence, without a call.
    let paused = f.open(OpenMode::Interactive).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(target_calls.load(Ordering::SeqCst), 2);
    assert_eq!(accepted_entries(&f), entries);
    assert_eq!(private_material(&f), material);
    paused.shutdown().await.unwrap();
    resumed.store(true, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_secs(4)).await;
    let reopened = f.open(OpenMode::Interactive).await;
    f.wait(|| f.count("tournament.champion") == 1).await;
    let after = accepted_entries(&f);
    assert_eq!(after.len(), 3);
    assert!(
        entries.iter().all(|entry| after.contains(entry)),
        "other seats' accepted answers must not regenerate"
    );
    assert_eq!(target_calls.load(Ordering::SeqCst), 3);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT status FROM work WHERE work_id=?",
                [&replacement],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
        "completed"
    );
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM events WHERE kind='tournament.entry' AND payload LIKE '%Did not answer:%'", [], |r| r.get::<_,i64>(0)).unwrap(), 0);
    reopened.shutdown().await.unwrap();
    f.assert_ledger();
}
