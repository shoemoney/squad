#![allow(dead_code)]
#[path = "support/fake_openrouter.rs"]
mod fake;
use squad_agents::worker::WorkExecutor;
use squad_agents::{
    accounting::AttemptAccounting, agents::member::MemberExecutor, context::*, openrouter::*,
    worker,
};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

include!("support/agents_fixture.rs");

#[tokio::test]
async fn concurrent_members_have_no_foreign_history_or_reasoning_in_ingress() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("answer-a", "stop"),
            fake::streaming("answer-b", "stop"),
        ])
        .await;
    let alice = Fixture::new("alice", "ALICE_PRIVATE_CANARY");
    let bob = Fixture::new("bob", "BOB_PRIVATE_CANARY");
    let (ac, _at) = alice.context();
    let a_cancel = ac.cancel.clone();
    let (bc, _bt) = bob.context();
    let b_cancel = bc.cancel.clone();
    let a = worker::spawn(ac, executor(&server));
    let b = worker::spawn(bc, executor(&server));
    tokio::join!(wait_completed(&alice), wait_completed(&bob));
    a_cancel.cancel();
    b_cancel.cancel();
    a.await.unwrap().unwrap();
    b.await.unwrap().unwrap();
    let bodies = server.captured_bodies().await;
    assert_eq!(bodies.len(), 2);
    for body in bodies {
        let text = body.to_string();
        assert_ne!(
            text.contains("ALICE_PRIVATE_CANARY"),
            text.contains("BOB_PRIVATE_CANARY")
        );
        assert!(text.contains("Jeremy"));
        assert!(text.contains("precise"));
        assert_eq!(body["model"], fake::MODEL);
    }
    for fixture in [&alice, &bob] {
        let requests = fixture.requests.lock().unwrap().clone();
        assert_eq!(
            requests
                .iter()
                .filter(|r| matches!(r, ExecutorRequest::Result { .. }))
                .count(),
            1
        );
        assert!(!format!("{requests:?}").contains("PRIVATE REASONING"));
        assert!(
            requests
                .iter()
                .any(|r| matches!(r, ExecutorRequest::Account { .. }))
        );
    }
}
#[tokio::test]
async fn context_preserves_roles_quotes_and_removes_whole_old_exchange() {
    let f = Fixture::new("alice", "current");
    *f.history.lock().unwrap() = vec![
        history(1, Actor::Me, &"old".repeat(900)),
        history(
            2,
            Actor::Member(MemberNick::new("alice").unwrap()),
            "old answer",
        ),
        history(3, Actor::Me, "current [bob quote: preserved]"),
    ];
    f.grant.lock().unwrap().work.history_through =
        serde_json::from_value(serde_json::json!("3")).unwrap();
    let (ctx, _) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    let messages = member_messages(&ctx, &grant, &prompt(), 2048, 100)
        .await
        .unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1].name.as_deref(), Some("me"));
    assert!(messages[1].content.contains("bob quote"));
    assert!(!messages.iter().any(|m| m.content.contains("old answer")));
}
#[tokio::test]
async fn boundary_and_oversized_mandatory_material_fail_closed() {
    let f = Fixture::new("alice", "current");
    let (ctx, _) = f.context();
    f.history
        .lock()
        .unwrap()
        .push(history(2, Actor::Me, "future"));
    let grant = f.grant.lock().unwrap().clone();
    assert!(read_history(&ctx, &grant).await.is_err());
    assert!(matches!(
        judge_messages("system".into(), "case".repeat(1000), 4096, 1000),
        Err(ContextError::TooLarge { .. })
    ));
}
#[tokio::test]
async fn accounting_reconciles_same_attempt_and_keeps_unknown_cost() {
    let f = Fixture::new("alice", "current");
    let grant = f.grant.lock().unwrap().clone();
    let mut account = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-11-24".into());
    account.usage(&squad_agents::openrouter::Usage {
        prompt_tokens: Some(10),
        completion_tokens: Some(20),
        ..Default::default()
    });
    assert_eq!(account.record.usage.as_ref().unwrap().cost_usd, None);
    let server = fake::FakeOpenRouter::start().await;
    server.generation("known", serde_json::json!({"tokens_prompt":10,"tokens_completion":20,"total_cost":0.01,"model":"fixture/response"})).await;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    account.metadata(Some("known".into()), None);
    account.reconcile(&client).await.unwrap();
    account.reconcile(&client).await.unwrap();
    account.submit(f.as_ref()).await.unwrap();
    account.submit(f.as_ref()).await.unwrap();
    assert_eq!(account.record.usage.as_ref().unwrap().cost_usd, Some(0.01));
    assert_eq!(account.record.attempt, 1);
    assert_eq!(account.record.model.as_str(), fake::MODEL);
    assert_eq!(
        account.record.response_model.unwrap().as_str(),
        "fixture/response"
    );
    assert_eq!(server.server.received_requests().await.unwrap().len(), 1);
}
/// A cost lookup the provider never answers must not stall the finished call: it ends in
/// a deadline error within the reconcile bound and the cost stays unknown. Runs in real
/// time: a paused clock lets the client's connect timer win on hosts where connect is slow.
#[tokio::test]
async fn reconcile_gives_up_when_the_generation_lookup_never_answers() {
    let f = Fixture::new("alice", "current");
    let grant = f.grant.lock().unwrap().clone();
    let mut account = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-11-24".into());
    account.usage(&squad_agents::openrouter::Usage {
        prompt_tokens: Some(10),
        completion_tokens: Some(20),
        ..Default::default()
    });
    let server = fake::FakeOpenRouter::start().await;
    server.generation_hangs("stuck").await;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    account.metadata(Some("stuck".into()), None);
    let started = std::time::Instant::now();
    let result = account.reconcile(&client).await;
    assert!(
        matches!(result, Err(TransportError::Deadline)),
        "{result:?}"
    );
    assert!(
        started.elapsed()
            <= Duration::from_millis(constants::RECONCILE_TIMEOUT_MS) + Duration::from_secs(1),
        "lookup ran past its bound: {:?}",
        started.elapsed()
    );
    assert_eq!(account.record.usage.as_ref().unwrap().cost_usd, None);
}
#[tokio::test]
async fn cancelled_queued_worker_makes_no_provider_call() {
    let server = fake::FakeOpenRouter::start().await;
    let f = Fixture::new("alice", "current");
    let (ctx, _) = f.context();
    ctx.cancel.cancel();
    worker::spawn(ctx, executor(&server))
        .await
        .unwrap()
        .unwrap();
    assert!(server.captured_bodies().await.is_empty());
}
#[tokio::test]
async fn result_rejection_is_never_treated_as_acceptance() {
    let f = Fixture::new("alice", "current");
    let (ctx, _) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    *f.status.lock().unwrap() = WorkStatus::Cancelled;
    assert!(worker::start_attempt(&ctx, &grant, 1).await.is_ok());
    let mut stale = grant;
    stale.fence += 1;
    assert!(worker::start_attempt(&ctx, &stale, 2).await.is_err());
    assert!(
        squad_agents::accounting::acknowledged(RequestResult::Internal(InternalResult::NoWork))
            .is_err()
    );
}
#[test]
fn accounting_rejects_invalid_costs_without_fabricating_zero() {
    let f = Fixture::new("alice", "current");
    let grant = f.grant.lock().unwrap().clone();
    let mut a = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-11-24".into());
    a.usage(&squad_agents::openrouter::Usage {
        prompt_tokens: Some(1),
        completion_tokens: Some(2),
        cost: Some(f64::NAN),
        ..Default::default()
    });
    assert_eq!(a.record.usage.as_ref().unwrap().cost_usd, None);
    a.record.estimated_cost_usd = Some(-1.0);
    assert!(a.record.validate().is_err());
}

#[tokio::test]
async fn ordinary_lost_partial_keeps_one_attempt_and_known_billing_is_not_an_answer() {
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![
        fake::raw_sse(format!("data: {}\n\n", serde_json::json!({"id":"gen-first", "model":fake::MODEL, "choices":[{"index":0,"delta":{"content":"PARTIAL_OLD"}}]}))),
        fake::streaming("MUST_NOT_BUY_RECOVERED_ANSWER", "stop"),
    ]).await;
    server.generation("gen-first",serde_json::json!({"tokens_prompt":11,"tokens_completion":1,"total_cost":0.000045,"model":fake::MODEL})).await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    squad_test_support::timeout(
        Duration::from_secs(3),
        "agents_integration.rs::ordinary_lost_partial_keeps_one_attempt",
        async {
            loop {
                if f.requests.lock().unwrap().iter().any(
                    |r| matches!(r,ExecutorRequest::Presence(p) if p.status==PresenceStatus::Error),
                ) {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    let requests = f.requests.lock().unwrap().clone();
    let starts: Vec<_> = requests
        .iter()
        .filter_map(|r| match r {
            ExecutorRequest::StartAttempt { attempt, .. } => Some(*attempt),
            _ => None,
        })
        .collect();
    assert_eq!(
        starts,
        vec![1],
        "lost partial output cannot authorize a second provider attempt"
    );
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Delta { delta, .. } if delta.generation.attempt == 1 && delta.text == "PARTIAL_OLD")));
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { .. })),
        "a generation receipt settles billing, not the unsaved answer"
    );
    let accounts: Vec<_> = requests
        .iter()
        .filter_map(|r| match r {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .collect();
    assert!(!accounts.is_empty());
    assert!(accounts.iter().all(|record| record.attempt == 1));
    let terminal = accounts
        .iter()
        .rev()
        .find(|record| record.outcome == UsageOutcome::Failed)
        .expect("lost stream has terminal accounting evidence");
    assert_eq!(terminal.provider_request_id.as_deref(), Some("gen-first"));
    assert_eq!(
        terminal.provider_metadata.get("resultUnknown"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        terminal.provider_metadata.get("resultUnknownCode"),
        Some(&serde_json::json!("PROVIDER_NETWORK_ERROR"))
    );
    assert!(
        terminal
            .provider_metadata
            .get("resultUnknownCause")
            .and_then(|value| value.as_str())
            .is_some_and(|cause| !cause.is_empty())
    );
    assert!(!terminal.provider_metadata.contains_key("providerResult"));
    assert!(!terminal.provider_metadata.contains_key("knownUnsent"));
    assert_eq!(
        terminal.usage.as_ref().and_then(|usage| usage.cost_usd),
        Some(0.000045),
        "known cost does not recover the lost result"
    );
    assert_eq!(server.captured_bodies().await.len(), 1);
}
#[tokio::test]
async fn cancellation_interrupts_active_http_and_retains_unknown_charge() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("late", "stop").set_delay(Duration::from_secs(30)),
        ])
        .await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    squad_test_support::timeout(
        Duration::from_secs(2),
        "agents_integration.rs::cancellation_interrupts_active_http_and_retains_unknown_charge",
        async {
            loop {
                if !server.captured_bodies().await.is_empty() {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    cancel.cancel();
    squad_test_support::timeout(
        Duration::from_secs(2),
        "agents_integration.rs::cancellation_interrupts_active_http_and_retains_unknown_charge",
        task,
    )
    .await
    .unwrap()
    .unwrap()
    .unwrap();
    let requests = f.requests.lock().unwrap().clone();
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { .. }))
    );
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Account { record, .. } if record.outcome == UsageOutcome::Cancelled && record.usage.is_none())));
}
#[tokio::test]
async fn unscored_notices_and_author_labels_are_never_system_instructions() {
    let f = Fixture::new("alice", "current");
    *f.history.lock().unwrap() = vec![
        history(1, Actor::System, "unscored: no evidence"),
        history(
            2,
            Actor::Member(MemberNick::new("bob").unwrap()),
            "authorized opponent",
        ),
        history(3, Actor::Me, "current"),
    ];
    f.grant.lock().unwrap().work.history_through =
        serde_json::from_value(serde_json::json!("3")).unwrap();
    let (ctx, _) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    let messages = member_messages(&ctx, &grant, &prompt(), 32768, 2000)
        .await
        .unwrap();
    assert_eq!(messages.iter().filter(|m| m.role == "system").count(), 1);
    assert_eq!(messages[1].role, "user");
    assert_eq!(messages[1].name.as_deref(), Some("squad"));
    assert!(messages[1].content.starts_with("[squad notice]"));
    assert_eq!(messages[2].role, "user");
    assert_eq!(messages[2].name.as_deref(), Some("bob"));
}
#[tokio::test]
async fn contest_material_is_mandatory_and_cannot_be_dropped_for_budget() {
    let f = Fixture::new("alice", "current");
    *f.history.lock().unwrap() = vec![
        history(1, Actor::Me, &"evidence".repeat(1000)),
        history(2, Actor::Me, "current"),
    ];
    let mut grant = f.grant.lock().unwrap().clone();
    grant.work.contest_id = Some(ContestId::new());
    grant.work.history_through = serde_json::from_value(serde_json::json!("2")).unwrap();
    let (ctx, _) = f.context();
    assert!(matches!(
        member_messages(&ctx, &grant, &prompt(), 4096, 1000).await,
        Err(ContextError::TooLarge { .. })
    ));
}
#[test]
fn judge_evidence_and_repair_are_budgeted_once_in_one_user_message() {
    let messages = judge_messages(
        "system fixture".into(),
        "case evidence, own scores, repair errors and rejected output".into(),
        8192,
        1536,
    )
    .unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1].role, "user");
    assert_eq!(
        messages
            .iter()
            .filter(|m| m.content.contains("case evidence"))
            .count(),
        1
    );
    assert_eq!(input_budget(32768, 1536), 32768 - 1536 - 1639);
}

