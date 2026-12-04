//! Synthetic D-shaped admission replay. No executor or provider is started.
#[path = "../../squad-tui/tests/support/saved_followups.rs"]
mod saved_followups;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use squad_core::router::Router;
use squad_protocol::*;
use squad_store::Store;
use squad_tui::{
    app::App, fx::TerminalCaps, now_what::ResultPlan, save::SavedResult, session::LifecycleStatus,
};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

// Paid consent requires the production UI to paint the complete current quote.
// A buffer rendered directly from a menu does not create that display receipt.
fn draw_review(app: &mut App, size: (u16, u16)) -> String {
    app.handle(Event::Resize(size.0, size.1), Duration::ZERO);
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn assert_prices_drawn(app: &mut App, size: (u16, u16), prices: [&str; 3]) -> String {
    let visible = draw_review(app, size);
    for price in prices {
        // Literal human expectations must match a complete amount, not the
        // prefix of an over-precise amount such as $4.680000.
        assert!(
            visible.match_indices(price).any(|(index, _)| {
                visible[index + price.len()..]
                    .chars()
                    .next()
                    .is_none_or(|next| !next.is_ascii_digit())
            }),
            "{size:?}: missing complete {price}: {visible}"
        );
    }
    visible
}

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
    for size in [(80, 24), (120, 36)] {
        d_shaped_nancy_quote_continue_is_the_only_stage_approval_at_size(size);
    }
}

