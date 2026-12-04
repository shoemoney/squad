//! Raw entry repair navigates to the real Core whole-chain review, without approval.
#[path = "../../squad-core/tests/room_support.rs"]
mod support;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{app::App, fx::TerminalCaps, recovery};
use std::time::Duration;

fn draw(app: &mut App, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(app, frame, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(size.0 as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
async fn navigation(size: (u16, u16), shared: bool, guided: bool) {
    let root = tempfile::tempdir().unwrap();
    let launcher = support::Launcher::default();
    let (room, server) = support::open4(root.path(), &launcher, OpenMode::OneShot).await;
    let state = room.state().await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = guided;
    app.guided.screen = None;
    app.confirmation_limit_usd = 0.000001;
    app.session
        .restore(squad_tui::room_adapter::snapshot(&state, vec![]));
    if shared {
        app.guided.admission_origin = Some((
            squad_tui::guided::Door::Build,
            "$tournament".into(),
            "Design a bridge".into(),
            "@all @peers".into(),
        ));
    }
    let mut error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "The original entry allowance does not fit. Review a shorter entry plan.",
    );
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "1".into(),
                label: "Shorter plans (1024 tokens; forecast $0.02)".into(),
                action: RecoveryAction::Submit,
                selected: true,
                entry_tokens: Some(1024),
                draft: Some("@all @peers $tournament Design a bridge".into()),
            },
            RecoveryOption {
                key: "m".into(),
                label: "Choose models".into(),
                action: RecoveryAction::Models,
                selected: false,
                entry_tokens: None,
                draft: None,
            },
            RecoveryOption {
                key: "Esc".into(),
                label: "Back".into(),
                action: RecoveryAction::Cancel,
                selected: false,
                entry_tokens: None,
                draft: None,
            },
        ],
        details: serde_json::json!({"preStart":true}),
    });
    app.session.last_error = Some(error.text.to_string());
    app.session.error_payload = Some(error);
    app.expire(Duration::ZERO);
    let screen = draw(&mut app, size);
    assert!(
        recovery::decision(&app).unwrap().options[0].selected,
        "navigation must retain its selected row rather than presenting it as paid approval: {screen}"
    );
    assert!(
        screen.contains("(recommended)"),
        "navigation must be visibly recommended: {screen}"
    );
    assert!(
        screen.contains("forecast $0.02"),
        "forecast must remain explicitly named: {screen}"
    );
    if shared {
        let row = screen
            .lines()
            .find(|line| line.contains("[1]") && line.contains("forecast"))
            .expect("printed navigation row");
        assert!(
            row.contains("forecast $0.02"),
            "row must not convert forecast into an unlabeled price: {row}"
        );
    }
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    let request = app
        .pending
        .take()
        .expect("fresh plain Enter must open review");
    assert!(
        matches!(&request,Request::UserMessage {input, parsed:ParsedInput::Tournament {..},preconfirmed:false}
        if input.tournament_entry_tokens==Some(1024)),
        "navigation cannot approve: {request:?}"
    );
    assert!(launcher.wakes.lock().unwrap().is_empty());
    let result = room.submit(request).await;
    let plan = match &result {
        RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } => plan,
        other => panic!("entry navigation must reach actual Core quote before work: {other:?}"),
    };
    assert_eq!(plan.kind, ContestKind::Tournament);
    assert!(plan.settings["guidedChain"].is_object());
    let plan_id = plan.plan_id;
    let after = room.state().await;
    assert_eq!(after.daily_spend.spent_usd, 0.);
    assert_eq!(after.daily_spend.reserved_usd, 0.);
    assert!(launcher.wakes.lock().unwrap().is_empty());
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| request.method.as_str() == "GET")
    );
    app.acknowledge(result);
    let screen = draw(&mut app, size);
    if guided {
        assert!(
            app.guided_chain_review.is_some(),
            "real whole-chain review must appear: {screen}"
        );
    } else {
        assert!(
            app.guided_chain_review.is_none(),
            "expert mode must retain its native cost review: {screen}"
        );
        assert!(
            screen.contains("Preflight") && screen.contains("Back") && screen.contains("Run"),
            "native review must expose the distinct approval and way out: {screen}"
        );
    }
    assert!(
        matches!(app.cost_review(),Some(PendingPreflight::Contest(plan)) if plan.plan_id==plan_id)
    );
    assert!(
        app.pending.is_none(),
        "drawing review cannot dispatch its quoted plan"
    );
    room.shutdown().await.unwrap();
}
#[tokio::test]
async fn recovery_review_navigation_direct_80x24() {
    navigation((80, 24), false, true).await;
}
#[tokio::test]
async fn recovery_review_navigation_direct_120x36() {
    navigation((120, 36), false, true).await;
}
#[tokio::test]
async fn recovery_review_navigation_shared_80x24() {
    navigation((80, 24), true, true).await;
}
#[tokio::test]
async fn recovery_review_navigation_shared_120x36() {
    navigation((120, 36), true, true).await;
}