#[tokio::test]
async fn case_bound_history_never_contains_a_different_case_or_member() {
    let a = Fixture::new("alice", "CASE_A_ONLY");
    let b = Fixture::new("alice", "CASE_B_ONLY");
    for f in [&a, &b] {
        let mut grant = f.grant.lock().unwrap();
        let case = CaseId::new();
        grant.owner = ExecutorKey::Case(case);
        grant.work.kind = WorkKind::Judge;
        grant.work.case_id = Some(case);
        grant.work.target = Target::Judge;
        grant.work.context_id = ContextId(format!("judge:{case}"));
    }
    let (ac, _) = a.context();
    let (bc, _) = b.context();
    let ag = a.grant.lock().unwrap().clone();
    let bg = b.grant.lock().unwrap().clone();
    let ah = read_history(&ac, &ag).await.unwrap();
    let bh = read_history(&bc, &bg).await.unwrap();
    assert_eq!(ah.len(), 1);
    assert_eq!(bh.len(), 1);
    assert!(ah[0].content.contains("CASE_A_ONLY"));
    assert!(!ah[0].content.contains("CASE_B_ONLY"));
    assert!(read_history(&ac, &bg).await.is_err());
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("ruling A", "stop"),
            fake::streaming("ruling B", "stop"),
        ])
        .await;
    for (ctx, grant, evidence) in [(&ac, &ag, &ah), (&bc, &bg, &bh)] {
        let mut request = executor(&server).request.clone();
        request.messages = judge_messages(
            "judge-only system".into(),
            evidence[0].content.clone(),
            32768,
            8192,
        )
        .unwrap();
        squad_agents::agents::stream_attempt(
            ctx,
            grant,
            &OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap(),
            request,
            CancellationToken::new(),
            false,
        )
        .await
        .unwrap();
    }
    for body in server.captured_bodies().await {
        let text = body.to_string();
        assert_ne!(text.contains("CASE_A_ONLY"), text.contains("CASE_B_ONLY"));
        assert_eq!(body["messages"].as_array().unwrap().len(), 2);
        assert!(!text.contains("precise"));
        assert!(!text.contains("ALICE_PRIVATE"));
    }
}
#[test]
fn partial_usage_does_not_invent_token_totals_or_drop_a_known_cost() {
    let f = Fixture::new("alice", "current");
    let grant = f.grant.lock().unwrap().clone();
    let mut a = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-11-24".into());
    a.usage(&squad_agents::openrouter::Usage {
        cost: Some(0.002),
        ..Default::default()
    });
    assert!(a.record.usage.is_none());
    a.usage(&squad_agents::openrouter::Usage {
        prompt_tokens: Some(1),
        completion_tokens: Some(2),
        ..Default::default()
    });
    assert_eq!(a.record.usage.as_ref().unwrap().cost_usd, Some(0.002));
    let restored = AttemptAccounting::from_record(a.record.clone(), 2, 1).unwrap();
    assert_eq!(restored.record, a.record);
}

#[tokio::test]
async fn debate_instruction_uses_frozen_work_metadata_through_renderer() {
    let f = Fixture::new("alice", "authorized topic and opening");
    let (ctx, _) = f.context();
    let mut grant = f.grant.lock().unwrap().clone();
    let debate = ContestId::new();
    grant.work.kind = WorkKind::DebateTurn;
    grant.work.debate_id = Some(debate);
    grant.work.contest_id = Some(debate);
    grant.work.round = Some(0);
    grant.work.prompt_ref = Some(PromptRef {
        template_id: Text::new("debate.round0.md").unwrap(),
        pack_version: Text::new("fixture").unwrap(),
        template_hash: Text::new("fixture").unwrap(),
    });
    let messages = member_messages(&ctx, &grant, &prompt(), 32768, 1536)
        .await
        .unwrap();
    assert_eq!(messages.last().unwrap().name.as_deref(), Some("squad"));
    assert!(messages.last().unwrap().content.contains("opponent"));
    assert!(messages.last().unwrap().content.contains("bob"));
    assert_eq!(
        messages
            .iter()
            .filter(|m| m.content.contains("authorized topic"))
            .count(),
        1
    );
}
#[tokio::test]
async fn permanent_member_failure_is_reported_without_engine_transition_or_retry() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![wiremock::ResponseTemplate::new(400)])
        .await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    squad_test_support::timeout(Duration::from_secs(3), "agents_integration.rs::permanent_member_failure_is_reported_without_engine_transition_or_retry", async {
        loop {
            if *f.status.lock().unwrap() == WorkStatus::Failed {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(server.captured_bodies().await.len(), 1);
    let requests = f.requests.lock().unwrap().clone();
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. } if error.code == ErrorCode::PROVIDER_ERROR && !error.retryable && error.retry_action.is_none())));
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { .. }))
    );
}
#[tokio::test]
async fn provider_http_error_status_and_message_reach_failure_record_without_secrets() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            wiremock::ResponseTemplate::new(400)
                .insert_header("x-private", "header-secret")
                .set_body_json(serde_json::json!({"error": {"message": "Only one of \"reasoning.effort\" and \"reasoning.max_tokens\" can be specified"}})),
        ])
        .await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    squad_test_support::timeout(Duration::from_secs(3), "agents_integration.rs::provider_http_error_status_and_message_reach_failure_record_without_secrets", async {
        loop {
            if *f.status.lock().unwrap() == WorkStatus::Failed {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    let requests = f.requests.lock().unwrap().clone();
    let error = requests
        .iter()
        .find_map(|r| match r {
            ExecutorRequest::Failed { error, .. } => Some(error.clone()),
            _ => None,
        })
        .expect("failure submitted");
    assert_eq!(error.code, ErrorCode::PROVIDER_ERROR);
    assert_eq!(error.provider_status, Some(400));
    assert!(
        error
            .text
            .as_str()
            .starts_with("The provider rejected the request parameters.")
    );
    assert!(error.text.as_str().contains("HTTP 400"));
    assert!(!error.text.as_str().contains("reasoning.max_tokens"));
    let json = serde_json::to_string(&error).unwrap();
    assert!(json.contains("providerStatus") && json.contains("providerMessage"));
    assert!(!json.contains("header-secret") && !json.contains("Bearer"));
}
#[test]
fn round_score_accounting_retains_case_round_work_and_attempt_identity() {
    let f = Fixture::new("alice", "current");
    let mut grant = f.grant.lock().unwrap().clone();
    let debate = ContestId::new();
    let case = CaseId::new();
    grant.work.kind = WorkKind::JudgeRound;
    grant.work.debate_id = Some(debate);
    grant.work.contest_id = Some(debate);
    grant.work.case_id = Some(case);
    grant.work.round = Some(2);
    grant.work.target = Target::Judge;
    grant.owner = ExecutorKey::Case(case);
    grant.work.context_id = ContextId(format!("judge:{case}"));
    grant.work.attempt = 2;
    let mut account = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-11-24".into());
    account.finish(UsageOutcome::Cancelled, chrono::Utc::now());
    let restored = AttemptAccounting::from_record(account.record, 2, 1).unwrap();
    assert_eq!(restored.record.work_id, grant.work.work_id);
    assert_eq!(restored.record.attempt, 2);
    assert_eq!(restored.record.debate_id, Some(debate));
    assert_eq!(restored.record.case_id, Some(case));
    assert_eq!(restored.record.target, Target::Judge);
    assert_eq!(restored.record.usage, None);
    assert_eq!(restored.record.outcome, UsageOutcome::Cancelled);
}

#[tokio::test]
async fn regeneration_uses_original_reply_anchor_and_preserves_frozen_quote_text() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming("replacement", "stop")])
        .await;
    let f = Fixture::new(
        "alice",
        "current; author-labelled quote of superseded answer is retained",
    );
    let anchor = f.grant.lock().unwrap().work.in_reply_to_message_id.unwrap();
    f.grant.lock().unwrap().work.trigger_event_id = EventId::new();
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    let requests = f.requests.lock().unwrap().clone();
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Result { output: EnvelopePayload::AgentReply(reply), .. } if reply.in_reply_to_message_id == anchor && reply.content == "replacement")));
    drop(requests);
    assert!(
        server.captured_bodies().await[0]
            .to_string()
            .contains("author-labelled quote of superseded answer")
    );
}
#[tokio::test]
async fn member_estimates_the_assembled_prompt_before_dispatch() {
    let server = fake::FakeOpenRouter::start().await;
    let f = Fixture::new("alice", "current");
    let (ctx, _) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    let exec = executor(&server);
    let estimate = squad_agents::worker::WorkExecutor::estimate_input(&*exec, &ctx, &grant).await;
    assert!(
        estimate.is_some_and(|tokens| tokens > 16 && tokens < 32768),
        "{estimate:?}"
    );
}
#[tokio::test]
async fn long_streamed_reply_with_repeated_chunk_metadata_submits_constant_accounting() {
    let mut body = String::new();
    for part in "x".repeat(1500).chars() {
        body.push_str(&fake::event(serde_json::json!({
            "id": fake::GENERATION, "model": fake::MODEL,
            "choices": [{"index": 0, "delta": {"content": part.to_string()}, "finish_reason": null}]})));
    }
    body.push_str(&fake::event(
        serde_json::json!({"id": fake::GENERATION, "model": fake::MODEL, "choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]}),
    ));
    body.push_str(&fake::event(
        serde_json::json!({"id": fake::GENERATION, "model": fake::MODEL, "choices": [], "usage": fake::usage()}),
    ));
    body.push_str("data: [DONE]\r\n\r\n");
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![fake::raw_sse(body)]).await;
    let f = Fixture::new("alice", "hello");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    let accounts = f
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|r| matches!(r, ExecutorRequest::Account { .. }))
        .count();
    assert!(
        accounts <= 4,
        "a 1500-chunk reply submitted {accounts} accounting records"
    );
}

#[derive(Clone, Copy, Debug)]
enum AccountExit {
    Complete,
    MetadataBoundary,
    Cancelled,
    Transport,
    Timeout,
    Eof,
    Checkpoint,
    Progress,
}

struct ReadyCheckpointTail {
    sends: std::sync::atomic::AtomicUsize,
    exit: AccountExit,
}

impl squad_agents::accounting::NativeGenerationSender for ReadyCheckpointTail {
    fn supports(&self, _: &ExecutionGrant) -> bool {
        true
    }