fn d_shaped_nancy_quote_continue_is_the_only_stage_approval_at_size(size: (u16, u16)) {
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
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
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
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
            resolved_at: std::time::SystemTime::now().into(),
        })
        .chain(std::iter::once(Model {
            nick: Actor::Judge,
            requested_slug: Text::new(physical[1]).unwrap(),
            resolved_slug: Text::new(physical[1]).unwrap(),
            roster_order: None,
            context_length: 1_000_000,
            pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
            resolved_at: std::time::SystemTime::now().into(),
        }))
        .collect();
    let mut result = ResultPlan { repeat: None, chain: None, id: ContestId::new(), kind: ContestKind::Tournament, question: "Build an offline queue service".into(), rematch_prompt: "Build an offline queue service".into(), rematch_command: None, plan: Some("Use a bounded durable queue, idempotent writes, explicit retry limits and tested restores. ".repeat(40)), action: None, champion: Some("member0".into()), members: roster.iter().map(ToString::to_string).collect(), saved: Some(SavedResult { path: PathBuf::from("synthetic-plan.md"), markdown: "Synthetic bounded queue plan".into(), acknowledgement: "saved".into() }), root: None, findings: None, status: LifecycleStatus::Complete, error: None, can_save: true };
    saved_followups::attach(&mut app, &mut result);
    // The presentation helper uses arbitrary committed identities. Native
    // seeding must satisfy the real UserMessage actor/identity contract.
    for event in &mut app.session.snapshot.events {
        if let EnvelopePayload::UserMessage(message) = &mut event.content {
            event.base.sender = Actor::Me;
            message.input.message_id = event.base.id.to_string().parse().unwrap();
        }
        ProducerEnvelope {
            base: event.base.clone(),
            content: event.content.clone(),
        }
        .validate()
        .expect("synthetic D source must be a valid native envelope");
    }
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
        for model in physical { db.execute("INSERT INTO catalog VALUES (?,1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)", rusqlite::params![model,chrono::Utc::now().to_rfc3339()])?; }
        db.execute("INSERT INTO spend_daily VALUES (?,1160000,0,0)", [chrono::Local::now().format("%Y-%m-%d").to_string()])?;
        Ok(())
    }).unwrap();
    let mut router = Router::new(store.clone(), roster, bindings, 20_000_000)
        .unwrap()
        .with_confirmation_threshold(0.0)
        .unwrap();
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
    let Request::FollowupQuote {
        request_id: quote_id,
        ..
    } = &quote_request
    else {
        unreachable!()
    };
    let quote_id = *quote_id;
    let quoted = router.process(quote_request, None).unwrap();
    assert!(quoted.events.is_empty());
    assert_eq!(
        counts(&store),
        before,
        "a quote must not persist a contest, event, work or reservation"
    );
    let RequestResult::Internal(InternalResult::FollowupQuote {
        estimate,
        approval: Some(authority),
    }) = &quoted.result
    else {
        panic!("expected an authoritative quote: {:?}", quoted.result)
    };
    assert_eq!(authority.quote_request_id, quote_id);
    let authority = authority.clone();
    assert_eq!(
        estimate.model_calls, 31,
        "five members and three Nancy rounds match D's reported second panel"
    );
    assert!((estimate.remaining_usd - 18.84).abs() < 0.000001);
    assert!(
        estimate.reserved_usd > 0.5 && estimate.reserved_usd < estimate.remaining_usd,
        "synthetic paid quote must require and fit a real approval: {estimate:?}"
    );
    let prices = [
        estimate.estimated_usd,
        estimate.reserved_usd,
        estimate.remaining_usd,
    ];
    app.acknowledge(quoted.result);
    assert!(
        app.pending.is_none(),
        "displaying the quote must not start work"
    );
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        app.pending.is_none(),
        "an undrawn quote cannot authorize Nancy"
    );
    // These raw figures come from the real, read-only native quote, never
    // reconstructed from the rounded frame. Check each rounding direction
    // independently of the product formatter before checking literal text.
    let [estimate_micros, reserve_micros, remaining_micros] =
        prices.map(|amount| (amount * 1_000_000.0).round() as i64);
    assert_eq!((estimate_micros + 5_000) / 10_000, 69);
    assert_eq!((reserve_micros + 9_999) / 10_000, 619);
    assert_eq!(remaining_micros / 10_000, 1_884);
    let frame = assert_prices_drawn(&mut app, size, ["$0.69", "$6.19", "$18.84"]);
    assert!(
        frame.lines().any(|line| {
            line.contains("Likely $0.69; at most $6.19") && line.contains("$18.84")
        }),
        "estimate, ceiling and remainder must retain their meanings: {frame}"
    );
    assert_eq!(app.confirmation_limit_usd, 2.0);
    assert_eq!(app.now_what.menu.as_ref().unwrap().selected, 0);
    assert!(
        frame.lines().any(|line| {
            line.contains("Run this step")
                && line.contains("at most $6.19")
                && line.contains("(recommended)")
        }),
        "the inherited estimate-based policy currently recommends Run: {frame}"
    );
    // This inherited default follows the estimate, not the ceiling. The
    // one-admission batch will intentionally change it to Back for this quote.
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let approved = app
        .pending
        .take()
        .expect("Enter must explicitly approve the displayed stage");
    let Request::FollowupApprove {
        quote_request_id,
        fingerprint,
        ..
    } = &approved
    else {
        panic!("Continue must carry an explicit quote approval")
    };
    assert_eq!(*quote_request_id, authority.quote_request_id);
    assert_eq!(*fingerprint, authority.fingerprint);
    let started = router.process(approved, None).unwrap();
    assert!(
        matches!(started.result, RequestResult::Accepted { .. }),
        "the same frozen, affordable Nancy plan must consume its first explicit quote approval; result={}",
        match &started.result {
            RequestResult::PendingConfirmation { preflight, .. } => match preflight {
                PendingPreflight::Contest(plan) => format!(
                    "pending kind={:?} calls={} max={:.6} reason={}",
                    plan.kind,
                    plan.estimate.model_calls,
                    plan.estimate.reserved_usd,
                    plan.warning.as_ref().map_or("none", |text| text.as_str())
                ),
                PendingPreflight::Debate(plan) =>
                    format!("pending debate calls={}", plan.estimate.model_calls),
            },
            RequestResult::Rejected { error, .. } => format!("rejected {:?}", error.code),
            _ => "other".into(),
        }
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

// Keep the historical regression name: correlated review still preserves the
// exact forward stage, while words 1ee7c8516/affbb73d2/96eea3328/012a3fe3a
// require fresh explicit approval above the configured allowance.
#[test]
fn every_stage_second_review_is_forward_only_with_correlated_prior_approval() {
    for size in [(80, 24), (120, 36)] {
        every_stage_second_review_is_forward_only_with_correlated_prior_approval_at_size(size);
    }
}

fn every_stage_second_review_is_forward_only_with_correlated_prior_approval_at_size(
    size: (u16, u16),
) {
    for kind in inventory() {
        for resumed in [false, true] {
            for prior_review in [false, true] {
                let estimate = DebateEstimate {
                    estimated_usd: 4.68,
                    reserved_usd: 10.38,
                    remaining_usd: 18.84,
                    model_calls: 31,
                };
                let plan_id = PlanId::new();
                let contest_id = ContestId::new();
                let request_id = EventId::new();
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
                        expires_at: (std::time::SystemTime::now() + Duration::from_secs(600))
                            .into(),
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
                        expires_at: (std::time::SystemTime::now() + Duration::from_secs(600))
                            .into(),
                        estimate,
                        participants: participants.clone(),
                        confirmation_required: true,
                        warning: None,
                        settings: serde_json::json!({}),
                    })
                };
                // A prior review preserves the forward stage, but cannot grant
                // allowance above the unchanged $2 confirmation limit. Keep both
                // original Enter/Esc negatives and add explicit Y for that stage.
                let keys = if prior_review {
                    vec![KeyCode::Enter, KeyCode::Esc, KeyCode::Char('y')]
                } else {
                    vec![KeyCode::Enter, KeyCode::Esc]
                };
                for key in keys {
                    let cancel = key == KeyCode::Esc;
                    let mut app =
                        App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
                    app.guided.enabled = false;
                    // Forward fixtures have an explicitly sufficient prior allowance.
                    // Above/no allowance remains Back even with a recovery-origin flag.
                    app.confirmation_limit_usd = if prior_review { 20.0 } else { 2.0 };
                    for limit in [0.0, 2.0] {
                        let mut guarded = App::new(
                            TerminalCaps::resolve(|_| None, false, (120, 36).into()).unwrap(),
                        );
                        guarded.guided.enabled = false;
                        guarded.confirmation_limit_usd = limit;
                        guarded.recovery_review = true;
                        guarded.session.snapshot.preflights.push(plan.clone());
                        guarded.handle(
                            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                            Duration::ZERO,
                        );
                        assert!(
                            matches!(guarded.pending,Some(Request::ContestCancel{plan_id:actual,..}|Request::DebateCancel{plan_id:actual,..}) if actual==plan_id),
                            "{kind:?}, limit {limit}: recovery cannot bypass the allowance"
                        );
                    }

                    if prior_review {
                        let mode = match kind {
                            ContestKind::BlowItUp => FollowupMode::BlowItUp,
                            ContestKind::NegativeNancy => FollowupMode::NegativeNancy,
                            ContestKind::Forge => FollowupMode::Forge,
                            ContestKind::BassAckwardsPrd => FollowupMode::Prd,
                            ContestKind::Tournament => FollowupMode::TournamentRematch,
                            ContestKind::Debate => FollowupMode::DebateRematch,
                            ContestKind::Grill => FollowupMode::Grill,
                            _ => FollowupMode::RepeatOriginal,
                        };
                        let source = SavedFollowup {
                            mode,
                            question: EventId::new(),
                            plan: None,
                            final_entries: vec![],
                            findings: vec![],
                            participants: participants.clone(),
                            leader: Some(participants[0].clone()),
                            summary: false,
                            prd_staged: false,
                            prd_free_roster: false,
                        };
                        app.now_what.pending_request = Some(Request::FollowupStart {
                            request_id,
                            source: source.clone(),
                        });
                        app.now_what.result = Some(ResultPlan {
                            repeat: None,
                            chain: None,
                            id: ContestId::new(),
                            kind,
                            question: "Synthetic previous stage".into(),
                            rematch_prompt: "Synthetic previous stage".into(),
                            rematch_command: None,
                            plan: Some("Synthetic saved plan".into()),
                            action: None,
                            champion: Some("member0".into()),
                            members: participants.iter().map(ToString::to_string).collect(),
                            saved: None,
                            root: None,
                            findings: None,
                            status: LifecycleStatus::Complete,
                            error: None,
                            can_save: true,
                        });
                        if resumed {
                            let mut preflight = saved_followups::committed(match &plan {
                                PendingPreflight::Debate(plan) => {
                                    EnvelopePayload::DebatePreflight(plan.clone())
                                }
                                PendingPreflight::Contest(plan) => {
                                    EnvelopePayload::ContestPreflight(plan.clone())
                                }
                            });
                            preflight.base.correlation_id = request_id;
                            let mut admitted = saved_followups::committed(
                                EnvelopePayload::UserMessage(UserMessage {
                                    input: UserMessageInput {
                                        message_id: request_id.to_string().parse().unwrap(),
                                        text: Text::new(format!(
                                            "{}{}",
                                            followup::SAVED_FOLLOWUP_PREFIX,
                                            serde_json::to_string(&source).unwrap()
                                        ))
                                        .unwrap(),
                                        quote: None,
                                        reply_to: None,
                                        tournament_entry_tokens: None,
                                    },
                                    body: "Synthetic approved followup".into(),
                                    resolved_quotes: vec![],
                                    debate_id: None,
                                    case_id: None,
                                    contest_id: Some(contest_id),
                                }),
                            );
                            admitted.base.correlation_id = request_id;
                            app.session.snapshot.events.extend([preflight, admitted]);
                        }
                    }
                    if resumed {
                        app.session.snapshot.preflights.push(plan.clone());
                        app.restore_plan_chain_intent();
                    } else {
                        app.acknowledge(RequestResult::PendingConfirmation {
                            request_id,
                            preflight: plan.clone(),
                            cursor: Cursor::new(1).unwrap(),
                        });
                    }
                    assert!(
                        app.pending.is_none(),
                        "{kind:?} resumed={resumed}: presenting a bounded plan is read-only"
                    );
                    app.handle(
                        Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)),
                        Duration::ZERO,
                    );
                    assert!(
                        app.pending.is_none(),
                        "{kind:?}: an undrawn preflight cannot approve"
                    );
                    assert_prices_drawn(&mut app, size, ["$4.68", "$10.38", "$18.84"]);
                    app.handle(
                        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                        Duration::ZERO,
                    );
                    let request = app
                        .pending
                        .take()
                        .expect("a stage review must expose forward and cancel actions");
                    let approve = prior_review && key == KeyCode::Char('y');
                    match (&plan, request) {
                        (
                            PendingPreflight::Debate(_),
                            Request::DebateConfirm {
                                debate_id,
                                plan_id: actual,
                                ..
                            },
                        ) if approve => {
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
                        ) if approve => {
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
                        ) if !approve => {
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
                        ) if !approve => {
                            assert_eq!(actual, contest_id);
                            assert_eq!(actual_plan, plan_id);
                        }
                        (_, other) => panic!(
                            "{kind:?} resumed={resumed} prior_review={prior_review} cancel={cancel} key={key:?}: above-limit Enter and Esc cancel; only explicit Y approves the exact forward stage: {other:?}"
                        ),
                    }
                }
            }
        }
    }
}

