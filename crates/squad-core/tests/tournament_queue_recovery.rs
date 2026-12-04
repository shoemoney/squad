//! Offline router and durable-event regressions for a missing tournament runtime.
mod support;
use squad_core::{orchestrator::watchdog, router::Router};
use squad_protocol::*;
use support::*;

async fn tournament() -> (Fixture, Router, Vec<(Work, ExecutorKey)>) {
    let f = Fixture::new(3, 20_000_000).await;
    f.store
        .call(|db| {
            db.execute("UPDATE catalog SET context_length=1000000", [])?;
            Ok(())
        })
        .unwrap();
    let bindings = f
        .config
        .agents
        .iter()
        .map(|a| {
            (
                a.nick.to_string(),
                ExecutorBinding {
                    model: Text::new(&a.model).unwrap(),
                    effort: ReasoningEffort::Medium,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new(&f.config.judge.model).unwrap(),
                effort: ReasoningEffort::Medium,
            },
        )))
        .collect();
    let mut router = Router::new(
        f.store.clone(),
        f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        bindings,
        20_000_000,
    )
    .unwrap();
    router.engine_config = Some(f.config.clone());
    let meta = parser::SubmissionMeta::default();
    let context = parser::ParseContext {
        roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let input = parse("@all $tournament Design a bridge", &meta, &context).unwrap();
    let out = router
        .process(
            Request::from_parsed(EventId::new(), input, &meta, false).unwrap(),
            None,
        )
        .unwrap();
    assert!(
        matches!(out.result, RequestResult::Accepted { .. }),
        "{:?}",
        out.result
    );
    let works = f
        .store
        .call(|db| {
            let mut q = db.prepare(
                "SELECT work_id FROM work WHERE kind='reply' AND round=1 ORDER BY target",
            )?;
            let ids = q
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            ids.into_iter()
                .map(|id| {
                    let (work, _) = squad_store::work::template(db, id.parse().unwrap())?.unwrap();
                    let Target::Member(nick) = &work.target else {
                        panic!("member work")
                    };
                    let owner = ExecutorKey::Member(nick.clone());
                    Ok((work, owner))
                })
                .collect::<squad_store::Result<Vec<_>>>()
        })
        .unwrap();
    assert_eq!(works.len(), 3);
    (f, router, works)
}
fn executor(router: &mut Router, owner: ExecutorKey, request: ExecutorRequest) -> RequestResult {
    match router.process(
        Request::Internal(InternalRequest::Executor(request)),
        Some(owner),
    ) {
        Ok(outcome) => outcome.result,
        Err(error) => squad_core::router::rejected(EventId::new(), error),
    }
}
fn start(router: &mut Router, work: &Work, owner: &ExecutorKey) -> ExecutionGrant {
    let RequestResult::Internal(InternalResult::Claimed(claim)) = executor(
        router,
        owner.clone(),
        ExecutorRequest::Claim {
            work_id: work.work_id,
        },
    ) else {
        panic!("claim")
    };
    let RequestResult::Internal(InternalResult::Started(grant)) = executor(
        router,
        owner.clone(),
        ExecutorRequest::StartAttempt {
            work_id: work.work_id,
            attempt: claim.work.attempt,
            fence: claim.fence,
            input_tokens: Some(100),
        },
    ) else {
        panic!("start")
    };
    grant
}

#[tokio::test]
async fn queued_judge_expires_without_a_runtime() {
    let (f, mut router, works) = tournament().await;
    // Accept entries through the router to create a real queued judge.
    for (work, owner) in &works {
        let grant = start(&mut router, work, owner);
        assert!(matches!(
            executor(
                &mut router,
                owner.clone(),
                ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: account(&grant, Some(0.0)),
                }
            ),
            RequestResult::Accepted { .. }
        ));
        assert!(matches!(
            executor(
                &mut router,
                owner.clone(),
                ExecutorRequest::Result {
                    work_id: work.work_id,
                    attempt: grant.work.attempt,
                    fence: grant.fence,
                    epoch: grant.epoch,
                    output: EnvelopePayload::TournamentEntry(TournamentEntry {
                        generation: squad_agents::agents::identity(&grant),
                        contest_id: work.contest_id.unwrap(),
                        round: work.round.unwrap(),
                        replay: work.replay.unwrap(),
                        entrant: match &work.target {
                            Target::Member(n) => n.clone(),
                            _ => unreachable!(),
                        },
                        outcome: DebateTurnOutcome::Completed {
                            content: "A supported design".into(),
                            model: grant.binding.model.clone(),
                            finish_reason: FinishReason::Stop,
                            usage: None
                        },
                    }),
                }
            ),
            RequestResult::Accepted { .. }
        ));
    }
    router.drive_contests().unwrap();
    let judge = f
        .store
        .call(|db| {
            Ok(db.query_row(
                "SELECT work_id FROM work WHERE kind='judge.tournament' AND status='queued'",
                [],
                |r| r.get::<_, String>(0),
            )?)
        })
        .unwrap()
        .parse::<WorkId>()
        .unwrap();
    let now = chrono::Utc::now();
    watchdog::sweep(&mut router, now).unwrap();
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(121)).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, judge))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Failed
    );
}