#[tokio::test]
async fn expert_direct_navigation_80x24() {
    navigation((80, 24), false, false).await;
}
#[tokio::test]
async fn expert_direct_navigation_120x36() {
    navigation((120, 36), false, false).await;
}

fn raw_free_survivors_keep_price_class(size: (u16, u16)) {
    // Three surviving entrants keep the tournament syntactically valid; the
    // unselected fourth seat establishes the current paid room's price class.
    let draft = "@free1 @free2 @free3 @peers $tournament Design a bridge";
    for shared in [false, true] {
        for explicit in [false, true] {
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
            app.guided.enabled = shared;
            app.guided.screen = None;
            app.session.snapshot.context.roster = ["free1", "free2", "free3", "paid"]
                .map(|nick| nick.parse().unwrap())
                .into();
            app.session.snapshot.models = ["free1", "free2", "free3", "paid"]
                .map(|nick| {
                    let price = if nick == "paid" { "0.000001" } else { "0" };
                    serde_json::from_value(serde_json::json!({
                        "nick":nick,
                        "requestedSlug":format!("fixture/{nick}"),
                        "resolvedSlug":format!("fixture/{nick}"),
                        "contextLength":1000000,
                        "pricing":{"prompt":price,"completion":price},
                        "resolvedAt":"2026-12-01T00:00:00Z"
                    }))
                    .unwrap()
                })
                .into();
            let mut judge = app.session.snapshot.models[0].clone();
            judge.nick = Actor::Judge;
            app.session.snapshot.models.push(judge);
            assert!(!app.free_room());
            if shared {
                app.guided.admission_origin = Some((
                    squad_tui::guided::Door::Build,
                    "$tournament".into(),
                    "Design a bridge".into(),
                    "@free1 @free2 @free3 @peers".into(),
                ));
            }
            let mut error = squad_core::router::error(
                ErrorCode::CONTEXT_TOO_LARGE,
                "Review the remaining free entrants or keep the chosen price class.",
            );
            error.recovery = Some(RecoveryDecision {
                options: vec![
                    RecoveryOption {
                        key: "1".into(),
                        label: "Use free survivors".into(),
                        selected: true,
                        action: RecoveryAction::Submit,
                        draft: Some(draft.into()),
                        entry_tokens: Some(1024),
                    },
                    RecoveryOption {
                        key: "q".into(),
                        label: "Back".into(),
                        selected: false,
                        action: RecoveryAction::Cancel,
                        draft: None,
                        entry_tokens: None,
                    },
                ],
                details: serde_json::json!({"preStart":true}),
            });
            app.session.last_error = Some(error.text.to_string());
            app.session.error_payload = Some(error);
            app.expire(Duration::ZERO);
            let screen = draw(&mut app, size);
            let options = &recovery::decision(&app).unwrap().options;
            assert!(
                !options[0].selected,
                "Enter cannot change price class: {screen}"
            );
            assert!(options[1].selected, "Back must be selected: {screen}");
            assert!(screen.contains("Back (recommended)"), "{screen}");
            app.handle(
                Event::Key(KeyEvent::new(
                    if explicit {
                        KeyCode::Char('1')
                    } else {
                        KeyCode::Enter
                    },
                    KeyModifiers::NONE,
                )),
                Duration::ZERO,
            );
            if explicit {
                assert!(
                    matches!(&app.pending,
                        Some(Request::UserMessage {
                            input,
                            parsed: ParsedInput::Tournament { entrants, .. },
                            preconfirmed: false,
                            ..
                        }) if input.tournament_entry_tokens == Some(1024)
                            && entrants.iter().all(|nick| nick.as_str().starts_with("free"))
                    ),
                    "the printed key changes class explicitly but still only requests review: {:?}",
                    app.pending
                );
            } else {
                assert!(
                    app.pending.is_none(),
                    "Enter must return without submitting"
                );
                assert!(app.readiness_admission.pending.is_none());
            }
        }
    }
}
#[test]
fn raw_free_survivors_cannot_change_price_class_on_enter_80x24() {
    raw_free_survivors_keep_price_class((80, 24));
}
#[test]
fn raw_free_survivors_cannot_change_price_class_on_enter_120x36() {
    raw_free_survivors_keep_price_class((120, 36));
}