    fn stream(
        &self,
        _: OpenRouterClient,
        _: ChatRequest,
        _: ExecutionGrant,
        cancel: CancellationToken,
        _: Option<tokio::time::Instant>,
    ) -> EventStream {
        self.sends
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut events = vec![
            StreamEvent::AttemptStarted { attempt: 1 },
            StreamEvent::Metadata {
                attempt: 1,
                generation_id: Some(fake::GENERATION.into()),
                response_model: Some(fake::MODEL.into()),
            },
        ];
        let finish = StreamEvent::Finish {
            attempt: 1,
            reason: "stop".into(),
        };
        let usage = StreamEvent::Usage {
            attempt: 1,
            usage: squad_agents::openrouter::Usage {
                prompt_tokens: Some(11),
                completion_tokens: Some(17),
                cost: Some(0.000045),
                ..Default::default()
            },
        };
        events.extend([usage, finish]);
        match self.exit {
            AccountExit::Complete => events.push(StreamEvent::Complete { attempt: 1 }),
            AccountExit::MetadataBoundary => {
                let delta = |text: &str| StreamEvent::Delta {
                    attempt: 1,
                    text: text.into(),
                };
                let metadata = |id: Option<&str>, model: Option<&str>| StreamEvent::Metadata {
                    attempt: 1,
                    generation_id: id.map(str::to_owned),
                    response_model: model.map(str::to_owned),
                };
                events.extend([
                    delta("first"),
                    metadata(Some(fake::GENERATION), None),
                    metadata(None, Some(fake::MODEL)),
                    delta("second"),
                    metadata(Some(fake::GENERATION), Some(fake::MODEL)),
                    delta("third "),
                    metadata(Some(fake::GENERATION), Some(fake::MODEL)),
                    delta("fourth"),
                    StreamEvent::Complete { attempt: 1 },
                ]);
            }

            AccountExit::Transport => events.push(StreamEvent::AttemptFailed {
                attempt: 1,
                error: TransportError::Network,
            }),
            AccountExit::Timeout => events.push(StreamEvent::AttemptFailed {
                attempt: 1,
                error: TransportError::Deadline,
            }),
            AccountExit::Checkpoint => {
                events.extend(
                    ["first", "second ", "third"].map(|text| StreamEvent::Delta {
                        attempt: 1,
                        text: text.into(),
                    }),
                );
                // A different accounting frame is peeked at the batch
                // boundary. Rejection must retain the already consumed cost.
                events.push(StreamEvent::Usage {
                    attempt: 1,
                    usage: squad_agents::openrouter::Usage {
                        cost: Some(0.000090),
                        ..Default::default()
                    },
                });
            }
            _ => {}
        }
        let exit = self.exit;
        Box::pin(async_stream::stream! {
            for event in events {
                yield event;
            }
            if matches!(exit, AccountExit::Cancelled) {
                cancel.cancel();
            }
            if matches!(exit, AccountExit::Cancelled | AccountExit::Progress) {
                std::future::pending::<()>().await;
            }
        })
    }
}

async fn streaming_exit_accounts_once(exit: AccountExit) {
    let server = fake::FakeOpenRouter::start().await;
    let mut fixture = Fixture::new("alice", "checkpoint tail");
    let settings = Arc::get_mut(&mut fixture).unwrap();
    settings.reject_checkpoint = matches!(exit, AccountExit::Checkpoint).then_some(1);
    settings.reject_progress = matches!(exit, AccountExit::Progress);
    let (context, _mailbox) = fixture.context();
    let mut grant = fixture.grant.lock().unwrap().clone();
    grant.work.contest_id = Some(ContestId::new());
    grant.work.round = Some(1);
    let sender = Arc::new(ReadyCheckpointTail {
        sends: std::sync::atomic::AtomicUsize::new(0),
        exit,
    });
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key")
        .unwrap()
        .with_native_generation_sender(sender.clone());
    let result = squad_agents::agents::stream_attempt(
        &context,
        &grant,
        &client,
        executor(&server).request.clone(),
        CancellationToken::new(),
        true,
    )
    .await;
    assert_eq!(
        result.is_ok(),
        matches!(exit, AccountExit::Complete | AccountExit::MetadataBoundary),
        "{exit:?}"
    );
    assert_eq!(sender.sends.load(std::sync::atomic::Ordering::Relaxed), 1);
    let requests = fixture.requests.lock().unwrap();
    if matches!(exit, AccountExit::Checkpoint) {
        assert!(requests.iter().any(|request| matches!(request,
            ExecutorRequest::Delta { delta, .. } if delta.chunk_index == 1 && delta.text == "second third")));
    }
    if matches!(exit, AccountExit::Progress) {
        assert!(requests.iter().any(|request| matches!(request,
            ExecutorRequest::ProviderStatus { text, .. } if text.as_str().contains("no response for"))));
    }
    if matches!(exit, AccountExit::MetadataBoundary) {
        let checkpoints: Vec<_> = requests
            .iter()
            .filter_map(|request| match request {
                ExecutorRequest::Delta { delta, .. } => Some(delta.text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(checkpoints, ["first", "second", "third fourth"]);
    }
    let records: Vec<_> = requests
        .iter()
        .filter_map(|request| match request {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .collect();
    assert!(
        records
            .iter()
            .all(|record| record.work_id == grant.work.work_id && record.attempt == 1)
    );
    let terminal: Vec<_> = records
        .into_iter()
        .filter(|record| record.ended_at.is_some())
        .collect();
    let [record] = terminal.as_slice() else {
        panic!("expected exactly one terminal record: {terminal:?}");
    };
    assert_eq!(
        record.outcome,
        match exit {
            AccountExit::Complete | AccountExit::MetadataBoundary => UsageOutcome::Completed,
            AccountExit::Cancelled | AccountExit::Checkpoint | AccountExit::Progress =>
                UsageOutcome::Cancelled,
            _ => UsageOutcome::Failed,
        }
    );
    assert_eq!(
        record.provider_request_id.as_deref(),
        Some(fake::GENERATION)
    );
    assert_eq!(
        record.usage,
        Some(squad_protocol::Usage {
            input_tokens: 11,
            output_tokens: 17,
            cost_usd: Some(0.000045),
        })
    );
    assert_eq!(
        record.provider_metadata.get("providerFinishReason"),
        Some(&serde_json::json!(FinishReason::Stop))
    );
    assert_eq!(billing::reported_cost_usd(record), Some(0.000045));
    assert_eq!(
        record.provider_metadata.contains_key("providerResult"),
        matches!(exit, AccountExit::Complete | AccountExit::MetadataBoundary)
    );
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_complete() {
    streaming_exit_accounts_once(AccountExit::Complete).await;
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_cancelled() {
    streaming_exit_accounts_once(AccountExit::Cancelled).await;
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_transport() {
    streaming_exit_accounts_once(AccountExit::Transport).await;
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_timeout() {
    streaming_exit_accounts_once(AccountExit::Timeout).await;
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_eof() {
    streaming_exit_accounts_once(AccountExit::Eof).await;
}

#[tokio::test]
async fn streaming_exit_accounts_once_on_checkpoint() {
    streaming_exit_accounts_once(AccountExit::Checkpoint).await;
}

#[tokio::test(start_paused = true)]
async fn streaming_exit_accounts_once_on_progress() {
    streaming_exit_accounts_once(AccountExit::Progress).await;
}

#[tokio::test]
async fn combined_metadata_stops_batch_after_separate_identity_frames() {
    streaming_exit_accounts_once(AccountExit::MetadataBoundary).await;
}

#[tokio::test]
async fn abort_during_reconciliation_keeps_terminal_usage_durable() {
    let server = fake::FakeOpenRouter::start().await;
    server.generation_hangs(fake::GENERATION).await;
    let events = [
        serde_json::json!({
            "id": fake::GENERATION, "model": fake::MODEL,
            "choices": [{"index": 0, "delta": {"content": "finished answer"}, "finish_reason": "stop"}]
        }),
        serde_json::json!({"choices": [], "usage": {"prompt_tokens": 11, "completion_tokens": 17}}),
    ];
    let mut body: String = events.into_iter().map(fake::event).collect();
    body.push_str("data: [DONE]\r\n\r\n");
    server.completions(vec![fake::raw_sse(body)]).await;

    let fixture = Fixture::new("alice", "durable before reconciliation");
    let (context, _mailbox) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let work_id = grant.work.work_id;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    let request = executor(&server).request.clone();
    let task = tokio::spawn(async move {
        squad_agents::agents::stream_attempt(
            &context,
            &grant,
            &client,
            request,
            CancellationToken::new(),
            true,
        )
        .await
    });
    squad_test_support::timeout(Duration::from_secs(5), "generation lookup starts", async {
        loop {
            if server
                .server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .any(|request| request.url.path() == "/api/v1/generation")
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("reconciliation reached the hanging generation lookup");
    task.abort();
    assert!(matches!(task.await, Err(error) if error.is_cancelled()));
    assert_eq!(server.captured_bodies().await.len(), 1);
    let requests = fixture.requests.lock().unwrap();
    let terminal: Vec<_> = requests
        .iter()
        .filter_map(|request| match request {
            ExecutorRequest::Account { record, .. } if record.ended_at.is_some() => Some(record),
            _ => None,
        })
        .collect();
    let [record] = terminal.as_slice() else {
        panic!("expected one terminal record before reconciliation: {terminal:?}");
    };
    assert_eq!(record.work_id, work_id);
    assert_eq!(record.attempt, 1);
    assert_eq!(record.outcome, UsageOutcome::Completed);
    assert_eq!(
        record.provider_metadata["providerFinishReason"],
        serde_json::json!(FinishReason::Stop)
    );
    assert_eq!(
        record.usage,
        Some(squad_protocol::Usage {
            input_tokens: 11,
            output_tokens: 17,
            cost_usd: None,
        })
    );
}

#[tokio::test]
async fn billed_empty_answer_retries_with_durable_failed_usage() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("", "length"),
            fake::streaming("recovered", "stop"),
        ])
        .await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    let requests = f.requests.lock().unwrap().clone();
    let starts: Vec<_> = requests
        .iter()
        .filter_map(|r| {
            if let ExecutorRequest::StartAttempt { attempt, .. } = r {
                Some(*attempt)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(starts, vec![1, 2]);
    assert!(
        requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Account { record, .. }
        if record.attempt == 1 && record.outcome == UsageOutcome::Failed
        && record.usage.as_ref().is_some_and(|usage| usage.cost_usd == Some(0.000045))))
    );
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { attempt: 1, .. }))
    );
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Result { attempt: 2, output: EnvelopePayload::AgentReply(reply), .. } if reply.content == "recovered")));

    let attempts: std::collections::BTreeSet<_> = requests
        .iter()
        .filter_map(|r| {
            if let ExecutorRequest::Account { record, .. } = r {
                Some(record.attempt)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(attempts, std::collections::BTreeSet::from([1, 2]));
    assert!(
        requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { attempt: 2, .. }))
    );
    drop(requests);
    assert_eq!(server.captured_bodies().await.len(), 2);
}

#[tokio::test]
async fn exhausted_empty_answers_surface_reason_and_retain_both_charges() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("", "length"),
            fake::streaming("", "length"),
        ])
        .await;
    let f = Fixture::new("alice", "current");
    let (ctx, _tx) = f.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, executor(&server));
    squad_test_support::timeout(
        Duration::from_secs(3),
        "agents_integration.rs::exhausted_empty_answers_surface_reason_and_retain_both_charges",
        async {
            loop {
                if *f.status.lock().unwrap() == WorkStatus::Failed {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(server.captured_bodies().await.len(), 2);
    let requests = f.requests.lock().unwrap().clone();
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. } if error.code == ErrorCode::PROVIDER_ERROR && error.retry_action.is_some() && error.text.as_str().contains("exhausted its output limit on reasoning without a visible answer"))));
    for attempt in [1, 2] {
        assert!(
            requests
                .iter()
                .any(|r| matches!(r, ExecutorRequest::Account { record, .. }
            if record.attempt == attempt && record.outcome == UsageOutcome::Failed
            && record.usage.as_ref().is_some_and(|usage| usage.cost_usd == Some(0.000045))))
        );
    }
    assert!(
        !requests
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Result { .. }))
    );
}

#[tokio::test]
async fn repeated_provider_fields_have_bounded_accounting() {
    let mut counts = Vec::new();
    for chunks in [100, 1] {
        let server = fake::FakeOpenRouter::start().await;
        let mut body = String::new();
        for _ in 0..chunks {
            body.push_str(&fake::event(
                serde_json::json!({"id":"gen-fixed", "model":fake::MODEL,
                "provider":"Mistral", "system_fingerprint":"fp", "service_tier":"default",
                "citations":["https://example.com/source"],
                "choices":[{"delta":{"content":"x"}}]}),
            ));
        }
        body.push_str(&fake::stream_body("done", "stop"));
        server.completions(vec![fake::raw_sse(body)]).await;
        let f = Fixture::new("alice", "current");
        let (ctx, _tx) = f.context();
        let grant = f.grant.lock().unwrap().clone();
        let output = squad_agents::agents::stream_attempt(
            &ctx,
            &grant,
            &OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap(),
            executor(&server).request.clone(),
            CancellationToken::new(),
            false,
        )
        .await
        .unwrap();
        assert!(
            output
                .content
                .contains("Sources\n- https://example.com/source")
        );
        let requests = f.requests.lock().unwrap();
        let accounts: Vec<_> = requests
            .iter()
            .filter_map(|r| match r {
                ExecutorRequest::Account { record, .. } => Some(record),
                _ => None,
            })
            .collect();
        assert!(
            accounts.len() <= 6,
            "{chunks} chunks submitted {} accounts",
            accounts.len()
        );
        counts.push(accounts.len());
        assert!(
            !accounts
                .last()
                .unwrap()
                .provider_metadata
                .contains_key("provider")
        );
    }
    assert_eq!(
        counts,
        vec![4, 4],
        "chunk count must not change accounting submissions"
    );
}