#[test]
fn guided_paid_tournament_review_already_approves_its_exact_plan_once() {
    for size in [(80, 24), (120, 36)] {
        for key in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char('t')] {
            guided_paid_tournament_review_already_approves_its_exact_plan_once_at_size(size, key);
        }
    }
}

fn guided_paid_tournament_review_already_approves_its_exact_plan_once_at_size(
    size: (u16, u16),
    key: KeyCode,
) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = true;
    assert_eq!(app.confirmation_limit_usd, 2.0);
    assert!(4.68 > app.confirmation_limit_usd);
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
        Event::Key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    assert!(
        app.pending.is_none(),
        "an undrawn guided quote cannot approve"
    );
    assert_prices_drawn(&mut app, size, ["$4.68", "$10.38", "$18.84"]);
    // The guided panel labels 3/t as explicit approval; Y belongs to the
    // native/saved-quote panels. Above $2, its Enter default remains Cancel.
    app.handle(
        Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    match app.pending.take() {
        Some(Request::ContestConfirm {
            contest_id: actual,
            plan_id: actual_plan,
            ..
        }) if key == KeyCode::Char('t') => {
            assert_eq!(actual, contest_id);
            assert_eq!(actual_plan, plan_id);
        }
        Some(Request::ContestCancel {
            contest_id: actual,
            plan_id: actual_plan,
            ..
        }) if matches!(key, KeyCode::Enter | KeyCode::Esc) => {
            assert_eq!(actual, contest_id);
            assert_eq!(actual_plan, plan_id);
        }
        other => panic!(
            "{size:?} {key:?}: the guided review must directly confirm its exact plan once or cancel, without another start/quote panel: {other:?}"
        ),
    }
    assert!(app.guided_chain_review.is_none());
    assert!(
        app.pending.is_none(),
        "the single decision has been consumed"
    );
}

