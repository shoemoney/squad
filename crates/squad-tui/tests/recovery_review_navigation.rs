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
async fn navigation(size: (u16, u16), shared: bool) {
    let root = tempfile::tempdir().unwrap();
    let launcher = support::Launcher::default();
    let (room, server) = support::open4(root.path(), &launcher, OpenMode::OneShot).await;
    let state = room.state().await;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, size.into()).unwrap());
    app.guided.enabled = true;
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
    assert!(
        app.guided_chain_review.is_some(),
        "real whole-chain review must appear: {screen}"
    );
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
    navigation((80, 24), false).await;
}
#[tokio::test]
async fn recovery_review_navigation_direct_120x36() {
    navigation((120, 36), false).await;
}
#[tokio::test]
async fn recovery_review_navigation_shared_80x24() {
    navigation((80, 24), true).await;
}
#[tokio::test]
async fn recovery_review_navigation_shared_120x36() {
    navigation((120, 36), true).await;
}
