//! Synthetic D-shaped admission replay. No executor or provider is started.
#[path = "../../squad-tui/tests/support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_core::router::Router;
use squad_protocol::*;
use squad_tui::{
    app::App, fx::TerminalCaps, now_what::ResultPlan, save::SavedResult, session::LifecycleStatus,
};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

fn counts(store: &squad_store::Store) -> (i64, i64, i64, i64) {
    store
        .call(|db| {
            Ok((
                db.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?,
                db.query_row("SELECT COUNT(*) FROM contests", [], |r| r.get(0))?,
                db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get(0))?,
                db.query_row(
                    "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                    [],
                    |r| r.get(0),
                )?,
            ))
        })
        .unwrap()
}

#[test]
fn d_shaped_nancy_quote_continue_is_the_only_stage_approval() {
    let root = tempfile::tempdir().unwrap();
    let physical = [
        "anthropic/claude-haiku-5.5",
        "openai/gpt-6.1-sol",
        "google/gemini-4-neon",
        "x-ai/grok-4.3",
        "deepseek/deepseek-v4.1-flash",
    ];
    let roster: Vec<MemberNick> = (0..5)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let mut environment = BTreeMap::from([
        ("OPENROUTER_API_KEY".into(), "synthetic".into()),
        (
            "OPENROUTER_BASE_URL".into(),
            "http://127.0.0.1:9/api/v1/".into(),
        ),
        ("SQUAD_DAILY_MAX_USD".into(), "20".into()),
        ("SQUAD_JUDGE_MODEL".into(), physical[1].into()),
    ]);
    for (nick, model) in roster.iter().zip(physical) {
        environment.insert(
            format!("SQUAD_MODEL_{}", nick.to_string().to_uppercase()),
            model.into(),
        );
    }
    let config = config::SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        },
        &environment,
    )
    .unwrap();
    let bindings: BTreeMap<String, ExecutorBinding> = roster
        .iter()
        .zip(physical)
        .map(|(nick, model)| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new(model).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new(physical[1]).unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    let store = squad_store::Store::open(":memory:").unwrap();
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.session.snapshot.context.roster = roster.clone();
    app.session.snapshot.models = roster
        .iter()
        .enumerate()
        .map(|(i, nick)| Model {
            nick: Actor::Member(nick.clone()),
            requested_slug: Text::new(physical[i]).unwrap(),
            resolved_slug: Text::new(physical[i]).unwrap(),
            roster_order: Some(i as u32),
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.00001","completion":"0.00002"}),
            resolved_at: std::time::SystemTime::now().into(),
        })
        .chain(std::iter::once(Model {
            nick: Actor::Judge,
            requested_slug: Text::new(physical[1]).unwrap(),
            resolved_slug: Text::new(physical[1]).unwrap(),
            roster_order: None,
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.00001","completion":"0.00002"}),
            resolved_at: std::time::SystemTime::now().into(),
        }))
        .collect();
    let mut result = ResultPlan { repeat: None, chain: None, id: ContestId::new(), kind: ContestKind::Tournament, question: "Build an offline queue service".into(), rematch_prompt: "Build an offline queue service".into(), rematch_command: None, plan: Some("Use a bounded durable queue, idempotent writes, explicit retry limits and tested restores. ".repeat(40)), action: None, champion: Some("member0".into()), members: roster.iter().map(ToString::to_string).collect(), saved: Some(SavedResult { path: PathBuf::from("synthetic-plan.md"), markdown: "Synthetic bounded queue plan".into(), acknowledgement: "saved".into() }), root: None, findings: None, status: LifecycleStatus::Complete, error: None, can_save: true };
    saved_followups::attach(&mut app, &mut result);
    let source_events = app.session.snapshot.events.clone();
    store
        .commit(
            EventId::new(),
            "fixture".into(),
            "d-shaped-material".into(),
            move |tx, group| {
                for event in source_events {
                    group.push(
                        tx,
                        ProducerEnvelope {
                            base: event.base,
                            content: event.content,
                        },
                    )?;
                }
                Ok(group.accepted(EventId::new()))
            },
        )
        .unwrap();
    store.call(move |db| {
        for model in physical { db.execute("INSERT INTO catalog VALUES (?,1000000,65536,'{\"prompt\":\"0.00001\",\"completion\":\"0.00002\"}','[]',?)", rusqlite::params![model,chrono::Utc::now().to_rfc3339()])?; }
        db.execute("INSERT INTO spend_daily VALUES (?,1160000,0,0)", [chrono::Local::now().format("%Y-%m-%d").to_string()])?;
        Ok(())
    }).unwrap();
    let mut router = Router::new(store.clone(), roster, bindings, 20_000_000).unwrap();
    router.engine_config = Some(config);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let quote_request = app
        .pending
        .take()
        .expect("Nancy must first request an authoritative read-only quote");
    assert!(matches!(quote_request, Request::FollowupQuote { .. }));
    let before = counts(&store);
    let quoted = router.process(quote_request, None).unwrap();
    assert!(quoted.events.is_empty());
    assert_eq!(
        counts(&store),
        before,
        "a quote must not persist a contest, event, work or reservation"
    );
    let RequestResult::Internal(InternalResult::FollowupQuote { estimate }) = &quoted.result else {
        panic!("expected an authoritative quote: {:?}", quoted.result)
    };
    assert_eq!(
        estimate.model_calls, 31,
        "five members and three Nancy rounds match D's reported second panel"
    );
    assert!((estimate.remaining_usd - 18.84).abs() < 0.000001);
    assert!(
        estimate.reserved_usd > 0.5 && estimate.reserved_usd < estimate.remaining_usd,
        "synthetic paid quote must require and fit a real approval: {estimate:?}"
    );
    app.acknowledge(quoted.result);
    assert!(
        app.pending.is_none(),
        "displaying the quote must not start work"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let approved = app
        .pending
        .take()
        .expect("Enter must explicitly approve the displayed stage");
    let started = router.process(approved, None).unwrap();
    assert!(
        matches!(started.result, RequestResult::Accepted { .. }),
        "the same frozen, affordable Nancy plan must consume its first explicit quote approval instead of opening a second cancel-default panel: {:?}",
        started.result
    );
    assert!(
        counts(&store).2 > before.2,
        "the single approved stage must queue real native work"
    );
}

fn inventory() -> [ContestKind; 19] {
    [
        ContestKind::Tune,
        ContestKind::BassAckwardsPrd,
        ContestKind::Forge,
        ContestKind::Forecast,
        ContestKind::Decide,
        ContestKind::Negotiate,
        ContestKind::BlowItUp,
        ContestKind::NegativeNancy,
        ContestKind::Readback,
        ContestKind::Debugging,
        ContestKind::Trace,
        ContestKind::Rank,
        ContestKind::Debate,
        ContestKind::Tournament,
        ContestKind::Grill,
        ContestKind::Census,
        ContestKind::Crosscheck,
        ContestKind::Survey,
        ContestKind::Probe,
    ]
}

#[test]
fn every_native_stage_review_requires_one_forward_approval_and_keeps_escape_cancel() {
    for kind in inventory() {
        for resumed in [false, true] {
            let estimate = DebateEstimate {
                estimated_usd: 4.68,
                reserved_usd: 10.38,
                remaining_usd: 18.84,
                model_calls: 31,
            };
            let plan_id = PlanId::new();
            let contest_id = ContestId::new();
            let participants: Vec<MemberNick> = vec![
                "member0".parse().unwrap(),
                "member1".parse().unwrap(),
                "member2".parse().unwrap(),
            ];
            let plan = if kind == ContestKind::Debate {
                PendingPreflight::Debate(DebatePreflight {
                    judge_only: false,
                    debate_id: contest_id.to_string().parse().unwrap(),
                    plan_id,
                    expires_at: (std::time::SystemTime::now() + Duration::from_secs(600)).into(),
                    estimate,
                    judge_model: Some("openai/gpt-6.1-sol".into()),
                    warning: None,
                    confirmation_required: true,
                    debaters: [participants[0].clone(), participants[1].clone()],
                    rounds: 3,
                    judge_requested: true,
                    opening_round_required: true,
                })
            } else {
                PendingPreflight::Contest(ContestPreflight {
                    contest_id,
                    kind,
                    plan_id,
                    expires_at: (std::time::SystemTime::now() + Duration::from_secs(600)).into(),
                    estimate,
                    participants,
                    confirmation_required: true,
                    warning: None,
                    settings: serde_json::json!({}),
                })
            };
            for cancel in [false, true] {
                let mut app =
                    App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
                app.guided.enabled = false;
                if resumed {
                    app.session.snapshot.preflights.push(plan.clone());
                } else {
                    app.acknowledge(RequestResult::PendingConfirmation {
                        request_id: EventId::new(),
                        preflight: plan.clone(),
                        cursor: Cursor::new(1).unwrap(),
                    });
                }
                assert!(
                    app.pending.is_none(),
                    "{kind:?} resumed={resumed}: presenting a bounded plan is read-only"
                );
                app.handle(
                    Event::Key(KeyEvent::new(
                        if cancel { KeyCode::Esc } else { KeyCode::Enter },
                        KeyModifiers::NONE,
                    )),
                    Duration::ZERO,
                );
                let request = app
                    .pending
                    .take()
                    .expect("every stage panel must expose forward and cancel actions");
                match (&plan, request) {
                    (
                        PendingPreflight::Debate(_),
                        Request::DebateConfirm {
                            debate_id,
                            plan_id: actual,
                            ..
                        },
                    ) if !cancel => {
                        assert_eq!(debate_id.to_string(), contest_id.to_string());
                        assert_eq!(actual, plan_id);
                    }
                    (
                        PendingPreflight::Contest(_),
                        Request::ContestConfirm {
                            contest_id: actual,
                            plan_id: actual_plan,
                            ..
                        },
                    ) if !cancel => {
                        assert_eq!(actual, contest_id);
                        assert_eq!(actual_plan, plan_id);
                    }
                    (
                        PendingPreflight::Debate(_),
                        Request::DebateCancel {
                            debate_id,
                            plan_id: actual,
                            ..
                        },
                    ) if cancel => {
                        assert_eq!(debate_id.to_string(), contest_id.to_string());
                        assert_eq!(actual, plan_id);
                    }
                    (
                        PendingPreflight::Contest(_),
                        Request::ContestCancel {
                            contest_id: actual,
                            plan_id: actual_plan,
                            ..
                        },
                    ) if cancel => {
                        assert_eq!(actual, contest_id);
                        assert_eq!(actual_plan, plan_id);
                    }
                    (_, other) => panic!(
                        "{kind:?} resumed={resumed} cancel={cancel}: Enter must approve the displayed stage and Esc must cancel it: {other:?}"
                    ),
                }
            }
        }
    }
}

#[test]
fn guided_paid_tournament_review_already_approves_its_exact_plan_once() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap());
    app.guided.enabled = true;
    let contest_id = ContestId::new();
    let plan_id = PlanId::new();
    app.acknowledge(RequestResult::PendingConfirmation {
        request_id: EventId::new(),
        preflight: PendingPreflight::Contest(ContestPreflight {
            contest_id, kind: ContestKind::Tournament, plan_id,
            expires_at: (std::time::SystemTime::now() + Duration::from_secs(600)).into(),
            estimate: DebateEstimate {estimated_usd:4.68,reserved_usd:10.38,remaining_usd:18.84,model_calls:31},
            participants: (0..5).map(|i|format!("member{i}").parse().unwrap()).collect(),
            confirmation_required:true,warning:None,
            settings:serde_json::json!({"guidedChain":{"stages":[],"reservedUsd":10.38,"remainingUsd":18.84,"affordable":true,"nextStageAffordable":true,"method":"Synthetic checked chain forecast; approve only this tournament"}}),
        }), cursor:Cursor::new(1).unwrap(),
    });
    assert!(app.guided_chain_review.is_some());
    assert!(app.pending.is_none());
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::ContestConfirm {
        contest_id: actual,
        plan_id: actual_plan,
        ..
    }) = app.pending.take()
    else {
        panic!(
            "the existing guided approval must confirm directly, without another start/quote panel"
        )
    };
    assert_eq!(actual, contest_id);
    assert_eq!(actual_plan, plan_id);
    assert!(app.guided_chain_review.is_none());
}