#[test]
fn every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices() {
    for size in [(80, 24), (120, 36)] {
        every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices_at_size(
            size,
        );
    }
}

fn every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices_at_size(
    size: (u16, u16),
) {
    use squad_tui::now_what::Action;
    let cases = [
        (
            FollowupMode::BlowItUp,
            Action::BlowUp,
            ContestKind::Tournament,
            'b',
        ),
        (
            FollowupMode::NegativeNancy,
            Action::Nancy,
            ContestKind::Tournament,
            'n',
        ),
        (
            FollowupMode::Grill,
            Action::Grill,
            ContestKind::Tournament,
            'g',
        ),
        (
            FollowupMode::Forge,
            Action::Forge,
            ContestKind::Tournament,
            'f',
        ),
        (
            FollowupMode::Prd,
            Action::Prd,
            ContestKind::NegativeNancy,
            'w',
        ),
        (
            FollowupMode::Patch,
            Action::Patch,
            ContestKind::BlowItUp,
            'p',
        ),
        (FollowupMode::Ask, Action::Ask, ContestKind::Tournament, 'a'),
        (
            FollowupMode::TournamentRematch,
            Action::Rematch,
            ContestKind::Tournament,
            'r',
        ),
        (
            FollowupMode::DebateRematch,
            Action::Rematch,
            ContestKind::Debate,
            'r',
        ),
        (
            FollowupMode::RepeatOriginal,
            Action::Rematch,
            ContestKind::Forecast,
            'r',
        ),
    ];
    for (mode, action, kind, shortcut) in cases {
        // Exhaustive match deliberately makes a future FollowupMode require a
        // classification: collection and plain replies are distinct stages.
        let authoritative = match mode {
            FollowupMode::BlowItUp
            | FollowupMode::NegativeNancy
            | FollowupMode::Grill
            | FollowupMode::Forge
            | FollowupMode::Prd
            | FollowupMode::TournamentRematch
            | FollowupMode::RepeatOriginal => true,
            FollowupMode::Patch | FollowupMode::Ask | FollowupMode::DebateRematch => false,
        };
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
        app.guided.enabled = false;
        app.session.snapshot.context.roster = (0..4)
            .map(|i| format!("member{i}").parse().unwrap())
            .collect();
        app.session.snapshot.models = (0..4)
            .map(|i| Model {
                nick: Actor::Member(format!("member{i}").parse().unwrap()),
                requested_slug: Text::new(format!("fixture/member{i}")).unwrap(),
                resolved_slug: Text::new(format!("fixture/member{i}")).unwrap(),
                roster_order: Some(i),
                context_length: 1_000_000,
                pricing: serde_json::json!({"prompt":"0.000001","completion":"0.000002"}),
                resolved_at: std::time::SystemTime::now().into(),
            })
            .collect();
        let mut result = ResultPlan {
            repeat: None,
            chain: None,
            id: ContestId::new(),
            kind,
            question: "Keep a bounded durable queue".into(),
            rematch_prompt: "Keep a bounded durable queue".into(),
            rematch_command: None,
            plan: Some("Use explicit capacity and tested restores.".into()),
            action: None,
            champion: Some("member0".into()),
            members: (0..4).map(|i| format!("member{i}")).collect(),
            saved: Some(SavedResult {
                path: "synthetic-plan.md".into(),
                markdown: "Synthetic queue plan".into(),
                acknowledgement: "saved".into(),
            }),
            root: None,
            findings: Some("An unbounded queue can exhaust memory.".into()),
            status: LifecycleStatus::Complete,
            error: None,
            can_save: true,
        };
        saved_followups::attach(&mut app, &mut result);
        let first = result
            .chain
            .as_ref()
            .unwrap()
            .references
            .as_ref()
            .unwrap()
            .plan
            .unwrap();
        let original = app
            .session
            .snapshot
            .events
            .iter()
            .find(|event| event.base.id == first)
            .unwrap()
            .clone();
        for _ in 0..3 {
            let mut event = original.clone();
            event.base.id = EventId::new();
            result
                .chain
                .as_mut()
                .unwrap()
                .references
                .as_mut()
                .unwrap()
                .final_entries
                .push(event.base.id);
            app.session.snapshot.events.push(event);
        }
        app.now_what.result = Some(result);
        app.rebuild_now_what();
        let menu = app.now_what.menu.as_ref().unwrap();
        let row = menu
            .options
            .iter()
            .position(|row| row.action == action)
            .unwrap();
        assert!(
            !menu.unavailable.contains_key(&row),
            "{mode:?}: fixture must expose the real stage"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Char(shortcut), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        if authoritative {
            let Some(Request::FollowupQuote { request_id, source }) = app.pending.take() else {
                panic!("{mode:?}: an actual quote must precede its first approval")
            };
            assert_eq!(source.mode, mode);
            assert_eq!(app.confirmation_limit_usd, 2.0);
            assert!(4.68 > app.confirmation_limit_usd);
            let proof = "ab".repeat(32);
            // The synthetic router response retains exact request/fingerprint
            // authority; human consent still requires the actual priced frame.
            let quote:RequestResult=serde_json::from_value(serde_json::json!({"Internal":{"FollowupQuote":{"estimate":{"estimatedUsd":4.68,"reservedUsd":10.38,"remainingUsd":18.84,"modelCalls":31},"approval":{"quoteRequestId":request_id,"fingerprint":proof}}}})).unwrap();
            app.acknowledge(quote);
            assert!(
                app.pending.is_none(),
                "{mode:?}: quoted work must still await human approval"
            );
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                app.pending.is_none(),
                "{mode:?}: an undrawn quote cannot approve"
            );
            assert_prices_drawn(&mut app, size, ["$4.68", "$10.38", "$18.84"]);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            let approved = app
                .pending
                .take()
                .expect("Continue must queue the single approval");
            let value = serde_json::to_value(approved).unwrap();
            assert_eq!(
                value["FollowupApprove"]["quoteRequestId"],
                serde_json::json!(request_id),
                "{mode:?}: approval must link this exact authoritative quote"
            );
            assert_eq!(value["FollowupApprove"]["fingerprint"], proof);
            assert_eq!(
                value["FollowupApprove"]["source"],
                serde_json::to_value(source).unwrap()
            );
        } else if mode == FollowupMode::Patch {
            let Some(Request::FollowupQuote { source, .. }) = app.pending.take() else {
                panic!("Patch must request a real read-only numeric quote before approval")
            };
            assert_eq!(source.mode, FollowupMode::Patch);
            assert!(app.now_what.quote_pending);
            // The request is only a read-only forecast, never provider work or
            // an authority token. Enter cannot skip its response.
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            assert!(
                app.pending.is_none(),
                "Patch cannot dispatch before its numeric quote arrives"
            );
            app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
                estimate: DebateEstimate {
                    estimated_usd: 0.34,
                    reserved_usd: 1.25,
                    remaining_usd: 18.84,
                    model_calls: 4 * u32::from(constants::attempt_limit(&WorkKind::Reply)),
                },
                approval: None,
            }));
            assert!(!app.now_what.quote_pending);
            assert!(
                app.pending.is_none(),
                "receiving a Patch quote cannot approve provider work"
            );
            assert!(
                app.now_what
                    .menu
                    .as_ref()
                    .unwrap()
                    .title
                    .iter()
                    .any(|line| line.contains("Likely $0.34; at most $1.25"))
            );
            assert_prices_drawn(&mut app, size, ["$0.34", "$1.25", "$18.84"]);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                Duration::ZERO,
            );
            let Some(Request::FollowupStart {
                source: started, ..
            }) = app.pending.take()
            else {
                panic!(
                    "an explicitly approved ordinary Patch quote must not manufacture FollowupApprove authority"
                )
            };
            assert_eq!(
                started, source,
                "Patch must start the exact saved source whose price was displayed"
            );
        } else {
            assert!(
                app.pending.is_none(),
                "{mode:?}: sample-price review cannot dispatch work before approval"
            );
            draw_review(&mut app, size);
            app.handle(
                Event::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE)),
                Duration::ZERO,
            );
            let Some(Request::FollowupStart { source, .. }) = app.pending.take() else {
                panic!("{mode:?}: a sample price must never manufacture quote authority")
            };
            assert_eq!(source.mode, mode);
        }
    }
}

