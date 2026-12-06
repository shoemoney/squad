use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_tui::{
    app::App,
    fx::{ColorTier, Palette, TerminalCaps},
    session, ui,
    widgets::budget::{self, DailySpendView},
};
use std::time::Duration;

fn price_count(text: &str, expected: &str) -> usize {
    // Bound the token: $0.0010 must not pass against $0.001000.
    text.match_indices(expected)
        .filter(|(index, _)| {
            let mut suffix = text[*index + expected.len()..].chars();
            match suffix.next() {
                Some(next) if next.is_ascii_digit() => false,
                Some('.') => !suffix.next().is_some_and(|next| next.is_ascii_digit()),
                _ => true,
            }
        })
        .count()
}
fn rows(buffer: &Buffer) -> Vec<String> {
    (buffer.area.y..buffer.area.bottom())
        .map(|y| {
            (buffer.area.x..buffer.area.right())
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}
fn room_header(width: u16, height: u16) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.guided.enabled = false;
    app.guided.screen = None;
    app.session.snapshot.daily_spend = session::DailySpendView {
        day: "2026-12-04".into(),
        spent_usd: 3.42,
        reserved_usd: 1.5,
        limit_usd: 20.,
        unknown_calls: 1,
    };
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    let screen = rows(terminal.backend().buffer());
    let header = &screen[1];
    assert!(
        header.contains("Session limit"),
        "{width}x{height}: {header}"
    );
    for amount in ["$3.42", "$20.00", "$1.50", "$15.08"] {
        assert!(
            price_count(header, amount) > 0,
            "{width}x{height} missing {amount}: {header}"
        );
    }
    assert!(
        screen.last().unwrap().contains("Ctrl+C quit"),
        "{}",
        screen.join("\n")
    );
    assert!(
        screen.last().unwrap().contains("Ctrl+P commands"),
        "{}",
        screen.join("\n")
    );
    insta::assert_snapshot!(
        format!("room_session_limit_{width}x{height}"),
        screen.join("\n")
    );
}
#[test]
fn room_header_80x24() {
    room_header(80, 24);
}
fn free_labels(width: u16, height: u16) {
    let budget = DailySpendView {
        day: "2026-12-04".into(),
        actual: Some(0),
        pending: Some(0),
        max: Some(0),
        ..Default::default()
    };
    let projection = session::DailySpendView::default();
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    budget::render(
        &budget,
        Rect::new(0, 0, width, 1),
        &mut buffer,
        &Palette::new(ColorTier::NoColor),
    );
    for text in [rows(&buffer).remove(0), projection.label()] {
        assert!(
            text.contains("Free") && price_count(&text, "Session limit $0.00") > 0,
            "{width}x{height}: {text}"
        );
        assert!(text.contains("paid requests disabled"), "{text}");
    }
}
#[test]
fn free_labels_80x24() {
    free_labels(80, 24);
}

fn ledger_projection_rounds_integral_units(width: u16, height: u16) {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
    app.guided.enabled = false;
    app.guided.screen = None;
    app.session.snapshot.daily_spend = session::DailySpendView {
        day: "2026-12-04".into(),
        spent_usd: 0.18,
        reserved_usd: 0.250001,
        limit_usd: 0.500001,
        unknown_calls: 0,
    };
    let spend = &app.session.snapshot.daily_spend;
    let frozen = (
        spend.day.clone(),
        spend.spent_usd.to_bits(),
        spend.reserved_usd.to_bits(),
        spend.limit_usd.to_bits(),
        spend.unknown_calls,
    );
    let events = app.session.snapshot.events.clone();
    let cursor = app.session.snapshot.cursor;
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| ui::render(&mut app, frame, Duration::ZERO))
        .unwrap();
    let screen = rows(terminal.backend().buffer());
    let header = &screen[1];
    assert!(
        header.contains("Session limit"),
        "{width}x{height}: {header}"
    );
    // These values came from integral ledger microdollars. Floating projection
    // must not turn the 250001-microdollar hold into 250000 before rounding Up.
    for amount in ["$0.18", "$0.26", "$0.51", "$0.07"] {
        assert!(
            price_count(header, amount) > 0,
            "{width}x{height} lost complete authoritative amount {amount}: {header}"
        );
    }
    assert!(
        header.contains("pending $0.26"),
        "reservation rounds Up: {header}"
    );
    assert!(
        header.contains("remaining $0.07") || header.contains("left $0.07"),
        "available ledger funds round Down: {header}"
    );
    assert!(
        screen.last().unwrap().contains("Ctrl+C quit"),
        "{}",
        screen.join("\n")
    );
    assert!(
        screen.last().unwrap().contains("Ctrl+P commands"),
        "{}",
        screen.join("\n")
    );
    let spend = &app.session.snapshot.daily_spend;
    assert_eq!(
        (
            spend.day.clone(),
            spend.spent_usd.to_bits(),
            spend.reserved_usd.to_bits(),
            spend.limit_usd.to_bits(),
            spend.unknown_calls
        ),
        frozen,
        "display conversion must preserve exact raw snapshot values"
    );
    assert_eq!(app.session.snapshot.events, events);
    assert_eq!(app.session.snapshot.cursor, cursor);
    assert!(
        app.pending.is_none(),
        "drawing accounting must not dispatch work"
    );
}
#[test]
fn room_ledger_conversion_80x24() {
    ledger_projection_rounds_integral_units(80, 24);
}
