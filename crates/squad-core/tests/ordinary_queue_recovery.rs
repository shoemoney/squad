//! A tournament cannot wait forever for an ordinary reply with no executor.
mod support;
use squad_core::{orchestrator::watchdog, router::Router};
use squad_protocol::*;
use std::collections::BTreeMap;
use support::*;

async fn waiting_tournament(paid: bool) -> (Fixture, Router, WorkId, ContestId) {
    let f = Fixture::new(3, 20_000_000).await;
    if paid {
        f.use_paid_prices();
    }
    f.store
        .call(|db| {
            db.execute("UPDATE catalog SET context_length=1000000", [])?;
            Ok(())
        })
        .unwrap();
    let bindings: BTreeMap<_, _> = f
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
    let roster: Vec<_> = f.config.agents.iter().map(|a| a.nick.clone()).collect();
    let mut router = Router::new(f.store.clone(), roster.clone(), bindings, 20_000_000).unwrap();
    router.engine_config = Some(f.config.clone());
    let meta = parser::SubmissionMeta::default();
    let context = parser::ParseContext {
        roster,
        ..Default::default()
    };
    for text in [
        "@member0 Finish the earlier answer",
        "@all $tournament Design a bridge",
    ] {
        let parsed = parse(text, &meta, &context).unwrap();
        let outcome = router
            .process(
                Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap(),
                None,
            )
            .unwrap();
        assert!(
            matches!(outcome.result, RequestResult::Accepted { .. }),
            "{:?}",
            outcome.result
        );
    }
    let (work_id, contest) = f
        .store
        .call(|db| {
            let work: String = db.query_row(
                "SELECT work_id FROM work WHERE contest_id IS NULL AND kind='reply'",
                [],
                |r| r.get(0),
            )?;
            let contest: String = db.query_row(
                "SELECT contest_id FROM contests WHERE active=1 AND kind='tournament'",
                [],
                |r| r.get(0),
            )?;
            Ok((
                work.parse::<WorkId>().unwrap(),
                contest.parse::<ContestId>().unwrap(),
            ))
        })
        .unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::tournaments::state(db, contest))
            .unwrap()
            .state,
        TournamentStatus::WaitingForEntrants
    );
    router.engine_scope = Some([contest].into());
    (f, router, work_id, contest)
}

#[tokio::test]
async fn ownerless_ordinary_queue_cannot_block_waiting_tournament_forever() {
    let (f, mut router, work_id, contest) = waiting_tournament(true).await;
    f.store
        .call(|db| {
            assert!(
                db.query_row(
                    "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                    [],
                    |r| r.get::<_, i64>(0)
                )? > 0,
                "real paid admission must reserve a pool before release is tested"
            );
            Ok(())
        })
        .unwrap();
    let now = chrono::Utc::now();
    watchdog::sweep(&mut router, now).unwrap();
    assert_eq!(
        f.store
            .call(move |db| squad_store::work::record(db, work_id))
            .unwrap()
            .unwrap()
            .status,
        WorkStatus::Queued
    );
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(121)).unwrap();
    let record = f
        .store
        .call(move |db| squad_store::work::record(db, work_id))
        .unwrap()
        .unwrap();
    assert_eq!(
        record.status,
        WorkStatus::Failed,
        "a missing ordinary executor must not block the tournament forever"
    );
    assert!(!record.runnable);
    f.store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT error_json FROM work WHERE work_id=?",
                [work_id.to_string()],
                |r| r.get(0),
            )?;
            let failure: ErrorPayload = serde_json::from_str(&raw)?;
            assert_eq!(failure.code, ErrorCode::PROVIDER_TIMEOUT);
            assert!(failure.text.as_str().contains("two minutes"));
            assert!(
                failure.recovery.as_ref().is_some_and(|r| r
                    .options
                    .iter()
                    .any(|o| o.selected && o.action == RecoveryAction::Cancel)),
                "safe labelled dismissal is selected"
            );
            assert!(
                failure
                    .recovery
                    .as_ref()
                    .unwrap()
                    .options
                    .iter()
                    .all(|o| matches!(o.action, RecoveryAction::Cancel | RecoveryAction::Edit)),
                "a timeout must not implicitly retry, raise budget, or change models"
            );
            let edit = failure
                .recovery
                .as_ref()
                .unwrap()
                .options
                .iter()
                .find(|o| o.action == RecoveryAction::Edit)
                .expect("edit original option");
            assert!(!edit.selected);
            assert_eq!(
                edit.draft.as_deref(),
                Some("@member0 Finish the earlier answer")
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work_id.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0,
                "never claimed work has no provider charge"
            );
            Ok(())
        })
        .unwrap();
    router.drive_contests().unwrap();
    assert_ne!(
        f.store
            .call(move |db| squad_store::tournaments::state(db, contest))
            .unwrap()
            .state,
        TournamentStatus::WaitingForEntrants
    );
    // If no executor exists for the admitted tournament either, its own bounded
    // queues must end in an actionable failure and release the unused paid pool.
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(122)).unwrap();
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(244)).unwrap();
    router.drive_contests().unwrap();
    f.store.call(move|db| {
        assert_eq!(squad_store::tournaments::state(db,contest)?.state,TournamentStatus::Failed);
        let raw:String=db.query_row("SELECT payload FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.tournamentRecovery')=1 ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
        let failure:ErrorPayload=serde_json::from_str(&raw)?;
        assert!(failure.recovery.unwrap().options.iter().any(|o|o.selected && o.label.contains("Stop")));
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations",[],|r|r.get::<_,i64>(0))?,0);
        Ok(())
    }).unwrap();
    assert_ledger(&f);
}

