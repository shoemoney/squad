//! Offline router and durable-event regressions for a missing tournament runtime.
mod support;
use squad_core::router::Router;
use squad_protocol::*;
use support::*;

async fn tournament() -> (Fixture, Router, Vec<(Work, ExecutorKey)>) {
    let f = Fixture::new(3, 20_000_000).await;
    f.use_paid_prices();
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
    let input = parse("@all $tournament Design a bridge @judge", &meta, &context).unwrap();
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

/// Use native work insertion and the schema-28 seat index, keeping every
/// predecessor failed (required by schema26 replacement triggers) to prove that
/// only the final seat drives settlement. Legacy queued rows have a query-only control.
fn live_seat_chain(f: &Fixture, original: &Work, replacements: usize) -> Vec<Work> {
    let original = original.clone();
    let mut chain = vec![original.clone()];
    for _ in 0..replacements {
        let mut next = original.clone();
        next.work_id = WorkId::new();
        next.message_id = MessageId::new();
        next.attempt = 1;
        chain.push(next);
    }
    let committed_chain = chain.clone();
    let id = EventId::new();
    f.store
        .commit(id, "test".into(), "live-seat-chain".into(), move |tx, group| {
            let (_, binding) = squad_store::work::template(tx, original.work_id)?.unwrap();
            let contest = original.contest_id.unwrap();
            tx.execute(
                "UPDATE work SET status='failed',runnable=0 WHERE contest_id=? AND work_id<>? AND status IN ('queued','running')",
                rusqlite::params![contest.to_string(), original.work_id.to_string()],
            )?;
            let day = chrono::Utc::now().date_naive().to_string();
            let future = (chrono::Utc::now() + chrono::Duration::hours(1)).to_rfc3339();
            let expired = (chrono::Utc::now() - chrono::Duration::minutes(1)).to_rfc3339();
            let predecessor_error = serde_json::json!({
                "code":"PROVIDER_NETWORK_ERROR", "text":"predecessor connection failed",
                "providerMessage":"old predecessor connection failure", "retryable":false
            }).to_string();
            let current_error = serde_json::json!({
                "code":"PROVIDER_TIMEOUT", "text":"current replacement timed out",
                "providerMessage":"produced no output for 137 seconds", "retryable":false
            }).to_string();
            let chain = committed_chain;
            squad_store::accounting::reserve(tx, &format!("live-seat:{}", chain[0].work_id), Some(chain[0].work_id), &day, 101, 20_000_000)?;
            for index in 0..replacements {
                let previous = &chain[index];
                let next = &chain[index + 1];
                // A JSON-null marker is still present and frees the seat.
                let marker = if index == 1 { serde_json::Value::Null } else { serde_json::json!(next.work_id) };
                tx.execute("UPDATE work SET status='failed',runnable=0 WHERE work_id=?",[previous.work_id.to_string()])?;
                tx.execute(
                    "UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',json(?)),status='failed',runnable=0,execution_deadline=?,error_json=? WHERE work_id=?",
                    rusqlite::params![marker.to_string(), future, predecessor_error, previous.work_id.to_string()],
                )?;
                squad_store::accounting::release_unstarted_work(tx, previous.work_id)?;
                squad_store::work::insert(tx, next, &binding, None)?;
                squad_store::accounting::reserve(tx, &format!("live-seat:{}", next.work_id), Some(next.work_id), &day, 102 + index as i64, 20_000_000)?;
            }
            let current = chain.last().unwrap();
            tx.execute(
                "UPDATE work SET status='queued',runnable=0,execution_deadline=?,error_json=? WHERE work_id=?",
                rusqlite::params![expired, current_error, current.work_id.to_string()],
            )?;
            Ok(group.accepted(id))
        })
        .unwrap();
    chain
}

async fn live_seat_settles_current_replacement(replacements: usize) {
    let (f, mut router, works) = tournament().await;
    let chain = live_seat_chain(&f, &works[0].0, replacements);
    let current = chain.last().unwrap().clone();
    let contest = current.contest_id.unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Failed
            );
            let entries = squad_store::tournaments::entries(db, contest, 1, 0)?;
            assert_eq!(entries.len(), 3, "exactly one entry per admitted entrant");
            let entry = &entries
                .iter()
                .find(|(_, e)| e.entrant.to_string() == current.target.to_string())
                .unwrap()
                .1;
            assert_eq!(entry.generation.work_id, current.work_id);
            assert_eq!(entry.generation.message_id, current.message_id);
            assert_eq!(entry.generation.trigger_event_id, current.trigger_event_id);
            assert_eq!(entry.generation.attempt, current.attempt);
            let DebateTurnOutcome::Forfeit { reason_code, text } = &entry.outcome else {
                panic!("current seat must forfeit")
            };
            assert_eq!(*reason_code, ForfeitReason::Timeout);
            assert!(
                text.as_str().contains("no response for 137 seconds"),
                "{text}"
            );
            assert!(!text.as_str().contains("connection"));
            let original: String = db.query_row(
                "SELECT json_extract(error_json,'$.providerMessage') FROM work WHERE work_id=?",
                [current.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                original, "produced no output for 137 seconds",
                "keep the underlying provider evidence unchanged"
            );
            let status: String = db.query_row(
                "SELECT status FROM work WHERE work_id=?",
                [current.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(status, "failed");
            for predecessor in &chain[..chain.len() - 1] {
                let (status, error, meta): (String, String, String) = db.query_row(
                    "SELECT status,error_json,scheduling_meta FROM work WHERE work_id=?",
                    [predecessor.work_id.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )?;
                assert_eq!(status, "failed", "predecessor evidence is untouched");
                assert!(error.contains("old predecessor connection failure"));
                assert!(
                    serde_json::from_str::<serde_json::Value>(&meta)?
                        .get("replacedBy")
                        .is_some()
                );
                let (frozen, _) = squad_store::work::template(db, predecessor.work_id)?.unwrap();
                assert_eq!(frozen.message_id, predecessor.message_id);
                assert_eq!(frozen.context_id, predecessor.context_id);
                assert_eq!(frozen.history_through, predecessor.history_through);
            }
            for work in &chain {
                let held: i64 = db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE reservation_id=?",
                    [format!("live-seat:{}", work.work_id)],
                    |r| r.get(0),
                )?;
                assert_eq!(held, 0, "unstarted hold released for {}", work.work_id);
            }
            let allocated: i64 = db.query_row(
                "SELECT COUNT(*) FROM work WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                allocated,
                3 + replacements as i64,
                "no duplicate seats or judge allocation"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn live_seat_replacement_ignores_terminal_predecessor() {
    live_seat_settles_current_replacement(1).await;
}

#[tokio::test]
async fn live_seat_replacement_chain_ignores_present_json_null_marker() {
    live_seat_settles_current_replacement(2).await;
}

#[tokio::test]
async fn live_seat_manual_recovery_retains_current_replacement_forfeit() {
    let (f, mut router, works) = tournament().await;
    accept_entry(&mut router, &works[1].0, &works[1].1);
    let chain = live_seat_chain(&f, &works[0].0, 2);
    let current = chain.last().unwrap().clone();
    let contest = current.contest_id.unwrap();
    fail(&f, contest);
    let keep = draft(&f, "Continue with existing answers");
    assert!(matches!(
        submit(&f, &mut router, &keep),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.carry'",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            let saved: serde_json::Value = serde_json::from_str(&raw)?;
            let entries: Vec<TournamentEntry> = serde_json::from_value(saved["entries"].clone())?;
            let entry = entries.iter().find(|e| e.entrant.to_string() == current.target.to_string()).unwrap();
            assert_eq!(entry.generation.work_id, current.work_id);
            assert_eq!(entry.generation.message_id, current.message_id);
            let DebateTurnOutcome::Forfeit { reason_code, text } = &entry.outcome else {
                panic!("retained current seat must forfeit")
            };
            assert_eq!(*reason_code, ForfeitReason::Timeout);
            assert!(text.as_str().contains("no response for 137 seconds"), "{text}");
            assert!(!text.as_str().contains("connection"));
            let original: String = db.query_row(
                "SELECT json_extract(error_json,'$.providerMessage') FROM work WHERE work_id=?",
                [current.work_id.to_string()], |r|r.get(0),
            )?;
            assert_eq!(original,"produced no output for 137 seconds","keep the underlying provider evidence unchanged");
            assert!(entries.iter().all(|entry| chain[..chain.len()-1].iter().all(|old| entry.generation.work_id != old.work_id)));
            assert_eq!(db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",[current.work_id.to_string()],|r|r.get::<_,i64>(0))?,0,"carrying a terminal current-seat forfeit must release its unused hold");
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn all_failed_entries_end_failed_without_calling_a_judge() {
    let (f, mut router, _) = tournament().await;
    f.store
        .call(|db| {
            db.execute(
                "UPDATE work SET status='failed',runnable=0 WHERE kind='reply'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(|db| {
            let state: String = db.query_row(
                "SELECT state_json FROM contests WHERE kind='tournament'",
                [],
                |r| r.get(0),
            )?;
            let state: TournamentState = serde_json::from_str(&state)?;
            assert_eq!(
                state.state,
                TournamentStatus::Failed,
                "all failures must not produce a judged winner"
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE kind='judge.tournament'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            let raw: String = db.query_row(
                "SELECT payload FROM events WHERE kind='error' ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            let error: ErrorPayload = serde_json::from_str(&raw)?;
            let menu = error
                .recovery
                .expect("failure must offer executable recovery");
            assert!(menu.options.iter().any(|o| o.selected
                && o.label == "Stop (recommended: safest; no new calls)"
                && o.action == RecoveryAction::Submit));
            assert!(
                menu.options
                    .iter()
                    .any(|o| o.label.starts_with("Retry failed seats") && o.draft.is_some())
            );
            Ok(())
        })
        .unwrap();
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

fn accept_entry(router: &mut Router, work: &Work, owner: &ExecutorKey) {
    let grant = start(router, work, owner);
    assert!(matches!(
        executor(
            router,
            owner.clone(),
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(0.000001)),
            }
        ),
        RequestResult::Accepted { .. }
    ));
    assert!(matches!(
        executor(
            router,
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
                        content: "Retained supported design".into(),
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
fn fail(f: &Fixture, contest: ContestId) {
    let id = EventId::new();
    f.store.commit(id, "test".into(), "recovery-failure".into(), move |tx,group| {
        tx.execute("UPDATE work SET status='failed',runnable=0 WHERE contest_id=? AND status='queued'",[contest.to_string()])?;
        let mut s=squad_store::tournaments::state(tx,contest)?;
        let old=s.state_version;
        s.state_version+=1; s.state=TournamentStatus::Failed; s.terminal_reason=Some("fixture hard failure".into());
        squad_core::router::tournaments::save(tx,group,id,&s,Some(old))?;
        Ok(group.accepted(id))
    }).unwrap();
}
fn draft(f: &Fixture, prefix: &str) -> String {
    let prefix = prefix.to_owned();
    f.store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT payload FROM events WHERE kind='error' ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            let e: ErrorPayload = serde_json::from_str(&raw)?;
            Ok(e.recovery
                .unwrap()
                .options
                .into_iter()
                .find(|o| o.label.starts_with(&prefix))
                .unwrap()
                .draft
                .unwrap())
        })
        .unwrap()
}
fn submit(f: &Fixture, router: &mut Router, text: &str) -> RequestResult {
    let request = if let Ok(source) = serde_json::from_str::<SavedFollowup>(text) {
        Request::FollowupStart {
            request_id: EventId::new(),
            source,
        }
    } else {
        let meta = parser::SubmissionMeta::default();
        let ctx = parser::ParseContext {
            roster: f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        Request::from_parsed(
            EventId::new(),
            parse(text, &meta, &ctx).unwrap(),
            &meta,
            false,
        )
        .unwrap()
    };
    match router.process(request, None) {
        Ok(out) => out.result,
        Err(e) => squad_core::router::rejected(EventId::new(), e),
    }
}
#[tokio::test]
async fn retry_preserves_answer_charge_and_rejects_reused_or_forged_quote() {
    let (f, mut router, works) = tournament().await;
    accept_entry(&mut router, &works[0].0, &works[0].1);
    accept_entry(&mut router, &works[1].0, &works[1].1);
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    let mut stale: SavedFollowup = serde_json::from_str(&retry).unwrap();
    stale.plan = Some(EventId::new());
    assert!(matches!(
        submit(&f, &mut router, &serde_json::to_string(&stale).unwrap()),
        RequestResult::Rejected { .. }
    ));
    let mut forged: SavedFollowup = serde_json::from_str(&retry).unwrap();
    forged.question = EventId::new();
    assert!(matches!(
        submit(&f, &mut router, &serde_json::to_string(&forged).unwrap()),
        RequestResult::Rejected { .. }
    ));
    let mut forged: SavedFollowup = serde_json::from_str(&retry).unwrap();
    forged.mode = FollowupMode::Forge;
    assert!(matches!(
        submit(&f, &mut router, &serde_json::to_string(&forged).unwrap()),
        RequestResult::Rejected { .. }
    ));
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            let s = squad_store::tournaments::state(db, contest)?;
            assert_eq!(s.round, 3);
            assert_eq!(s.replay, 0);
            let entries = squad_store::tournaments::entries(db, contest, s.round, s.replay)?;
            assert_eq!(entries.len(), 2);
            assert!(
                entries
                    .iter()
                    .all(|(_, e)| matches!(e.outcome, DebateTurnOutcome::Completed { .. }))
            );
            let targets: Vec<String> = db
                .prepare("SELECT target FROM work WHERE contest_id=? AND round=3 AND kind='reply'")?
                .query_map([contest.to_string()], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            assert_eq!(targets, vec!["member2"]);
            let mismatched:i64=db.query_row("SELECT COUNT(*) FROM work w JOIN contests c ON c.contest_id=w.contest_id WHERE w.round=3 AND (json_extract(w.scheduling_meta,'$.planId')<>c.plan_id OR json_extract(c.plan_json,'$.base.planId')<>c.plan_id)",[],|r|r.get(0))?;
            assert_eq!(mismatched,0,"new work and canonical plan must share one reservation identity");
            let plan_reservations:i64=db.query_row("SELECT COUNT(*) FROM reservations r JOIN contests c ON c.contest_id=r.contest_id WHERE r.work_id IS NULL AND r.plan_id=c.plan_id",[],|r|r.get(0))?;
            assert_eq!(plan_reservations,1);

            assert_eq!(
                db.query_row("SELECT SUM(reported_cost_micros) FROM attempts", [], |r| {
                    r.get::<_, i64>(0)
                })?,
                2
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE round=1", [], |r| r
                    .get::<_, i64>(0))?,
                3
            );
            Ok(())
        })
        .unwrap();
    let (work, owner) = current_reply(&f, contest);
    let grant = start(&mut router, &work, &owner);
    let values = squad_store::readers::ScopedReaders::new(f.store.clone(), owner, grant.epoch)
        .prompt_values_for_work(work.work_id)
        .await
        .unwrap();
    let original:String=f.store.call(move |db| Ok(db.query_row("SELECT json_extract(map_json,'$.instructions.\"1\"') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.original_prompts'",[contest.to_string()],|r|r.get(0))?)).unwrap();
    assert_eq!(values["tournament_frozen_instruction"], original);
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
}
#[tokio::test]
async fn continue_only_judges_retained_answers_and_stop_never_queues_work() {
    let (f, mut router, works) = tournament().await;
    accept_entry(&mut router, &works[0].0, &works[0].1);
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let keep = draft(&f, "Continue with existing answers");
    assert!(matches!(
        submit(&f, &mut router, &keep),
        RequestResult::Accepted { .. }
    ));
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE round=3 AND kind='reply'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE round=3 AND kind='judge.tournament'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                1
            );
            assert!(
                squad_store::tournaments::entries(db, contest, 3, 0)?
                    .iter()
                    .any(|(_, e)| matches!(e.outcome, DebateTurnOutcome::Completed { .. }))
            );
            Ok(())
        })
        .unwrap();
    fail(&f, contest);
    let stop = draft(&f, "Stop");
    assert!(matches!(
        submit(&f, &mut router, &stop),
        RequestResult::Accepted { .. }
    ));
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Stopped
            );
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
                    "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn recovery_rechecks_daily_cap_without_consuming_the_quote() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    router.engine_config.as_mut().unwrap().budget.daily_max_usd = 0.;
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Failed
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE round>1", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
            Ok(())
        })
        .unwrap();
    router.engine_config.as_mut().unwrap().budget.daily_max_usd = 20.;
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
}

#[tokio::test]
async fn changed_catalog_refreshes_quote_without_starting_or_switching_models() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let old = draft(&f, "Retry failed seats");
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0.00000001","completion":"0.00000001"}"#],
            )?;
            Ok(())
        })
        .unwrap();
    let result = submit(&f, &mut router, &old);
    assert!(
        matches!(result,RequestResult::Rejected{error,..} if error.code==ErrorCode::CONTEST_PLAN_STALE && error.recovery.is_some())
    );
    let fresh = draft(&f, "Retry failed seats");
    assert_ne!(old, fresh);
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Failed
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE round>1", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
            Ok(())
        })
        .unwrap();
    assert!(matches!(
        submit(&f, &mut router, &old),
        RequestResult::Rejected { .. }
    ));
    assert!(matches!(
        submit(&f, &mut router, &fresh),
        RequestResult::Accepted { .. }
    ));
}