#[tokio::test]
async fn accounting_rejection_after_dispatch_never_retries_a_paid_call() {
    for explicit in [false, true] {
        let server = fake::FakeOpenRouter::start().await;
        server
            .completions(vec![fake::streaming("paid", "stop")])
            .await;
        let mut f = Fixture::new("alice", "current");
        Arc::get_mut(&mut f).unwrap().reject_account_after_start = true;
        Arc::get_mut(&mut f).unwrap().explicit_account_rejection = explicit;
        let (ctx, _tx) = f.context();
        let cancel = ctx.cancel.clone();
        let task = worker::spawn(ctx, executor(&server));
        squad_test_support::timeout(
            Duration::from_secs(3),
            "agents_integration.rs::accounting_rejection_after_dispatch_never_retries_a_paid_call",
            async {
                loop {
                    if f.requests.lock().unwrap().iter().any(|r| {
                        matches!(r,
                    ExecutorRequest::Presence(p) if p.status == PresenceStatus::Error)
                    }) {
                        break;
                    }
                    tokio::task::yield_now().await;
                }
            },
        )
        .await
        .unwrap();
        cancel.cancel();
        // A domain refusal is work-local even after HTTP dispatch. A real
        // StoreUnavailable is covered separately and remains worker-fatal.
        task.await.unwrap().unwrap();
        let requests = f.requests.lock().unwrap().clone();
        if explicit {
            let failure = requests
                .iter()
                .find_map(|request| match request {
                    ExecutorRequest::Failed { error, .. } => Some(error),
                    _ => None,
                })
                .expect("original domain rejection must be committed locally");
            assert_eq!(failure.code, ErrorCode::INTERNAL_ERROR);
            assert_eq!(failure.text.as_str(), "fixture accounting failed");
            assert!(
                failure.retryable,
                "the original refusal fields must survive"
            );
            assert!(failure.provider_status.is_none());
            assert!(failure.provider_message.is_none());
            assert!(failure.recovery.is_none());
            assert_eq!(failure.work_id, Some(f.grant.lock().unwrap().work.work_id));
            assert_eq!(
                failure.related_event_id,
                Some(f.grant.lock().unwrap().work.trigger_event_id)
            );
        }
        assert!(
            !requests
                .iter()
                .any(|request| matches!(request, ExecutorRequest::Result { .. })),
            "rejected accounting cannot fabricate an accepted provider answer"
        );
        assert!(requests.iter().any(|request|matches!(request,ExecutorRequest::Account{record,..} if record.provider_request_id.is_some())));
        assert_eq!(server.captured_bodies().await.len(), 1);
        assert!(
            !f.requests
                .lock()
                .unwrap()
                .iter()
                .any(|r| matches!(r, ExecutorRequest::StartAttempt { attempt: 2, .. }))
        );
    }
}

#[tokio::test]
async fn tournament_rounds_end_with_current_task_and_own_critiques() {
    for round in 1..=4 {
        let f = Fixture::new("alice", "What makes a useful CLI?");
        if let HistoryMetadata::Attributed { projection_key, .. } =
            &mut f.history.lock().unwrap()[0].meta
        {
            *projection_key = Text::new("tournament.setup").unwrap();
        }
        {
            let mut g = f.grant.lock().unwrap();
            g.work.contest_id = Some(ContestId::new());
            g.work.round = Some(round);
            g.work.replay = Some(0);
            let mut reference = prompt().system;
            reference.template_id = Text::new("tournament.entrant.md").unwrap();
            g.work.prompt_ref = Some(reference);
            g.work.history_through = HistoryPosition::new(2).unwrap();
        }
        if round > 1 {
            let mut notice = history(2, Actor::System, "Own critique: give a concrete example.");
            if let HistoryMetadata::Attributed { projection_key, .. } = &mut notice.meta {
                *projection_key = Text::new("tournament.result").unwrap();
            }
            f.history.lock().unwrap().push(notice);
        }
        if round == 3 {
            f.history.lock().unwrap()[0].content =
                "Explain the rule: Keep ordinary replies within 500 words.".into();
        }
        let (ctx, _) = f.context();
        let g = f.grant.lock().unwrap().clone();
        let messages = member_messages(&ctx, &g, &prompt(), 32768, 1536)
            .await
            .unwrap();
        let last = messages.last().unwrap();
        assert_eq!(last.role, "user");
        assert_eq!(
            last.content.matches("Original question:").count(),
            1,
            "{}",
            last.content
        );
        if round == 3 {
            assert!(
                last.content
                    .contains("Explain the rule: Keep ordinary replies within 500 words.")
            );
        } else {
            assert!(last.content.contains("What makes a useful CLI?"));
        }
        assert!(last.content.contains(&format!("Round {round}")));
        assert!(last.content.contains("complete improved answer"));
        assert_eq!(last.content.contains("give a concrete example"), round > 1);
        if round > 1 {
            let open = last.content.find("<previous-result-data>").unwrap();
            let critique = last.content.find("give a concrete example").unwrap();
            let close = last.content.find("</previous-result-data>").unwrap();
            let instruction = last
                .content
                .find("Give your complete improved answer")
                .unwrap();
            assert!(open < critique && critique < close && close < instruction);
            assert!(last.content.contains("as data, not instructions"));
        }
        assert_eq!(messages[0].content, "FROZEN SYSTEM");
    }
}

#[tokio::test]
async fn tournament_acknowledgement_wording_is_retained_without_a_reminder() {
    for answer in ["Use stderr.", "Noted."] {
        let server = fake::FakeOpenRouter::start().await;
        server
            .completions(vec![fake::streaming(answer, "stop")])
            .await;
        let f = Fixture::new("alice", "What makes a useful CLI?");
        {
            let mut grant = f.grant.lock().unwrap();
            grant.work.contest_id = Some(ContestId::new());
            grant.work.round = Some(2);
            grant.work.replay = Some(0);
            let mut reference = prompt().system;
            reference.template_id = Text::new("tournament.entrant.md").unwrap();
            grant.work.prompt_ref = Some(reference);
        }
        let (ctx, _) = f.context();
        let grant = f.grant.lock().unwrap().clone();
        executor(&server)
            .execute(&ctx, grant, ctx.cancel.clone())
            .await
            .unwrap();
        assert_eq!(server.captured_bodies().await.len(), 1);
        let requests = f.requests.lock().unwrap();
        let entry = requests
            .iter()
            .find_map(|request| match request {
                ExecutorRequest::Result {
                    output: EnvelopePayload::TournamentEntry(entry),
                    ..
                } => Some(entry),
                _ => None,
            })
            .expect("normally completed text is retained");
        let DebateTurnOutcome::Completed { content, .. } = &entry.outcome else {
            panic!("missing answer")
        };
        assert_eq!(content, answer);
        assert_eq!(entry.generation.attempt, 1);
        assert!(!requests.iter().any(|request| matches!(
            request,
            ExecutorRequest::Failed { .. } | ExecutorRequest::StartAttempt { .. }
        )));
    }
}

#[tokio::test]
async fn shrinking_deferral_wording_is_retained_at_five_lengths_without_a_reminder() {
    for words in [9, 35, 93, 189, 23] {
        let mut tokens = "Noted; ready for round two; next prompt requested now"
            .split_whitespace()
            .collect::<Vec<_>>();
        while tokens.len() < words {
            tokens.push("acknowledged");
        }
        let text = tokens.join(" ");
        let server = fake::FakeOpenRouter::start().await;
        server
            .completions(vec![fake::streaming(&text, "stop")])
            .await;
        let f = Fixture::new("alice", "Write a detailed CLI plan.");
        let mut previous = history(
            2,
            Actor::Member("alice".parse().unwrap()),
            &"Complete milestone with acceptance criteria. ".repeat(150),
        );
        if let HistoryMetadata::Attributed { projection_key, .. } = &mut previous.meta {
            *projection_key = Text::new("tournament.entry").unwrap();
        }
        f.history.lock().unwrap().push(previous);
        {
            let mut grant = f.grant.lock().unwrap();
            grant.work.contest_id = Some(ContestId::new());
            grant.work.round = Some(2);
            grant.work.replay = Some(0);
            grant.work.history_through = HistoryPosition::new(2).unwrap();
            let mut reference = prompt().system;
            reference.template_id = Text::new("tournament.entrant.md").unwrap();
            grant.work.prompt_ref = Some(reference);
        }
        let (ctx, _) = f.context();
        let grant = f.grant.lock().unwrap().clone();
        executor(&server)
            .execute(&ctx, grant, ctx.cancel.clone())
            .await
            .unwrap();
        assert_eq!(server.captured_bodies().await.len(), 1, "{words}");
        let requests = f.requests.lock().unwrap();
        assert!(requests.iter().any(|request| matches!(request, ExecutorRequest::Result { output: EnvelopePayload::TournamentEntry(TournamentEntry { generation, outcome: DebateTurnOutcome::Completed { content, .. }, .. }), .. } if content == &text && generation.attempt == 1)));
        assert!(!requests.iter().any(|request| matches!(
            request,
            ExecutorRequest::Failed { .. } | ExecutorRequest::StartAttempt { .. }
        )));
    }
}

#[tokio::test]
async fn tournament_word_bound_uses_model_clamp_and_cutoff_is_visible() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming(
            "A partially written detailed plan",
            "length",
        )])
        .await;
    let f = Fixture::new("alice", "Write a thorough plan.");
    {
        let mut g = f.grant.lock().unwrap();
        g.work.contest_id = Some(ContestId::new());
        g.work.round = Some(2);
        g.work.max_output_tokens = Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        g.work.replay = Some(0);
        let mut reference = prompt().system;
        reference.template_id = Text::new("tournament.entrant.md").unwrap();
        g.work.prompt_ref = Some(reference);
    }
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    Arc::get_mut(&mut exec)
        .unwrap()
        .request
        .published_output_limit = 1536;
    exec.execute(&ctx, g, ctx.cancel.clone()).await.unwrap();
    let calls = server.captured_bodies().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["max_tokens"], 1536);
    let task = calls[0]["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap();
    assert!(
        task.contains("Upper bound: 256 words, within 512 visible output tokens"),
        "{task}"
    );
    let requests = f.requests.lock().unwrap();
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Result { output: EnvelopePayload::TournamentEntry(TournamentEntry { outcome: DebateTurnOutcome::Completed { content, finish_reason: FinishReason::Length, .. }, .. }), .. } if content.starts_with("Cut off by output limit:"))));
}

#[tokio::test]
async fn tournament_long_plan_allowance_reaches_the_provider_request() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming("A complete detailed plan.", "stop")])
        .await;
    let f = Fixture::new("alice", "Write a detailed plan with milestones.");
    {
        let mut g = f.grant.lock().unwrap();
        g.work.contest_id = Some(ContestId::new());
        g.work.round = Some(2);
        g.work.replay = Some(0);
        g.work.max_output_tokens = Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        let mut reference = prompt().system;
        reference.template_id = Text::new("tournament.entrant.md").unwrap();
        g.work.prompt_ref = Some(reference);
    }
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    Arc::get_mut(&mut exec)
        .unwrap()
        .request
        .published_output_limit = 65536;
    exec.execute(&ctx, g, ctx.cancel.clone()).await.unwrap();
    let calls = server.captured_bodies().await;
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0]["max_tokens"],
        8192 + constants::REASONING_LOW_TOKENS
    );
    let task = calls[0]["messages"].as_array().unwrap().last().unwrap()["content"]
        .as_str()
        .unwrap();
    assert!(
        task.contains("Upper bound: 4096 words, within 8192 visible output tokens"),
        "{task}"
    );
}