#[tokio::test]
async fn queued_entrants_expire_without_a_runtime() {
    let (f, mut router, works) = tournament().await;
    let now = chrono::Utc::now();
    watchdog::sweep(&mut router, now).unwrap();
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(121)).unwrap();
    for (work, _) in works {
        let record = f
            .store
            .call(move |db| squad_store::work::record(db, work.work_id))
            .unwrap()
            .unwrap();
        assert_eq!(record.status, WorkStatus::Failed);
        assert!(record.error.unwrap().text.as_str().contains("not started"));
    }
}

#[tokio::test]
async fn watchdog_lost_started_result_stays_unknown_without_retry() {
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let deadline = grant.deadline.unwrap();
    let id = work.work_id;
    let now = chrono::Utc::now();
    f.store
        .call(move |db| {
            db.execute(
                "UPDATE attempts SET ended_at=? WHERE work_id=?",
                rusqlite::params![
                    (now - chrono::Duration::seconds(31)).to_rfc3339(),
                    id.to_string()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    watchdog::sweep(&mut router, now).unwrap();
    let record = f
        .store
        .call(move |db| squad_store::work::record(db, id))
        .unwrap()
        .unwrap();
    assert_eq!(record.status, WorkStatus::Failed);
    assert!(
        record
            .error
            .as_ref()
            .and_then(|e| e.recovery.as_ref())
            .is_some_and(|menu| menu.details["resultUnknown"] == true)
    );
    let attempt:u32 = f.store.call(move |db| Ok(db.query_row("SELECT json_extract(payload,'$.attempt') FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1", [id.to_string()], |r|r.get(0))?)).unwrap();
    assert_eq!(
        attempt, 1,
        "committed unknown-result event retains the consumed ordinal"
    );
    assert_eq!(
        record.deadline, None,
        "terminal unknown work is not given another execution clock"
    );
    watchdog::sweep(&mut router, deadline + chrono::Duration::seconds(1)).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Failed
    );
    f.store.call(move|db|{
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?",[id.to_string()],|r|r.get::<_,i64>(0))?,1);
        let last:String=db.query_row("SELECT json_extract(payload,'$.status') FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1",[id.to_string()],|r|r.get(0))?;
        assert_eq!(last,"failed");
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn quota_blocked_queued_tournament_gets_fresh_dispatch_after_reset() {
    let (f, mut router, works) = tournament().await;
    let id = works[0].0.work_id;
    let now = chrono::Utc::now();
    let reset = now + chrono::Duration::hours(1);
    f.store.call(move |db| {
        let error = serde_json::json!({"code":"PROVIDER_ERROR","text":"Daily free quota exhausted","retryable":false,"providerStatus":429,"providerMessage":serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily","quota_received_ms":now.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()}}}).to_string()});
        db.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0\",\"completion\":\"0\"}'", [])?;
        db.execute("UPDATE work SET error_json=?,execution_deadline=?,scheduling_meta=json_set(scheduling_meta,'$.tournamentDispatchDeadline',?) WHERE work_id=?", rusqlite::params![error.to_string(), (now-chrono::Duration::seconds(1)).to_rfc3339(),(now-chrono::Duration::seconds(1)).to_rfc3339(),id.to_string()])?;
        Ok(())
    }).unwrap();
    watchdog::sweep(&mut router, now).unwrap();
    let record = f
        .store
        .call(move |db| squad_store::work::record(db, id))
        .unwrap()
        .unwrap();
    assert_eq!(
        record.status,
        WorkStatus::Queued,
        "quota wait is not a dispatch failure"
    );
    assert_eq!(
        record.deadline, None,
        "quota wait suspends the execution clock"
    );
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(1)).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Queued
    );
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(122)).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Failed
    );
}

#[tokio::test]
async fn paid_substitution_does_not_suspend_queued_deadlines_at_free_quota() {
    let (f, mut router, works) = tournament().await;
    let id = works[0].0.work_id;
    let contest = works[0].0.contest_id.unwrap();
    let now = chrono::Utc::now();
    f.store.call(move |db| {
        let error = serde_json::json!({"code":"PROVIDER_ERROR","text":"Daily free quota exhausted","retryable":false,"providerStatus":429,"providerMessage":serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily","quota_received_ms":now.timestamp_millis(),"quota_reset_ms":(now+chrono::Duration::hours(1)).timestamp_millis()}}}).to_string()});
        let source: String = db.query_row("SELECT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE work_id=?", [id.to_string()], |r|r.get(0))?;
        db.execute("INSERT INTO catalog SELECT 'fixture/paid',context_length,max_output,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}',supported_params_json,fetched_at FROM catalog LIMIT 1", [])?;
        db.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'quota.paid',?)", rusqlite::params![contest.to_string(),serde_json::json!({(source):"fixture/paid"}).to_string()])?;
        db.execute("UPDATE work SET error_json=?,execution_deadline=? WHERE work_id=?",rusqlite::params![error.to_string(),(now-chrono::Duration::seconds(1)).to_rfc3339(),id.to_string()])?;
        Ok(())
    }).unwrap();
    watchdog::sweep(&mut router, now).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Failed
    );
}

#[tokio::test]
async fn quota_failure_atomically_suspends_clocks_before_reopen_after_reset() {
    let (f, mut router, works) = tournament().await;
    let (source_id, source_case) = f.standalone("quota-source");
    let work = f
        .store
        .call(move |db| Ok(squad_store::work::template(db, source_id)?.unwrap().0))
        .unwrap();
    let owner = ExecutorKey::Case(source_case);
    let sibling = works[1].0.work_id;
    let now = chrono::Utc::now();
    let reset = now + chrono::Duration::hours(1);
    f.store.call(move |db| {
        db.execute("UPDATE work SET execution_deadline=?,scheduling_meta=json_set(scheduling_meta,'$.tournamentDispatchDeadline',?) WHERE work_id=?", rusqlite::params![(now+chrono::Duration::seconds(10)).to_rfc3339(),(now+chrono::Duration::seconds(10)).to_rfc3339(),sibling.to_string()])?;
        Ok(())
    }).unwrap();
    let grant = start(&mut router, &work, &owner);
    let error = serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Daily free quota exhausted","retryable":false,"workId":work.work_id,"contestId":work.contest_id,"caseId":work.case_id,"relatedEventId":work.trigger_event_id,"providerStatus":429,"providerMessage":serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":reset.timestamp_millis()}}}).to_string()})).unwrap();
    let outcome = executor(
        &mut router,
        owner.clone(),
        ExecutorRequest::Failed {
            work_id: work.work_id,
            attempt: grant.work.attempt,
            fence: grant.fence,
            epoch: grant.epoch,
            error,
            repair: None,
        },
    );
    assert!(
        matches!(outcome, RequestResult::Accepted { .. }),
        "{outcome:?}"
    );
    // Do not run any watchdog tick while the barrier is active: the failure
    // transaction itself must suspend both clocks before the process closes.
    f.store.call(move |db| {
        let (execution, dispatch): (Option<String>, Option<String>) = db.query_row("SELECT execution_deadline,json_extract(scheduling_meta,'$.tournamentDispatchDeadline') FROM work WHERE work_id=?", [sibling.to_string()], |r| Ok((r.get(0)?,r.get(1)?)))?;
        assert_eq!(execution, None, "quota failure must atomically suspend execution");
        assert_eq!(dispatch, None, "quota failure must atomically suspend dispatch");
        Ok(())
    }).unwrap();
    router.store = squad_store::Store::open(f.dir.path().join("room.sqlite")).unwrap();
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(1)).unwrap();
    assert_eq!(
        router
            .store
            .call(move |db| squad_store::work::record(db, sibling))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Queued
    );
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(122)).unwrap();
    assert_eq!(
        router
            .store
            .call(move |db| squad_store::work::record(db, sibling))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Failed
    );
}