fn capped_c_approval_fixture() -> (
    tempfile::TempDir,
    Store,
    squad_core::router::Router,
    SavedFollowup,
) {
    let captured: serde_json::Value = serde_json::from_str(include_str!(
        "../../squad-core/tests/fixtures/captured-c-costs.json"
    ))
    .unwrap();
    assert_eq!(captured["goal"].as_str().unwrap().len(), 83238);
    assert_eq!(captured["observedPrdAttemptCostMicros"], 95054);
    assert_eq!(captured["quoted"]["reservedUsd"], 36.657474);
    assert_eq!(captured["quoted"]["remainingUsd"], 4.318447);
    let dir = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(dir.path().join("data")),
        working_dir: dir.path().into(),
        config_dir: Some(dir.path().join("config")),
        default_data_dir: dir.path().join("data"),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
    )
    .unwrap();
    let bindings: BTreeMap<String, ExecutorBinding> =
        serde_json::from_value(captured["bindings"].clone()).unwrap();
    let roster: Vec<MemberNick> = serde_json::from_value(captured["participants"].clone()).unwrap();
    config.agents = roster
        .iter()
        .map(|nick| config::AgentConfig {
            nick: nick.clone(),
            model: bindings[nick.as_str()].model.to_string(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = bindings["judge"].model.to_string();
    config.budget.daily_max_usd = 5.;
    let store = Store::open(dir.path().join("state.db")).unwrap();
    let source_event = EventId::new();
    let request = EventId::new();
    let fixture = captured.clone();
    let source_roster = roster.clone();
    store.commit(request,"captured-c-fixture".into(),request.to_string(),move |tx,group| {
        for model in fixture["catalog"].as_array().unwrap() {
            tx.execute("INSERT INTO catalog VALUES(?,?,?,?,?,?)",rusqlite::params![model["id"].as_str().unwrap(),model["context"].as_i64().unwrap(),model["outputLimit"].as_i64().unwrap(),model["pricing"].to_string(),model["supported"].to_string(),"2026-12-03T00:00:00Z"])?;
        }
        let day=chrono::Local::now().format("%Y-%m-%d").to_string();
        tx.execute("INSERT INTO spend_daily VALUES(?,681553,0,0)",[day])?;
        group.push(tx,ProducerEnvelope{base:EnvelopeBase{version:1,id:source_event,room_id:MainRoom::Main,correlation_id:request,causation_id:None,sender:Actor::System,recipients:vec![Recipient::Me],created_at:group.accepted_at},content:EnvelopePayload::BassAckwardsPrdSetup(ContestSetup{contest_id:ContestId::new(),kind:ContestKind::BassAckwardsPrd,script_version:Text::new("captured-c").unwrap(),participants:source_roster,source_event_ids:vec![],settings:serde_json::json!({"endResult":fixture["goal"],"today":fixture["today"],"variableUpdates":[]})})})?;
        Ok(group.accepted(request))
    }).unwrap();
    let mut router =
        squad_core::router::Router::new(store.clone(), roster.clone(), bindings, 5_000_000)
            .unwrap();
    router.engine_config = Some(config);
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question: source_event,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: roster.clone(),
        leader: Some(roster[0].clone()),
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    (dir, store, router, source)
}

#[test]
fn captured_c_unchanged_capped_prd_quote_uses_one_explicit_approval() {
    let (_dir, store, mut router, source) = capped_c_approval_fixture();
    let snapshot = |store: &Store| {
        store
            .call(|db| {
                Ok((
                    db.query_row("SELECT COUNT(*) FROM events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                    db.query_row("SELECT COUNT(*) FROM contests", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                    db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))?,
                    db.query_row(
                        "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                        [],
                        |row| row.get::<_, i64>(0),
                    )?,
                ))
            })
            .unwrap()
    };
    let before = snapshot(&store);
    let quote_id = EventId::new();
    let quoted = router
        .process(
            Request::FollowupQuote {
                request_id: quote_id,
                source: source.clone(),
            },
            None,
        )
        .unwrap();
    assert_eq!(
        snapshot(&store),
        before,
        "the capped quote must remain side-effect free"
    );
    assert!(quoted.events.is_empty());
    let RequestResult::Internal(InternalResult::FollowupQuote {
        estimate,
        approval: Some(authority),
    }) = quoted.result
    else {
        panic!("a capped native PRD needs authoritative quote metadata")
    };
    assert_eq!(authority.quote_request_id, quote_id);
    assert!(
        estimate.estimated_usd < estimate.remaining_usd,
        "C's likely-affordable source must qualify for exact remaining-cap admission"
    );
    let disclosure = authority
        .disclosure
        .as_deref()
        .expect("the first capped quote must disclose cap and partial-output risk");
    assert!(
        disclosure.contains("uncapped maximum")
            && disclosure.contains("hard remaining-budget cap")
            && disclosure.contains("partial")
            && disclosure.contains("limit is unchanged")
    );
    let admitted = router
        .process(
            Request::FollowupApprove {
                request_id: EventId::new(),
                quote_request_id: authority.quote_request_id,
                fingerprint: authority.fingerprint,
                source,
            },
            None,
        )
        .unwrap();
    let diagnostic = match &admitted.result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } => format!(
            "second review: kind={:?} calls={} quoted_max={:.6} actual_max={:.6} cap={} reason={}",
            plan.kind,
            plan.estimate.model_calls,
            estimate.reserved_usd,
            plan.estimate.reserved_usd,
            plan.settings["remainingBudgetCapMicros"],
            plan.warning
                .as_ref()
                .map_or("none", |warning| warning.as_str())
        ),
        RequestResult::Rejected { error, .. } => format!("rejected {:?}", error.code),
        RequestResult::Accepted { .. } => "accepted".into(),
        _ => "other result".into(),
    };
    assert!(
        matches!(admitted.result, RequestResult::Accepted { .. }),
        "unchanged capped source/bindings/balance must consume its first explicit approval: {diagnostic}"
    );
    let plan = admitted
        .events
        .iter()
        .find_map(|event| match &event.content {
            EnvelopePayload::BassAckwardsPrdPreflight(plan)
            | EnvelopePayload::ContestPreflight(plan)
                if plan.kind == ContestKind::BassAckwardsPrd =>
            {
                Some(plan)
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(plan.settings["remainingBudgetCapMicros"], 4318447);
    assert!(
        (estimate.reserved_usd - plan.estimate.reserved_usd).abs() < 0.000001,
        "quote and accepted cap must be exactly the same contract"
    );
    assert!(
        snapshot(&store).2 > before.2,
        "one explicit approval queues native PRD work"
    );
}

#[test]
fn capped_quote_disclosure_is_visible_before_the_human_approval() {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.guided.enabled = false;
    app.session.snapshot.context.roster = (0..3)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let mut result = ResultPlan {
        repeat: None,
        chain: None,
        id: ContestId::new(),
        kind: ContestKind::Tournament,
        question: "Synthetic bounded queue".into(),
        rematch_prompt: "Synthetic bounded queue".into(),
        rematch_command: None,
        plan: Some("Keep a durable bounded queue.".into()),
        action: None,
        champion: Some("member0".into()),
        members: (0..3).map(|i| format!("member{i}")).collect(),
        saved: Some(SavedResult {
            path: "synthetic.md".into(),
            markdown: "Synthetic queue plan".into(),
            acknowledgement: "saved".into(),
        }),
        root: None,
        findings: None,
        status: LifecycleStatus::Complete,
        error: None,
        can_save: true,
    };
    saved_followups::attach(&mut app, &mut result);
    app.now_what.result = Some(result);
    app.rebuild_now_what();
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let Some(Request::FollowupQuote { request_id, .. }) = app.pending.take() else {
        panic!("first request must be a read-only quote")
    };
    let disclosure = "Uncapped maximum $36.66. Hard remaining-budget cap $4.32; calls may stop with a partial result. Today's limit is unchanged.";
    app.acknowledge(RequestResult::Internal(InternalResult::FollowupQuote {
        estimate: DebateEstimate {
            estimated_usd: 1.62,
            reserved_usd: 4.318447,
            remaining_usd: 4.318447,
            model_calls: 24,
        },
        approval: Some(FollowupQuoteAuthority {
            quote_request_id: request_id,
            fingerprint: "ab".repeat(32),
            disclosure: Some(disclosure.into()),
        }),
    }));
    assert!(
        app.pending.is_none(),
        "disclosure cannot start provider work"
    );
    let menu = app.now_what.menu.as_ref().unwrap();
    assert!(menu.title.iter().any(|line| line == disclosure));
    let area = ratatui::layout::Rect::new(0, 0, 80, 24);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    menu.render(area, &mut buffer, &app.theme, false);
    let text = buffer
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [
        "Uncapped maximum",
        "remaining-budget cap",
        "partial result",
        "limit is unchanged",
    ] {
        assert!(
            text.contains(phrase),
            "{phrase} must be visible before approval"
        );
    }
}

#[test]
fn genuinely_unaffordable_quote_rolls_back_failed_speculation_before_forecasting() {
    let (_dir, store, mut router, source) = capped_c_approval_fixture();
    store
        .call(|db| {
            db.execute("UPDATE spend_daily SET spent_micros=4999999", [])?;
            Ok(())
        })
        .unwrap();
    let snapshot = |store: &Store| {
        store
            .call(|db| {
                Ok((
                    db.query_row("SELECT COUNT(*) FROM events", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                    db.query_row("SELECT COUNT(*) FROM contests", [], |row| {
                        row.get::<_, i64>(0)
                    })?,
                    db.query_row("SELECT COUNT(*) FROM work", [], |row| row.get::<_, i64>(0))?,
                    db.query_row(
                        "SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                        [],
                        |row| row.get::<_, i64>(0),
                    )?,
                ))
            })
            .unwrap()
    };
    let before = snapshot(&store);
    let quote = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap();
    assert!(quote.events.is_empty());
    assert_eq!(
        snapshot(&store),
        before,
        "failed cap preparation and fallback forecast must not leak native rows or reservations"
    );
    let RequestResult::Internal(InternalResult::FollowupQuote {
        estimate,
        approval: Some(_),
    }) = quote.result
    else {
        panic!("a genuine refusal still needs a useful read-only forecast")
    };
    assert!(estimate.reserved_usd > estimate.remaining_usd);
    assert!((estimate.remaining_usd - 0.000001).abs() < 0.0000001);
}