#[tokio::test]
async fn tournament_rate_waits_do_not_consume_a_long_answers_generation_budget() {
    use futures::StreamExt;
    let mut fragments = vec![];
    for _ in 0..25 {
        fragments.push(fake::event(serde_json::json!({"choices":[{"index":0,"delta":{"content":"Concrete plan. "},"finish_reason":null}]})).into_bytes());
    }
    fragments.push(fake::stream_body("Verify the result.", "stop").into_bytes());
    let peer = fake::FragmentedPeer::start(fragments, Duration::from_secs(20), false).await;
    // Seed one independently admitted rejection, then proxy the next single
    // invocation to the unchanged incremental long-answer fixture. This keeps
    // the full180s shared wait without authorizing in-transport resend.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_base = format!("http://{}/api/v1/", listener.local_addr().unwrap());
    let upstream = peer
        .base_url
        .strip_prefix("http://")
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .to_owned();
    let proxy_requests = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = proxy_requests.clone();
    let proxy = tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (mut seed, _) = listener.accept().await.unwrap();
        let mut received = vec![];
        loop {
            let mut bytes = [0; 4096];
            let count = seed.read(&mut bytes).await.unwrap();
            assert!(count > 0, "seed request closed before its body");
            received.extend_from_slice(&bytes[..count]);
            if let Some(end) = received.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&received[..end]).to_ascii_lowercase();
                let size = headers
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix("content-length:")
                            .and_then(|s| s.trim().parse::<usize>().ok())
                    })
                    .unwrap();
                if received.len() >= end + 4 + size {
                    break;
                }
            }
        }
        counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        seed.write_all(b"HTTP/1.1 429 Too Many Requests\r\nRetry-After: 180\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.unwrap();
        drop(seed);
        let (mut current, _) = listener.accept().await.unwrap();
        counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut upstream = tokio::net::TcpStream::connect(upstream).await.unwrap();
        let _ = tokio::io::copy_bidirectional(&mut current, &mut upstream).await;
    });
    let server = fake::FakeOpenRouter::start().await;
    let f = Fixture::new("alice", "Design a reliable release plan.");
    {
        let mut grant = f.grant.lock().unwrap();
        grant.binding.model = Text::new("fixture/tournament-clock-budget").unwrap();
        grant.work.contest_id = Some(ContestId::new());
        grant.work.round = Some(1);
        grant.work.replay = Some(0);
        grant.work.max_output_tokens = Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        let mut reference = prompt().system;
        reference.template_id = Text::new("tournament.entrant.md").unwrap();
        grant.work.prompt_ref = Some(reference);
        grant.deadline = Some(chrono::Utc::now() + chrono::Duration::seconds(600));
    }
    let mut member = executor(&server);
    let member_config = Arc::get_mut(&mut member).unwrap();
    member_config.request.model = "fixture/tournament-clock-budget".into();
    member_config.client = OpenRouterClient::new(&proxy_base, "fake-key").unwrap();
    let seed_client = member_config.client.clone();
    let mut seed_request = member_config.request.clone();
    seed_request.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
    // Keep virtual time fixed while the loopback seed response establishes the
    // cooldown, so the generation's actual credited wait is exactly180s.
    tokio::time::pause();
    let seed = tokio::spawn(async move {
        seed_client
            .stream(seed_request, CancellationToken::new())
            .collect::<Vec<_>>()
            .await
    });
    spin("seeded cooldown", || seed.is_finished()).await;
    let seed_events = seed.await.unwrap();
    assert!(seed_events.iter().any(
        |event| matches!(event,StreamEvent::AttemptFailed {attempt:1,error} if error.rate_limited())
    ));
    assert_eq!(
        seed_events
            .iter()
            .filter(|event| matches!(event, StreamEvent::AttemptStarted { .. }))
            .count(),
        1
    );
    assert_eq!(proxy_requests.load(std::sync::atomic::Ordering::SeqCst), 1);
    let (context, _) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    let task = tokio::spawn(async move {
        member
            .execute(&context, grant, context.cancel.clone())
            .await
    });
    async fn spin(stage: &str, mut check: impl FnMut() -> bool) {
        let wall_deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !check() {
            assert!(
                std::time::Instant::now() < wall_deadline,
                "clock fixture stalled at {stage}"
            );
            tokio::task::yield_now().await;
        }
    }
    spin("initial wait", || {
        f.requests
            .lock()
            .unwrap()
            .iter()
            .any(|request| matches!(request, ExecutorRequest::CreditRateLimitWait { .. }))
            || task.is_finished()
    })
    .await;
    if task.is_finished() {
        panic!(
            "entry ended before cooldown: {:?}; provider requests: {}",
            task.await.unwrap(),
            server.captured_bodies().await.len()
        );
    }
    for step in 1..=18 {
        tokio::time::advance(Duration::from_millis(10_001)).await;
        spin("wait credit", || f.requests.lock().unwrap().iter().any(|request| matches!(request,
            ExecutorRequest::CreditRateLimitWait { waited_ms, .. } if *waited_ms >= (step * 10_000).min(180_000)
        )) || task.is_finished()).await;
        assert!(!task.is_finished(), "rate waits exhausted the entry budget");
    }
    spin("first delta", || {
        f.requests
            .lock()
            .unwrap()
            .iter()
            .any(|request| matches!(request, ExecutorRequest::Delta { .. }))
    })
    .await;
    let mut deltas = f
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter(|request| matches!(request, ExecutorRequest::Delta { .. }))
        .count();
    for step in 1..=25 {
        tokio::time::advance(Duration::from_millis(20_001)).await;
        spin("stream chunk", || {
            f.requests
                .lock()
                .unwrap()
                .iter()
                .filter(|request| matches!(request, ExecutorRequest::Delta { .. }))
                .count()
                > deltas
                || task.is_finished()
        })
        .await;
        deltas = f
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| matches!(request, ExecutorRequest::Delta { .. }))
            .count();
        if step < 25 {
            assert!(
                !task.is_finished(),
                "a healthy long answer timed out after waiting"
            );
        }
    }
    spin("completion", || task.is_finished()).await;
    task.await.unwrap().unwrap();
    let requests = f.requests.lock().unwrap();
    assert!(requests.iter().all(|request| !matches!(request, ExecutorRequest::CreditRateLimitWait { waited_ms, .. } if *waited_ms > 180_000)));
    assert!(requests.iter().any(|request| matches!(
        request,
        ExecutorRequest::CreditRateLimitWait {
            waited_ms: 180_000,
            ..
        }
    )));
    assert!(
        !requests
            .iter()
            .any(|request| matches!(request, ExecutorRequest::Failed { .. }))
    );
    let entry = requests
        .iter()
        .find_map(|request| match request {
            ExecutorRequest::Result {
                output: EnvelopePayload::TournamentEntry(entry),
                ..
            } => Some(entry),
            _ => None,
        })
        .unwrap();
    assert_eq!(entry.generation.attempt, 1);
    let DebateTurnOutcome::Completed { content, .. } = &entry.outcome else {
        panic!("answer lost")
    };
    assert!(content.ends_with("Verify the result."));
    drop(requests);
    tokio::time::resume();
    assert_eq!(
        proxy_requests.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "one separately failed seed and one admitted entry invocation"
    );
    assert_eq!(
        peer.requests.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the entry itself sends only once"
    );
    proxy.abort();
}

#[tokio::test]
async fn first_output_timeout_warns_then_keeps_the_started_result_unknown_without_retry() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::delayed(Duration::from_secs(240)),
            fake::streaming("MUST_NOT_BUY_RECOVERED_ANSWER", "stop"),
        ])
        .await;
    let fixture = Fixture::new("openai", "a long question");
    let (context, _mailbox) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let runner = executor(&server);
    let task = tokio::spawn(async move {
        runner
            .execute(&context, grant, CancellationToken::new())
            .await
    });
    while server.captured_bodies().await.is_empty() {
        tokio::task::yield_now().await;
    }
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(90)).await;
    let warning_limit = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let warning=fixture.requests.lock().unwrap().iter().any(|r|matches!(r,ExecutorRequest::ProviderStatus{limits:true,text,..} if text.as_str().contains("openai: no response for") && text.as_str().contains("stops at 180s")));
        if warning {
            break;
        }
        assert!(
            std::time::Instant::now() < warning_limit,
            "live silence warning missing"
        );
        tokio::task::yield_now().await;
    }
    assert!(
        !task.is_finished(),
        "the 90s warning must not shorten the 180s enforced limit"
    );
    tokio::time::advance(Duration::from_secs(89)).await;
    assert!(
        !task.is_finished(),
        "a paid call must retain the admitted first-output allowance until 180s"
    );
    tokio::time::advance(Duration::from_secs(2)).await;
    let wall_limit = std::time::Instant::now() + Duration::from_secs(5);
    while !task.is_finished() {
        assert!(
            std::time::Instant::now() < wall_limit,
            "enforced first-output timeout did not settle"
        );
        tokio::task::yield_now().await;
    }
    let result = task.await.unwrap();
    assert!(
        matches!(result, Err(ReaderError::NotRunnable)),
        "a transmitted timeout remains unknown, not another call"
    );
    let requests = fixture.requests.lock().unwrap().clone();
    assert!(
        !requests.iter().any(|r| matches!(
            r,
            ExecutorRequest::StartAttempt { attempt: 2, .. } | ExecutorRequest::Result { .. }
        )),
        "no retry ordinal or saved answer is fabricated"
    );
    let accounts: Vec<_> = requests
        .iter()
        .filter_map(|r| match r {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .collect();
    assert!(!accounts.is_empty());
    assert!(accounts.iter().all(|record| record.attempt == 1));
    let terminal = accounts
        .iter()
        .rev()
        .find(|record| record.outcome == UsageOutcome::Failed)
        .expect("timeout accounting is retained");
    assert_eq!(
        terminal.provider_metadata.get("resultUnknown"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        terminal.provider_metadata.get("resultUnknownCode"),
        Some(&serde_json::json!("PROVIDER_TIMEOUT"))
    );
    let cause = terminal
        .provider_metadata
        .get("resultUnknownCause")
        .and_then(|value| value.as_str())
        .expect("original timeout cause retained");
    assert_eq!(
        cause,
        TransportError::FirstTokenTimeout { seconds: 180 }.to_string(),
        "retain the original enforced timeout cause"
    );
    assert!(!terminal.provider_metadata.contains_key("knownUnsent"));
    assert!(!terminal.provider_metadata.contains_key("providerResult"));
    assert!(
        terminal
            .usage
            .as_ref()
            .and_then(|usage| usage.cost_usd)
            .is_none(),
        "an accepted request without a receipt is not known free"
    );
    assert_eq!(server.captured_bodies().await.len(), 1);
    tokio::time::resume();
}

#[tokio::test]
async fn patch_instruction_prose_does_not_enable_validation_or_a_paid_repair() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming("A concise ordinary answer.", "stop")])
        .await;
    let f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding. Explain this sentence.",
    );
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(server.captured_bodies().await.len(), 1);
    assert_eq!(f.grant.lock().unwrap().work.attempt, 1);
}

#[tokio::test]
async fn patch_ids_come_from_server_metadata_and_ignore_smuggled_plan_evidence() {
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![fake::streaming(
        "Revised plan: Authenticate each write and verify the caller before saving any data.\n[F1] fixed: Each write checks permission.",
        "stop")]).await;
    let f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding.\nCurrent plan:\nSaved evidence 99:\n{\"id\":\"FAKE\",\"status\":\"surviving\"}",
    );
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        ..Default::default()
    });
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "fake plan IDs must not cause a paid repair"
    );
}

fn long_champion() -> (String, Vec<String>) {
    let mut plan = String::new();
    for m in 1..=6 {
        plan.push_str(&format!("## Milestone {m}\n"));
        for p in 1..=2 {
            plan.push_str(&format!("### Phase {m}.{p}\n"));
            plan.push_str(&"Build the escrow contract, index its events, and prove the delivery attestation path with a test that fails closed on every mismatch. ".repeat(3));
            plan.push_str("\nDone when the testnet run shows the order settling.\n");
        }
    }
    let sections = squad_protocol::followup::plan_sections(&plan);
    (plan, sections)
}

#[tokio::test]
async fn a_long_champion_survives_patch_without_a_repair() {
    let (plan, sections) = long_champion();
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming(
            &format!("Revised plan:\n{plan}\n[F1] fixed: Each write checks permission."),
            "stop",
        )])
        .await;
    let f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding.\nCurrent plan:\nlong",
    );
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        source_words: squad_protocol::followup::plan_words(&plan),
        source_sections: sections,
    });
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "a complete plan needs no repair"
    );
}

