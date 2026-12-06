use ratatui::buffer::Buffer;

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
    app.acknowledge(squad_protocol::RequestResult::Rejected {
        request_id: squad_protocol::EventId::new(),
        error: squad_core::router::error(squad_protocol::ErrorCode::DAILY_MAX_REACHED, refusal),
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
fn session_limit_refusal_80x24() {
    refusal(80, 24);
}
