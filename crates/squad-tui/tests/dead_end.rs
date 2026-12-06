use ratatui::{Terminal, backend::TestBackend, layout::Size};
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    help::{self, DeadEnd},
};
use std::time::Duration;
#[test]
fn typed_recovery_distinguishes_credentials_rate_provider_output_and_cost() {
    use squad_protocol::*;
    for (code, status, expected) in [
        (ErrorCode::PROVIDER_ERROR, Some(401), DeadEnd::Credentials),
        (ErrorCode::PROVIDER_ERROR, Some(403), DeadEnd::Credentials),
        (ErrorCode::RATE_LIMITED, Some(429), DeadEnd::RateLimit),
        (ErrorCode::PROVIDER_ERROR, Some(429), DeadEnd::RateLimit),
        (ErrorCode::PROVIDER_ERROR, Some(500), DeadEnd::Provider),
        (ErrorCode::PROVIDER_NETWORK_ERROR, None, DeadEnd::Provider),
        (ErrorCode::MODE_INVALID_OUTPUT, None, DeadEnd::InvalidOutput),
        (ErrorCode::COST_UNKNOWN, None, DeadEnd::Accounting),
        (ErrorCode::DAILY_MAX_REACHED, None, DeadEnd::CapRefusal),
    ] {
        let error = serde_json::from_value(serde_json::json!({"code":code,"text":"fixture","retryable":true,"providerStatus":status})).unwrap();
        assert_eq!(help::classify_error(&error), expected);
    }
}

#[test]
fn dismissed_contest_recovery_does_not_reappear() {
    use squad_protocol::*;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    let id = ContestId::new();
    app.session.contests.entry(id).or_default().state =
        Some(ContestState::Generic(GenericContestState {
            contest_id: id,
            kind: ContestKind::Forge,
            state_version: 1,
            status: Text::new("FAILED").unwrap(),
            step_id: None,
            artifact_event_ids: vec![],
            terminal_reason: None,
        }));
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Failed));
    app.session.dismiss_error();
    assert_eq!(help::dead_end(&app), None);
}

#[test]
fn dead_end_accounting_is_dismissible_and_current_error_wins() {
    use squad_tui::app::EscapeAction;
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.snapshot.daily_spend.unknown_calls = 1;
    app.session.snapshot.daily_spend.reserved_usd = 0.95;
    app.session.last_error = Some("Current request failed".into());
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Error));
    app.escape(Duration::ZERO);
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert_eq!(app.escape_action(Duration::ZERO), EscapeAction::Accounting);
    app.escape(Duration::ZERO);
    assert_ne!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert_eq!(app.session.snapshot.daily_spend.unknown_calls, 1);
    assert_eq!(app.session.snapshot.daily_spend.reserved_usd, 0.95);
    app.session.snapshot.daily_spend.unknown_calls = 2;
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
}

fn result(nick: &str, free: bool, ok: bool, detail: &str) -> squad_core::ping::PingResult {
    squad_core::ping::PingResult {
        nick: nick.into(),
        model: format!("vendor/{nick}-model:free"),
        free,
        price_known: true,
        ok,
        detail: detail.into(),
        response: None,
        latency_ms: 20,
        cached_age_seconds: None,
        readiness: None,
    }
}

fn candidates(nicks: &[(&str, bool)]) -> Vec<squad_protocol::roster::PickerCandidate> {
    nicks
        .iter()
        .enumerate()
        .map(
            |(i, (nick, free))| squad_protocol::roster::PickerCandidate {
                id: format!("vendor/{nick}-model:free"),
                nick: (*nick).into(),
                free: *free,
                note: None,
                order: i as u32,
                hidden: false,
            },
        )
        .collect()
}

#[test]
fn saved_line_says_where_and_who_can_read_it() {
    let line = squad_tui::startup::saved_line(std::path::Path::new("/srv/squad/settings.env"));
    assert!(line.contains("settings.env") && !line.contains("/srv/squad"));
    if cfg!(unix) {
        assert!(line.contains("Only you can read it"));
    }
}

