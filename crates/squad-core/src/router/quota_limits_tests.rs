//! Committed failure/queue events with an injected, forward-only clock.
use super::*;
use serde_json::json;
use squad_store::Store;

fn fixture(store: &Store, now: DateTime) -> WorkId {
    store.call(move |db| {
        let id = EventId::new();
        let mut result = None;
        squad_store::commit::commit(db, id, "fixture", "quota limits", |tx, group| {
            group.accepted_at = now;
            let (trigger, seq) = super::resume_coverage::source(tx, group)?;
            let event = squad_store::events::at(tx, seq.get())?;
            squad_store::history::project(tx, &squad_store::history::attributed(&event, ContextId("alice".into()), "fixture", HistoryRole::User, None, "Frozen admitted material".into())?)?;
            let work = Work { work_id: WorkId::new(), message_id: MessageId::new(), in_reply_to_message_id: Some(MessageId::new()),
                kind: WorkKind::Reply, target: Target::Member("alice".parse().unwrap()), context_id: ContextId("alice".into()),
                trigger_event_id: trigger, history_through: HistoryPosition::new(1).unwrap(), attempt: 1,
                debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None,
                max_output_tokens: Some(128), contest_id: None, step_id: None };
            tx.execute("INSERT INTO catalog VALUES ('fixture/model:free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)", [now.to_rfc3339()])?;
            squad_store::work::insert(tx, &work, &super::resume_coverage::binding(), None)?;
            super::super::contests::queued(tx, group, &work)?;
            result = Some(work.work_id);
            Ok(group.accepted(id))
        })?;
        Ok(result.unwrap())
    }).unwrap()
}

fn reject(store: &Store, work_id: WorkId, now: DateTime, reset: DateTime) -> WorkId {
    store.call(move |db| {
        let id = EventId::new();
        let mut next = None;
        squad_store::commit::commit(db, id, "fixture", &id.to_string(), |tx, group| {
            group.accepted_at = now;
            let owner = ExecutorKey::Member("alice".parse().unwrap());
            let mut grant = squad_store::leases::claim(tx, work_id, &owner, now, None)?.expect("eligible free work");
            squad_store::accounting::start_budgeted(tx, &mut grant, now, "2026-12-04", Some(32), 1_000_000)?;
            let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily free quota exhausted");
            failure.work_id = Some(work_id);
            failure.provider_status = Some(429);
            failure.provider_message = Some(json!({"error":{"message":"free-models-per-day","metadata":{
                "limit_source":"openrouter_free_tier_daily", "quota_received_ms":now.timestamp_millis(), "quota_reset_ms":reset.timestamp_millis()
            }}}).to_string());
            assert!(super::try_next(tx, group, id, &grant.work, &failure)?);
            let raw: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?", [work_id.to_string()], |r| r.get(0))?;
            next = Some(raw.parse().unwrap());
            Ok(group.accepted(id))
        })?;
        Ok(next.unwrap())
    }).unwrap()
}

#[test]
fn quota_limits_stale_cycles_park_bounded_work_and_interactive_reopen_resumes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("room.sqlite");
    let store = Store::open(&path).unwrap();
    let now = chrono::Utc::now();
    let mut next = fixture(&store, now);
    for cycle in 0..3 {
        let at = now + chrono::Duration::hours(cycle * 2);
        next = reject(&store, next, at, at - chrono::Duration::seconds(1));
    }
    store.call(move |db| {
        assert_eq!(db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?, 4);
        let row = squad_store::work::record(db, next)?.unwrap();
        assert_eq!(row.status, WorkStatus::Queued, "bound preserves a resumable seat");
        assert!(!row.runnable, "third replacement must stop automatic cycling");
        assert!(squad_store::leases::eligible_at(db, now + chrono::Duration::hours(7))?.is_empty());
        let notice: String = db.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT'", [], |r| r.get(0))?;
        assert!(notice.contains("3") && notice.contains("squad -r") && notice.contains("recommended"));
        Ok(())
    }).unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    let later = now + chrono::Duration::hours(7);
    super::super::recovery::recover_on_open_mode(&store, OpenMode::OneShot, later).unwrap();
    store
        .call(move |db| {
            assert!(!squad_store::work::record(db, next)?.unwrap().runnable);
            Ok(())
        })
        .unwrap();
    let report =
        super::super::recovery::recover_on_open_mode(&store, OpenMode::Interactive, later).unwrap();
    assert!(report.eligible.iter().any(|row| row.work_id == next));
    store
        .call(move |db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                4,
                "reopening uses the saved work identity"
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                3,
                "resume preserves all started-call ordinals"
            );
            let (work, binding) = squad_store::work::template(db, next)?.unwrap();
            assert_eq!(work.history_through.get(), 1);
            let history = squad_store::history::read(db, &work.context_id, work.history_through)?;
            assert_eq!(history.len(), 1);
            assert_eq!(history[0].content, "Frozen admitted material");
            assert_eq!(binding.model.as_str(), "fixture/model:free");
            Ok(())
        })
        .unwrap();
}

