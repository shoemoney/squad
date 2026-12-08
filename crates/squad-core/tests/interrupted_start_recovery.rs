//! Real process death after durable admission must never silently buy another request.
use squad_core::router::Router;
use squad_protocol::*;
use squad_store::Store;
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
fn nick(name: &str) -> MemberNick {
    serde_json::from_value(serde_json::json!(name)).unwrap()
}
fn fixture(path: &std::path::Path) -> (Store, Router) {
    let store = Store::open(path).unwrap();
    store.call(|db| {
        for slug in ["test/model", "test/judge"] {
            db.execute("INSERT OR IGNORE INTO catalog VALUES (?,131072,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}','[]','2026-11-25T00:00:00Z')", [slug])?;
        }
        Ok(())
    }).unwrap();
    let roster = vec![nick("alice"), nick("bob")];
    let mut bindings = roster
        .iter()
        .map(|nick| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new("test/model").unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    bindings.insert(
        "judge".into(),
        ExecutorBinding {
            model: Text::new("test/judge").unwrap(),
            effort: ReasoningEffort::Low,
        },
    );
    let router = Router::new(store.clone(), roster, bindings, 20_000_000).unwrap();
    (store, router)
}
fn message(text: &str, id: EventId) -> Request {
    let meta = parser::SubmissionMeta::default();
    let ctx = parser::ParseContext {
        roster: vec![nick("alice"), nick("bob")],
        ..Default::default()
    };
    let parsed = parse(text, &meta, &ctx).unwrap();
    Request::from_parsed(id, parsed, &meta, false).unwrap()
}

fn result_request(grant: &ExecutionGrant) -> Request {
    Request::Internal(InternalRequest::Executor(ExecutorRequest::Result {
        work_id: grant.work.work_id,
        attempt: grant.work.attempt,
        fence: grant.fence,
        epoch: grant.epoch,
        output: EnvelopePayload::AgentReply(Completion {
            completed: CompletedGeneration {
                generation: GenerationIdentity {
                    message_id: grant.work.message_id,
                    work_id: grant.work.work_id,
                    trigger_event_id: grant.work.trigger_event_id,
                    attempt: grant.work.attempt,
                },
                model: grant.binding.model.clone(),
                finish_reason: FinishReason::Stop,
                usage: Some(Usage {
                    input_tokens: 1,
                    output_tokens: 1,
                    cost_usd: Some(0.01),
                }),
            },
            in_reply_to_message_id: grant.work.in_reply_to_message_id.unwrap(),
            content: "accepted final".into(),
        }),
    }))
}

fn pause(path: &std::path::Path) -> ! {
    std::fs::write(path.join("checkpoint"), b"ready").unwrap();
    loop {
        std::thread::park_timeout(Duration::from_secs(60));
    }
}
fn call_provider(address: &str, accepted: impl FnOnce()) {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(b"POST /completion HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    let mut header = Vec::new();
    while !header.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.read_exact(&mut byte).unwrap();
        header.push(byte[0]);
    }
    accepted();
    let mut body = String::new();
    stream.read_to_string(&mut body).unwrap();
    assert_eq!(body, "accepted final");
}
#[test]
fn crash_worker() {
    let Ok(dir) = std::env::var("SQUAD_CRASH_DIR") else {
        return;
    };
    let dir = std::path::Path::new(&dir);
    let stage = std::env::var("SQUAD_CRASH_STAGE").unwrap();
    let (store, mut router) = fixture(&dir.join("room.db"));
    router
        .process(message("@alice interrupted answer", EventId::new()), None)
        .unwrap();
    let id = store
        .call(|db| {
            Ok(db
                .query_row("SELECT work_id FROM work LIMIT 1", [], |r| {
                    r.get::<_, String>(0)
                })?
                .parse::<WorkId>()
                .unwrap())
        })
        .unwrap();
    if stage == "before_claim" {
        pause(dir);
    }
    let owner = ExecutorKey::Member(nick("alice"));
    let request = Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
        work_id: id,
    }));
    let RequestResult::Internal(InternalResult::Claimed(claim)) =
        router.process(request, Some(owner.clone())).unwrap().result
    else {
        panic!("claim")
    };
    if stage == "after_claim" {
        pause(dir);
    }
    let request = Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
        work_id: id,
        attempt: claim.work.attempt,
        fence: claim.fence,
        input_tokens: Some(1),
    }));
    let RequestResult::Internal(InternalResult::Started(grant)) =
        router.process(request, Some(owner.clone())).unwrap().result
    else {
        panic!("start")
    };
    if stage == "after_start" {
        pause(dir);
    }
    call_provider(&std::env::var("SQUAD_CRASH_PROVIDER").unwrap(), || {
        if stage == "provider_accepted" {
            pause(dir);
        }
    });
    if stage == "provider_finished" {
        pause(dir);
    }
    let outcome = router.process(result_request(&grant), Some(owner)).unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{outcome:?}"
    );
    pause(dir);
}
fn hardkill_boundary(stage: &str) {
    {
        let dir = tempfile::tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let requests = Arc::new(AtomicUsize::new(0));
        let count = requests.clone();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = stop.clone();
        let server = std::thread::spawn(move || {
            while !stopped.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let mut request = [0; 1024];
                        let _ = stream.read(&mut request);
                        count.fetch_add(1, Ordering::SeqCst);
                        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 14\r\nConnection: close\r\n\r\naccepted final");
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(2))
                    }
                    Err(e) => panic!("{e}"),
                }
            }
        });
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "crash_worker", "--nocapture"])
            .env("SQUAD_CRASH_DIR", dir.path())
            .env("SQUAD_CRASH_STAGE", stage)
            .env("SQUAD_CRASH_PROVIDER", &address)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        while !dir.path().join("checkpoint").exists() {
            if let Some(exit) = child.try_wait().unwrap() {
                panic!("child {stage} exited {exit}");
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("child {stage} checkpoint timeout");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let store = Store::open(dir.path().join("room.db")).unwrap();
        let report = squad_core::router::recovery::recover_on_open(&store).unwrap();
        let unstarted = matches!(stage, "before_claim" | "after_claim");
        let committed = stage == "local_result_committed";
        // A real scheduler would send any recovered eligible work. Count that
        // second HTTP request independently of accepted local result rows.
        if !unstarted && !committed && !report.eligible.is_empty() {
            call_provider(&address, || {});
        }
        let state = store
            .call(|db| {
                Ok((
                    db.query_row("SELECT status FROM work LIMIT 1", [], |r| {
                        r.get::<_, String>(0)
                    })?,
                    db.query_row(
                        "SELECT COUNT(*) FROM events WHERE kind='message.final'",
                        [],
                        |r| r.get::<_, i64>(0),
                    )?,
                ))
            })
            .unwrap();
        stop.store(true, Ordering::SeqCst);
        server.join().unwrap();
        if unstarted {
            assert_eq!(report.eligible.len(), 1, "{stage}");
            assert_eq!(
                report.eligible[0].attempt, 0,
                "{stage}: unused ordinal returned"
            );
            let work_id = report.eligible[0].work_id;
            store
                .call(move |db| {
                    let grant = squad_store::leases::claim(
                        db,
                        work_id,
                        &ExecutorKey::Member(nick("alice")),
                        chrono::Utc::now(),
                        None,
                    )?
                    .unwrap();
                    assert_eq!(grant.work.attempt, 1);
                    Ok(())
                })
                .unwrap();
            assert_eq!(requests.load(Ordering::SeqCst), 0, "{stage}");
            return;
        }
        assert!(
            report.eligible.is_empty(),
            "{stage}: started unknown work must not become schedulable; HTTP requests={}, local accepted={}",
            requests.load(Ordering::SeqCst),
            state.1
        );
        assert_eq!(
            requests.load(Ordering::SeqCst),
            usize::from(stage != "after_start"),
            "{stage}"
        );
        assert_eq!(
            state.0,
            if committed { "completed" } else { "failed" },
            "{stage}"
        );
        assert_eq!(
            state.1,
            i64::from(committed),
            "{stage}: accepted local results"
        );
        if !committed {
            store.call(|db| {
                let unknown: bool = db.query_row("SELECT json_extract(scheduling_meta,'$.resultUnknown')=1 FROM work LIMIT 1",[],|r|r.get(0))?;
                assert!(unknown);
                let ledger=squad_store::accounting::daily(db,&chrono::Local::now().format("%Y-%m-%d").to_string())?;
                assert_eq!(ledger.unknown_calls,1);
                assert!(ledger.reserved_micros>0,"unresolved started charge remains held");
                let attempts:i64=db.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get(0))?;assert_eq!(attempts,1);
                let error:String=db.query_row("SELECT error_json FROM work LIMIT 1",[],|r|r.get(0))?;
                let error:ErrorPayload=serde_json::from_str(&error)?;
                let recovery=error.recovery.expect("labelled recovery");
                assert!(recovery.options.iter().any(|o|o.selected&&o.label.contains("recommended")));
                assert!(recovery.options.iter().any(|o|o.action==RecoveryAction::Cancel));
                assert!(recovery.options.iter().any(|option|option.action==RecoveryAction::Submit && option.draft.as_deref()==Some("/stop") && option.label=="Stop this saved run; keep answers and charges"));
                assert!(error.text.as_str().contains("Waiting can resolve billing; it cannot retrieve the lost answer"));
                Ok(())
            }).unwrap();
        }
    }
}