#[test]
fn first_run_screens_never_panic_in_tiny_or_odd_terminals() {
    use squad_tui::fx::{ColorTier, ThemeMode};
    let nicks = [("alpha", true), ("beta", false)];
    let report = squad_core::ping::PingReport {
        models: vec![
            result("alpha", true, true, "ok (20 ms)"),
            result("beta", false, false, "no access; needs credits"),
            result("judge", true, true, "ok (20 ms)"),
        ],
        notice: Some(squad_core::ping::FREE_NOTICE.into()),
    };
    let picker = squad_tui::wizard::Picker::new(candidates(&nicks), report.clone(), false);
    let theme = squad_tui::theme::Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark);
    for (width, height) in [
        (1, 1),
        (10, 3),
        (29, 9),
        (30, 10),
        (45, 12),
        (60, 14),
        (200, 60),
    ] {
        let area = ratatui::layout::Rect::new(0, 0, width, height);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        picker.render_themed(&theme, area, &mut buffer);
        squad_tui::wizard::render_key_themed(
            &theme,
            area,
            &mut buffer,
            400,
            "A status line that is far longer than the terminal is wide, to be wrapped.",
            squad_tui::wizard::Tone::Working,
        );
        squad_tui::startup::render_ping_failure_themed(&theme, &report, area, &mut buffer);
        squad_tui::startup::render_ping_help_themed(&theme, area, &mut buffer);
        squad_tui::startup::render_scan_help_themed(&theme, area, &mut buffer);
    }
}

#[tokio::test]
async fn accounting_wait_is_only_offered_after_provider_execution_ends() {
    use squad_protocol::*;
    use squad_tui::session::{FakeRoom, RoomPort};
    let room = FakeRoom::default();
    let work_id = WorkId::new();
    let mut work = WorkStateEvent {
        work_id,
        trigger_event_id: EventId::new(),
        target: Target::Member("member0".parse().unwrap()),
        context_id: ContextId("main".into()),
        attempt: 1,
        status: WorkStatus::Running,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
    };
    room.commit(Actor::System, EnvelopePayload::WorkState(work.clone()));
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
    app.session.restore(room.state().await);
    app.session.snapshot.daily_spend.unknown_calls = 1;
    assert!(app.session.execution_in_flight());
    assert_ne!(help::dead_end(&app), Some(DeadEnd::Accounting));
    let message = help::recovery_message(&app, DeadEnd::Accounting);
    assert!(message.contains("Models are working"));
    assert!(!message.contains("Wait for accounting to settle"));
    work.status = WorkStatus::Completed;
    room.commit(Actor::System, EnvelopePayload::WorkState(work));
    app.session.restore(room.state().await);
    app.session.snapshot.daily_spend.unknown_calls = 1;
    assert!(!app.session.execution_in_flight());
    assert_eq!(help::dead_end(&app), Some(DeadEnd::Accounting));
    assert!(
        help::recovery_message(&app, DeadEnd::Accounting).contains("Wait for accounting to settle")
    );
}

#[test]
fn every_unscoped_error_has_a_visible_safe_default_and_help() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use squad_protocol::*;
    let contracts: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../docs/help/state-contracts.json")).unwrap();
    for contract in contracts
        .iter()
        .filter(|row| row["key"].as_str().unwrap().starts_with("refusal/"))
    {
        let code: ErrorCode = serde_json::from_value(serde_json::json!(
            contract["key"]
                .as_str()
                .unwrap()
                .strip_prefix("refusal/")
                .unwrap()
        ))
        .unwrap();
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, Size::new(80, 24)).unwrap());
        let cause = help::recovery::repair(code);
        app.session.error_payload = Some(squad_core::router::error(code, cause));
        app.session.last_error = Some(cause.into());
        app.expire(Duration::ZERO);
        let decision =
            squad_tui::recovery::decision(&app).expect("unscoped errors need labelled options");
        assert_eq!(
            decision.options.iter().filter(|o| o.selected).count(),
            1,
            "{code:?}"
        );
        assert!(
            decision
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Cancel)
        );
        assert!(
            !decision
                .options
                .iter()
                .any(|o| o.action == RecoveryAction::Submit)
        );
        let selected = decision
            .options
            .iter()
            .find(|o| o.selected)
            .unwrap()
            .clone();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(
            text.contains(&format!("> {}", selected.key)),
            "default not visible for {code:?}: {text}"
        );
        assert!(
            text.contains("Esc cancel") && text.contains("Ctrl+C exit"),
            "exit not visible for {code:?}: {text}"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            app.help
                .as_ref()
                .unwrap()
                .notice
                .as_deref()
                .unwrap()
                .contains(&selected.label),
            "{code:?}"
        );
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        assert!(
            app.help.is_none() && app.pending.is_none(),
            "help must not activate a recovery option"
        );
    }
}