#[test]
fn quota_limits_maximum_wait_parks_without_forfeiting_or_replay_reset() {
    let store = Store::open(":memory:").unwrap();
    let now = chrono::Utc::now();
    let first = fixture(&store, now);
    // With no usable provider reset, the labelled fallback must still stop
    // at the 25-hour horizon. A validated natural reset is a separate episode.
    let next = reject(&store, first, now, now + chrono::Duration::days(7));
    store.call(move |db| {
        db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.tournamentDispatchDeadline',?) WHERE work_id=?", rusqlite::params![(now+chrono::Duration::minutes(2)).to_rfc3339(),next.to_string()])?;
        Ok(())
    }).unwrap();
    let mut router = super::super::Router::new(
        store.clone(),
        vec!["alice".parse().unwrap()],
        BTreeMap::new(),
        1_000_000,
    )
    .unwrap();
    crate::orchestrator::watchdog::sweep(&mut router, now + chrono::Duration::hours(26)).unwrap();
    store.call(move |db| {
        let row = squad_store::work::record(db, next)?.unwrap();
        assert_eq!(row.status, WorkStatus::Queued);
        assert!(!row.runnable, "25h bounds fallback checks; an expired fallback is not a new provider reset");
        assert!(db.query_row("SELECT json_extract(scheduling_meta,'$.tournamentDispatchDeadline') IS NULL FROM work WHERE work_id=?", [next.to_string()], |r|r.get::<_,bool>(0))?,"holding work must discard its old dispatch clock so reopening can start it");
        let notice: String = db.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT'", [], |r| r.get(0))?;
        assert!(notice.contains("25 hours") && notice.contains("squad -r"));
        Ok(())
    }).unwrap();
}