macro_rules! boundary_test {
    ($name:ident, $stage:literal) => {
        #[test]
        fn $name() {
            hardkill_boundary($stage);
        }
    };
}
boundary_test!(hardkill_before_claim_rearms_unused_work, "before_claim");
boundary_test!(hardkill_after_claim_returns_unused_ordinal, "after_claim");
boundary_test!(hardkill_after_start_keeps_unknown_result, "after_start");
boundary_test!(
    hardkill_provider_accepted_never_resubmits,
    "provider_accepted"
);
boundary_test!(
    hardkill_provider_finished_before_local_commit_never_resubmits,
    "provider_finished"
);
boundary_test!(
    hardkill_after_local_commit_keeps_accepted_result,
    "local_result_committed"
);

#[test]
fn watchdog_lost_started_owner_is_unknown_without_requeue_or_peer_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    let (store, mut router) = fixture(&dir.path().join("room.db"));
    router
        .process(message("@all watchdog uncertainty", EventId::new()), None)
        .unwrap();
    let ids = store
        .call(|db| {
            let mut q = db.prepare("SELECT work_id FROM work ORDER BY target")?;
            Ok(q.query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .map(|s| s.parse::<WorkId>().unwrap())
                .collect::<Vec<_>>())
        })
        .unwrap();
    assert_eq!(ids.len(), 2);
    let mut grants = Vec::new();
    for (id, name) in ids.iter().zip(["alice", "bob"]) {
        let owner = ExecutorKey::Member(nick(name));
        let RequestResult::Internal(InternalResult::Claimed(claim)) = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                    work_id: *id,
                })),
                Some(owner.clone()),
            )
            .unwrap()
            .result
        else {
            panic!("claim")
        };
        let RequestResult::Internal(InternalResult::Started(grant)) = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
                    work_id: *id,
                    attempt: claim.work.attempt,
                    fence: claim.fence,
                    input_tokens: Some(1),
                })),
                Some(owner),
            )
            .unwrap()
            .result
        else {
            panic!("start")
        };
        grants.push(grant);
    }
    let lost = grants[0].clone();
    let peer = grants[1].clone();
    store
        .call(move |db| {
            db.execute(
                "UPDATE work SET lease_until=? WHERE work_id=?",
                rusqlite::params![
                    (chrono::Utc::now() - chrono::Duration::seconds(1)).to_rfc3339(),
                    lost.work.work_id.to_string()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    squad_core::orchestrator::watchdog::sweep(&mut router, chrono::Utc::now()).unwrap();
    store
        .call(move |db| {
            let failed = squad_store::work::record(db, ids[0])?.unwrap();
            assert_eq!(failed.status, WorkStatus::Failed);
            assert_eq!(failed.attempt, 1);
            assert!(
                squad_store::leases::claim(
                    db,
                    ids[0],
                    &ExecutorKey::Member(nick("alice")),
                    chrono::Utc::now(),
                    None
                )?
                .is_none()
            );
            let alive = squad_store::work::record(db, peer.work.work_id)?.unwrap();
            assert_eq!(alive.status, WorkStatus::Running);

            assert!(
                squad_store::work::check_fence(
                    db,
                    peer.work.work_id,
                    &peer.owner,
                    peer.work.attempt,
                    peer.fence,
                    peer.epoch,
                    chrono::Utc::now()
                )
                .is_ok()
            );
            Ok(())
        })
        .unwrap();
}

mod support;
async fn tournament() -> (support::Fixture, Router, Vec<(Work, ExecutorKey)>) {
    let f = support::Fixture::new(3, 20_000_000).await;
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
async fn unknown_judge_result_recovery_never_replays_accepted_entrants_or_judge() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works {
        let grant = start(&mut router, work, owner);
        let Target::Member(entrant) = &work.target else {
            panic!("entrant")
        };
        let result = executor(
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
                    entrant: entrant.clone(),
                    outcome: DebateTurnOutcome::Completed {
                        content: "Supported design with concrete engineering tradeoffs".into(),
                        model: grant.binding.model.clone(),
                        finish_reason: FinishReason::Stop,
                        usage: None,
                    },
                }),
            },
        );
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
    }
    router.drive_contests().unwrap();
    let (judge, owner) = f
        .store
        .call(|db| {
            let raw: String = db.query_row(
                "SELECT work_id FROM work WHERE kind='judge.tournament' AND status='queued'",
                [],
                |r| r.get(0),
            )?;
            let work = squad_store::work::template(db, raw.parse().unwrap())?
                .unwrap()
                .0;
            let owner = ExecutorKey::Case(work.case_id.unwrap());
            Ok((work, owner))
        })
        .unwrap();
    let grant = start(&mut router, &judge, &owner);
    let contest = judge.contest_id.unwrap();
    let before = f
        .store
        .call(|db| {
            Ok((
                db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
            ))
        })
        .unwrap();
    squad_core::router::recovery::recover_on_open(&f.store).unwrap();
    router.drive_contests().unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            let state = squad_store::tournaments::state(db, contest)?;
            assert_eq!(state.state, TournamentStatus::Failed);
            assert_eq!(
                state.replay, 0,
                "unknown judge must not activate invalid-ballot replay"
            );
            assert!(state.terminal_reason.unwrap().contains("RESULT_UNKNOWN"));
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                before.0
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                before.1
            );
            assert!(
                squad_store::leases::claim(
                    db,
                    grant.work.work_id,
                    &grant.owner,
                    chrono::Utc::now(),
                    None
                )?
                .is_none()
            );
            let entries = squad_store::tournaments::entries(db, contest, 1, 0)?;
            assert_eq!(entries.len(), 3);
            assert!(
                entries
                    .iter()
                    .all(|e| matches!(e.1.outcome, DebateTurnOutcome::Completed { .. }))
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn non_tournament_unknown_marker_denies_new_claim_and_start_keeps_started_peer_valid() {
    let dir = tempfile::tempdir().unwrap();
    let (store, mut router) = fixture(&dir.path().join("room.db"));
    router
        .process(message("@all paused contest", EventId::new()), None)
        .unwrap();
    let ids = store
        .call(|db| {
            let mut q = db.prepare("SELECT work_id FROM work ORDER BY target")?;
            Ok(q.query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .map(|id| id.parse::<WorkId>().unwrap())
                .collect::<Vec<_>>())
        })
        .unwrap();
    let mut claims = Vec::new();
    for (id, name) in ids.iter().zip(["alice", "bob"]) {
        let owner = ExecutorKey::Member(nick(name));
        let RequestResult::Internal(InternalResult::Claimed(grant)) = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                    work_id: *id,
                })),
                Some(owner),
            )
            .unwrap()
            .result
        else {
            panic!("claim")
        };
        claims.push(grant);
    }
    let peer = claims[0].clone();
    let waiting = claims[1].clone();
    assert!(matches!(
        router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
                    work_id: peer.work.work_id,
                    attempt: peer.work.attempt,
                    fence: peer.fence,
                    input_tokens: Some(1)
                })),
                Some(peer.owner.clone())
            )
            .unwrap()
            .result,
        RequestResult::Internal(InternalResult::Started(_))
    ));
    let contest = ContestId::new();
    let waiting_id = waiting.work.work_id;
    let peer_id = peer.work.work_id;
    store.call(move |db| {
        db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'forge',1,1,'{}',1)",[contest.to_string()])?;
        for id in [waiting_id,peer_id] {db.execute("UPDATE work SET contest_id=? WHERE work_id=?",rusqlite::params![contest.to_string(),id.to_string()])?;}
        let mut failure=squad_core::router::error(ErrorCode::PROVIDER_ERROR,"Started result unknown; new calls paused");failure.contest_id=Some(contest);
        db.execute("INSERT INTO contest_private_maps VALUES (?,'resultUnknown',?)",rusqlite::params![contest.to_string(),serde_json::json!({"error":failure}).to_string()])?;
        Ok(())
    }).unwrap();
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::StartAttempt {
                work_id: waiting.work.work_id,
                attempt: waiting.work.attempt,
                fence: waiting.fence,
                input_tokens: Some(1),
            })),
            Some(waiting.owner.clone()),
        )
        .unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Rejected { .. }),
        "{outcome:?}"
    );
    let RequestResult::Rejected { error, .. } = &outcome.result else {
        unreachable!()
    };
    assert_eq!(
        error.work_id,
        Some(waiting_id),
        "a blocked new request must not borrow the previous unknown request's identity"
    );
    assert!(
        error.text.as_str().contains("earlier request")
            && error.text.as_str().contains("not been sent"),
        "{error:?}"
    );
    store.call(move |db| {
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,1,"no new provider admission");
        assert!(squad_store::work::check_fence(db,peer.work.work_id,&peer.owner,peer.work.attempt,peer.fence,peer.epoch,chrono::Utc::now()).is_ok());
        // A separate queued wakeup must also be denied before it consumes an ordinal.
        db.execute("UPDATE work SET status='queued',attempt=0,lease_owner=NULL,lease_until=NULL WHERE work_id=?",[waiting_id.to_string()])?;
        Ok(())
    }).unwrap();
    let outcome = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Claim {
                work_id: waiting.work.work_id,
            })),
            Some(waiting.owner),
        )
        .unwrap();
    assert!(
        !matches!(
            outcome.result,
            RequestResult::Internal(InternalResult::Claimed(_))
        ),
        "{outcome:?}"
    );
}