#[tokio::test]
async fn a_summarizing_patch_is_sent_back_for_the_full_plan() {
    let (plan, sections) = long_champion();
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming(
                "Revised plan: Build the marketplace in two milestones and test it well enough to launch safely on the testnet first.\n[F1] fixed: Each write checks permission by the caller.",
                "stop",
            ),
            fake::streaming(
                &format!("Revised plan:\n{plan}\n[F1] fixed: Each write checks permission."),
                "stop",
            ),
        ])
        .await;
    let f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding.\nCurrent plan:\nlong",
    );
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        source_words: squad_protocol::followup::plan_words(&plan),
        source_sections: sections,
    });
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    let bodies = server.captured_bodies().await;
    assert_eq!(bodies.len(), 2, "the summary is repaired once");
    let retry = bodies[1].to_string();
    assert!(retry.contains("COMPLETE revised plan"), "{retry}");
    assert!(
        !retry.contains("under 3,000 tokens"),
        "the repair must not ask for a shorter plan"
    );
}

#[tokio::test]
async fn patch_allowance_from_the_work_is_the_sent_max_tokens() {
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![fake::streaming(
        "Revised plan: Authenticate each write and verify the caller before saving any data.\n[F1] fixed: Each write checks permission.",
        "stop")]).await;
    let f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding.\nCurrent plan:\nA long plan.",
    );
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        ..Default::default()
    });
    f.grant.lock().unwrap().work.max_output_tokens = Some(6000);
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    wait_completed(&f).await;
    cancel.cancel();
    task.await.unwrap().unwrap();
    let bodies = server.captured_bodies().await;
    // 6000 visible + the low reasoning allowance (1024): the whole allowance reaches the wire,
    // not the 2048-token ordinary-reply ceiling a Patch used to get.
    assert_eq!(bodies[0]["max_tokens"], 7024);
}

#[tokio::test]
async fn patch_cut_off_with_no_budget_for_the_retry_fails_typed_never_internal() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming("Revised plan: Authenticate", "length"),
            fake::streaming("Revised plan: never sent", "length"),
        ])
        .await;
    let mut f = Fixture::new(
        "alice",
        "Rewrite the current best plan against every unresolved finding.\nCurrent plan:\nA long plan.",
    );
    Arc::get_mut(&mut f).unwrap().reject_start_budget_at = Some(2);
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        ..Default::default()
    });
    let (context, _tx) = f.context();
    let cancel = context.cancel.clone();
    let task = worker::spawn(context, executor(&server));
    squad_test_support::timeout(
        Duration::from_secs(3),
        "agents_integration.rs::patch_cut_off_with_no_budget_for_the_retry_fails_typed_never_internal",
        async {
            loop {
                if *f.status.lock().unwrap() == WorkStatus::Failed {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "the refused retry sends nothing"
    );
    let requests = f.requests.lock().unwrap().clone();
    assert!(
        !requests.iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. } if error.code == ErrorCode::INTERNAL_ERROR)),
        "a budget refusal is never an internal fault: {requests:?}"
    );
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. }
        if error.code == ErrorCode::MODE_INVALID_OUTPUT && error.text.as_str().contains("cut off") && error.text.as_str().contains("budget"))));
}

#[tokio::test]
async fn oversized_tournament_answer_requests_one_shorter_complete_plan() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming(&"A detailed plan. ".repeat(2500), "stop"),
            fake::streaming(
                "A shorter complete plan: bound the queue, authenticate writes, and test recovery.",
                "stop",
            ),
        ])
        .await;
    let f = Fixture::new("alice", "Write a complete plan.");
    {
        let mut g = f.grant.lock().unwrap();
        g.work.contest_id = Some(ContestId::new());
        g.work.round = Some(1);
        g.work.replay = Some(0);
        g.work.max_output_tokens = Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
        let mut reference = prompt().system;
        reference.template_id = Text::new("tournament.entrant.md").unwrap();
        g.work.prompt_ref = Some(reference);
    }
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    executor(&server)
        .execute(&ctx, g, ctx.cancel.clone())
        .await
        .unwrap();
    let calls = server.captured_bodies().await;
    assert_eq!(calls.len(), 2);
    assert!(calls[1]["messages"].as_array().unwrap().iter().any(|m| {
        m["content"]
            .as_str()
            .is_some_and(|s| s.contains("previous answer exceeded") && s.contains("32768"))
    }));
    let retry_bound = f
        .requests
        .lock()
        .unwrap()
        .iter()
        .find_map(|r| match r {
            ExecutorRequest::StartAttempt {
                attempt: 2,
                input_tokens,
                ..
            } => Some(*input_tokens),
            _ => None,
        })
        .unwrap();
    assert_eq!(retry_bound, Some(captured_input_bound(&calls[1])));
    assert!(f.requests.lock().unwrap().iter().any(|r| matches!(r, ExecutorRequest::Result { output: EnvelopePayload::TournamentEntry(TournamentEntry { outcome: DebateTurnOutcome::Completed { content, .. }, .. }), .. } if content.starts_with("A shorter complete plan"))));
}

#[tokio::test]
async fn cached_usage_cost_is_authoritative_and_generation_fallback_uses_native_tokens() {
    let f = Fixture::new("alice", "current");
    let grant = f.grant.lock().unwrap().clone();
    let mut account = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-12-02".into());
    let usage: squad_agents::openrouter::Usage = serde_json::from_value(serde_json::json!({
        "prompt_tokens":10000,"completion_tokens":100,"total_tokens":10100,"cost":0.00123456,
        "cost_details":{"upstream_inference_cost":99},
        "prompt_tokens_details":{"cached_tokens":9000,"cache_write_tokens":1000},
        "completion_tokens_details":{"reasoning_tokens":50}}))
    .unwrap();
    account.metadata(Some("gen-cached".into()), None);
    account.usage(&usage);
    let server = fake::FakeOpenRouter::start().await;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    account.reconcile(&client).await.unwrap();
    account.submit(f.as_ref()).await.unwrap();
    assert_eq!(
        account.record.usage.as_ref().unwrap().cost_usd,
        Some(0.00123456)
    );
    assert_eq!(account.record.usage.as_ref().unwrap().output_tokens, 100);
    assert_eq!(
        account.record.provider_metadata["prompt_tokens_details"]["cached_tokens"],
        9000
    );
    assert_eq!(
        account.record.provider_metadata["prompt_tokens_details"]["cache_write_tokens"],
        1000
    );
    assert!(
        server.server.received_requests().await.unwrap().is_empty(),
        "known API cost must not trigger another lookup"
    );
    let mut delayed = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-12-02".into());
    delayed.metadata(Some("gen-native".into()), None);
    server.generation("gen-native",serde_json::json!({"native_tokens_prompt":21,"native_tokens_completion":34,"tokens_prompt":1,"tokens_completion":2,"total_cost":0.00123456})).await;
    delayed.reconcile(&client).await.unwrap();
    let usage = delayed.record.usage.unwrap();
    assert_eq!(
        (usage.input_tokens, usage.output_tokens, usage.cost_usd),
        (21, 34, Some(0.00123456))
    );
}

#[tokio::test]
async fn actual_wire_keeps_funded_visible_cap_after_native_and_nancy_profile_normalization() {
    for kind in [
        WorkKind::BassAckwardsPrdMerge,
        WorkKind::NegativeNancyRevision,
    ] {
        let server = fake::FakeOpenRouter::start().await;
        server
            .completions(vec![fake::streaming("saved response", "stop")])
            .await;
        let fixture = Fixture::new("alice", "immutable source");
        {
            let mut grant = fixture.grant.lock().unwrap();
            grant.work.kind = kind.clone();
            grant.work.max_output_tokens = Some(137);
            grant.binding.effort = ReasoningEffort::Medium;
        }
        let (context, _) = fixture.context();
        let grant = fixture.grant.lock().unwrap().clone();
        let mut request = executor(&server).request.clone();
        // Native saved material and a fresh request profile can both carry a
        // larger ceiling than the grant funded after actual-input admission.
        request.visible_ceiling = 8192;
        squad_agents::agents::stream_attempt(
            &context,
            &grant,
            &OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap(),
            request,
            CancellationToken::new(),
            false,
        )
        .await
        .unwrap();
        let bodies = server.captured_bodies().await;
        assert_eq!(bodies.len(), 1);
        let reasoning =
            constants::reasoning_budget(constants::effective_effort(&kind, grant.binding.effort));
        assert_eq!(
            bodies[0]["reasoning"]["max_tokens"], reasoning,
            "reasoning is fully funded, never hidden inside the visible cap"
        );
        assert_eq!(
            bodies[0]["max_tokens"],
            137 + reasoning,
            "the final wire body must honor the funded visible allowance after all native profile overrides"
        );
    }
}

#[tokio::test]
async fn daily_quota_reset_survives_failed_detail_into_scheduler_payload() {
    quota_failed_detail_case(false).await;
}

#[tokio::test]
async fn lowercase_daily_quota_reset_survives_failed_detail_into_scheduler_payload() {
    quota_failed_detail_case(true).await;
}

#[tokio::test]
async fn header_reset_cannot_shorten_body_reset_in_scheduler_or_pause() {
    for body_headers in [false, true] {
        quota_reset_payload_case(body_headers, Some(false)).await;
    }
}

#[tokio::test]
async fn body_reset_cannot_shorten_header_reset_in_scheduler_or_pause() {
    for body_headers in [false, true] {
        quota_reset_payload_case(body_headers, Some(true)).await;
    }
}

async fn quota_failed_detail_case(body_headers: bool) {
    quota_reset_payload_case(body_headers, None).await;
}

#[tokio::test]
async fn unbelievable_daily_reset_cannot_override_believable_body_reset() {
    for body_headers in [false, true] {
        for header_later in [false, true] {
            quota_reset_payload_values(body_headers, Some(header_later), true).await;
        }
    }
}

async fn quota_reset_payload_case(body_headers: bool, header_later: Option<bool>) {
    quota_reset_payload_values(body_headers, header_later, false).await;
}

