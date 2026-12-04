use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::{
    fx::{ColorTier, ThemeMode},
    theme::Theme,
    wizard,
};

const SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";
fn text(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| {
            row.iter()
                .map(|c| c.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}
fn words(text: &str) -> String {
    text.replace('│', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn setup(width: u16, height: u16) {
    let theme = Theme::with_mode(ColorTier::NoColor, ThemeMode::Mono);
    let area = Rect::new(0, 0, width, height);
    let mut buffer = Buffer::empty(area);
    wizard::render_scan_consent(
        &theme,
        area,
        &mut buffer,
        "Paid option only: about $0.10 at most. Daily budget: $5.00.",
    );
    let visible = text(&buffer);
    let plain = words(&visible);
    for expected in [
        "Session limit: $5.00",
        SCOPE,
        "SQUAD_DAILY_MAX_USD=5",
        "recommended",
        "Esc Back",
    ] {
        assert!(
            plain.contains(expected),
            "{width}x{height} missing {expected}: {visible}"
        );
    }
    assert!(!plain.contains("$5/day"), "{visible}");
    assert!(!plain.contains("Daily budget"), "{visible}");
    insta::assert_snapshot!(format!("session_limit_setup_{width}x{height}"), visible);
}
fn refusal(width: u16, height: u16) {
    let refusal = squad_store::accounting::daily_max_text(100, Some((99, 101)));
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap(),
    );
    app.guided.screen = None;
    app.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "keep this request".into(),
        ))
        .unwrap();
    let error = squad_core::router::error(squad_protocol::ErrorCode::DAILY_MAX_REACHED, refusal);
    assert_eq!(
        serde_json::to_value(&error).unwrap()["code"],
        "DAILY_MAX_REACHED"
    );
    app.acknowledge(squad_protocol::RequestResult::Rejected {
        request_id: squad_protocol::EventId::new(),
        error,
    });
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
        .unwrap();
    let visible = text(terminal.backend().buffer());
    let plain = words(&visible);
    assert!(plain.contains("session limit"), "{visible}");
    assert!(plain.contains(SCOPE), "{visible}");
    assert!(!plain.contains("DAILY_MAX_REACHED"), "{visible}");
    insta::assert_snapshot!(format!("session_limit_refusal_{width}x{height}"), visible);
    app.handle(
        crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::NONE,
        )),
        std::time::Duration::ZERO,
    );
    assert!(
        app.pending.is_none(),
        "Enter must not dispatch above the session limit: {:?}",
        app.pending
    );
    assert_eq!(app.input.text(), "keep this request");
}
#[test]
fn session_limit_setup_80x24() {
    setup(80, 24);
}
#[test]
fn session_limit_setup_120x36() {
    setup(120, 36);
}
#[test]
fn session_limit_refusal_80x24() {
    refusal(80, 24);
}
#[test]
fn session_limit_refusal_120x36() {
    refusal(120, 36);
}

#[test]
fn cap_help_and_terminal_recovery_name_saved_session_and_local_day() {
    use squad_tui::help::{DeadEnd, next_action, recovery};
    for message in [
        next_action(DeadEnd::CapRefusal).message,
        recovery::terminal_repair("daily_max_reached")
            .unwrap()
            .into(),
    ] {
        assert!(message.contains(SCOPE), "{message}");
    }
}