#[test]
fn committed_next_ordinal_repair_is_known_but_current_ordinal_is_only_input() {
    for lost_repair in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (store, mut router) = fixture(&dir.path().join("room.db"));
        router
            .process(
                message("@alice private repair evidence", EventId::new()),
                None,
            )
            .unwrap();
        let id = store
            .call(|db| {
                Ok(db
                    .query_row("SELECT work_id FROM work LIMIT 1", [], |r| {
                        r.get::<_, String>(0)
                    })?
                    .parse::<WorkId>()
                    .unwrap())
            })
            .unwrap();
        store.call(move |db| {
            let owner=ExecutorKey::Member(nick("alice"));let now=chrono::Utc::now();let day=chrono::Local::now().format("%Y-%m-%d").to_string();
            let first=squad_store::leases::claim(db,id,&owner,now,None)?.unwrap();
            squad_store::accounting::start(db,&first,now,&day,20_000_000)?;
            // Production stores the rejected CURRENT result at the NEXT ordinal.
            db.execute("INSERT INTO mode_repairs VALUES (?,2,'rejected first result','[\"schema failure\"]')",[id.to_string()])?;
            if lost_repair {
                db.execute("UPDATE work SET status='queued' WHERE work_id=?",[id.to_string()])?;
                let repair=squad_store::leases::claim(db,id,&owner,now,None)?.unwrap();assert_eq!(repair.work.attempt,2);
                squad_store::accounting::start(db,&repair,now,&day,20_000_000)?;
            }
            squad_store::leases::recover(db,true,now)?;
            let record=squad_store::work::record(db,id)?.unwrap();
            assert_eq!(record.status,if lost_repair {WorkStatus::Failed}else{WorkStatus::Queued});
            let unknown:bool=db.query_row("SELECT COALESCE(json_extract(scheduling_meta,'$.resultUnknown'),0)=1 FROM work WHERE work_id=?",[id.to_string()],|r|r.get(0))?;
            assert_eq!(unknown,lost_repair,"a prior rejected output must not stand in for a lost repair result");
            Ok(())
        }).unwrap();
    }
}
