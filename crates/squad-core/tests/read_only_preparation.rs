#[path = "support/m6_room.rs"]
mod support;
use rusqlite::{Connection, OpenFlags};
use squad_core::router::prepared_action::{PreparationCoverage, prepare_action};
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};

fn readonly(f: &Fixture) -> Connection {
    Connection::open_with_flags(
        f.config.data_dir.join("squad.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}
fn counts(db: &Connection) -> (i64, i64, i64, i64, i64, i64) {
    db.query_row("SELECT (SELECT COUNT(*) FROM events),(SELECT COUNT(*) FROM work),(SELECT COUNT(*) FROM superseded),(SELECT COUNT(*) FROM attempts),(SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily),(SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap()
}

#[tokio::test]
async fn preparation_renders_real_ordinary_work_without_writing_original_or_posting() {
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let db = readonly(&f);
    let before = counts(&db);
    let posts = f.fake.captured_bodies().await.len();
    let prepared = prepare_action(
        &db,
        &f.config,
        f.request("@member0 PREPARE_WITHOUT_ORIGINAL_WORK"),
    )
    .unwrap();
    assert_eq!(
        prepared.coverage(),
        PreparationCoverage::FirstGenerationOnly
    );
    assert_eq!(prepared.work().len(), 1);
    assert!(
        prepared.work()[0]
            .request()
            .messages
            .iter()
            .any(|m| m.content.contains("PREPARE_WITHOUT_ORIGINAL_WORK"))
    );
    assert!(
        prepared.work()[0].request().body().unwrap()["max_tokens"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(counts(&db), before);
    assert_eq!(f.fake.captured_bodies().await.len(), posts);
    prepared.validate_current(&db, &f.config).unwrap();
    let mut changed = f.config.clone();
    changed.agents[0].persona.push_str(" changed");
    assert!(prepared.validate_current(&db, &changed).is_err());
    f.db()
        .execute("UPDATE catalog SET supported_params_json='[]'", [])
        .unwrap();
    assert!(prepared.validate_current(&db, &f.config).is_err());
}

#[tokio::test]
async fn prepared_ordinary_request_matches_native_wire_material() {
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    let db = readonly(&f);
    let action = f.request("@member0 compare prepared and dispatched content");
    let prepared = prepare_action(&db, &f.config, action.clone()).unwrap();
    let expected = prepared.work()[0].request().body().unwrap();
    f.fake
        .completions(vec![streaming("actual answer", "stop")])
        .await;
    room.submit(action).await;
    f.finals(1).await;
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 1);
    for key in [
        "model",
        "messages",
        "max_tokens",
        "reasoning",
        "response_format",
    ] {
        assert_eq!(expected[key], bodies[0][key], "provider field {key}");
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn retry_and_regen_prepare_fresh_ids_but_preserve_original_rows() {
    for retry in [true, false] {
        let f = Fixture::with_roster(1).await;
        f.fake
            .completions(if retry {
                vec![provider_error(503), provider_error(503)]
            } else {
                vec![streaming("retained original answer", "stop")]
            })
            .await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(f.request("@member0 ORIGINAL_ACTION_MUST_REMAIN_UNCHANGED"))
            .await;
        if retry {
            f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
                .await;
        } else {
            f.finals(1).await;
        }
        room.shutdown().await.unwrap();
        let db = readonly(&f);
        let before = counts(&db);
        let posts = f.fake.captured_bodies().await.len();
        let old: WorkId = db
            .query_row("SELECT work_id FROM work LIMIT 1", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap()
            .parse()
            .unwrap();
        let action = if retry {
            Request::Retry {
                request_id: EventId::new(),
                work_id: old,
            }
        } else {
            Request::Regen {
                request_id: EventId::new(),
                message_id: None,
            }
        };
        let prepared = prepare_action(&db, &f.config, action).unwrap();
        assert_eq!(
            prepared.coverage(),
            PreparationCoverage::FirstGenerationOnly
        );
        assert_eq!(prepared.work().len(), 1);
        assert_ne!(prepared.work()[0].work_id(), old);
        assert!(
            prepared.work()[0]
                .request()
                .messages
                .iter()
                .any(|m| m.content.contains("ORIGINAL_ACTION_MUST_REMAIN_UNCHANGED"))
        );
        assert_eq!(counts(&db), before);
        assert_eq!(f.fake.captured_bodies().await.len(), posts);
        prepared.validate_current(&db, &f.config).unwrap();
    }
}

#[tokio::test]
async fn explicit_retry_of_unknown_paid_reply_requires_a_fresh_review() {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.ordinary_confirm_micros = 10_000_000;
    f.fake
        .completions(vec![
            raw_sse(event(
                serde_json::json!({"choices":[{"delta":{"content":"interrupted"}}]}),
            )),
            streaming("freshly approved reply", "stop"),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let marker = "RETRY_THE_ORIGINAL_DRAFT";
    let first = room.submit(f.request(&format!("@member0 {marker}"))).await;
    assert!(matches!(first, RequestResult::Accepted { .. }), "{first:?}");
    f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed' AND json_extract(scheduling_meta,'$.resultUnknown')=1") == 1).await;
    let db = readonly(&f);
    let work_id: String = db
        .query_row("SELECT work_id FROM work", [], |row| row.get(0))
        .unwrap();
    let (_, work, superseded, attempts, spent, reserved) = counts(&db);
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    let result = room
        .submit(Request::Retry {
            request_id: EventId::new(),
            work_id: work_id.parse().unwrap(),
        })
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = result
    else {
        panic!("retry must return a new quote: {result:?}");
    };
    assert_eq!(review.quote.price_class, AdmissionPriceClass::Paid);
    assert!(review.quote.upper_bound_micros > 0);
    let (_, next_work, next_superseded, next_attempts, next_spent, next_reserved) = counts(&db);
    assert_eq!(
        (
            next_work,
            next_superseded,
            next_attempts,
            next_spent,
            next_reserved
        ),
        (work, superseded, attempts, spent, reserved)
    );
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    let result = room
        .submit(Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: review.run_id,
            confirm: true,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.finals(1).await;
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 2);
    assert_eq!(bodies[1]["messages"], bodies[0]["messages"]);
    assert!(bodies[1]["messages"].to_string().contains(marker));
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn native_probe_preparation_preserves_pending_confirmation_without_confirming_it() {
    let mut f = Fixture::with_roster(4).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let db = readonly(&f);
    let before = counts(&db);
    let prepared = prepare_action(
        &db,
        &f.config,
        f.request("@all $probe Canonical observation"),
    )
    .unwrap();
    assert_eq!(
        prepared.coverage(),
        PreparationCoverage::CanonicalPlanningOnly
    );
    assert!(matches!(
        prepared.canonical_planning_result(),
        RequestResult::PendingConfirmation { .. }
    ));
    assert!(
        prepared.work().is_empty(),
        "unknown future inputs are never fabricated as ChatRequests"
    );
    assert_eq!(counts(&db), before);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn complete_ordinary_quote_covers_each_recipient_and_logical_retry() {
    use squad_core::admission::{DispatchContract, DispatchSpec};
    let f = Fixture::with_roster(2).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let db = readonly(&f);
    let before = counts(&db);
    let action = f.request("@all quote both ordinary members and their retries");
    let first = prepare_action(&db, &f.config, action.clone()).unwrap();
    let second = prepare_action(&db, &f.config, action).unwrap();
    let quote = first.ordinary_job_quote(&db, &f.config).unwrap();
    assert_eq!(first.work().len(), 2);
    let first_cost: u64 = first
        .work()
        .iter()
        .enumerate()
        .map(|(index, work)| {
            DispatchContract::build(
                &db,
                DispatchSpec {
                    job_id: "cost-check".into(),
                    scope: index.to_string(),
                    request: work.request().clone(),
                },
            )
            .unwrap()
            .quote()
            .upper_bound_micros()
        })
        .sum();
    assert!(first_cost > 0);
    assert_eq!(
        quote.upper_bound_micros(),
        first_cost * u64::from(constants::REPLY_ATTEMPTS)
    );
    assert_eq!(quote, second.ordinary_job_quote(&db, &f.config).unwrap());
    assert_eq!(counts(&db), before);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn complete_ordinary_job_funds_once_and_materializes_only_after_exact_approval() {
    use squad_core::{
        admission::{AdmissionPolicy, RunBudget, lookup_review},
        router::prepared_action::PreparedOrdinaryDecision,
    };

    let f = Fixture::with_roster(2).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let source = readonly(&f);
    let action = f.request("@all quote and fund both ordinary replies");
    let request_id = squad_core::router::request_id(&action);
    let prepared = prepare_action(&source, &f.config, action).unwrap();
    let quote = prepared.ordinary_job_quote(&source, &f.config).unwrap();
    let bound = quote.upper_bound_micros();
    let run_id = request_id.to_string();
    let policy = AdmissionPolicy {
        daily_limit_micros: 20_000_000,
        confirmation_threshold_micros: bound - 1,
        force_review: false,
    };
    let mut db = f.db();
    let review_request = EventId::new();
    let mut receipt = None;
    let before = counts(&db);
    squad_store::commit::commit(&mut db, review_request, "me", "review-only", |tx, group| {
        let mut run = RunBudget::open_in(tx, &run_id, Some(bound)).unwrap();
        let PreparedOrdinaryDecision::NeedsApproval { review, .. } =
            prepared.fund_ordinary_in(tx, group, &mut run, &f.config, &policy, None)?
        else {
            panic!("a whole job above threshold needs an exact review");
        };
        assert_eq!(review.quote(), &quote);
        receipt = Some(review.receipt_id().to_owned());
        Ok(group.accepted(review_request))
    })
    .unwrap();
    assert_eq!(counts(&db), before);
    let approval = lookup_review(&db, &receipt.unwrap())
        .unwrap()
        .accept(&db)
        .unwrap();
    squad_store::commit::commit(
        &mut db,
        request_id,
        "me",
        "confirmed-whole-job",
        |tx, group| {
            let mut run = RunBudget::open_in(tx, &run_id, Some(bound)).unwrap();
            let PreparedOrdinaryDecision::Run(work) = prepared.fund_ordinary_in(
                tx,
                group,
                &mut run,
                &f.config,
                &policy,
                Some(approval),
            )?
            else {
                panic!("the exact approved job should materialize once");
            };
            assert_eq!(work.len(), 2);
            assert_eq!(run.remaining(tx).unwrap(), Some(0));
            Ok(group.accepted(request_id))
        },
    )
    .unwrap();
    let ledger: (i64, i64, i64, i64) = db.query_row(
        "SELECT (SELECT COALESCE(SUM(held_micros),0) FROM admission_jobs),
                (SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily),
                (SELECT COUNT(*) FROM work WHERE json_extract(scheduling_meta,'$.nativeJob.runId')=?),
                (SELECT COUNT(*) FROM admission_starts)",
        [&run_id], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
    ).unwrap();
    assert_eq!(ledger, (bound as i64, bound as i64, 2, 0));
    assert!(f.fake.captured_bodies().await.is_empty());
}

async fn prepared_question_router(f: &Fixture, threshold: f64) -> squad_core::router::Router {
    use std::collections::BTreeMap;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let path = f.config.data_dir.join("squad.db");
    let store = squad_store::Store::open(path).unwrap();
    let paid: BTreeMap<_, _> = f
        .config
        .agents
        .iter()
        .map(|agent| (agent.model.clone(), true))
        .collect();
    let choices = serde_json::json!({"room":paid}).to_string();
    store.call(move |db| {
        squad_core::admission::RunBudget::open(db,"native-room",None).unwrap();
        db.execute("UPDATE startup_resolution SET snapshot_json=json_set(snapshot_json,'$.roomProbeChoices',json(?))",[choices])?;
        Ok(())
    }).unwrap();
    let roster = f
        .config
        .agents
        .iter()
        .map(|agent| agent.nick.clone())
        .collect();
    let bindings = f
        .config
        .agents
        .iter()
        .map(|agent| {
            (
                agent.nick.to_string(),
                ExecutorBinding {
                    model: Text::diagnostic(agent.model.clone()),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .collect();
    let mut router = squad_core::router::Router::new(store, roster, bindings, 20_000_000)
        .unwrap()
        .with_confirmation_threshold(threshold)
        .unwrap();
    router.engine_config = Some(f.config.clone());
    router
}

fn price_question_above_ordinary_threshold(f: &Fixture) {
    f.db()
        .execute(
            "UPDATE catalog SET pricing_json=json_set(pricing_json,'$.completion','0.001')
         WHERE slug='fixture/member0'",
            [],
        )
        .unwrap();
}

fn question(f: &Fixture, body: &str) -> Request {
    let Request::UserMessage { input, parsed, .. } = f.request(body) else {
        panic!("ordinary fixture")
    };
    Request::QuestionStart {
        input,
        parsed,
        preconfirmed: false,
    }
}

#[tokio::test]
async fn within_limit_question_has_no_review_or_extra_confirmation() {
    let f = Fixture::with_roster(1).await;
    let mut router = prepared_question_router(&f, 0.0).await;
    let submit = question(&f, "@member0 fund a small ordinary question");
    let outcome = router.process(submit, None).unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{:?}",
        outcome.result
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM room_questions WHERE status='pending_confirmation'"),
        0
    );
    assert_eq!(
        f.scalar(
            "SELECT COUNT(*) FROM work WHERE json_type(scheduling_meta,'$.nativeJob')='object'"
        ),
        1
    );
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn above_limit_question_reopens_review_and_requires_the_same_exact_receipt() {
    let f = Fixture::with_roster(1).await;
    let mut router = prepared_question_router(&f, 20.0).await;
    price_question_above_ordinary_threshold(&f);
    let submit = question(&f, "@member0 save exact review without starting");
    let run = squad_core::router::request_id(&submit);
    let outcome = router.process(submit, None).unwrap();
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = outcome.result
    else {
        panic!("question review required: {:?}", outcome.result);
    };
    assert_eq!(review.run_id, run);
    assert_eq!(review.reason, QuestionReviewReason::AboveThreshold);
    assert!(
        review.quote.upper_bound_micros
            > squad_core::admission::DEFAULT_ORDINARY_CONFIRMATION_MICROS
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert_eq!(
        f.scalar("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily"),
        0
    );
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let snapshot = squad_core::state::snapshot(
        &readonly(&f),
        &[f.config.agents[0].nick.clone()],
        &Default::default(),
        &day,
        20_000_000,
    )
    .unwrap();
    assert_eq!(
        snapshot.pending_preflights,
        vec![PendingPreflight::Question(review.clone())]
    );
    drop(router);
    let room = f.open(OpenMode::Interactive).await;
    let reopened = room.question(run).await.unwrap().unwrap();
    assert_eq!(reopened["review"], serde_json::to_value(&review).unwrap());
    room.shutdown().await.unwrap();
    let mut router = prepared_question_router(&f, 20.0).await;
    price_question_above_ordinary_threshold(&f);
    let wrong = router.process(
        Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: EventId::new(),
            confirm: true,
        },
        None,
    );
    assert!(!matches!(wrong,Ok(outcome) if matches!(outcome.result,RequestResult::Accepted{..})));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    let confirmed = router
        .process(
            Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: run,
                confirm: true,
            },
            None,
        )
        .unwrap();
    assert!(
        matches!(confirmed.result, RequestResult::Accepted { .. }),
        "{:?}",
        confirmed.result
    );
    let raw: (String, String, bool) = f
        .db()
        .query_row(
            "SELECT run_id,fingerprint,consumed FROM admission_approvals WHERE approval_id=?",
            [&review.receipt_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(raw, (run.to_string(), review.quote.fingerprint, true));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 1);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn changed_or_expired_question_review_has_recovery_and_creates_no_work() {
    for reason in [QuestionReviewReason::Changed, QuestionReviewReason::Expired] {
        let f = Fixture::with_roster(1).await;
        let mut router = prepared_question_router(&f, 20.0).await;
        price_question_above_ordinary_threshold(&f);
        let action = question(&f, "@member0 the reviewed question");
        let run = squad_core::router::request_id(&action);
        let pending = router.process(action, None).unwrap();
        assert!(matches!(
            pending.result,
            RequestResult::PendingConfirmation {
                preflight: PendingPreflight::Question(_),
                ..
            }
        ));
        match reason {
            QuestionReviewReason::Changed => {
                f.db().execute("UPDATE catalog SET pricing_json=json_set(pricing_json,'$.prompt','0.000002') WHERE slug='fixture/member0'",[]).unwrap();
            }
            QuestionReviewReason::Expired => {
                f.db().execute("UPDATE room_questions SET expires_at='2020-01-01T00:00:00Z',request_json=json_set(request_json,'$.review.expiresAt','2020-01-01T00:00:00Z')",[]).unwrap();
            }
            _ => unreachable!(),
        }
        let result = router
            .process(
                Request::QuestionConfirm {
                    request_id: EventId::new(),
                    run_id: run,
                    confirm: true,
                },
                None,
            )
            .unwrap();
        let RequestResult::Rejected { error, .. } = result.result else {
            panic!("changed review must stop")
        };
        let recovery = error.recovery.unwrap();
        assert_eq!(
            recovery.details["reason"],
            serde_json::to_value(reason).unwrap()
        );
        assert_eq!(
            recovery
                .options
                .iter()
                .map(|o| o.key.as_str())
                .collect::<Vec<_>>(),
            ["r", "Esc"]
        );
        assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
        assert_eq!(
            f.scalar("SELECT COUNT(*) FROM admission_approvals WHERE consumed=1"),
            0
        );
    }
}

#[tokio::test]
async fn approved_ordinary_job_transfers_its_scope_to_the_native_post_without_charging_twice() {
    assert_ordinary_prepaid_native_send(true).await;
}

#[tokio::test]
async fn ordinary_job_admitted_at_its_quote_needs_no_second_review_to_send() {
    assert_ordinary_prepaid_native_send(false).await;
}

async fn assert_ordinary_prepaid_native_send(approve: bool) {
    use futures::StreamExt;
    use squad_agents::openrouter::{OpenRouterClient, StreamEvent};
    use squad_core::admission::{
        AdmissionOwner, AdmissionPolicy, NativeSendDecision, RunBudget, decide_native_send_in,
        prepare_native_generation_in,
    };

    let f = Fixture::with_roster(1).await;
    let mut router = prepared_question_router(&f, 0.0).await;
    if approve {
        price_question_above_ordinary_threshold(&f);
    }
    let action = question(&f, "@member0 run with only the original funded scopes");
    let id = squad_core::router::request_id(&action);
    let prepared = prepare_action(&readonly(&f), &f.config, action.clone()).unwrap();
    let request = prepared.work()[0].request().clone();
    let bound = prepared
        .ordinary_job_quote(&readonly(&f), &f.config)
        .unwrap()
        .upper_bound_micros();
    let outcome = router.process(action, None).unwrap();
    if approve {
        assert!(matches!(
            outcome.result,
            RequestResult::PendingConfirmation { .. }
        ));
        let confirmed = router
            .process(
                Request::QuestionConfirm {
                    request_id: EventId::new(),
                    run_id: id,
                    confirm: true,
                },
                None,
            )
            .unwrap();
        assert!(matches!(confirmed.result, RequestResult::Accepted { .. }));
    } else {
        assert!(matches!(outcome.result, RequestResult::Accepted { .. }));
        assert_eq!(f.scalar("SELECT COUNT(*) FROM admission_approvals"), 0);
    }
    drop(router);
    let mut db = f.db();
    let now = chrono::Utc::now();
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let work: String = db
        .query_row("SELECT work_id FROM work", [], |row| row.get(0))
        .unwrap();
    let expected = bound as i64;
    let ledger = |db: &Connection| {
        db.query_row(
            "SELECT reserved_micros, (SELECT debited_micros FROM admission_runs WHERE run_id=?)
             FROM spend_daily WHERE day=?",
            rusqlite::params![id.to_string(), day],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
        )
        .unwrap()
    };
    let tx = db.transaction().unwrap();
    let mut grant = squad_store::leases::claim(
        &tx,
        work.parse().unwrap(),
        &ExecutorKey::Member(f.config.agents[0].nick.clone()),
        now,
        None,
    )
    .unwrap()
    .unwrap();
    assert_eq!(ledger(&tx), (expected, expected));
    let hold = prepare_native_generation_in(
        &tx,
        &mut grant,
        now,
        &day,
        Some(squad_agents::context::estimate_request(&request)),
        20_000_000,
    )
    .unwrap();
    assert!(hold.prepaid().is_some());
    assert_eq!(ledger(&tx), (expected, expected));
    let mut run = RunBudget::open_in(&tx, &id.to_string(), None).unwrap();
    let policy = AdmissionPolicy {
        daily_limit_micros: 20_000_000,
        confirmation_threshold_micros: 0,
        force_review: false,
    };
    let decision = decide_native_send_in(&tx, &mut run, &grant, request, &policy, None);
    let NativeSendDecision::Run(grant) = decision else {
        panic!("prepaid scope refused: {decision:?}")
    };
    assert_eq!(ledger(&tx), (expected, expected));
    tx.commit().unwrap();
    f.fake
        .completions(vec![streaming("paid once", "stop")])
        .await;
    let store = squad_store::Store::open(f.config.data_dir.join("squad.db")).unwrap();
    let owner = AdmissionOwner::new(store, policy);
    let client = OpenRouterClient::new(&f.fake.base_url(), "fixture").unwrap();
    let events = grant
        .start_provider(&owner, &client, tokio_util::sync::CancellationToken::new())
        .collect::<Vec<_>>()
        .await;
    assert!(
        events
            .iter()
            .any(|event| matches!(event, StreamEvent::Complete { .. })),
        "{events:?}"
    );
    assert_eq!(f.fake.captured_bodies().await.len(), 1);
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM admission_starts WHERE state='settled'"),
        1
    );
}

#[tokio::test]
async fn bounded_question_submission_preserves_its_ceiling_as_part_of_request_identity() {
    use squad_core::room::QuestionAdmissionOptions;
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    let mut db = f.db();
    squad_core::admission::RunBudget::open(&mut db, "native-room", None).unwrap();
    let action = question(&f, "@member0 reject without increasing the caller ceiling");
    let id = squad_core::router::request_id(&action);
    let result = room
        .submit_bounded_question(
            action.clone(),
            QuestionAdmissionOptions {
                replace_review: None,
                ceiling_micros: Some(0),
                force_review: false,
            },
        )
        .await;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("zero ceiling admitted: {result:?}")
    };
    assert!(
        error
            .text
            .as_str()
            .contains("caller's hard spending ceiling"),
        "{error:?}"
    );
    let saved: (i64, i64) = db
        .query_row(
            "SELECT ceiling_micros,debited_micros FROM admission_runs WHERE run_id=?",
            [id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(saved, (0, 0));
    let result = room
        .submit_bounded_question(
            action,
            QuestionAdmissionOptions {
                replace_review: None,
                ceiling_micros: Some(20_000_000),
                force_review: false,
            },
        )
        .await;
    assert!(
        matches!(result, RequestResult::Rejected {error,..} if error.code == ErrorCode::IDEMPOTENCY_CONFLICT)
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn exact_ordinary_preparation_keeps_the_available_recipient_when_an_unrelated_model_is_down()
{
    let f = Fixture::with_roster(2).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    f.db()
        .execute("DELETE FROM models WHERE nick IN ('member1','judge')", [])
        .unwrap();
    let db = readonly(&f);
    let prepared = prepare_action(
        &db,
        &f.config,
        f.request("@member0 only one available seat is needed"),
    )
    .unwrap();
    assert_eq!(prepared.work().len(), 1);
    assert!(
        prepared
            .ordinary_job_quote(&db, &f.config)
            .unwrap()
            .upper_bound_micros()
            > 0
    );
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn configured_half_dollar_threshold_reviews_a_one_dollar_ordinary_quote() {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.ordinary_confirm_micros = 500_000;
    let mut router = prepared_question_router(&f, 20.0).await;
    let action = question(&f, "@member0 quote exactly a dollar");
    let prepared = prepare_action(&readonly(&f), &f.config, action.clone()).unwrap();
    let output = prepared.work()[0].request().body().unwrap()["max_tokens"]
        .as_u64()
        .unwrap();
    // Put each retry scope inside the half-dollar rounding interval.
    let scope_usd = (500_000.0 - 0.25) / 1_000_000.0;
    let rate = format!("{:.15}", scope_usd / output as f64);
    f.db()
        .execute(
            "UPDATE catalog SET pricing_json=json_set(pricing_json,'$.prompt','0','$.completion',?)
         WHERE slug='fixture/member0'",
            [rate],
        )
        .unwrap();
    let outcome = router.process(action, None).unwrap();
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = outcome.result
    else {
        panic!("ordinary review missing: {:?}", outcome.result)
    };
    assert_eq!(review.reason, QuestionReviewReason::AboveThreshold);
    assert_eq!(review.quote.upper_bound_micros, 1_000_000);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn queue_full_commits_input_without_a_native_quote_or_reservation() {
    let f = Fixture::with_roster(1).await;
    let mut router = prepared_question_router(&f, 0.0).await;
    let first = router
        .process(question(&f, "@member0 fill the queue"), None)
        .unwrap();
    assert!(matches!(first.result, RequestResult::Accepted { .. }));
    let db = f.db();
    let first_work: String = db
        .query_row("SELECT work_id FROM work", [], |r| r.get(0))
        .unwrap();
    let (template, binding) = squad_store::work::template(&db, first_work.parse().unwrap())
        .unwrap()
        .unwrap();
    for _ in 1..constants::AGENT_QUEUE_DEPTH {
        let mut work = template.clone();
        work.work_id = WorkId::new();
        work.message_id = MessageId::new();
        squad_store::work::insert(&db, &work, &binding, None).unwrap();
    }
    let jobs = f.scalar("SELECT COUNT(*) FROM admission_jobs");
    let outcome = router
        .process(question(&f, "@member0 save this while busy"), None)
        .unwrap();
    assert!(
        matches!(outcome.result, RequestResult::Accepted { .. }),
        "{:?}",
        outcome.result
    );
    assert!(outcome.events.iter().any(|event| matches!(&event.content,
        EnvelopePayload::Error(error) if error.code == ErrorCode::AGENT_QUEUE_FULL)));
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work"),
        constants::AGENT_QUEUE_DEPTH as i64
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM admission_jobs"), jobs);
    assert!(f.fake.captured_bodies().await.is_empty());
}

fn seed_held_debate(f: &Fixture) -> ContestId {
    let contest = ContestId::new();
    let state = DebateState {
        debate_id: contest,
        state: DebateStatus::RoundRunning,
        debaters: ["member0".parse().unwrap(), "member2".parse().unwrap()],
        round: 1,
        total_rounds: 1,
        judge_model: "fixture/judge".into(),
        judge_requested: false,
        state_version: 1,
        terminal_reason: None,
        case_id: None,
        case_ids: vec![],
    };
    f.db()
        .execute(
            "INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active)
         VALUES(?,'debate',1,1,?,1)",
            rusqlite::params![contest.to_string(), serde_json::to_string(&state).unwrap()],
        )
        .unwrap();
    contest
}

#[tokio::test]
async fn imported_held_ordinary_row_releases_without_inventing_a_receipt() {
    let f = Fixture::with_roster(3).await;
    let mut router = prepared_question_router(&f, 0.0).await;
    let outcome = router
        .process(question(&f, "@member0 imported held input"), None)
        .unwrap();
    assert!(matches!(outcome.result, RequestResult::Accepted { .. }));
    let contest = seed_held_debate(&f);
    let jobs = f.scalar("SELECT COUNT(*) FROM admission_jobs");
    let mut db = f.db();
    let tx = db.transaction().unwrap();
    assert_eq!(
        tx.execute(
            "UPDATE work SET held_by_contest_id=?,runnable=0,history_through=NULL,
         scheduling_meta=json_remove(scheduling_meta,'$.nativeJob','$.work.historyThrough')
         WHERE target='member0'",
            [contest.to_string()],
        )
        .unwrap(),
        1
    );
    squad_store::history::release(&tx, contest).unwrap();
    tx.commit().unwrap();
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work WHERE target='member0' AND runnable=1 AND held_by_contest_id IS NULL AND json_type(scheduling_meta,'$.nativeJob') IS NULL"), 1);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM admission_jobs"), jobs);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn mixed_ordinary_message_waits_for_one_complete_quote() {
    let mut f = Fixture::with_roster(3).await;
    f.config.budget.ordinary_confirm_micros = 0;
    let mut router = prepared_question_router(&f, 0.0).await;
    let contest = seed_held_debate(&f);
    let body = "@all one member is held and another is immediately ready";
    let before = counts(&f.db());
    let request = f.request(body);
    let id = squad_core::router::request_id(&request);
    let outcome = router.process(request, None).unwrap();
    let RequestResult::Rejected { error, .. } = outcome.result else {
        panic!("expected whole-message refusal: {:?}", outcome.result);
    };
    assert_eq!(error.code, ErrorCode::DEBATE_BUSY);
    let options = error
        .recovery
        .expect("a labelled way to keep the draft")
        .options;
    assert_eq!(options.len(), 2);
    assert!(options[0].selected);
    assert_eq!(
        options[0].label,
        "Wait until the contest ends, then send (recommended)"
    );
    let receipt: String = f
        .db()
        .query_row(
            "SELECT result_json FROM receipts WHERE request_id=?",
            [id.to_string()],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        !receipt.contains(body),
        "the refusal can suggest waiting without saving the user's local draft"
    );
    assert!(options[0].draft.is_none());
    assert_eq!(options[1].action, RecoveryAction::Cancel);
    assert_eq!(counts(&f.db()), before);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM deferred_history"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    f.db()
        .execute(
            "UPDATE contests SET active=0 WHERE contest_id=?",
            [contest.to_string()],
        )
        .unwrap();
    let outcome = router.process(f.request(body), None).unwrap();
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = outcome.result
    else {
        panic!("expected a fresh whole-job quote: {:?}", outcome.result);
    };
    assert!(review.quote.upper_bound_micros > 0);
    let outcome = router
        .process(
            Request::QuestionConfirm {
                request_id: EventId::new(),
                run_id: review.run_id,
                confirm: true,
            },
            None,
        )
        .unwrap();
    assert!(matches!(outcome.result, RequestResult::Accepted { .. }));
    assert_eq!(
        f.scalar(
            "SELECT COUNT(*) FROM work WHERE json_type(scheduling_meta,'$.nativeJob')='object'"
        ),
        3
    );
    assert_eq!(
        f.scalar(
            "SELECT COUNT(DISTINCT json_extract(scheduling_meta,'$.nativeJob.jobId')) FROM work"
        ),
        1
    );
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn legacy_retry_without_saved_price_choice_requires_explicit_paid_review() {
    let f = Fixture::with_roster(1).await;
    let mut router = prepared_question_router(&f, 0.0).await;
    let first = router
        .process(question(&f, "@member0 retain the original binding"), None)
        .unwrap();
    assert!(matches!(first.result, RequestResult::Accepted { .. }));
    let db = f.db();
    let work_id: String = db
        .query_row("SELECT work_id FROM work", [], |r| r.get(0))
        .unwrap();
    // Represent an imported terminal work row from before price-class metadata,
    // with no earlier native funding authority.
    db.execute(
        "UPDATE work SET status='failed',runnable=0,scheduling_meta=json_remove(
            scheduling_meta,'$.selectedPriceClass','$.selectedPriceModel','$.nativeJob')",
        [],
    )
    .unwrap();
    let before = f.scalar("SELECT COUNT(*) FROM admission_jobs");
    let result = router
        .process(
            Request::Retry {
                request_id: EventId::new(),
                work_id: work_id.parse().unwrap(),
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(
            result,
            RequestResult::PendingConfirmation {
                preflight: PendingPreflight::Question(_),
                ..
            }
        ),
        "{result:?}"
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 1);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM admission_jobs"), before);
    assert!(f.fake.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn fresh_message_reviews_two_paid_replies_as_one_quote_before_dispatch() {
    let mut f = Fixture::with_roster(2).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    fn fresh(f: &Fixture, text: &str) -> Request {
        let Request::UserMessage { input, parsed, .. } = f.request(text) else {
            panic!("expected an ordinary message");
        };
        Request::FreshMessage { input, parsed }
    }
    let text = "price this whole fresh request before dispatch";
    let db = readonly(&f);
    let quote = |target: &str| {
        let action = f.request(&format!("{target} {text}"));
        prepare_action(&db, &f.config, action)
            .unwrap()
            .ordinary_job_quote(&db, &f.config)
            .unwrap()
            .upper_bound_micros()
    };
    let one = quote("@member0").max(quote("@member1"));
    let total = quote("@all");
    assert!(one > 0 && total > one);
    drop(db);
    f.config.budget.ordinary_confirm_micros = one;
    let room = f.open(OpenMode::Interactive).await;
    let outcome = room.submit(fresh(&f, &format!("@all {text}"))).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(review),
        ..
    } = outcome
    else {
        panic!("fresh aggregate review missing: {outcome:?}");
    };
    assert_eq!(review.reason, QuestionReviewReason::AboveThreshold);
    assert_eq!(review.quote.upper_bound_micros, total);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    let approved = room
        .submit(Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: review.run_id,
            confirm: true,
        })
        .await;
    assert!(
        matches!(approved, RequestResult::Accepted { .. }),
        "{approved:?}"
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work WHERE context_id LIKE 'followup:%'"),
        2
    );
    assert_eq!(
        f.scalar(
            "SELECT COUNT(*) FROM work WHERE json_type(scheduling_meta,'$.nativeJob')='object'"
        ),
        2
    );
    room.shutdown().await.unwrap();
}

fn literal_contest(f: &Fixture, command: &str) -> Request {
    let Request::UserMessage { input, parsed, .. } = f.request(command) else {
        panic!("fixture uses the canonical parser");
    };
    Request::ContestPreview {
        input,
        parsed,
        material: "Review the safety and durability of a pedestrian bridge.".into(),
        focus: Some("Identify design and maintenance tradeoffs.".into()),
    }
}

#[tokio::test]
async fn paid_peer_tournament_quote_is_read_only_and_confirms_one_capped_run() {
    let f = Fixture::with_roster(4).await;
    let room = f.open(OpenMode::OneShot).await;
    let command = literal_contest(&f, "$tournament literal review");
    let db = readonly(&f);
    let before = counts(&db);
    let posts = f.fake.captured_bodies().await.len();
    let quoted = room.quote_contest(command.clone(), None).await.unwrap();
    assert_eq!(quoted.kind, ContestKind::Tournament);
    assert!(quoted.maximum_micros > 0);
    assert_eq!(counts(&db), before);
    assert_eq!(f.scalar("SELECT COUNT(*) FROM contests"), 0);
    assert_eq!(f.fake.captured_bodies().await.len(), posts);
    assert!(
        room.quote_contest(command, Some(quoted.maximum_micros - 1))
            .await
            .is_err()
    );
    assert_eq!(counts(&db), before);
    let accepted = room.confirm_contest_quote(quoted.receipt_id).await;
    assert!(
        matches!(accepted, RequestResult::Accepted { .. }),
        "{accepted:?}"
    );
    let plan: String = db
        .query_row("SELECT plan_json FROM contests", [], |row| row.get(0))
        .unwrap();
    let plan: TournamentPreflight = serde_json::from_str(&plan).unwrap();
    assert_eq!(plan.base.settings["votingCalls"], 12);
    assert_eq!(
        plan.base.settings["remainingBudgetCapMicros"],
        quoted.maximum_micros
    );
    assert_eq!(
        squad_store::accounting::reported_micros(
            plan.base.settings["worstCaseUsd"].as_f64().unwrap()
        )
        .unwrap(),
        quoted.maximum_micros as i64,
    );
    assert!(matches!(
        room.confirm_contest_quote(quoted.receipt_id).await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM contests"), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn paid_direct_review_requires_a_fresh_receipt_after_catalog_changes() {
    let f = Fixture::with_roster(3).await;
    let room = f.open(OpenMode::OneShot).await;
    let command = literal_contest(&f, "@all $forge supplied material");
    let before = counts(&readonly(&f));
    let posts = f.fake.captured_bodies().await.len();
    let quote = room.quote_contest(command.clone(), None).await.unwrap();
    assert_eq!(quote.kind, ContestKind::Forge);
    assert!(quote.maximum_micros > 0);
    assert_eq!(counts(&readonly(&f)), before);
    f.db()
        .execute(
            "UPDATE catalog SET pricing_json=json_set(pricing_json,'$.completion','0.000003')",
            [],
        )
        .unwrap();
    assert!(matches!(
        room.confirm_contest_quote(quote.receipt_id).await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(counts(&readonly(&f)), before);
    assert_eq!(f.fake.captured_bodies().await.len(), posts);
    let refreshed = room.quote_contest(command, None).await.unwrap();
    assert!(refreshed.maximum_micros > quote.maximum_micros);
    let result = room.confirm_contest_quote(refreshed.receipt_id).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    assert_eq!(f.scalar("SELECT COUNT(*) FROM contests"), 1);
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn paid_direct_review_preflights_share_the_same_receipt_gate() {
    for (mode, kind) in [
        ("negative_nancy", ContestKind::NegativeNancy),
        ("blow_it_up", ContestKind::BlowItUp),
        ("grill", ContestKind::Grill),
    ] {
        let f = Fixture::with_roster(3).await;
        let room = f.open(OpenMode::OneShot).await;
        let request = if kind == ContestKind::Grill {
            let Request::UserMessage { input, .. } = f.request("@member0 review this material")
            else {
                panic!("fixture ordinary input");
            };
            Request::GrillPlanPreview {
                input,
                plan: "Build a pedestrian bridge using a staged inspection plan.".into(),
                participants: f
                    .config
                    .agents
                    .iter()
                    .map(|agent| agent.nick.clone())
                    .collect(),
                rounds: 2,
                focus: "Durability".into(),
            }
        } else {
            literal_contest(&f, &format!("@all ${mode} staged inspection plan"))
        };
        let quote = room.quote_contest(request, None).await.unwrap();
        assert_eq!(quote.kind, kind);
        assert!(quote.maximum_micros > 0);
        assert_eq!(f.scalar("SELECT COUNT(*) FROM contests"), 0);
        let result = room.confirm_contest_quote(quote.receipt_id).await;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{mode}: {result:?}"
        );
        let cap = f.scalar(
            "SELECT json_extract(plan_json,'$.settings.remainingBudgetCapMicros') FROM contests",
        );
        assert_eq!(cap, quote.maximum_micros as i64);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn refreshed_question_replaces_the_review_without_sending() {
    use squad_core::room::QuestionAdmissionOptions;
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    squad_core::admission::RunBudget::open(&mut f.db(), "native-room", None).unwrap();
    let result = room
        .submit_bounded_question(
            question(&f, "@member0 review before sending"),
            QuestionAdmissionOptions {
                replace_review: None,
                ceiling_micros: Some(20_000_000),
                force_review: true,
            },
        )
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(original),
        ..
    } = result
    else {
        panic!("expected a review: {result:?}");
    };
    // Interrupt the writer where retirement follows replacement insertion.
    // A rollback must leave only the original review.
    f.db()
        .execute_batch(
            "CREATE TRIGGER fixture_stop_at_retirement BEFORE UPDATE OF status ON room_questions
         WHEN NEW.status='cancelled' BEGIN SELECT RAISE(ABORT, 'fixture interruption'); END;",
        )
        .unwrap();
    assert!(matches!(
        room.refresh_question(original.run_id).await,
        RequestResult::Rejected { .. }
    ));
    let pending = room.state().await.pending_preflights;
    assert!(
        matches!(pending.as_slice(), [PendingPreflight::Question(q)] if q.run_id == original.run_id)
    );
    f.db()
        .execute_batch("DROP TRIGGER fixture_stop_at_retirement;")
        .unwrap();
    let (first, second) = tokio::join!(
        room.refresh_question(original.run_id),
        room.refresh_question(original.run_id),
    );
    let refreshed = match (first, second) {
        (accepted @ RequestResult::PendingConfirmation { .. }, RequestResult::Rejected { .. })
        | (RequestResult::Rejected { .. }, accepted @ RequestResult::PendingConfirmation { .. }) => {
            accepted
        }
        other => panic!("two refreshes should leave exactly one replacement: {other:?}"),
    };
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(fresh),
        ..
    } = refreshed
    else {
        panic!("expected a replacement review: {refreshed:?}");
    };
    assert_ne!(original.run_id, fresh.run_id);
    assert_ne!(original.receipt_id, fresh.receipt_id);
    assert!(matches!(
        room.submit(Request::QuestionConfirm {
            request_id: EventId::new(),
            run_id: original.run_id,
            confirm: true,
        })
        .await,
        RequestResult::Rejected { .. }
    ));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM work"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
    let reopened = f.open(OpenMode::Interactive).await;
    let pending = reopened.state().await.pending_preflights;
    assert!(
        matches!(pending.as_slice(), [PendingPreflight::Question(q)] if q.run_id == fresh.run_id)
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    reopened.shutdown().await.unwrap();
}

#[tokio::test]
async fn rejected_question_requote_preserves_the_durable_review() {
    use squad_core::room::QuestionAdmissionOptions;
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    squad_core::admission::RunBudget::open(&mut f.db(), "native-room", None).unwrap();
    let pending = room
        .submit_bounded_question(
            question(&f, "@member0 review before sending"),
            QuestionAdmissionOptions {
                replace_review: None,
                ceiling_micros: Some(20_000_000),
                force_review: true,
            },
        )
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Question(original),
        ..
    } = pending
    else {
        panic!("expected a review: {pending:?}");
    };
    f.db()
        .execute(
            "UPDATE catalog SET pricing_json=json_set(pricing_json,'$.completion','100')
             WHERE slug='fixture/member0'",
            [],
        )
        .unwrap();
    let result = room.refresh_question(original.run_id).await;
    assert!(
        matches!(result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
    assert!(
        room.state()
            .await
            .pending_preflights
            .iter()
            .any(|p| matches!(p, PendingPreflight::Question(q) if q.run_id == original.run_id))
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
    let reopened = f.open(OpenMode::Interactive).await;
    let pending = reopened.state().await.pending_preflights;
    assert!(
        matches!(pending.as_slice(), [PendingPreflight::Question(q)] if q.run_id == original.run_id)
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    reopened.shutdown().await.unwrap();
}