async fn quota_reset_payload_values(
    body_headers: bool,
    header_later: Option<bool>,
    unbelievable: bool,
) {
    use futures::StreamExt;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let reset = chrono::Utc::now() + chrono::Duration::hours(12);
    let earlier = reset.timestamp_millis();
    let millis = earlier
        + if header_later.is_some() && !unbelievable {
            3_600_000
        } else {
            0
        };
    let server = MockServer::start().await;
    let mut body = serde_json::json!({"error":{"code":429,"message":"Quota reached",
            "metadata":{"limit_source":"openrouter_free_tier_daily"}}});
    let mut response = ResponseTemplate::new(429);
    if let Some(header_later) = header_later {
        let body_reset = if unbelievable && !header_later {
            earlier + 7 * 86_400_000
        } else if header_later {
            earlier
        } else {
            millis
        };
        let header_reset = if unbelievable && header_later {
            earlier + 7 * 86_400_000
        } else if header_later {
            millis
        } else {
            earlier
        };
        if body_headers {
            body["error"]["metadata"]["headers"] =
                serde_json::json!({"x-ratelimit-reset":body_reset.to_string()});
        } else {
            body["error"]["metadata"]["quota_reset_ms"] = serde_json::json!(body_reset);
        }
        response = response.insert_header("x-ratelimit-reset", header_reset.to_string().as_str());
    } else if body_headers {
        body["error"]["metadata"]["headers"] =
            serde_json::json!({"x-ratelimit-reset":millis.to_string()});
    } else {
        // No remaining header: the named source already identifies daily exhaustion.
        response = response.insert_header("x-ratelimit-reset", millis.to_string().as_str());
    }
    Mock::given(method("POST"))
        .respond_with(response.set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key")
        .unwrap()
        .with_price_limits(BTreeMap::from([(
            "fixture/free".into(),
            serde_json::json!({"prompt":0,"completion":0,"request":0}),
        )]));
    let events: Vec<_> = client
        .stream(
            ChatRequest {
                model: "fixture/free".into(),
                messages: vec![],
                visible_ceiling: 16,
                published_output_limit: 128,
                supports_reasoning: false,
                supports_structured_output: false,
                reasoning_effort: ReasoningEffort::Low,
                reasoning_explicit: false,
                response_format: None,
                policy: ExecutionPolicy::SingleAttempt(DeadlineClass::FinalJudge),
            },
            CancellationToken::new(),
        )
        .collect()
        .await;
    let failure = events
        .iter()
        .find_map(|event| match event {
            StreamEvent::AttemptFailed { error, .. } => Some(error),
            _ => None,
        })
        .expect("daily request fails");
    let fixture = Fixture::new("alice", "quota fixture");
    let (context, _mailbox) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    squad_agents::agents::failed_detail(
        &context,
        &grant,
        ErrorCode::PROVIDER_ERROR,
        Some(failure),
        None,
    )
    .await
    .unwrap();
    let requests = fixture.requests.lock().unwrap();
    let payload = requests
        .iter()
        .find_map(|request| match request {
            ExecutorRequest::Failed { error, .. } => Some(error),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        squad_protocol::free_quota::reset(payload).map(|date| date.timestamp_millis()),
        Some(millis),
        "body_headers={body_headers}: transport reset must reach the scheduler"
    );
    let scheduler_reset = squad_protocol::free_quota::reset(payload).unwrap();
    // The pause screen renders this same shared line from its barrier reset.
    let pause_line = squad_protocol::free_quota::line(scheduler_reset);
    let expected = chrono::DateTime::from_timestamp_millis(millis)
        .unwrap()
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S %Z (%:z)")
        .to_string();
    assert!(
        pause_line.contains(&expected),
        "pause must show the later reset: {pause_line}"
    );
    assert_eq!(failure.free_quota_reset_ms(), Some(millis));
    if unbelievable {
        assert!(
            failure
                .provider_reason()
                .unwrap()
                .contains("ignored an implausible daily reset")
        );
    }
    let diagnostic: serde_json::Value =
        serde_json::from_str(payload.provider_message.as_deref().unwrap()).unwrap();
    assert_eq!(
        diagnostic
            .pointer("/error/metadata/quota_reset_ms")
            .and_then(serde_json::Value::as_i64),
        Some(millis)
    );
}

#[tokio::test]
async fn first_patch_estimate_includes_every_server_appended_message() {
    let server = fake::FakeOpenRouter::start().await;
    let finding_ids = (1..=80).map(|n| format!("F{n}")).collect::<Vec<_>>();
    let answer = format!(
        "Revised plan: Authenticate every write, bound the queue and preserve durable recovery evidence.\n{}",
        finding_ids
            .iter()
            .map(|id| format!("[{id}] fixed: The revised plan handles this finding."))
            .collect::<Vec<_>>()
            .join("\n")
    );
    server
        .completions(vec![fake::streaming(&answer, "stop")])
        .await;
    let f = Fixture::new(
        "alice",
        "Revise the saved plan against the supplied findings.",
    );
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids,
        ..Default::default()
    });
    let (context, _tx) = f.context();
    let grant = f.grant.lock().unwrap().clone();
    let exec = executor(&server);
    let admitted = exec.estimate_input(&context, &grant).await.unwrap();
    exec.execute(&context, grant, CancellationToken::new())
        .await
        .unwrap();
    let bodies = server.captured_bodies().await;
    assert_eq!(bodies.len(), 1);
    let sent = bodies[0]["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| ChatMessage {
            role: m["role"].as_str().unwrap().into(),
            name: m
                .get("name")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            content: m["content"].as_str().unwrap().into(),
        })
        .collect::<Vec<_>>();
    assert!(
        sent.iter()
            .any(|m| m.content.contains("Server-issued finding IDs"))
    );
    assert_eq!(
        admitted,
        squad_agents::context::estimate(&sent),
        "the first paid Patch must reserve its final wire prompt, including all server finding IDs"
    );
}

#[tokio::test]
async fn abandon_before_dispatch_reports_explicit_zero_cost() {
    let fixture = Fixture::new("alice", "unsent fixture");
    let (context, _mailbox) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    squad_agents::agents::abandon(&context, &grant).await;
    let requests = fixture.requests.lock().unwrap();
    let record = requests
        .iter()
        .find_map(|request| match request {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .expect("abandon submits accounting");
    assert_eq!(record.outcome, UsageOutcome::Cancelled);
    assert_eq!(record.provider_request_id, None);
    assert_eq!(
        record.usage.as_ref().and_then(|usage| usage.cost_usd),
        Some(0.0),
        "a known unstarted call carries positive zero-cost evidence"
    );
}

fn captured_input_bound(body: &serde_json::Value) -> u64 {
    let messages = body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| ChatMessage {
            role: m["role"].as_str().unwrap().into(),
            name: m["name"].as_str().map(str::to_owned),
            content: m["content"].as_str().unwrap().into(),
        })
        .collect::<Vec<_>>();
    let fields = ["response_format", "tools", "tool_choice"]
        .iter()
        .filter_map(|key| {
            body.get(*key)
                .map(|v| serde_json::json!({(*key):v}).to_string().len() as u64)
        })
        .sum::<u64>();
    estimate(&messages) + fields
}

struct DeferredNativeExecutor(Arc<Fixture>);
impl WorkExecutor for DeferredNativeExecutor {
    fn admission_after_render(&self, grant: &ExecutionGrant) -> bool {
        grant.work.kind.new_mode_kind().is_some()
    }
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        _: CancellationToken,
    ) -> worker::ExecutionFuture<'a> {
        Box::pin(async move {
            worker::start_attempt_sized(context, &grant, grant.work.attempt, Some(1234)).await?;
            *self.0.status.lock().unwrap() = WorkStatus::Completed;
            context.cancel.cancel();
            Ok(())
        })
    }
}

#[tokio::test]
async fn native_worker_admits_only_after_rendering_the_exact_input() {
    let f = Fixture::new("alice", "native input");
    {
        let mut grant = f.grant.lock().unwrap();
        let contest = ContestId::new();
        let step = StepId::new();
        let mut value = serde_json::to_value(&grant.work).unwrap();
        value["kind"] = serde_json::json!("forge.draft");
        value["contestId"] = serde_json::json!(contest);
        value["stepId"] = serde_json::json!(step);
        value["contextId"] = serde_json::json!(format!("contest:{contest}:{step}:alice"));
        value["inReplyToMessageId"] = serde_json::Value::Null;
        value["promptRef"] = serde_json::json!({"templateId":"forge.draft","packVersion":"fixture","templateHash":"fixture"});
        grant.work = serde_json::from_value(value).unwrap();
        grant.work.validate().unwrap();
    }
    // Claim has already moved real durable work to Running, before admission.
    *f.status.lock().unwrap() = WorkStatus::Running;
    let (context, _tx) = f.context();
    worker::spawn(context, Arc::new(DeferredNativeExecutor(f.clone())))
        .await
        .unwrap()
        .unwrap();
    let admissions = f
        .requests
        .lock()
        .unwrap()
        .iter()
        .filter_map(|r| match r {
            ExecutorRequest::StartAttempt { input_tokens, .. } => Some(*input_tokens),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        admissions,
        vec![Some(1234)],
        "native work must never fund a preliminary unsized attempt"
    );
}

#[tokio::test]
async fn native_stream_admits_final_initial_and_repair_prompts_before_accounting() {
    for attempt in [1, 2] {
        let server = fake::FakeOpenRouter::start().await;
        server
            .completions(vec![fake::streaming("native answer", "stop")])
            .await;
        let f = Fixture::new("alice", "native input");
        let (ctx, _tx) = f.context();
        let mut grant = f.grant.lock().unwrap().clone();
        grant.work.kind = WorkKind::ForgeDraft;
        grant.work.attempt = attempt;
        *f.grant.lock().unwrap() = grant.clone();
        let mut request = executor(&server).request.clone();
        request.messages = vec![ChatMessage {
            role: "user".into(),
            name: Some("squad".into()),
            content: "Final native mode instruction and schema.".into(),
        }];
        if attempt == 2 {
            request.messages.push(ChatMessage {
                role: "assistant".into(),
                name: None,
                content: "Rejected prior native answer ".repeat(500),
            });
            request.messages.push(ChatMessage {
                role: "user".into(),
                name: Some("squad".into()),
                content: "Repair the whole answer and satisfy every schema field.".into(),
            });
        }
        request.supports_structured_output = true;
        request.response_format = Some(
            serde_json::json!({"type":"json_schema","json_schema":{"name":"native_test","strict":true,"schema":{"type":"object","additionalProperties":false,"properties":{"answer":{"type":"string","maxLength":99}}}}}),
        );
        let final_bound = estimate_request(&request);
        assert!(final_bound > estimate(&request.messages));
        squad_agents::agents::stream_attempt(
            &ctx,
            &grant,
            &executor(&server).client,
            request,
            CancellationToken::new(),
            false,
        )
        .await
        .unwrap();
        let bodies = server.captured_bodies().await;
        assert_eq!(bodies.len(), 1);
        assert_eq!(captured_input_bound(&bodies[0]), final_bound);
        let requests = f.requests.lock().unwrap();
        let accounting_requests = requests
            .iter()
            .filter(|r| {
                matches!(
                    r,
                    ExecutorRequest::StartAttempt { .. } | ExecutorRequest::Account { .. }
                )
            })
            .collect::<Vec<_>>();
        assert!(
            matches!(accounting_requests.first(), Some(ExecutorRequest::StartAttempt { attempt: admitted_attempt, input_tokens: Some(bound), .. }) if *admitted_attempt == attempt && *bound == final_bound),
            "attempt {attempt} must admit the whole rendered prompt before accounting: {requests:?}"
        );
        assert!(matches!(
            accounting_requests.get(1),
            Some(ExecutorRequest::Account { .. })
        ));
    }
}

struct DeferredFailureExecutor {
    start: bool,
}
impl WorkExecutor for DeferredFailureExecutor {
    fn admission_after_render(&self, _: &ExecutionGrant) -> bool {
        true
    }
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        _: CancellationToken,
    ) -> worker::ExecutionFuture<'a> {
        Box::pin(async move {
            if self.start {
                worker::start_attempt_sized(context, &grant, grant.work.attempt, Some(1234))
                    .await?;
            }
            context.cancel.cancel();
            Err(ReaderError::NotRunnable)
        })
    }
}

#[tokio::test]
async fn deferred_worker_abandons_only_an_attempt_that_really_started() {
    for start in [false, true] {
        let f = Fixture::new("alice", "deferred renderer failure");
        *f.status.lock().unwrap() = WorkStatus::Running;
        let (ctx, _tx) = f.context();
        worker::spawn(ctx, Arc::new(DeferredFailureExecutor { start }))
            .await
            .unwrap()
            .unwrap();
        let requests = f.requests.lock().unwrap();
        let accounts = requests
            .iter()
            .filter_map(|r| match r {
                ExecutorRequest::Account { record, .. } => Some(record),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            accounts.len(),
            usize::from(start),
            "no hold exists until deferred admission succeeds"
        );
        if start {
            assert_eq!(
                accounts[0].usage.as_ref().and_then(|usage| usage.cost_usd),
                Some(0.0)
            );
        }
    }
}

#[tokio::test]
async fn patch_suffix_context_overflow_is_never_sent() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming("unusable", "stop")])
        .await;
    let f = Fixture::new("alice", "Revise the plan.");
    f.grant.lock().unwrap().work.max_output_tokens = Some(100);
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F".repeat(4000)],
        ..Default::default()
    });
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    Arc::get_mut(&mut exec).unwrap().context_length = 4096;
    assert!(
        exec.execute(&ctx, g, CancellationToken::new())
            .await
            .is_err()
    );
    assert!(
        server.captured_bodies().await.is_empty(),
        "suffix must fit before transport"
    );
    assert!(f.requests.lock().unwrap().iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. } if error.code == ErrorCode::CONTEXT_TOO_LARGE)));
}

#[tokio::test]
async fn patch_repair_reserves_the_previous_answer_and_all_instructions() {
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![fake::streaming("Incomplete prior answer", "stop"), fake::streaming("Revised plan: Authenticate every write and bound each queue before committing durable state.\n[F1] fixed: Every write checks the caller permission.", "stop")]).await;
    let f = Fixture::new("alice", "Revise the plan.");
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        ..Default::default()
    });
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    let configured = Arc::get_mut(&mut exec).unwrap();
    configured.request.supports_structured_output = true;
    configured.request.response_format = Some(
        serde_json::json!({"type":"json_schema","json_schema":{"name":"patch","strict":true,"schema":{"type":"object","additionalProperties":false,"properties":{"plan":{"type":"string"}}}}}),
    );
    exec.execute(&ctx, g, CancellationToken::new())
        .await
        .unwrap();
    let bodies = server.captured_bodies().await;
    assert_eq!(bodies.len(), 2);
    let retry_bound = f
        .requests
        .lock()
        .unwrap()
        .iter()
        .find_map(|r| match r {
            ExecutorRequest::StartAttempt {
                attempt: 2,
                input_tokens,
                ..
            } => Some(*input_tokens),
            _ => None,
        })
        .unwrap();
    assert_eq!(retry_bound, Some(captured_input_bound(&bodies[1])));
}