#[test]
fn quota_limits_far_future_reset_never_becomes_valid_on_replay() {
    let store = Store::open(":memory:").unwrap();
    let now = chrono::Utc::now();
    let first = fixture(&store, now);
    let _next = reject(&store, first, now, now + chrono::Duration::days(7));
    store
        .call(move |db| {
            // Replay six days later must still use the original receipt, not make
            // the once-seven-day reset look like a plausible tomorrow reset.
            assert!(
                squad_store::free_quota::active(db, now + chrono::Duration::days(6))?.is_none()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn quota_limits_explicit_reopen_emits_running_only_after_provider_start() {
    let store = Store::open(":memory:").unwrap();
    let origin = chrono::Utc::now() - chrono::Duration::hours(7);
    let mut next = fixture(&store, origin);
    for cycle in 0..3 {
        let at = origin + chrono::Duration::hours(cycle * 2);
        next = reject(&store, next, at, at - chrono::Duration::seconds(1));
    }
    let now = chrono::Utc::now();
    super::super::recovery::recover_on_open_mode(&store, OpenMode::Interactive, now).unwrap();
    let grant = store.call(move |db| {
        assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='running'", [next.to_string()], |r|r.get::<_,i64>(0))?,0,"reopening does not invent a provider start");
        squad_store::leases::claim(db,next,&ExecutorKey::Member("alice".parse().unwrap()),now,None)
    }).unwrap().unwrap();
    let out = super::super::executor::start(
        &store,
        grant.owner,
        next,
        grant.work.attempt,
        grant.fence,
        Some(32),
        1_000_000,
    )
    .unwrap();
    assert!(matches!(
        out.result,
        RequestResult::Internal(InternalResult::Started(_))
    ));
    store.call(move |db| {
        let raw:String=db.query_row("SELECT payload FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='running' ORDER BY seq DESC LIMIT 1",[next.to_string()],|r|r.get(0))?;
        let running:WorkStateEvent=serde_json::from_str(&raw)?;
        assert_eq!(running.work_id,next);
        assert_eq!(running.status,WorkStatus::Running);
        assert_eq!(running.attempt,1,"held replacement uses its fresh physical call ordinal");
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?",[next.to_string()],|r|r.get::<_,i64>(0))?,1);
        Ok(())
    }).unwrap();
}

#[test]
fn quota_limits_crossing_horizon_after_claim_cannot_start_or_consume_an_ordinal() {
    let store = Store::open(":memory:").unwrap();
    let now = chrono::Utc::now();
    let first_pause = now - chrono::Duration::hours(25) - chrono::Duration::seconds(1);
    let original = fixture(&store, first_pause);
    let next = reject(
        &store,
        original,
        first_pause,
        first_pause + chrono::Duration::hours(1),
    );
    let claim_at = now - chrono::Duration::seconds(2);
    let grant = store
        .call(move |db| {
            super::super::quota_limits::claim(
                db,
                next,
                &ExecutorKey::Member("alice".parse().unwrap()),
                claim_at,
                None,
            )
        })
        .unwrap()
        .expect("claim before episode horizon");
    let outcome = super::super::executor::start(
        &store,
        grant.owner,
        next,
        grant.work.attempt,
        grant.fence,
        Some(32),
        1_000_000,
    )
    .unwrap();
    assert!(
        !matches!(
            outcome.result,
            RequestResult::Internal(InternalResult::Started(_))
        ),
        "an automatic provider call cannot start after the 25h boundary even with an existing claim"
    );
    store
        .call(move |db| {
            let row = squad_store::work::record(db, next)?.unwrap();
            assert_eq!(row.status, WorkStatus::Queued);
            assert!(!row.runnable);
            assert_eq!(
                row.attempt, 0,
                "the shared unstarted-claim recovery rule keeps the unused ordinal"
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [next.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='queued'",[next.to_string()],|r|r.get::<_,i64>(0))?,2,"requeue is visible before its hold marker");
            Ok(())
        })
        .unwrap();
    let report = super::super::recovery::recover_on_open_mode(
        &store,
        OpenMode::Interactive,
        chrono::Utc::now(),
    )
    .unwrap();
    assert!(
        report.eligible.iter().any(|row| row.work_id == next),
        "explicit reopening retains the saved work identity"
    );
}

#[test]
fn quota_natural_reset_rearms_saved_hold_once_without_reopen() {
    let store = Store::open(":memory:").unwrap();
    let now = chrono::Utc::now();
    let origin = now - chrono::Duration::hours(4);
    let mut work = fixture(&store, origin);
    for cycle in 0..2 {
        let at = origin + chrono::Duration::hours(cycle * 2);
        work = reject(&store, work, at, at - chrono::Duration::seconds(1));
    }
    let due = now + chrono::Duration::hours(2);
    work = reject(&store, work, now, due);
    let mut router = super::super::Router::new(
        store.clone(),
        vec!["alice".parse().unwrap()],
        BTreeMap::new(),
        1_000_000,
    )
    .unwrap();
    crate::orchestrator::watchdog::sweep(&mut router, due - chrono::Duration::milliseconds(1))
        .unwrap();
    store
        .call(move |db| {
            assert!(!squad_store::work::record(db, work)?.unwrap().runnable);
            Ok(())
        })
        .unwrap();
    crate::orchestrator::watchdog::sweep(&mut router, due + chrono::Duration::milliseconds(1))
        .unwrap();
    store
        .call(move |db| {
            let row = squad_store::work::record(db, work)?.unwrap();
            assert_eq!(row.status, WorkStatus::Queued);
            assert!(
                row.runnable,
                "a trusted natural reset must release the saved hold without a person's action"
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                4
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [work.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0,
                "rearm is not a provider start"
            );
            Ok(())
        })
        .unwrap();
    crate::orchestrator::watchdog::sweep(&mut router, due + chrono::Duration::milliseconds(2))
        .unwrap();
    store.call(move|db| {
        let count:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_REARMED' AND json_extract(payload,'$.workId')=?",[work.to_string()],|r|r.get(0))?;
        assert_eq!(count,1,"repeated timer delivery consumes one durable rearm");
        let (saved,binding)=squad_store::work::template(db,work)?.unwrap();
        assert_eq!(saved.history_through.get(),1);
        assert_eq!(binding.model.as_str(),"fixture/model:free");
        Ok(())
    }).unwrap();
}

#[test]
fn quota_natural_reset_reopen_before_due_keeps_hold_and_after_due_rearms_once() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("room.sqlite");
    let store = Store::open(&path).unwrap();
    let now = chrono::Utc::now();
    let origin = now - chrono::Duration::hours(4);
    let mut work = fixture(&store, origin);
    for cycle in 0..2 {
        let at = origin + chrono::Duration::hours(cycle * 2);
        work = reject(&store, work, at, at - chrono::Duration::seconds(1));
    }
    let due = now + chrono::Duration::hours(2);
    work = reject(&store, work, now, due);
    drop(store);
    for at in [
        due - chrono::Duration::seconds(1),
        due - chrono::Duration::milliseconds(1),
    ] {
        let store = Store::open(&path).unwrap();
        let report =
            super::super::recovery::recover_on_open_mode(&store, OpenMode::Interactive, at)
                .unwrap();
        assert!(!report.eligible.iter().any(|r| r.work_id == work));
        store
            .call(move |db| {
                assert!(
                    !squad_store::work::record(db, work)?.unwrap().runnable,
                    "opening before a trusted reset must not reset the retry episode"
                );
                Ok(())
            })
            .unwrap();
    }
    for at in [
        due + chrono::Duration::milliseconds(1),
        due + chrono::Duration::milliseconds(2),
    ] {
        let store = Store::open(&path).unwrap();
        let report =
            super::super::recovery::recover_on_open_mode(&store, OpenMode::Interactive, at)
                .unwrap();
        assert!(report.eligible.iter().any(|r| r.work_id == work));
        store
            .call(move |db| {
                assert_eq!(
                    db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                    4
                );
                Ok(())
            })
            .unwrap();
    }
}

fn pause_rearm_write(statement: &str) {
    let phase = std::env::var("SQUAD_REARM_PHASE").unwrap();
    let matched = match phase.as_str() {
        "row" => statement.starts_with("UPDATE work SET runnable=1"),
        "notice" => {
            statement.starts_with("INSERT INTO events") && statement.contains("FREE_QUOTA_REARMED")
        }
        "commit_size" => statement.starts_with("UPDATE events SET commit_size="),
        "cursor" => statement.starts_with("UPDATE room_meta SET next_event_seq="),
        "receipt" => statement.starts_with("INSERT INTO receipts"),
        "commit" => statement == "COMMIT",
        _ => false,
    };
    if matched {
        std::fs::write(std::env::var("SQUAD_REARM_READY").unwrap(), "ready").unwrap();
        loop {
            std::thread::park();
        }
    }
}

#[test]
fn quota_rearm_crash_worker() {
    let Ok(path) = std::env::var("SQUAD_REARM_DB") else {
        return;
    };
    let due = chrono::DateTime::from_timestamp_millis(
        std::env::var("SQUAD_REARM_DUE").unwrap().parse().unwrap(),
    )
    .unwrap();
    let store = Store::open(&path).unwrap();
    store
        .call(|db| {
            db.trace_v2(
                rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT,
                Some(|event: rusqlite::trace::TraceEvent<'_>| {
                    if let rusqlite::trace::TraceEvent::Stmt(statement, _) = event {
                        pause_rearm_write(
                            &statement
                                .expanded_sql()
                                .unwrap_or_else(|| statement.sql().into_owned()),
                        );
                    }
                }),
            )?;
            Ok(())
        })
        .unwrap();
    let start_store = store.clone();
    let mut router = super::super::Router::new(
        store,
        vec!["alice".parse().unwrap()],
        BTreeMap::new(),
        1_000_000,
    )
    .unwrap();
    crate::orchestrator::watchdog::sweep(&mut router, due).unwrap();
    if std::env::var("SQUAD_REARM_PHASE").unwrap() == "after_rearmed_start" {
        let store = start_store;
        store.call(move |db| {
            let id = EventId::new();
            squad_store::commit::commit(db,id,"fixture","rearmed provider start",|tx,group| {
                group.accepted_at=due;
                let work_id:String=tx.query_row("SELECT work_id FROM work WHERE runnable=1 AND status='queued' ORDER BY rowid DESC LIMIT 1",[],|r|r.get(0))?;
                let mut grant=squad_store::leases::claim(tx,work_id.parse().unwrap(),&ExecutorKey::Member("alice".parse().unwrap()),due,None)?.unwrap();
                squad_store::accounting::start_budgeted(tx,&mut grant,due,"2026-12-04",Some(32),1_000_000)?;
                Ok(group.accepted(id))
            })?;
            Ok(())
        }).unwrap();
    }
    // Reaching this boundary means the complete release transaction committed.
    std::fs::write(std::env::var("SQUAD_REARM_READY").unwrap(), "committed").unwrap();
    loop {
        std::thread::park();
    }
}

#[test]
fn quota_natural_reset_hard_kill_between_release_writes_rearms_once() {
    use std::process::{Command, Stdio};
    for phase in [
        "row",
        "notice",
        "commit_size",
        "cursor",
        "receipt",
        "commit",
        "after_commit",
        "after_rearmed_start",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("room.sqlite");
        let ready = directory.path().join("ready");
        let now = chrono::Utc::now();
        let origin = now - chrono::Duration::hours(4);
        let store = Store::open(&path).unwrap();
        let mut work = fixture(&store, origin);
        for cycle in 0..2 {
            let at = origin + chrono::Duration::hours(cycle * 2);
            work = reject(&store, work, at, at - chrono::Duration::seconds(1));
        }
        let reset = now + chrono::Duration::hours(2);
        work = reject(&store, work, now, reset);
        drop(store);
        let at = reset + chrono::Duration::milliseconds(1);
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "router::failover::quota_limit_coverage::quota_rearm_crash_worker",
                "--nocapture",
            ])
            .env("SQUAD_REARM_DB", &path)
            .env("SQUAD_REARM_DUE", at.timestamp_millis().to_string())
            .env("SQUAD_REARM_PHASE", phase)
            .env("SQUAD_REARM_READY", &ready)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !ready.exists() && std::time::Instant::now() < limit {
            assert!(
                child.try_wait().unwrap().is_none(),
                "rearm child exited before {phase}"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if !ready.exists() {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("rearm child did not reach {phase}");
        }
        let reached = std::fs::read_to_string(&ready).unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(
            reached,
            if matches!(phase, "after_commit" | "after_rearmed_start") {
                "committed"
            } else {
                "ready"
            },
            "natural release must perform its durable writes before {phase}"
        );
        let store = Store::open(&path).unwrap();
        store.call(move|db|{
            let count:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_REARMED'",[],|r|r.get(0))?;
            assert_eq!(count,if matches!(phase,"after_commit"|"after_rearmed_start"){1}else{0},"partial release must roll back at {phase}");
            Ok(())
        }).unwrap();
        // A restart and duplicate timer delivery must finish the same release,
        // never allocate another seat or consume a provider-call ordinal.
        super::super::recovery::recover_on_open_mode(&store, OpenMode::Interactive, at).unwrap();
        let mut router = super::super::Router::new(
            store.clone(),
            vec!["alice".parse().unwrap()],
            BTreeMap::new(),
            1_000_000,
        )
        .unwrap();
        crate::orchestrator::watchdog::sweep(&mut router, at).unwrap();
        store.call(move|db|{
            let row=squad_store::work::record(db,work)?.unwrap();
            if phase=="after_rearmed_start" {assert_eq!(row.status,WorkStatus::Failed);assert!(!row.runnable,"started unknown result must not rearm again");let unknown:bool=db.query_row("SELECT json_extract(scheduling_meta,'$.resultUnknown')=1 FROM work WHERE work_id=?",[work.to_string()],|r|r.get(0))?;assert!(unknown);} else {assert!(row.runnable,"release must resume at {phase}");}
            assert_eq!(db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_REARMED' AND json_extract(payload,'$.workId')=?",[work.to_string()],|r|r.get::<_,i64>(0))?,1,"one release at {phase}");
            assert_eq!(db.query_row("SELECT COUNT(*) FROM work",[],|r|r.get::<_,i64>(0))?,4);
            assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=?",[work.to_string()],|r|r.get::<_,i64>(0))?,i64::from(phase=="after_rearmed_start"));
            Ok(())
        }).unwrap();
    }
}

#[test]
fn unit_review4_all_rearm_write_and_started_result_kill_boundaries() {
    quota_natural_reset_hard_kill_between_release_writes_rearms_once();
}
