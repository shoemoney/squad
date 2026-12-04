//! A tournament cannot wait forever for an ordinary reply with no executor.
mod support;
use squad_core::{orchestrator::watchdog, router::Router};
use squad_protocol::*;
use std::collections::BTreeMap;
use support::*;

#[tokio::test]
async fn ownerless_ordinary_queue_cannot_block_waiting_tournament_forever() {
    let f = Fixture::new(3, 20_000_000).await;
    f.use_paid_prices();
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
    f.assert_ledger();
}