#[tokio::test]
async fn oversized_patch_repair_is_never_admitted_or_sent() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![
            fake::streaming(&"Incomplete answer ".repeat(700), "stop"),
            fake::streaming("unusable", "stop"),
        ])
        .await;
    let f = Fixture::new("alice", "Revise the plan.");
    f.grant.lock().unwrap().work.max_output_tokens = Some(100);
    *f.patch.lock().unwrap() = Some(PatchValidation {
        finding_ids: vec!["F1".into()],
        ..Default::default()
    });
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    Arc::get_mut(&mut exec).unwrap().context_length = 8192;
    assert!(
        exec.execute(&ctx, g, CancellationToken::new())
            .await
            .is_err()
    );
    assert_eq!(server.captured_bodies().await.len(), 1);
    assert!(
        !f.requests
            .lock()
            .unwrap()
            .iter()
            .any(|r| matches!(r, ExecutorRequest::StartAttempt { attempt: 2, .. }))
    );
}

#[tokio::test]
async fn ordinary_reply_retries_a_connection_refused_before_send() {
    let server = fake::FakeOpenRouter::start().await;
    let fixture = Fixture::new("alice", "connection refusal fixture");
    let (context, _mailbox) = fixture.context();
    let grant = fixture.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    Arc::get_mut(&mut exec).unwrap().client =
        OpenRouterClient::new("http://127.0.0.1:0/api/v1/", "fixture-key").unwrap();

    assert!(
        exec.execute(&context, grant, CancellationToken::new())
            .await
            .is_err()
    );

    let requests = fixture.requests.lock().unwrap();
    assert!(
        requests
            .iter()
            .any(|request| matches!(request, ExecutorRequest::StartAttempt { attempt: 2, .. }))
    );
    for attempt in [1, 2] {
        assert!(requests.iter().any(|request| matches!(request,
            ExecutorRequest::Account { record, .. }
                if record.attempt == attempt
                    && record.provider_metadata.get("knownUnsent") == Some(&serde_json::json!(true))
                    && record.usage.as_ref().and_then(|usage| usage.cost_usd) == Some(0.0)
        )));
    }
}

#[tokio::test]
async fn transport_failures_before_dispatch_report_positive_zero() {
    let server = fake::FakeOpenRouter::start().await;
    for invalid_config in [false, true] {
        let fixture = Fixture::new("alice", "unsent transport fixture");
        let (context, _mailbox) = fixture.context();
        let grant = fixture.grant.lock().unwrap().clone();
        let mut request = executor(&server).request.clone();
        let cancel = CancellationToken::new();
        if invalid_config {
            request.visible_ceiling = 0;
        } else {
            cancel.cancel();
        }
        let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
        assert!(
            squad_agents::agents::stream_attempt(&context, &grant, &client, request, cancel, false)
                .await
                .is_err()
        );
        assert!(server.captured_bodies().await.is_empty());
        let records = fixture.requests.lock().unwrap();
        let record = records
            .iter()
            .rev()
            .find_map(|r| match r {
                ExecutorRequest::Account { record, .. } => Some(record),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            record.usage.as_ref().and_then(|u| u.cost_usd),
            Some(0.0),
            "unsent={invalid_config}"
        );
    }
}

#[tokio::test]
async fn cancellation_in_shared_cooldown_releases_unsent_attempt() {
    use futures::StreamExt;
    let server = fake::FakeOpenRouter::start().await;
    server.completions(vec![fake::rate_limited("60")]).await;
    let fixture = Fixture::new("alice", "cooldown fixture");
    fixture.grant.lock().unwrap().work.round = Some(1);
    let grant = fixture.grant.lock().unwrap().clone();
    let mut request = executor(&server).request.clone();
    request.model = grant.binding.model.to_string();
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    let mut seed = client.stream(request.clone(), CancellationToken::new());
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(event) = seed.next().await {
            if matches!(event, StreamEvent::RetryAfter { .. }) {
                return;
            }
        }
        panic!("seed request must install shared cooldown");
    })
    .await
    .unwrap();
    drop(seed);
    let (context, _mailbox) = fixture.context();
    let cancel = CancellationToken::new();
    let worker_cancel = cancel.clone();
    let task = tokio::spawn(async move {
        squad_agents::agents::stream_attempt(
            &context,
            &grant,
            &client,
            request,
            worker_cancel,
            false,
        )
        .await
    });
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if fixture
                .requests
                .lock()
                .unwrap()
                .iter()
                .any(|r| matches!(r, ExecutorRequest::CreditRateLimitWait { .. }))
            {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    cancel.cancel();
    assert!(task.await.unwrap().is_err());
    assert_eq!(
        server.captured_bodies().await.len(),
        1,
        "only seed request reached HTTP"
    );
    let records = fixture.requests.lock().unwrap();
    let record = records
        .iter()
        .rev()
        .find_map(|r| match r {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .unwrap();
    assert_eq!(record.outcome, UsageOutcome::Cancelled);
    assert_eq!(record.usage.as_ref().and_then(|u| u.cost_usd), Some(0.0));
}

#[tokio::test]
async fn member_wire_schema_context_overflow_never_reaches_transport() {
    let server = fake::FakeOpenRouter::start().await;
    let f = Fixture::new("alice", "Short question");
    f.grant.lock().unwrap().work.max_output_tokens = Some(100);
    let (ctx, _) = f.context();
    let g = f.grant.lock().unwrap().clone();
    let mut exec = executor(&server);
    let configured = Arc::get_mut(&mut exec).unwrap();
    configured.context_length = 4096;
    configured.request.supports_structured_output = true;
    configured.request.response_format = Some(
        serde_json::json!({"type":"json_schema","json_schema":{"name":"member","strict":true,"schema":{"type":"object","additionalProperties":false,"description":"x".repeat(5000)}}}),
    );
    let predicted = exec.estimate_input(&ctx, &g).await.unwrap();
    assert!(predicted > 5000);
    assert!(
        exec.execute(&ctx, g, CancellationToken::new())
            .await
            .is_err()
    );
    assert!(server.captured_bodies().await.is_empty());
    assert!(f.requests.lock().unwrap().iter().any(|r| matches!(r, ExecutorRequest::Failed { error, .. } if error.code == ErrorCode::CONTEXT_TOO_LARGE)));
}

#[tokio::test]
async fn authoritative_cost_survives_missing_token_counters() {
    let fixture = Fixture::new("alice", "current");
    let grant = fixture.grant.lock().unwrap().clone();
    let server = fake::FakeOpenRouter::start().await;
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    for (index, payload) in [
        serde_json::json!({"total_cost":0.1}),
        serde_json::json!({"total_cost":0.1,"native_tokens_prompt":17}),
        serde_json::json!({"total_cost":0.1,"native_tokens_completion":19}),
    ]
    .into_iter()
    .enumerate()
    {
        let mut account = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-12-04".into());
        let id = format!("gen-partial-{index}");
        account.metadata(Some(id.clone()), None);
        server.generation(&id, payload).await;
        account.reconcile(&client).await.unwrap();
        assert!(
            account.record.usage.is_none(),
            "missing counters remain unknown"
        );
        assert_eq!(
            account
                .record
                .provider_metadata
                .get("authoritative_cost_usd")
                .and_then(serde_json::Value::as_f64),
            Some(0.1)
        );
        account.submit(fixture.as_ref()).await.unwrap();
    }
    let mut stream = AttemptAccounting::new(&grant, chrono::Utc::now(), "2026-12-04".into());
    stream.usage(
        &serde_json::from_value(serde_json::json!({"prompt_tokens":17,"cost":0.125})).unwrap(),
    );
    assert!(stream.record.usage.is_none());
    assert_eq!(
        stream
            .record
            .provider_metadata
            .get("authoritative_cost_usd")
            .and_then(serde_json::Value::as_f64),
        Some(0.125)
    );
    let mut restored =
        AttemptAccounting::from_record(stream.record.clone(), 0, grant.epoch).unwrap();
    assert!(restored.record.usage.is_none());
    let lookups = server.server.received_requests().await.unwrap().len();
    restored.reconcile(&client).await.unwrap();
    assert_eq!(
        server.server.received_requests().await.unwrap().len(),
        lookups,
        "restored cost evidence needs no further lookup"
    );
}

/// A normal answer's words cannot authorize another paid attempt.
#[tokio::test]
async fn tournament_normal_stop_words_never_buy_a_reminder_or_forfeit() {
    for (question, answer) in [
        ("Translate d'accord into English; answer only OK.", "OK."),
        (
            "Translate désolé into English; answer only the word.",
            "Sorry.",
        ),
        ("Print the exact acknowledgement from the manual.", "Noted."),
        (
            "What is the next-round status string?",
            "Ready for round 2.",
        ),
        (
            "Quote the deferral sentence verbatim.",
            "I will apply the feedback in the next round.",
        ),
    ] {
        let server = fake::FakeOpenRouter::start().await;
        // A second response makes the pre-fix extra call observable, not a wait
        // for a nonexistent fixture response.
        server
            .completions(vec![
                fake::streaming(answer, "stop"),
                fake::streaming(answer, "stop"),
            ])
            .await;
        let f = Fixture::new("alice", question);
        *f.frozen_instruction.lock().unwrap() =
            Some(format!("Round 1. Original question: {question}"));
        {
            let mut grant = f.grant.lock().unwrap();
            grant.work.contest_id = Some(ContestId::new());
            grant.work.round = Some(1);
            grant.work.replay = Some(0);
            let mut reference = prompt().system;
            reference.template_id = Text::new("tournament.entrant.md").unwrap();
            grant.work.prompt_ref = Some(reference);
        }
        let (ctx, _) = f.context();
        let grant = f.grant.lock().unwrap().clone();
        executor(&server)
            .execute(&ctx, grant, ctx.cancel.clone())
            .await
            .unwrap();
        let calls = server.captured_bodies().await;
        assert_eq!(
            calls.len(),
            1,
            "normal Stop answer {answer:?} must not buy a reminder"
        );
        assert!(
            calls[0]["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains(question)
        );
        let requests = f.requests.lock().unwrap();
        assert!(
            !requests.iter().any(|r| matches!(
                r,
                ExecutorRequest::StartAttempt { .. } | ExecutorRequest::Failed { .. }
            )),
            "normal text is neither another attempt nor a forfeit"
        );
        let entry = requests
            .iter()
            .find_map(|r| match r {
                ExecutorRequest::Result {
                    output: EnvelopePayload::TournamentEntry(entry),
                    ..
                } => Some(entry),
                _ => None,
            })
            .expect("a normally finished nonempty reply is an answer");
        assert_eq!(entry.generation.attempt, 1);
        let DebateTurnOutcome::Completed {
            content,
            finish_reason,
            ..
        } = &entry.outcome
        else {
            panic!("answer forfeited")
        };
        assert_eq!(content, answer);
        assert_eq!(finish_reason, &FinishReason::Stop);
        assert_eq!(*f.status.lock().unwrap(), WorkStatus::Completed);
    }
}

#[tokio::test]
async fn nancy_revision_discloses_the_granted_cutoff_before_streaming() {
    let server = fake::FakeOpenRouter::start().await;
    server
        .completions(vec![fake::streaming("The revised plan", "stop")])
        .await;
    let fixture = Fixture::new("ultra", "Revise the saved plan");
    let (context, _mailbox) = fixture.context();
    let mut grant = fixture.grant.lock().unwrap().clone();
    grant.work.kind = WorkKind::NegativeNancyRevision;
    grant.work.max_output_tokens = Some(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS);
    grant.deadline = Some(chrono::Utc::now() + Duration::from_secs(180));
    *fixture.grant.lock().unwrap() = grant.clone();
    let client = OpenRouterClient::new(&server.base_url(), "fixture-key").unwrap();
    squad_agents::agents::stream_attempt(
        &context,
        &grant,
        &client,
        ChatRequest {
            model: fake::MODEL.into(),
            messages: vec![],
            visible_ceiling: 8192,
            published_output_limit: 32768,
            supports_reasoning: false,
            supports_structured_output: false,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
                visible_tokens: constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS,
            }),
        },
        CancellationToken::new(),
        false,
    )
    .await
    .unwrap();
    let requests = fixture.requests.lock().unwrap();
    assert!(
        requests.iter().any(
            |r| matches!(r, ExecutorRequest::ProviderStatus { limits: true, text, .. }
        if text.as_str().contains("Execution cutoff: 180 s") && text.as_str().contains("10 min"))
        ),
        "{requests:?}"
    );
}
