//! Clock-driven entry budget, forfeit, lease and recovery contracts.
mod support;
#[path = "support/tournament_review.rs"]
mod tournament_review;
use squad_agents::worker::{self, ExecutionFuture, WorkExecutor};
use squad_core::{bus::InProcessBus, router::Router, runtime::contexts::agent_context};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use support::*;
use tokio_util::sync::CancellationToken;

async fn tournament() -> (Fixture, Router, Vec<(Work, ExecutorKey)>) {
    tournament_with_prices(false).await
}
async fn tournament_with_prices(priced: bool) -> (Fixture, Router, Vec<(Work, ExecutorKey)>) {
    let f = Fixture::new(3, 20_000_000).await;
    f.store
        .call(move |db| {
            db.execute("UPDATE catalog SET context_length=1000000", [])?;
            if priced {
                // Freeze positive fixture prices before admission, so the
                // unresolved-charge control represents a paid request.
                db.execute(r#"UPDATE catalog SET pricing_json='{"prompt":"0.000001","completion":"0.000002"}'"#, [])?;
            }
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
    if priced {
        router = router.with_confirmation_threshold(0.0).unwrap();
    }
    let meta = parser::SubmissionMeta::default();
    let context = parser::ParseContext {
        roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
        ..Default::default()
    };
    let input = parse("@all $tournament Design a bridge @judge", &meta, &context).unwrap();
    let out = router
        .process(
            Request::from_parsed(EventId::new(), input, &meta, false).unwrap(),
            None,
        )
        .unwrap();
    let out = if priced {
        let work_rows = f
            .store
            .call(|db| Ok(db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get(0))?))
            .unwrap();
        let confirm = tournament_review::exact_confirmation(
            out.result,
            0.0,
            work_rows,
            f.fake.captured_bodies().await.len(),
        );
        router.process(confirm, None).unwrap()
    } else {
        out
    };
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
async fn router_deadlines_scale_and_timeout_forfeits_explain_the_budget() {
    let (f, mut router, works) = tournament().await;
    for ((work, owner), (tokens, seconds)) in
        works.iter().zip([(2048, 300), (6144, 450), (8192, 600)])
    {
        let id = work.work_id;
        f.store.call(move |db| { db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.work.maxOutputTokens',?) WHERE work_id=?", rusqlite::params![tokens, id.to_string()])?; Ok(()) }).unwrap();
        let before = chrono::Utc::now();
        let grant = start(&mut router, work, owner);
        let deadline = grant.deadline.unwrap();
        assert!((deadline - before).num_milliseconds() >= seconds * 1000);
        assert!(deadline <= chrono::Utc::now() + chrono::Duration::seconds(seconds));
        let clock_start = tokio::time::Instant::now();
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(seconds as u64 + 1)).await;
        let now = before + chrono::Duration::from_std(clock_start.elapsed()).unwrap();
        let work = grant.work.clone();
        let outcome = f
            .store
            .call(move |db| squad_core::router::tournaments::entry_forfeit(db, &work, now))
            .unwrap();
        let DebateTurnOutcome::Forfeit { text, reason_code } = outcome else {
            panic!("forfeit")
        };
        assert_eq!(reason_code, ForfeitReason::Timeout);
        assert!(text.as_str().contains("ran out of time after"), "{text}");
        assert!(!text.as_str().contains("PROVIDER_TIMEOUT"));
        if tokens == 8192 {
            assert!(text.as_str().contains("10 minutes"), "{text}");
        }
        tokio::time::resume();
    }
}
struct HeldCall {
    started: AtomicUsize,
}
impl WorkExecutor for HeldCall {
    fn execute<'a>(
        &'a self,
        _: &'a AgentContext,
        _: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            self.started.fetch_add(1, Ordering::SeqCst);
            cancel.cancelled().await;
            Err(ReaderError::StaleWork)
        })
    }
}
struct UnusedRenderer;
impl PromptRenderer for UnusedRenderer {
    fn render(&self, _: &PromptRef, _: &BTreeMap<String, String>) -> Result<String, ReaderError> {
        unreachable!("held call does not render")
    }
}
async fn spin_until(mut check: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !check() {
        assert!(
            std::time::Instant::now() < deadline,
            "router did not respond"
        );
        tokio::task::yield_now().await;
    }
}
#[tokio::test]
async fn worker_renews_the_same_tournament_lease_beyond_five_minutes() {
    let (f, router, works) = tournament().await;
    let bus = InProcessBus::start(router).unwrap();
    let mut feed = bus.subscribe();
    let (work, owner) = &works[0];
    let id = work.work_id;
    let cancel = CancellationToken::new();
    let context = agent_context(
        f.store.clone(),
        &bus,
        owner.clone(),
        1,
        Arc::new(UnusedRenderer),
        cancel.clone(),
    );
    let held = Arc::new(HeldCall {
        started: AtomicUsize::new(0),
    });
    let task = worker::spawn(context, held.clone());
    spin_until(|| held.started.load(Ordering::SeqCst) == 1).await;
    let lease = || {
        f.store
            .call(move |db| {
                Ok(db.query_row(
                    "SELECT lease_until FROM work WHERE work_id=?",
                    [id.to_string()],
                    |r| r.get::<_, String>(0),
                )?)
            })
            .unwrap()
    };
    let mut previous = lease();
    let initial_deadline = f
        .store
        .call(move |db| squad_store::work::record(db, id))
        .unwrap()
        .unwrap()
        .deadline;
    tokio::time::pause();
    let mut heartbeats = 0;
    for tick in 0..29 {
        tokio::time::advance(Duration::from_secs(20)).await;
        spin_until(|| {
            while let Ok(item) = feed.try_recv() {
                if let FeedItem::Presence(event) = item
                    && let EnvelopePayload::Presence(presence) = event.content
                    && presence.work_id == Some(id)
                    && presence.status == PresenceStatus::Thinking
                {
                    heartbeats += 1;
                }
            }
            lease() != previous && heartbeats >= tick + 2
        })
        .await;
        previous = lease();
        let record = f
            .store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap();
        assert_eq!(record.status, WorkStatus::Running);
        assert_eq!(record.attempt, 1);
        assert_eq!(record.deadline, initial_deadline);
        let recovered = f
            .store
            .call(|db| {
                let tx = db.transaction()?;
                let recovered = squad_store::leases::recover(&tx, false, chrono::Utc::now())?;
                tx.commit()?;
                Ok(recovered)
            })
            .unwrap();
        assert!(recovered.is_empty(), "healthy lease was recovered");
    }
    assert_eq!(held.started.load(Ordering::SeqCst), 1);
    cancel.cancel();
    task.await.unwrap().unwrap();
    tokio::time::resume();
}

#[tokio::test]
async fn cooldown_credit_is_durable_idempotent_bounded_and_fenced() {
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let original = grant.deadline.unwrap();
    let clock = tokio::time::Instant::now();
    tokio::time::pause();
    for (advance, expected) in [(60, 60), (0, 60), (70, 130), (90, 180)] {
        tokio::time::advance(Duration::from_secs(advance)).await;
        let result = executor(
            &mut router,
            owner.clone(),
            ExecutorRequest::CreditRateLimitWait {
                work_id: work.work_id,
                attempt: 1,
                fence: grant.fence,
                epoch: grant.epoch,
                waited_ms: clock.elapsed().as_millis() as u64,
            },
        );
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        let id = work.work_id;
        let record = f
            .store
            .call(move |db| squad_store::work::record(db, id))
            .unwrap()
            .unwrap();
        assert_eq!(
            record.deadline.unwrap() - original,
            chrono::Duration::seconds(expected)
        );
    }
    let stale = executor(
        &mut router,
        owner.clone(),
        ExecutorRequest::CreditRateLimitWait {
            work_id: work.work_id,
            attempt: 1,
            fence: grant.fence + 1,
            epoch: grant.epoch,
            waited_ms: 180_000,
        },
    );
    assert!(
        matches!(stale, RequestResult::Rejected { error, .. } if error.code == ErrorCode::STALE_WORK_ATTEMPT)
    );
    let id = work.work_id;
    let attempts: i64 = f
        .store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                [id.to_string()],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(attempts, 1, "waits do not create provider attempts");
    let result = executor(
        &mut router,
        owner.clone(),
        ExecutorRequest::Account {
            fence: grant.fence,
            epoch: grant.epoch,
            record: {
                let mut record = account(&grant, Some(0.0));
                // Credit the actual committed oversized first output, not a
                // billing snapshot, before authorizing its bounded repair.
                record.provider_metadata.insert("providerResult".into(),serde_json::json!({
                    "content":"Completed oversized response. ".repeat(8192),"finishReason":"stop"
                }));
                record
            },
        },
    );
    assert!(matches!(result, RequestResult::Accepted { .. }));
    let RequestResult::Internal(InternalResult::Started(reminder)) = executor(
        &mut router,
        owner.clone(),
        ExecutorRequest::StartAttempt {
            work_id: work.work_id,
            attempt: 2,
            fence: grant.fence,
            input_tokens: Some(100),
        },
    ) else {
        panic!("reminder start")
    };
    for waited_ms in [30_000, 10_000, 30_000] {
        assert!(matches!(
            executor(
                &mut router,
                owner.clone(),
                ExecutorRequest::CreditRateLimitWait {
                    work_id: work.work_id,
                    attempt: 2,
                    fence: grant.fence,
                    epoch: grant.epoch,
                    waited_ms,
                }
            ),
            RequestResult::Accepted { .. }
        ));
    }
    let id = work.work_id;
    let deadline = f
        .store
        .call(move |db| {
            Ok(squad_store::work::record(db, id)?
                .unwrap()
                .deadline
                .unwrap())
        })
        .unwrap();
    assert_eq!(
        deadline - reminder.deadline.unwrap(),
        chrono::Duration::seconds(30)
    );
    tokio::time::resume();
}

#[tokio::test]
async fn early_provider_timeout_keeps_its_cause_unknown_without_automatic_retry() {
    let (f, mut router, works) = tournament_with_prices(true).await;
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let cause = format!("{} produced no output for 90 seconds.", work.target);
    let mut failure = squad_core::router::error(ErrorCode::PROVIDER_TIMEOUT, &cause);
    failure.retryable = true;
    failure.work_id = Some(work.work_id);
    failure.contest_id = work.contest_id;
    failure.provider_message = Some("produced no output for 90 seconds".into());
    let result = router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Failed {
                work_id: work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                repair: None,
                error: failure,
            })),
            Some(owner.clone()),
        )
        .unwrap();
    assert!(!result.events.iter().any(|e|matches!(&e.content,EnvelopePayload::SystemNotice(n) if n.code.as_str()=="PROVIDER_RETRY")),"unknown timeouts never buy an automatic second call");
    let id = work.work_id;
    let error = f
        .store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [id.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                1
            );
            let (status, raw): (String, String) = db.query_row(
                "SELECT status,error_json FROM work WHERE work_id=?",
                [id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!(status, "failed");
            Ok(serde_json::from_str::<ErrorPayload>(&raw)?)
        })
        .unwrap();
    // A lost provider result retains the exact attempt's positive charge hold.
    let held = || {
        f.store
            .call(move |db| {
                Ok(db.query_row(
            "SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=1 AND unresolved=1",
            [id.to_string()], |r| r.get::<_, i64>(0),
        )?)
            })
            .unwrap()
    };
    let held_before_stop = held();
    assert!(
        held_before_stop > 0,
        "unknown provider outcome must retain a positive reservation for {id}"
    );
    assert_eq!(error.code, ErrorCode::PROVIDER_TIMEOUT);
    assert!(error.text.as_str().starts_with(&cause));
    assert!(
        !error.text.as_str().contains("10 minutes"),
        "retain the real early timeout, not the tournament budget"
    );
    assert!(!error.retryable);
    let recovery = error.recovery.expect("labelled recovery");
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert!(recovery.options.iter().any(|o| o.selected
        && o.action == RecoveryAction::Cancel
        && o.label.contains("recommended")));
    assert!(
        recovery
            .options
            .iter()
            .any(|o| o.action == RecoveryAction::Submit && o.draft.as_deref() == Some("/stop"))
    );
    assert!(matches!(
        router
            .process(
                Request::Stop {
                    request_id: EventId::new(),
                    target: None
                },
                None
            )
            .unwrap()
            .result,
        RequestResult::Accepted { .. }
    ));
    assert_eq!(
        held(),
        held_before_stop,
        "Stop must preserve the exact unresolved attempt hold"
    );
    f.store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                    [id.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                1
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn exhausted_entrant_is_published_before_siblings_finish_and_only_once() {
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    let sibling = start(&mut router, &works[1].0, &works[1].1);
    for attempt in 1..=2 {
        let grant = start(&mut router, work, owner);
        let error: ErrorPayload = serde_json::from_value(serde_json::json!({
            "code":"PROVIDER_ERROR","text":"PROVIDER_ERROR (HTTP 429): Provider returned error; retry-after: 43.632 seconds; rate-limit retries exhausted: 3",
            "retryable":true,"workId":work.work_id,"contestId":work.contest_id,
            "relatedEventId":work.trigger_event_id,"providerStatus":429,
            "providerMessage":"Provider returned error; retry-after: 43.632 seconds; rate-limit retries exhausted: 3"
        })).unwrap();
        let out = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Failed {
                    work_id: work.work_id,
                    attempt,
                    fence: grant.fence,
                    epoch: grant.epoch,
                    error,
                    repair: None,
                })),
                Some(owner.clone()),
            )
            .unwrap();
        let entries: Vec<_> = out
            .events
            .iter()
            .filter_map(|e| {
                if let EnvelopePayload::TournamentEntry(entry) = &e.content {
                    Some(entry)
                } else {
                    None
                }
            })
            .collect();
        if attempt == 1 {
            assert!(entries.is_empty(), "retry is still available");
        } else {
            assert_eq!(entries.len(), 1);
            let DebateTurnOutcome::Forfeit { text, .. } = &entries[0].outcome else {
                panic!("forfeit")
            };
            assert!(
                text.as_str().contains("provider was rate limiting it"),
                "{text}"
            );
            assert!(
                text.as_str().contains("3 retries did not get through"),
                "{text}"
            );
            assert!(!text.as_str().contains("PROVIDER_ERROR") && !text.as_str().contains("43.632"));
        }
    }
    let contest = work.contest_id.unwrap();
    let sibling_id = sibling.work.work_id;
    f.store
        .call(move |db| {
            let entries = squad_store::tournaments::entries(db, contest, 1, 0)?;
            assert_eq!(entries.len(), 1);
            let status: String = db.query_row(
                "SELECT status FROM work WHERE work_id=?",
                [sibling_id.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(status, "running");
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Answering
            );
            let raw: String = db.query_row(
                "SELECT error_json FROM work WHERE work_id=?",
                [entries[0].1.generation.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert!(raw.contains("PROVIDER_ERROR") && raw.contains("43.632"));
            Ok(())
        })
        .unwrap();
    let saved =
        squad_core::export::export(&f.store, ExportScope::Tournament, Some(contest)).unwrap();
    assert!(
        saved.contains("Call failure details")
            && saved.contains("rate limiting")
            && saved.contains("Cost unknown:")
            && !saved.contains("43.632")
    );
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::entries(db, contest, 1, 0)?.len(),
                1
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn rejected_entrant_is_published_immediately_with_provider_reason_and_no_retry() {
    for status in [400, 404, 413, 422] {
        let (f, mut router, works) = tournament().await;
        let (work, owner) = &works[0];
        let sibling = start(&mut router, &works[1].0, &works[1].1);
        let grant = start(&mut router, work, owner);
        let error = serde_json::from_value(serde_json::json!({
            "code":"PROVIDER_ERROR",
            "text":"member0's provider rejected the request: unsupported message role",
            "retryable":true,"workId":work.work_id,"contestId":work.contest_id,
            "relatedEventId":work.trigger_event_id,"providerStatus":status,
            "providerMessage":"{\"error\":\"unsupported message role\",\"provider_name\":\"fixture\"}"
        })).unwrap();
        let out = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Failed {
                    work_id: work.work_id,
                    attempt: 1,
                    fence: grant.fence,
                    epoch: grant.epoch,
                    error,
                    repair: None,
                })),
                Some(owner.clone()),
            )
            .unwrap();
        let entries: Vec<_> = out
            .events
            .iter()
            .filter_map(|e| {
                if let EnvelopePayload::TournamentEntry(entry) = &e.content {
                    Some(entry)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            entries.len(),
            1,
            "HTTP {status}: terminal failure must publish immediately"
        );
        let DebateTurnOutcome::Forfeit { text, .. } = &entries[0].outcome else {
            panic!("forfeit")
        };
        assert!(text.as_str().contains("is out of this round"), "{text}");
        let cause = match status {
            404 => "could not find the model",
            _ => "rejected the request",
        };
        assert!(text.as_str().contains(cause), "{text}");
        assert!(
            !text.as_str().contains("unsupported message role"),
            "{text}"
        );
        assert!(!text.as_str().contains("PROVIDER_ERROR"), "{text}");
        let contest = work.contest_id.unwrap();
        let work_id = work.work_id;
        let sibling_id = sibling.work.work_id;
        router.drive_contests().unwrap();
        f.store
            .call(move |db| {
                assert_eq!(
                    squad_store::tournaments::entries(db, contest, 1, 0)?.len(),
                    1
                );
                let (state, attempt, raw): (String, u32, String) = db.query_row(
                    "SELECT status,attempt,error_json FROM work WHERE work_id=?",
                    [work_id.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?;
                assert_eq!(state, "failed");
                assert_eq!(attempt, 1);
                let failure: ErrorPayload = serde_json::from_str(&raw)?;
                assert!(!failure.retryable);
                assert_eq!(failure.provider_status, Some(status));
                assert!(failure.provider_message.unwrap().contains("provider_name"));
                let sibling_state: String = db.query_row(
                    "SELECT status FROM work WHERE work_id=?",
                    [sibling_id.to_string()],
                    |r| r.get(0),
                )?;
                assert_eq!(sibling_state, "running");
                Ok(())
            })
            .unwrap();
        let saved =
            squad_core::export::export(&f.store, ExportScope::Tournament, Some(contest)).unwrap();
        assert!(saved.contains(&format!("HTTP {status}")));
        assert!(!saved.contains("unsupported message role") && !saved.contains("provider_name"));
        let report = squad_core::export::result::render(
            &saved,
            ContestKind::Tournament,
            &squad_core::export::result::ResultMeta::default(),
        );
        let plain = report.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            plain.contains(&format!("HTTP {status}")) && plain.contains("Call failure details"),
            "{report}"
        );
        assert!(plain.contains("that reply did not contribute to the result"));
        assert!(!report.contains("{\"error\":"));
    }
}

#[tokio::test]
async fn spending_stop_does_not_claim_the_tournament_continues() {
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    for attempt in 1..=2 {
        let grant = start(&mut router, work, owner);
        // These are authoritative fixture receipts: first a completed HTTP
        // rejection, then a local cap refusal that never sent its second call.
        // Neither is a lost provider result, so this test can reach its cap path.
        let mut record = account(&grant, Some(0.0));
        record.outcome = UsageOutcome::Failed;
        record.usage = Some(Usage {
            input_tokens: 0,
            output_tokens: 0,
            cost_usd: Some(0.0),
        });
        if attempt == 1 {
            record.provider_metadata.insert("providerTerminalResponse".into(),serde_json::json!({"error":"Definitive fixture HTTP 500 rejection","status":500,"kind":"server"}));
        } else {
            record
                .provider_metadata
                .insert("knownUnsent".into(), serde_json::json!(true));
        }
        assert!(matches!(
            executor(
                &mut router,
                owner.clone(),
                ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record
                }
            ),
            RequestResult::Accepted { .. }
        ));
        let code = if attempt == 1 {
            "PROVIDER_ERROR"
        } else {
            "DAILY_MAX_REACHED"
        };
        let error = serde_json::from_value(serde_json::json!({
            "code":code,"text":"The daily spending limit was reached.","retryable":false,
            "workId":work.work_id,"contestId":work.contest_id,"relatedEventId":work.trigger_event_id
        }))
        .unwrap();
        let out = router
            .process(
                Request::Internal(InternalRequest::Executor(ExecutorRequest::Failed {
                    work_id: work.work_id,
                    attempt,
                    fence: grant.fence,
                    epoch: grant.epoch,
                    error,
                    repair: None,
                })),
                Some(owner.clone()),
            )
            .unwrap();
        assert!(
            !out.events
                .iter()
                .any(|e| matches!(e.content, EnvelopePayload::TournamentEntry(_)))
        );
    }
    let contest = work.contest_id.unwrap();
    let work_id = work.work_id;
    f.store
        .call(move |db| {
            assert!(squad_store::tournaments::entries(db, contest, 1, 0)?.is_empty());
            let (status, raw): (String, String) = db.query_row(
                "SELECT status,error_json FROM work WHERE work_id=?",
                [work_id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!(status, "failed");
            let error: ErrorPayload = serde_json::from_str(&raw)?;
            assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn contestant_declined_text_is_visible_only_in_its_own_forfeit_and_judge_repair_stays_private()
 {
    const DECLINED: &str = "CONTESTANT_DECLINED_VISIBLE_ONLY_29";
    const REJECTED: &str = "JUDGE_VALIDATION_REJECTED_PRIVATE_37";
    let (f, mut router, works) = tournament().await;
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let (judge_work, case) = f.standalone("private rejected judge fixture");
    f.store
        .call(move |db| {
            db.execute(
                "INSERT INTO judge_repairs VALUES (?,2,?,?,?)",
                rusqlite::params![
                    judge_work.to_string(),
                    case.to_string(),
                    REJECTED,
                    serde_json::json!([format!("{REJECTED}_METADATA")]).to_string()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    let mut record = account(&grant, Some(0.000001));
    record
        .provider_metadata
        .insert("modelDeclined".into(), serde_json::json!(true));
    record.provider_metadata.insert(
        "providerResult".into(),
        serde_json::json!({"content":DECLINED,"finishReason":"stop"}),
    );
    assert!(matches!(
        executor(
            &mut router,
            owner.clone(),
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record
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
                attempt: 1,
                fence: grant.fence,
                epoch: grant.epoch,
                output: EnvelopePayload::TournamentEntry(TournamentEntry {
                    generation: squad_agents::agents::identity(&grant),
                    contest_id: work.contest_id.unwrap(),
                    round: work.round.unwrap(),
                    replay: work.replay.unwrap(),
                    entrant: match &work.target {
                        Target::Member(nick) => nick.clone(),
                        _ => unreachable!(),
                    },
                    outcome: DebateTurnOutcome::Completed {
                        content: DECLINED.into(),
                        model: grant.binding.model.clone(),
                        finish_reason: FinishReason::Stop,
                        usage: None
                    },
                }),
            }
        ),
        RequestResult::Accepted { .. }
    ));
    let events = f
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))
        .unwrap();
    let mut own_forfeits = 0;
    for event in &events {
        let raw = serde_json::to_string(event).unwrap();
        assert!(
            !raw.contains(REJECTED),
            "private judge validation output escaped: {raw}"
        );
        if raw.contains(DECLINED) {
            let EnvelopePayload::TournamentEntry(entry) = &event.content else {
                panic!("declined response escaped its own entry: {raw}")
            };
            assert_eq!(entry.generation.work_id, work.work_id);
            let DebateTurnOutcome::Forfeit { text, .. } = &entry.outcome else {
                panic!("declined answer must be a forfeit")
            };
            assert!(
                text.as_str().contains("Original response:") && text.as_str().contains(DECLINED)
            );
            own_forfeits += 1;
        }
    }
    assert_eq!(own_forfeits, 1);
    let snapshot = f
        .store
        .call(|db| {
            squad_core::state::snapshot(
                db,
                &[],
                &BTreeMap::new(),
                &chrono::Local::now().format("%Y-%m-%d").to_string(),
                20_000_000,
            )
        })
        .unwrap();
    let public = serde_json::to_string(&snapshot).unwrap();
    assert!(!public.contains(REJECTED) && !public.contains(DECLINED));
    let exported =
        squad_core::export::export(&f.store, ExportScope::Tournament, work.contest_id).unwrap();
    assert!(!exported.contains(REJECTED));
    // Public exports may repeat the contestant's own visible Forfeit. They must
    // never expose the separate private judge response or validation metadata.
    let export_snapshot = squad_core::export::ExportSource::snapshot(&f.store).unwrap();
    assert!(!format!("{export_snapshot:?}").contains(REJECTED));
}

#[tokio::test]
async fn tournament_terminal_paths_release_prepared_cash_and_preserve_the_sending_wire() {
    use futures::StreamExt;
    use squad_agents::openrouter::{ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient};
    use squad_core::admission::*;
    use wiremock::{
        Mock, ResponseTemplate,
        matchers::{method, path},
    };

    for automatic in [true, false] {
        let (f, mut router, works) = tournament_with_prices(true).await;
        let contest = works[0].0.contest_id.unwrap();
        f.store
            .call(|db| {
                RunBudget::open(db, "native-room", None).unwrap();
                Ok(())
            })
            .unwrap();
        let (sending_work, owner) = &works[0];
        let grant = start(&mut router, sending_work, owner);
        let prepared = start(&mut router, &works[1].0, &works[1].1);
        let policy = AdmissionPolicy {
            daily_limit_micros: 20_000_000,
            confirmation_threshold_micros: 20_000_000,
            force_review: false,
        };
        let request = ChatRequest {
            model: grant.binding.model.as_str().to_owned(),
            messages: vec![ChatMessage {
                role: "user".into(),
                name: None,
                content: "One bounded test answer".into(),
            }],
            visible_ceiling: 16,
            published_output_limit: 65_536,
            supports_reasoning: true,
            supports_structured_output: true,
            reasoning_effort: grant.binding.effort,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::OrdinaryReply,
        };
        let send = f
            .store
            .call({
                let grant = grant.clone();
                let policy = policy.clone();
                move |db| {
                    let tx = db.transaction()?;
                    let mut run = RunBudget::open_in(&tx, "native-room", None).unwrap();
                    let decision =
                        decide_native_send_in(&tx, &mut run, &grant, request, &policy, None);
                    let NativeSendDecision::Run(send) = decision else {
                        panic!("send denied: {decision:?}")
                    };
                    tx.commit()?;
                    Ok(send)
                }
            })
            .unwrap();
        let start_id = send.start_id().to_owned();
        let wire = send.quote().upper_bound_micros() as i64;
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        let response = format!(
            "data: {}\n\ndata: [DONE]\n\n",
            serde_json::json!({"id":"terminal-wire","model":grant.binding.model,
                "choices":[{"index":0,"delta":{"content":"A completed physical reply."},"finish_reason":"stop"}],
                "usage":{"prompt_tokens":18,"completion_tokens":1,"cost":0.000011}})
        );
        Mock::given(method("POST"))
            .and(path("/api/v1/chat/completions"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "text/event-stream")
                    .set_delay(Duration::from_secs(2))
                    .set_body_string(response),
            )
            .with_priority(1)
            .mount(&f.fake.server)
            .await;
        let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
        let owner_handle = AdmissionOwner::new(f.store.clone(), policy);
        let stream = send.start_provider(&owner_handle, &client, CancellationToken::new());
        let finish = tokio::spawn(async move { stream.collect::<Vec<_>>().await });
        let expiry = tokio::time::Instant::now() + Duration::from_secs(1);
        while !f
            .fake
            .server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .any(|r| r.method == "POST")
        {
            assert!(
                tokio::time::Instant::now() < expiry,
                "physical request did not leave"
            );
            tokio::task::yield_now().await;
        }

        if automatic {
            let refused = works[2].0.work_id;
            f.store.call(move |db| {
                let error = squad_core::router::error(ErrorCode::DAILY_MAX_REACHED, "fixture exhausted the daily limit");
                db.execute("UPDATE work SET status='failed',runnable=0,error_json=? WHERE work_id=?",
                    rusqlite::params![serde_json::to_string(&error)?, refused.to_string()])?;
                db.execute("UPDATE work SET execution_deadline='2000-01-01T00:00:00Z' WHERE contest_id=? AND status='running'", [contest.to_string()])?;
                Ok(())
            }).unwrap();
            assert!(!router.drive_contests().unwrap().is_empty());
        } else {
            let result = router
                .process(
                    Request::ContestStop {
                        request_id: EventId::new(),
                        contest_id: contest,
                    },
                    None,
                )
                .unwrap();
            assert!(matches!(result.result, RequestResult::Accepted { .. }));
        }

        let snapshot = f.store.call({
            let start_id = start_id.clone();
            let day = day.clone();
            let prepared = prepared.work.work_id;
            move |db| {
                use rusqlite::OptionalExtension;
                assert_eq!(db.query_row("SELECT state FROM admission_starts WHERE start_id=?", [&start_id], |r| r.get::<_, String>(0))?, "sending");
                let status = db.query_row("SELECT status FROM work WHERE work_id=?", [prepared.to_string()], |r| r.get::<_, String>(0))?;
                let pool = db.query_row(
                    "SELECT r.amount_micros FROM reservations r JOIN contests c
                     ON c.contest_id=r.contest_id AND c.plan_id=r.plan_id WHERE c.contest_id=? AND r.work_id IS NULL",
                    [contest.to_string()], |r| r.get::<_, i64>(0),
                ).optional()?;
                Ok((status, pool, squad_store::accounting::daily(db, &day)?.reserved_micros))
            }
        }).unwrap();
        assert_eq!(
            snapshot,
            ("cancelled".into(), Some(0), wire),
            "automatic: {automatic}"
        );

        let events = finish.await.unwrap();
        assert!(
            events.iter().any(|event| matches!(
                event,
                squad_agents::openrouter::StreamEvent::Complete { .. }
            )),
            "{events:?}"
        );
        let now = chrono::Utc::now();
        let receipt = UsageRecord {
            work_id: grant.work.work_id,
            attempt: grant.work.attempt,
            target: grant.work.target.clone(),
            context_id: grant.work.context_id.clone(),
            provider_request_id: Some("terminal-wire".into()),
            response_model: None,
            model: grant.binding.model.clone(),
            started_at: now,
            ended_at: Some(now),
            outcome: UsageOutcome::Completed,
            usage: Some(Usage {
                input_tokens: 18,
                output_tokens: 1,
                cost_usd: Some(0.000011),
            }),
            estimated_cost_usd: None,
            provider_metadata: BTreeMap::from([(
                billing::NATIVE_SEND_START_ID_KEY.into(),
                serde_json::json!(start_id),
            )]),
            debate_id: None,
            case_id: None,
            contest_id: Some(contest),
            day: day.clone(),
        };
        for _ in 0..2 {
            squad_core::router::executor::account(
                &f.store,
                owner.clone(),
                grant.epoch,
                receipt.clone(),
                20_000_000,
            )
            .unwrap();
        }
        f.store
            .call(move |db| {
                let daily = squad_store::accounting::daily(db, &day)?;
                assert_eq!(
                    (
                        daily.spent_micros,
                        daily.reserved_micros,
                        daily.unknown_calls
                    ),
                    (11, 0, 0)
                );
                assert_eq!(
                    db.query_row(
                        "SELECT count(*) FROM reservations WHERE contest_id=? AND work_id IS NULL",
                        [contest.to_string()],
                        |r| r.get::<_, i64>(0)
                    )?,
                    0
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(f.fake.captured_bodies().await.len(), 1);
    }
}

#[tokio::test]
async fn tournament_judge_final_daily_refusal_is_terminal_without_a_post() {
    use futures::StreamExt;
    use squad_agents::openrouter::{
        ChatMessage, ChatRequest, ExecutionPolicy, OpenRouterClient, StreamEvent, TransportError,
    };
    use squad_core::admission::*;

    const MAX: i64 = 20_000_000;
    let (f, mut router, works) = tournament_with_prices(true).await;
    for (work, owner) in &works {
        let grant = start(&mut router, work, owner);
        assert!(matches!(
            executor(
                &mut router,
                owner.clone(),
                ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: account(&grant, Some(0.000001)),
                },
            ),
            RequestResult::Accepted { .. }
        ));
        let Target::Member(entrant) = &work.target else {
            unreachable!()
        };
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
                        entrant: entrant.clone(),
                        outcome: DebateTurnOutcome::Completed {
                            content: "A finished tournament entry.".into(),
                            model: grant.binding.model.clone(),
                            finish_reason: FinishReason::Stop,
                            usage: None,
                        },
                    }),
                },
            ),
            RequestResult::Accepted { .. }
        ));
    }
    router.drive_contests().unwrap();
    let judge = f
        .store
        .call(|db| {
            let raw: String = db.query_row(
                "SELECT work_id FROM work WHERE kind='judge.tournament'",
                [],
                |row| row.get(0),
            )?;
            Ok(squad_store::work::template(db, raw.parse().unwrap())?
                .unwrap()
                .0)
        })
        .unwrap();
    f.store
        .call(|db| {
            RunBudget::open(db, "native-room", None).unwrap();
            Ok(())
        })
        .unwrap();
    let executor_key = ExecutorKey::Case(judge.case_id.unwrap());
    let grant = start(&mut router, &judge, &executor_key);
    let policy = AdmissionPolicy {
        daily_limit_micros: MAX as u64,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    let request = ChatRequest {
        model: grant.binding.model.as_str().to_owned(),
        messages: vec![ChatMessage {
            role: "user".into(),
            name: None,
            content: "Rank the three tournament entries.".into(),
        }],
        visible_ceiling: 16,
        published_output_limit: 65_536,
        supports_reasoning: true,
        supports_structured_output: true,
        reasoning_effort: grant.binding.effort,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::OrdinaryReply,
    };
    let send = f
        .store
        .call({
            let policy = policy.clone();
            let grant = grant.clone();
            move |db| {
                let tx = db.transaction()?;
                let mut run = RunBudget::open_in(&tx, "native-room", None).unwrap();
                let decision = decide_native_send_in(&tx, &mut run, &grant, request, &policy, None);
                let NativeSendDecision::Run(send) = decision else {
                    panic!("Judge must reach the final gate: {decision:?}");
                };
                tx.commit()?;
                db.execute(
                    "UPDATE spend_daily SET spent_micros=? WHERE day=(
                    SELECT day FROM admission_starts WHERE start_id=?
                )",
                    rusqlite::params![MAX, send.start_id()],
                )?;
                Ok(send)
            }
        })
        .unwrap();
    let owner = AdmissionOwner::new(f.store.clone(), policy);
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture-key").unwrap();
    let events = send
        .start_provider(&owner, &client, CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    owner.flush_cleanup().unwrap();
    let message = events
        .iter()
        .find_map(|event| match event {
            StreamEvent::AttemptFailed {
                error:
                    TransportError::AdmissionRefused {
                        code: ErrorCode::DAILY_MAX_REACHED,
                        message,
                        ..
                    },
                ..
            } => Some(message.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("Expected final-gate daily refusal: {events:?}"));
    assert!(f.fake.captured_bodies().await.is_empty());

    // Report the transport failure across the same executor boundary the judge uses.
    let mut error = squad_core::router::error(ErrorCode::DAILY_MAX_REACHED, &message);
    error.work_id = Some(judge.work_id);
    error.contest_id = judge.contest_id;
    error.case_id = judge.case_id;
    assert!(matches!(
        executor(
            &mut router,
            executor_key.clone(),
            ExecutorRequest::Failed {
                work_id: judge.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: None,
            },
        ),
        RequestResult::Accepted { .. }
    ));
    let work_id = judge.work_id;
    let (status, attempt, published) = f.store.call(move |db| {
        let (status, attempt): (String, u32) = db.query_row(
            "SELECT status,attempt FROM work WHERE work_id=?",
            [work_id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let published = squad_store::events::page(db, None, usize::MAX)?.iter().any(|event| {
            matches!(&event.content, EnvelopePayload::WorkState(state)
                if state.work_id == work_id && state.status == WorkStatus::Failed
                && state.error.as_ref().is_some_and(|error| error.code == ErrorCode::DAILY_MAX_REACHED))
        });
        Ok((status, attempt, published))
    }).unwrap();
    assert_eq!((status.as_str(), attempt, published), ("failed", 1, true));
    assert!(!matches!(
        executor(
            &mut router,
            executor_key,
            ExecutorRequest::Claim { work_id }
        ),
        RequestResult::Internal(InternalResult::Claimed(_))
    ));
    assert!(f.fake.captured_bodies().await.is_empty());
}