fn executor(router: &mut Router, owner: &ExecutorKey, request: ExecutorRequest) -> RequestResult {
    router
        .process(
            Request::Internal(InternalRequest::Executor(request)),
            Some(owner.clone()),
        )
        .unwrap()
        .result
}

#[tokio::test]
async fn quota_replaced_ordinary_queue_gets_fresh_dispatch_after_account_barrier() {
    let (f, mut router, original, contest) = waiting_tournament(false).await;
    let work = f
        .store
        .call(move |db| Ok(squad_store::work::template(db, original)?.unwrap().0))
        .unwrap();
    let Target::Member(member) = &work.target else {
        panic!("ordinary member")
    };
    let owner = ExecutorKey::Member(member.clone());
    let RequestResult::Internal(InternalResult::Claimed(claim)) = executor(
        &mut router,
        &owner,
        ExecutorRequest::Claim { work_id: original },
    ) else {
        panic!("claim")
    };
    let RequestResult::Internal(InternalResult::Started(grant)) = executor(
        &mut router,
        &owner,
        ExecutorRequest::StartAttempt {
            work_id: original,
            attempt: claim.work.attempt,
            fence: claim.fence,
            input_tokens: Some(100),
        },
    ) else {
        panic!("start")
    };
    assert!(matches!(
        executor(
            &mut router,
            &owner,
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(0.0)),
            }
        ),
        RequestResult::Accepted { .. }
    ));
    // All real-time claim/start/account work precedes the single forward-only
    // injected watchdog clock. No future lease is followed by a real-time start.
    let now = chrono::Utc::now();
    let advertised_reset = now + chrono::Duration::hours(1);
    let error = serde_json::from_value(serde_json::json!({
        "code":"PROVIDER_ERROR", "text":"Daily free quota exhausted", "retryable":false,
        "workId":original, "relatedEventId":work.trigger_event_id, "providerStatus":429,
        "providerMessage":serde_json::json!({"error":{"metadata":{
            "limit_source":"openrouter_free_tier_daily", "quota_reset_ms":advertised_reset.timestamp_millis()
        }}}).to_string()
    })).unwrap();
    assert!(matches!(
        executor(
            &mut router,
            &owner,
            ExecutorRequest::Failed {
                work_id: original,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: None,
            }
        ),
        RequestResult::Accepted { .. }
    ));
    let (replacement, reset) = f
        .store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
                [original.to_string()],
                |r| r.get(0),
            )?;
            let replacement: WorkId = raw.parse().unwrap();
            assert_eq!(
                squad_store::work::record(db, original)?.unwrap().status,
                WorkStatus::Failed
            );
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::WaitingForEntrants
            );
            let reset =
                squad_store::free_quota::active(db, now)?.expect("canonical account barrier");
            Ok((replacement, reset))
        })
        .unwrap();
    for at in [
        now,
        now + chrono::Duration::seconds(121),
        reset - chrono::Duration::seconds(1),
    ] {
        watchdog::sweep(&mut router, at).unwrap();
        f.store.call(move |db| {
            let record = squad_store::work::record(db,replacement)?.unwrap();
            assert_eq!(record.status, WorkStatus::Queued);
            assert_eq!(record.deadline,None);
            let deadline: Option<String> = db.query_row("SELECT json_extract(scheduling_meta,'$.tournamentDispatchDeadline') FROM work WHERE work_id=?",[replacement.to_string()],|r|r.get(0))?;
            assert_eq!(deadline,None,"account quota pause cannot consume dispatch allowance");
            Ok(())
        }).unwrap();
    }
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(1)).unwrap();
    f.store.call(move |db| {
        let deadline: Option<String> = db.query_row("SELECT json_extract(scheduling_meta,'$.tournamentDispatchDeadline') FROM work WHERE work_id=?",[replacement.to_string()],|r|r.get(0))?;
        assert_eq!(deadline.expect("quota reset must arm a fresh ordinary dispatch deadline").parse::<DateTime>().unwrap(), reset + chrono::Duration::seconds(121));
        assert_eq!(squad_store::work::record(db,replacement)?.unwrap().status,WorkStatus::Queued);
        Ok(())
    }).unwrap();
    watchdog::sweep(&mut router, reset + chrono::Duration::seconds(122)).unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::work::record(db, replacement)?.unwrap().status,
                WorkStatus::Failed
            );
            assert_ne!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::WaitingForEntrants
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                1
            );
            Ok(())
        })
        .unwrap();
    assert_ledger(&f);
}

fn assert_ledger(f: &Fixture) {
    f.store.call(|db| {
        let (spent, reserved, unknown): (i64, i64, i64) = db.query_row(
            "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily", [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let settled: i64 = db.query_row("SELECT COALESCE(SUM(settled_cost_micros),0) FROM attempts", [], |r| r.get(0))?;
        let held: i64 = db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations", [], |r| r.get(0))?;
        let unresolved: i64 = db.query_row("SELECT COUNT(*) FROM attempts WHERE unresolved=1", [], |r| r.get(0))?;
        assert_eq!((spent, reserved, unknown), (settled, held, unresolved));
        assert_eq!((spent, unknown), (0, 0), "offline fixtures cannot spend or leave unknown charges");
        Ok(())
    }).unwrap();
}