fn navigation_has_one_selected_recommendation(size: (u16, u16), shared: bool) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = shared;
    app.guided.screen = None;
    app.session.snapshot.context.roster = ["a", "b", "c"].map(|nick| nick.parse().unwrap()).into();
    app.session.snapshot.models = ["a", "b", "c"]
        .map(|nick| {
            serde_json::from_value(serde_json::json!({
                "nick":nick,
                "requestedSlug":format!("fixture/{nick}"),
                "resolvedSlug":format!("fixture/{nick}"),
                "contextLength":1000000,
                "pricing":{"prompt":"0.000001","completion":"0.000001"},
                "resolvedAt":"2026-12-01T00:00:00Z"
            }))
            .unwrap()
        })
        .into();
    let mut judge = app.session.snapshot.models[0].clone();
    judge.nick = Actor::Judge;
    app.session.snapshot.models.push(judge);
    if shared {
        app.guided.admission_origin = Some((
            squad_tui::guided::Door::Build,
            "$tournament".into(),
            "Design a bridge".into(),
            "@all @peers".into(),
        ));
    }
    let mut error = squad_core::router::error(
        ErrorCode::CONTEXT_TOO_LARGE,
        "Choose fitting entrants or a shorter entry allowance.",
    );
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                key: "1".into(),
                label: "Use fitting entrants (all seats; forecast $0.02)".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: Some("@all @peers $tournament Design a bridge".into()),
                entry_tokens: Some(2048),
            },
            RecoveryOption {
                key: "2".into(),
                // Producer recommendations can arrive on a different row.
                label: "(recommended) Use shorter plans(recommended)".into(),
                selected: false,
                action: RecoveryAction::Submit,
                draft: Some("@all @peers $tournament Design a bridge".into()),
                entry_tokens: Some(1024),
            },
            RecoveryOption {
                key: "q".into(),
                label: "Back".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
                entry_tokens: None,
            },
        ],
        details: serde_json::json!({"preStart":true}),
    });
    app.session.last_error = Some(error.text.to_string());
    app.session.error_payload = Some(error);
    let check = |app: &mut App, expected: usize| {
        recovery::ensure_decision(app);
        let screen = draw(app, size);
        let options = &recovery::decision(app).unwrap().options;
        assert_eq!(
            options
                .iter()
                .map(|option| option.label.matches("(recommended)").count())
                .sum::<usize>(),
            1,
            "one recommendation must survive presentation: {screen}"
        );
        assert!(
            options[expected].selected,
            "selection must be retained: {screen}"
        );
        assert!(
            options[expected].label.contains("(recommended)"),
            "the selected navigation row must own the sole recommendation: {screen}"
        );
        assert!(app.pending.is_none());
    };
    check(&mut app, 0);
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    check(&mut app, 1);
    // Repeated ensure/draw must not accumulate or move the marker.
    check(&mut app, 1);
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
        Duration::ZERO,
    );
    check(&mut app, 0);
}
#[test]
fn direct_navigation_has_one_selected_recommendation_80x24() {
    navigation_has_one_selected_recommendation((80, 24), false);
}
#[test]
fn direct_navigation_has_one_selected_recommendation_120x36() {
    navigation_has_one_selected_recommendation((120, 36), false);
}
#[test]
fn shared_navigation_has_one_selected_recommendation_80x24() {
    navigation_has_one_selected_recommendation((80, 24), true);
}
#[test]
fn shared_navigation_has_one_selected_recommendation_120x36() {
    navigation_has_one_selected_recommendation((120, 36), true);
}