/// Keep the real entrant path failing until the store owner integrates the slot
/// replacement migration. The atomic-clock test separately checks suspension.
#[tokio::test]
async fn entrant_quota_failure_can_replace_its_own_tournament_slot() {
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let reset = chrono::Utc::now() + chrono::Duration::hours(1);
    let error = serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Daily free quota exhausted","retryable":false,"workId":work.work_id,"contestId":work.contest_id,"caseId":work.case_id,"relatedEventId":work.trigger_event_id,"providerStatus":429,"providerMessage":serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":reset.timestamp_millis()}}}).to_string()})).unwrap();
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Failed {
                work_id: work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: None,
            })),
            Some(owner.clone()),
        )
        .unwrap_or_else(|error| panic!("Raw entrant quota failure: {error:?}"));
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{outcome:?}"
    );
    let original = work.work_id;
    let expected_model = grant.binding.model.to_string();
    f.store
        .call(move |db| {
            let replaced: Option<String> = db.query_row(
                "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
                [original.to_string()],
                |row| row.get(0),
            )?;
            let replacement: WorkId = replaced
                .expect(
                    "accepted quota failure must actually replace the seat, not use generic retry",
                )
                .parse()
                .unwrap();
            assert_ne!(replacement, original);
            assert_eq!(
                squad_store::work::record(db, original)?.unwrap().status,
                WorkStatus::Failed
            );
            let row = squad_store::work::record(db, replacement)?.unwrap();
            assert_eq!(row.status, WorkStatus::Queued);
            assert_eq!(row.attempt, 0);
            let (work, binding) = squad_store::work::template(db, replacement)?.unwrap();
            assert_eq!(binding.model.as_str(), expected_model.as_str());
            assert!(
                squad_store::free_quota::active(db, chrono::Utc::now())?.is_some(),
                "the replacement must be protected by the durable allowance barrier"
            );
            assert!(
                squad_store::leases::claim(
                    db,
                    replacement,
                    &squad_store::work::owner(&work)?,
                    chrono::Utc::now(),
                    None
                )?
                .is_none()
            );
            Ok(())
        })
        .unwrap();
    drop(f);
}