#[tokio::test]
async fn judge_replay_keeps_answers_and_recovery_works_after_replay_one() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works {
        accept_entry(&mut router, work, owner);
    }
    let contest = works[0].0.contest_id.unwrap();
    f.store
        .call(|db| {
            db.execute(
                "UPDATE work SET status='failed',runnable=0 WHERE kind='judge.tournament'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            let s = squad_store::tournaments::state(db, contest)?;
            assert_eq!(s.replay, 1);
            assert_eq!(s.state, TournamentStatus::Judging);
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE kind='reply'", [], |r| r
                    .get::<_, i64>(0))?,
                3,
                "judge replay must not rebill accepted entrants"
            );
            assert_eq!(
                squad_store::tournaments::entries(db, contest, 1, 1)?.len(),
                3
            );
            db.execute(
                "UPDATE work SET status='failed',runnable=0 WHERE kind='judge.tournament'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    router.drive_contests().unwrap();
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            let s = squad_store::tournaments::state(db, contest)?;
            assert_eq!(
                (s.round, s.replay, s.state),
                (3, 0, TournamentStatus::Judging)
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE kind='reply'", [], |r| r
                    .get::<_, i64>(0))?,
                3
            );
            Ok(())
        })
        .unwrap();
}

fn judge_current(f: &Fixture, router: &mut Router, contest: ContestId) {
    let (work, owner, response)=f.store.call(move |db| {
        let s=squad_store::tournaments::state(db,contest)?;
        let id:String=db.query_row("SELECT judge_work_id FROM tournament_rounds WHERE contest_id=? AND round=? AND replay=?",rusqlite::params![contest.to_string(),s.round,s.replay],|r|r.get(0))?;
        let (work,_) = squad_store::work::template(db,id.parse().unwrap())?.unwrap();
        let owner=squad_store::work::owner(&work)?;
        let response=TournamentJudgeResponse { ranking:squad_store::tournaments::labels(db,contest,s.round,s.replay)?.into_iter().map(|(label,_)|TournamentJudgeEntry {label,score:8,critique:"Supported saved answer".into()}).collect() };
        Ok((work,owner,response))
    }).unwrap();
    let grant = start(router, &work, &owner);
    assert!(matches!(
        executor(
            router,
            owner.clone(),
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: account(&grant, Some(0.000001))
            }
        ),
        RequestResult::Accepted { .. }
    ));
    assert!(matches!(
        executor(
            router,
            owner,
            ExecutorRequest::Result {
                work_id: work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                output: EnvelopePayload::TournamentJudgment(TournamentJudgment {
                    generation: squad_agents::agents::identity(&grant),
                    contest_id: contest,
                    case_id: work.case_id.unwrap(),
                    round: work.round.unwrap(),
                    replay: work.replay.unwrap(),
                    response
                }),
            }
        ),
        RequestResult::Accepted { .. }
    ));
}
#[tokio::test]
async fn continue_completes_through_judge_replay_and_later_round_without_entrant_calls() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works[..2] {
        accept_entry(&mut router, work, owner);
    }
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let keep = draft(&f, "Continue with existing answers");
    assert!(matches!(
        submit(&f, &mut router, &keep),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(|db| {
            db.execute(
                "UPDATE work SET status='failed',runnable=0 WHERE kind='judge.tournament'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    router.drive_contests().unwrap();
    f.store
        .call(move |db| {
            let s = squad_store::tournaments::state(db, contest)?;
            assert_eq!(
                (s.round, s.replay, s.state),
                (3, 1, TournamentStatus::Judging)
            );
            Ok(())
        })
        .unwrap();
    judge_current(&f, &mut router, contest);
    judge_current(&f, &mut router, contest);
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Complete
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE kind='reply'", [], |r| r
                    .get::<_, i64>(0))?,
                3
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM events WHERE kind='tournament.champion'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                1
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn recovery_refuses_legacy_pending_work_without_allocating_a_new_plan() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    let old_work = works[0].0.work_id;
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    f.store
        .call(move |db| {
            db.execute(
                "UPDATE work SET status='queued',runnable=1 WHERE work_id=?",
                [old_work.to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(
        matches!(submit(&f,&mut router,&retry),RequestResult::Rejected{error,..} if error.text.as_str().contains("still pending") && error.recovery.is_some())
    );
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Failed
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE round>1", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
            Ok(())
        })
        .unwrap();
    let stop = draft(&f, "Stop");
    assert!(matches!(
        submit(&f, &mut router, &stop),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Stopped
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE status IN ('queued','running') OR runnable=1",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            let (status, fence): (String, i64) = db.query_row(
                "SELECT status,lease_fence FROM work WHERE work_id=?",
                [old_work.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!(status, "cancelled");
            assert!(fence > 0);
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn stop_fences_started_work_and_preserves_its_unknown_charge() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    let grant = start(&mut router, &works[0].0, &works[0].1);
    let work = grant.work.work_id;
    fail(&f, contest);
    let stop = draft(&f, "Stop");
    assert!(matches!(
        submit(&f, &mut router, &stop),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            let (status, fence): (String, i64) = db.query_row(
                "SELECT status,lease_fence FROM work WHERE work_id=?",
                [work.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_eq!(status, "cancelled");
            assert!(u64::try_from(fence).unwrap() > grant.fence);
            assert!(db.query_row(
                "SELECT unresolved FROM attempts WHERE work_id=?",
                [work.to_string()],
                |r| r.get::<_, bool>(0)
            )?);
            assert_eq!(
                db.query_row("SELECT SUM(unknown_calls) FROM spend_daily", [], |r| r
                    .get::<_, i64>(0))?,
                1
            );
            let pool: (i64, i64) = db.query_row(
                "SELECT COUNT(*),COALESCE(SUM(amount_micros),0) FROM reservations
                 WHERE work_id IS NULL AND contest_id=?",
                [contest.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            assert_eq!(
                pool,
                (1, 0),
                "the original plan identity remains with no unused cash"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn recovery_prices_only_the_accepted_paid_quota_mapping() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    let original = f.config.agents[0].model.clone();
    let frozen = original.clone();
    f.store.call(move |db| {
        db.execute("UPDATE catalog SET pricing_json=?",[r#"{"prompt":"0","completion":"0"}"#])?;
        db.execute(r#"INSERT INTO catalog VALUES ('fixture/approved-paid',1000000,65536,?,'["reasoning"]',?)"#,rusqlite::params![r#"{"prompt":"0.00000001","completion":"0.00000001"}"#,chrono::Utc::now().to_rfc3339()])?;
        let mapping=serde_json::json!({(original):"fixture/approved-paid"});
        db.execute("INSERT INTO contest_private_maps VALUES (?,'quota.paid.quote:pending',?)",rusqlite::params![contest.to_string(),serde_json::json!({"mapping":mapping,"used":false}).to_string()])?;
        Ok(())
    }).unwrap();
    fail(&f, contest);
    let free = draft(&f, "Retry failed seats");
    f.store.call(move |db| {
        let amount:i64=db.query_row("SELECT json_extract(map_json,'$.retry.micros') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery'",[contest.to_string()],|r|r.get(0))?;
        assert_eq!(amount,0,"an unaccepted paid quote cannot change class");
        db.execute("INSERT INTO contest_private_maps VALUES (?,'quota.paid',?)",rusqlite::params![contest.to_string(),serde_json::json!({(frozen):"fixture/approved-paid"}).to_string()])?;
        Ok(())
    }).unwrap();
    assert!(
        matches!(submit(&f,&mut router,&free),RequestResult::Rejected{error,..} if error.code==ErrorCode::CONTEST_PLAN_STALE)
    );
    let paid = draft(&f, "Retry failed seats");
    f.store.call(move |db| {
        let amount:i64=db.query_row("SELECT json_extract(map_json,'$.retry.micros') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery'",[contest.to_string()],|r|r.get(0))?;
        assert!(amount>0);
        Ok(())
    }).unwrap();
    assert!(matches!(
        submit(&f, &mut router, &paid),
        RequestResult::Accepted { .. }
    ));
    let (work,owner)=f.store.call(move |db| {
        let id:String=db.query_row("SELECT work_id FROM work WHERE contest_id=? AND round=3 AND kind='reply' ORDER BY target LIMIT 1",[contest.to_string()],|r|r.get(0))?;
        let (work,_)=squad_store::work::template(db,id.parse().unwrap())?.unwrap();
        let owner=squad_store::work::owner(&work)?;
        Ok((work,owner))
    }).unwrap();
    let grant = start(&mut router, &work, &owner);
    assert_eq!(grant.binding.model.as_str(), "fixture/approved-paid");
}

fn current_reply(f: &Fixture, contest: ContestId) -> (Work, ExecutorKey) {
    f.store.call(move |db| {
        let id:String=db.query_row("SELECT work_id FROM work WHERE contest_id=? AND kind='reply' AND status='queued' ORDER BY rowid DESC LIMIT 1",[contest.to_string()],|r|r.get(0))?;
        let (work,_)=squad_store::work::template(db,id.parse().unwrap())?.unwrap();
        let owner=squad_store::work::owner(&work)?;
        Ok((work,owner))
    }).unwrap()
}
#[tokio::test]
async fn failed_final_round_uses_original_final_instruction_through_native_reader() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works {
        accept_entry(&mut router, work, owner);
    }
    let contest = works[0].0.contest_id.unwrap();
    judge_current(&f, &mut router, contest);
    let original:String=f.store.call(move |db| Ok(db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[contest.to_string()],|r|r.get(0))?)).unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    let (work, owner) = current_reply(&f, contest);
    assert_eq!(work.round, Some(3));
    let grant = start(&mut router, &work, &owner);
    let readers = squad_store::readers::ScopedReaders::new(f.store.clone(), owner, grant.epoch);
    let values = readers.prompt_values_for_work(work.work_id).await.unwrap();
    let history = readers.for_work(work.work_id).await.unwrap();
    assert!(history.iter().any(|entry|matches!(&entry.meta,HistoryMetadata::Attributed {projection_key,..} if projection_key.as_str()=="tournament.result")),"a final-stage retry must retain its original preceding-round feedback");
    let source: serde_json::Value = serde_json::from_str(&original).unwrap();
    assert_eq!(
        values["tournament_frozen_instruction"],
        source["instructions"]["2"].as_str().unwrap()
    );
    f.store.call(move |db| {
        let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[contest.to_string()],|r|r.get(0))?;
        let current:serde_json::Value=serde_json::from_str(&raw)?;
        assert_eq!(source["instructions"]["1"],current["instructions"]["1"]);
        assert_eq!(source["instructions"]["2"],current["instructions"]["2"]);
        assert_eq!(current["instructions"]["3"],source["instructions"]["2"]);
        Ok(())
    }).unwrap();
}
#[tokio::test]
async fn another_active_contest_refuses_recovery_before_reservation() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, "@all $tournament A different bridge"),
        RequestResult::Accepted { .. }
    ));
    assert!(
        matches!(submit(&f,&mut router,&retry),RequestResult::Rejected{error,..} if error.code==ErrorCode::CONTEST_BUSY && error.recovery.is_some())
    );
    f.store
        .call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Failed
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE contest_id=?",
                    [contest.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE contest_id=? AND round>1",
                    [contest.to_string()],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn later_recovery_retains_feedback_from_a_recovered_logical_round() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works {
        accept_entry(&mut router, work, owner);
    }
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    judge_current(&f, &mut router, contest);
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    let (work, owner) = current_reply(&f, contest);
    assert_eq!(work.round, Some(5));
    let grant = start(&mut router, &work, &owner);
    let readers = squad_store::readers::ScopedReaders::new(f.store.clone(), owner, grant.epoch);
    let values = readers.prompt_values_for_work(work.work_id).await.unwrap();
    let history = readers.for_work(work.work_id).await.unwrap();
    assert!(history.iter().any(|entry|matches!(&entry.meta,HistoryMetadata::Attributed {projection_key,..} if projection_key.as_str()=="tournament.result")),"logical-round feedback survives a second recovery");
    f.store.call(move |db| {
        let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.rounds'",[contest.to_string()],|r|r.get(0))?;
        let mapping:serde_json::Value=serde_json::from_str(&raw)?;
        assert_eq!(mapping["3"],1);
        assert_eq!(mapping["5"],2);
        let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.original_prompts'",[contest.to_string()],|r|r.get(0))?;
        let original:serde_json::Value=serde_json::from_str(&raw)?;
        assert_eq!(values["tournament_frozen_instruction"],original["instructions"]["2"].as_str().unwrap());
        Ok(())
    }).unwrap();
}

fn recovery_menu(f: &Fixture) -> RecoveryDecision {
    f.store
        .call(|db| {
            let raw: String = db.query_row(
                "SELECT payload FROM events WHERE kind='error' ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )?;
            Ok(serde_json::from_str::<ErrorPayload>(&raw)?
                .recovery
                .unwrap())
        })
        .unwrap()
}

fn assert_no_recovery_spend(f: &Fixture) {
    f.store
        .call(|db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE round>1", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM reservations WHERE work_id IS NULL",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn recovery_uses_ceiling_when_estimate_is_below_threshold() {
    let (f, router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0.0000014874","completion":"0.0000014874"}"#],
            )?;
            Ok(())
        })
        .unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    let (estimate, micros): (f64, i64) = f
        .store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT json_extract(map_json,'$.retry.estimated_usd'), json_extract(map_json,'$.retry.micros') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery'",
                [contest.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .unwrap();
    let limit = 2.0;
    let ceiling = micros as f64 / 1e6;
    assert!(
        estimate < limit && ceiling > limit && ceiling < 20.0,
        "{estimate}, {micros}"
    );
    let mut router = router.with_confirmation_threshold(limit).unwrap();
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { error, .. }
            if error.recovery.as_ref().is_some_and(|decision| decision.details["confirmationRequired"] == true)
    ));
    assert_no_recovery_spend(&f);
    assert!(
        f.fake
            .server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method != "POST")
    );
}

#[tokio::test]
async fn recovery_above_threshold_requires_one_use_second_confirmation() {
    let (f, router, works) = tournament().await;
    let mut router = router.with_confirmation_threshold(0.0).unwrap();
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    let result = submit(&f, &mut router, &retry);
    assert!(
        matches!(result, RequestResult::Rejected { .. }),
        "initial recovery must stop for a separate approval: {result:?}"
    );
    assert_no_recovery_spend(&f);
    let menu = recovery_menu(&f);
    assert_eq!(menu.options.len(), 3);
    assert!(
        menu.options
            .iter()
            .any(|o| o.selected && o.label == "Stop (recommended: safest; no new calls)")
    );
    let confirm = draft(&f, "Confirm");
    let back = draft(&f, "Back");
    assert!(matches!(
        submit(&f, &mut router, &back),
        RequestResult::Rejected { .. }
    ));
    assert_no_recovery_spend(&f);
    assert!(
        matches!(
            submit(&f, &mut router, &confirm),
            RequestResult::Rejected { .. }
        ),
        "Back invalidates the old approval"
    );
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    let confirm = draft(&f, "Confirm");
    assert!(matches!(
        submit(&f, &mut router, &confirm),
        RequestResult::Accepted { .. }
    ));
    assert!(matches!(
        submit(&f, &mut router, &confirm),
        RequestResult::Rejected { .. }
    ));
}

#[tokio::test]
async fn recovery_confirmation_rechecks_threshold_quote_and_daily_cap() {
    let (f, router, works) = tournament().await;
    let mut router = router.with_confirmation_threshold(0.0).unwrap();
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    let confirm = draft(&f, "Confirm");
    f.store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET pricing_json=?",
                [r#"{"prompt":"0.00000002","completion":"0.00000002"}"#],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(
        matches!(submit(&f, &mut router, &confirm), RequestResult::Rejected {error,..} if error.code == ErrorCode::CONTEST_PLAN_STALE)
    );
    assert_no_recovery_spend(&f);
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    let confirm = draft(&f, "Confirm");
    // Router::process refreshes its effective cap from engine_config on each
    // request; the fixture config keeps the default $150, not Router::new's $20.
    let original_limit = router.engine_config.as_ref().unwrap().budget.daily_max_usd;
    router.engine_config.as_mut().unwrap().budget.daily_max_usd = 0.0;
    let refused = submit(&f, &mut router, &confirm);
    assert!(
        matches!(&refused, RequestResult::Rejected {error,..} if error.code == ErrorCode::DAILY_MAX_REACHED),
        "a reduced current cap must refuse the approved quote: {refused:?}"
    );
    assert_no_recovery_spend(&f);
    router.engine_config.as_mut().unwrap().budget.daily_max_usd = original_limit;
    assert!(matches!(
        submit(&f, &mut router, &confirm),
        RequestResult::Accepted { .. }
    ));

    // A threshold lowered after a menu was produced also requires a new approval.
    let (f, router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let retry = draft(&f, "Retry failed seats");
    let mut router = router.with_confirmation_threshold(0.0).unwrap();
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    assert_no_recovery_spend(&f);
    let stop = draft(&f, "Stop");
    assert!(matches!(
        submit(&f, &mut router, &stop),
        RequestResult::Accepted { .. }
    ));
}

#[tokio::test]
async fn recovery_labels_never_understate_microdollar_caps() {
    let (f, _router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let amount: i64 = f.store.call(move |db| Ok(db.query_row("SELECT json_extract(map_json,'$.retry.micros') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery'", [contest.to_string()], |r| r.get(0))?)).unwrap();
    let exact = format!("at most ${}.{:06}", amount / 1_000_000, amount % 1_000_000);
    let menu = recovery_menu(&f);
    assert!(
        menu.options
            .iter()
            .find(|o| o.label.starts_with("Retry failed seats"))
            .unwrap()
            .label
            .contains(&exact),
        "recovery cap must show all integer microdollars: {exact}"
    );
}

#[tokio::test]
async fn recovery_cap_includes_finalized_missing_id_estimate() {
    let (f, mut router, works) = tournament().await;
    let contest = works[0].0.contest_id.unwrap();
    let grant = start(&mut router, &works[0].0, &works[0].1);
    let mut record = account(&grant, None);
    record.outcome = UsageOutcome::Failed;
    record.provider_request_id = None;
    record.usage = None;
    assert!(matches!(
        executor(
            &mut router,
            works[0].1.clone(),
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record
            }
        ),
        RequestResult::Accepted { .. }
    ));
    let mut error = squad_core::router::error(
        ErrorCode::INTERNAL_ERROR,
        "fixture disconnect before receipt",
    );
    error.retryable = false;
    error.work_id = Some(grant.work.work_id);
    error.case_id = grant.work.case_id;
    error.contest_id = grant.work.contest_id;
    error.debate_id = grant.work.debate_id;
    assert!(matches!(
        executor(
            &mut router,
            works[0].1.clone(),
            ExecutorRequest::Failed {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: None
            }
        ),
        RequestResult::Accepted { .. }
    ));
    fail(&f, contest);
    let settled = f
        .store
        .call(move |db| {
            let rows = squad_store::accounting::finalize_lost_ids(
                db,
                chrono::Utc::now() + chrono::Duration::minutes(6),
            )?;
            assert_eq!(rows.len(), 1);
            assert!(rows[0].1 > 0);
            Ok(rows[0].1)
        })
        .unwrap();
    let quote: i64 = f.store.call(move |db| Ok(db.query_row("SELECT json_extract(map_json,'$.retry.micros') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery'", [contest.to_string()], |r|r.get(0))?)).unwrap();
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Accepted { .. }
    ));
    f.store.call(move |db| {
        let cap:i64 = db.query_row("SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros') FROM contests WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
        assert_eq!(cap, settled + quote, "historical estimates must not consume the fresh quote twice");
        Ok(())
    }).unwrap();
    let (work, owner) = current_reply(&f, contest);
    start(&mut router, &work, &owner);
    // A later actual receipt corrects the estimate once; it cannot manufacture
    // a second charge or rewrite the recovery's frozen total cap.
    for _ in 0..2 {
        assert!(matches!(
            executor(
                &mut router,
                works[0].1.clone(),
                ExecutorRequest::Account {
                    fence: grant.fence,
                    epoch: grant.epoch,
                    record: account(&grant, Some(0.000001)),
                }
            ),
            RequestResult::Accepted { .. }
        ));
    }
    f.store.call(move |db| {
        assert_eq!(db.query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |r|r.get::<_,i64>(0))?, 1);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM attempts", [], |r|r.get::<_,i64>(0))?, 2);
        let cap:i64 = db.query_row("SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros') FROM contests WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
        assert_eq!(cap, settled + quote);
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn recovery_continue_above_threshold_requires_confirmation() {
    let (f, mut router, works) = tournament().await;
    for (work, owner) in &works[..2] {
        accept_entry(&mut router, work, owner);
    }
    let mut router = router.with_confirmation_threshold(0.0).unwrap();
    let contest = works[0].0.contest_id.unwrap();
    fail(&f, contest);
    let keep = draft(&f, "Continue with existing answers");
    assert!(matches!(
        submit(&f, &mut router, &keep),
        RequestResult::Rejected { .. }
    ));
    assert_no_recovery_spend(&f);
    let confirm = draft(&f, "Confirm continue");
    assert!(matches!(
        submit(&f, &mut router, &confirm),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(|db| {
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM work WHERE kind='reply'", [], |r| r
                    .get::<_, i64>(0))?,
                3
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn recovery_menus_keep_one_visible_safest_recommendation_after_selection_moves() {
    let (f, router, works) = tournament().await;
    let mut router = router.with_confirmation_threshold(0.0).unwrap();
    fail(&f, works[0].0.contest_id.unwrap());
    let check = |mut menu: RecoveryDecision| {
        assert_eq!(menu.options.iter().filter(|o| o.selected).count(), 1);
        let recommended: Vec<_> = menu
            .options
            .iter()
            .filter(|o| o.label.to_ascii_lowercase().contains("recommended"))
            .collect();
        assert_eq!(
            recommended.len(),
            1,
            "exactly one visible recommendation: {menu:?}"
        );
        assert_eq!(
            recommended[0].label,
            "Stop (recommended: safest; no new calls)"
        );
        assert!(recommended[0].selected);
        assert_eq!(recommended[0].key, "3");
        assert_eq!(recommended[0].action, RecoveryAction::Submit);
        assert!(recommended[0].draft.is_some());
        // Moving the cursor does not erase the persistent recommendation label.
        for option in &mut menu.options {
            option.selected = option.key == "1";
        }
        assert_eq!(
            menu.options
                .iter()
                .filter(|o| o.label.contains("recommended"))
                .count(),
            1
        );
        assert!(
            !menu
                .options
                .iter()
                .find(|o| o.label.contains("recommended"))
                .unwrap()
                .selected
        );
    };
    check(recovery_menu(&f));
    let retry = draft(&f, "Retry failed seats");
    assert!(matches!(
        submit(&f, &mut router, &retry),
        RequestResult::Rejected { .. }
    ));
    assert_no_recovery_spend(&f);
    check(recovery_menu(&f));
}

#[tokio::test]
async fn unit_review4_recommended_stop_preserves_saved_retry_and_continue_after_reopen() {
    for next in ["Retry failed seats", "Continue with existing answers"] {
        let (mut f, mut router, works) = tournament().await;
        accept_entry(&mut router, &works[0].0, &works[0].1);
        let contest = works[0].0.contest_id.unwrap();
        fail(&f, contest);
        let stale = draft(&f, next);
        let stop = draft(&f, "Stop");
        assert!(matches!(
            submit(&f, &mut router, &stop),
            RequestResult::Accepted { .. }
        ));
        let stopped = f.store.call(move |db| {
            assert_eq!(
                squad_store::tournaments::state(db, contest)?.state,
                TournamentStatus::Stopped
            );
            assert_eq!(
                db.query_row(
                    "SELECT COUNT(*) FROM work WHERE status IN ('queued','running')",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            Ok(())
        });
        stopped.unwrap();
        // Reopen the file-backed Store and rebuild the router from saved state.
        drop(router);
        f.store = squad_store::Store::open(f.dir.path().join("room.sqlite")).unwrap();
        router = Router::new(
            f.store.clone(),
            f.config.agents.iter().map(|a| a.nick.clone()).collect(),
            f.config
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
                .collect(),
            20_000_000,
        )
        .unwrap();
        router.engine_config = Some(f.config.clone());
        let fresh = draft(&f, next);
        assert!(
            matches!(
                submit(&f, &mut router, &stale),
                RequestResult::Rejected { .. }
            ),
            "old offer remains one-use"
        );
        assert!(
            matches!(
                submit(&f, &mut router, &fresh),
                RequestResult::Accepted { .. }
            ),
            "recommended Stop must preserve {next}"
        );
    }
}

#[tokio::test]
async fn native_preparation_without_a_send_keeps_the_typed_admission_failure() {
    let (f, mut router, works) = tournament().await;
    f.store
        .call(|db| {
            squad_core::admission::RunBudget::open(db, "native-room", None).unwrap();
            Ok(())
        })
        .unwrap();
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let work_id = work.work_id;
    let attempt = grant.work.attempt;
    f.store.call(move |db| {
        assert!(squad_store::accounting::generation_is_known_unsent(db, work_id, attempt)?);
        let counts: (i64, i64) = db.query_row(
            "SELECT (SELECT count(*) FROM attempts WHERE work_id=?1 AND attempt=?2),
                    (SELECT count(*) FROM admission_starts WHERE generation_work_id=?1 AND generation_attempt=?2)",
            rusqlite::params![work_id.to_string(), attempt], |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        assert_eq!(counts, (1, 0), "logical preparation is not a physical send");
        Ok(())
    }).unwrap();

    let mut error =
        squad_core::router::error(ErrorCode::COST_UNKNOWN, "Review this exact new quote");
    error.work_id = Some(work_id);
    error.contest_id = work.contest_id;
    assert!(matches!(
        executor(
            &mut router,
            owner.clone(),
            ExecutorRequest::Failed {
                work_id,
                attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error: error.clone(),
                repair: None,
            }
        ),
        RequestResult::Accepted { .. }
    ));
    f.store
        .call(move |db| {
            let (status, raw, may_have_started): (String, String, bool) = db.query_row(
                "SELECT status,error_json,provider_may_have_started FROM work WHERE work_id=?",
                [work_id.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(status, "failed");
            assert!(!may_have_started);
            let committed: ErrorPayload = serde_json::from_str(&raw)?;
            assert_eq!(
                committed, error,
                "preserve the typed admission error and its review choices"
            );
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn late_physical_receipt_uses_its_saved_day_and_keeps_the_latest_result() {
    historical_account_receipt(false).await;
}

#[tokio::test]
async fn late_physical_receipt_crosses_older_limit_while_newer_wire_is_sending() {
    historical_account_receipt(true).await;
}

async fn historical_account_receipt(newer_is_sending: bool) {
    const EARLIER: &str = "2000-01-01";
    const LATEST: &str = "2000-01-02";
    const EARLIER_AT: &str = "2000-01-01T23:59:59Z";
    const LATEST_AT: &str = "2000-01-02T00:00:01Z";
    let (f, mut router, works) = tournament().await;
    f.store
        .call(|db| {
            squad_core::admission::RunBudget::open(db, "native-room", None).unwrap();
            Ok(())
        })
        .unwrap();
    let (work, owner) = &works[0];
    let grant = start(&mut router, work, owner);
    let work_id = work.work_id;
    let attempt = grant.work.attempt;
    // Seed a saved earlier estimate and a later completed send under the same
    // logical generation. The router, not the fixture, applies the correction.
    f.store.call(move |db| {
        let tx = db.transaction()?;
        squad_store::accounting::release_unstarted_work(&tx, work_id)?;
        tx.execute("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls)
                    VALUES (?1,7,0,0),(?2,13,0,0)", [EARLIER,LATEST])?;
        tx.execute("UPDATE admission_runs SET debited_micros=20 WHERE run_id='native-room'", [])?;
        for (ordinal, start, provider, day, sent_at, cost, estimated) in [
            (1, "older-start", "older-provider-id", EARLIER, EARLIER_AT, 7, true),
            (2, "newer-start", "newer-provider-id", LATEST, LATEST_AT, 13, false),
        ] {
            tx.execute(
                "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,
                    day,state,prepared_at,sent_at,provider_request_id,generation_work_id,generation_attempt,
                    settled_cost_micros,estimated,attempt_no)
                 VALUES (?1,'native-room','native-fixture',?1,?1,?2,?3,'settled',?4,?4,?5,?6,?7,?2,?8,?9)",
                rusqlite::params![start,cost,day,sent_at,provider,work_id.to_string(),attempt,estimated,ordinal],
            )?;
        }
        // A settled native generation retains its newest physical source
        // in the terminal marker so reconciliation can replay it safely.
        tx.execute(
            "UPDATE work SET scheduling_meta=json_set(scheduling_meta,?,'newer-start'),
                             provider_may_have_started=1 WHERE work_id=?",
            rusqlite::params![format!("$.nativeGenerations.\"{attempt}\".activeStart"),work_id.to_string()],
        )?;
        tx.execute("UPDATE attempts SET day=?1,started_at=?2,ended_at=?2,
                     provider_request_id='newer-provider-id',outcome='completed',
                     reported_cost_micros=13,settled_cost_micros=20,estimated_cost_usd=0.000007,
                     usage_json='{\"inputTokens\":2,\"outputTokens\":3,\"costUsd\":0.000013}'
                    WHERE work_id=?3 AND attempt=?4",
            rusqlite::params![LATEST,LATEST_AT,work_id.to_string(),attempt])?;
        if newer_is_sending {
            tx.execute(
                "UPDATE admission_starts SET state='sending',amount_micros=37,settled_cost_micros=NULL
                 WHERE start_id='newer-start'", [],
            )?;
            tx.execute("UPDATE spend_daily SET reserved_micros=37,unknown_calls=1 WHERE day=?", [LATEST])?;
            tx.execute("UPDATE admission_runs SET debited_micros=44 WHERE run_id='native-room'", [])?;
            tx.execute(
                "UPDATE attempts SET outcome='unknown',unresolved=1,ended_at=NULL,
                 reported_cost_micros=NULL,settled_cost_micros=7,usage_json=NULL
                 WHERE work_id=?1 AND attempt=?2",
                rusqlite::params![work_id.to_string(),attempt],
            )?;
        }
        tx.commit()?;
        Ok(())
    }).unwrap();

    let mut receipt = account(&grant, Some(0.000017));
    receipt.provider_request_id = Some("older-provider-id".into());
    receipt.day = LATEST.into();
    receipt.provider_metadata.insert(
        billing::NATIVE_SEND_START_ID_KEY.into(),
        serde_json::json!("older-start"),
    );
    let result = if newer_is_sending {
        squad_core::router::executor::account(&f.store, owner.clone(), grant.epoch, receipt, 12)
            .unwrap()
            .result
    } else {
        executor(
            &mut router,
            owner.clone(),
            ExecutorRequest::Account {
                fence: grant.fence,
                epoch: grant.epoch,
                record: receipt,
            },
        )
    };
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );

    f.store.call(move |db| {
        let latest: (String, String, String, i64) = db.query_row(
            "SELECT provider_request_id,day,outcome,settled_cost_micros FROM attempts
             WHERE work_id=? AND attempt=?", rusqlite::params![work_id.to_string(),attempt],
            |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
        )?;
        let (outcome, total, hold, unknown) =
            if newer_is_sending { ("unknown", 17, 37, 1) } else { ("completed", 30, 0, 0) };
        assert_eq!(latest, ("newer-provider-id".into(), LATEST.into(), outcome.into(), total));
        let old = squad_store::accounting::daily(db, EARLIER)?;
        assert_eq!((old.spent_micros, old.reserved_micros, old.unknown_calls), (17, 0, 0));
        let current = squad_store::accounting::daily(db, LATEST)?;
        assert_eq!((current.spent_micros, current.reserved_micros, current.unknown_calls), (13, hold, unknown));
        if newer_is_sending {
            let saved: (String, i64, Option<i64>) = db.query_row(
                "SELECT state,amount_micros,settled_cost_micros FROM admission_starts WHERE start_id='newer-start'",
                [],
                |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
            )?;
            assert_eq!(saved, ("sending".into(), 37, None));
        }
        let corrected: (i64, bool) = db.query_row(
            "SELECT settled_cost_micros,estimated FROM admission_starts WHERE start_id='older-start'",
            [], |r| Ok((r.get(0)?,r.get(1)?)),
        )?;
        assert_eq!(corrected, (17,false));
        let debit: i64 = db.query_row("SELECT debited_micros FROM admission_runs WHERE run_id='native-room'",[],|r|r.get(0))?;
        assert_eq!(debit, if newer_is_sending { 54 } else { 30 });
        let raw: String = db.query_row(
            "SELECT payload FROM events WHERE kind='usage.record' AND json_extract(payload,'$.workId')=?
             ORDER BY seq DESC LIMIT 1", [work_id.to_string()], |r| r.get(0),
        )?;
        let emitted: UsageRecord = serde_json::from_str(&raw)?;
        assert_eq!(emitted.provider_request_id.as_deref(),Some("older-provider-id"));
        assert_eq!(emitted.day, EARLIER);
        assert_eq!(emitted.started_at, EARLIER_AT.parse::<DateTime>().unwrap());
        assert_eq!(emitted.provider_metadata[billing::NATIVE_SEND_START_ID_KEY], "older-start");
        assert_eq!(billing::reported_cost_usd(&emitted), Some(0.000017));
        assert!(emitted.estimated_cost_usd.is_none());
        let notice: String = db.query_row(
            "SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice'
             AND json_extract(payload,'$.code')=? AND json_extract(payload,'$.workId')=?
             ORDER BY seq DESC LIMIT 1",
            rusqlite::params![
                if newer_is_sending { billing::CORRECTION_NOTICE_CODE } else { billing::COST_CORRECTION_NOTICE_CODE },
                work_id.to_string()
            ],
            |r| r.get(0),
        )?;
        let expected = if newer_is_sending {
            billing::correction_notice_text(work_id, EARLIER, 17, 12)
        } else {
            billing::cost_correction_notice_text(work_id, 7, 17, true)
        };
        assert_eq!(notice, expected);
        Ok(())
    }).unwrap();
}
