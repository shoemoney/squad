use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use squad_tui::{
    app::App,
    fx::{ColorTier, Palette, TerminalCaps},
    session, ui,
    widgets::budget::{self, DailySpendView},
};
use std::time::Duration;
use unicode_width::UnicodeWidthStr;

const SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";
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
fn view() -> DailySpendView {
    DailySpendView {
        day: "2026-12-04".into(),
        actual: Some(3_420_000),
        pending: Some(1_500_000),
        max: Some(20_000_000),
        unknown_calls: 1,
        refusal: None,
    }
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
fn projection_label(width: u16, height: u16) {
    let projection = session::DailySpendView {
        day: "2026-12-04".into(),
        spent_usd: 3.42,
        reserved_usd: 1.5,
        limit_usd: 20.,
        unknown_calls: 1,
    };
    let label = projection.label();
    assert!(label.contains("Session limit"), "{width}x{height}: {label}");
    assert!(!label.contains("Today"), "{label}");
    assert!(label.width() <= usize::from(width), "{label}");
    for amount in ["$3.42", "$20.00", "$1.50", "$15.08"] {
        assert!(price_count(&label, amount) > 0, "{label}");
    }
}
fn budget_scope(width: u16, height: u16) {
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    let rects = budget::render(
        &view(),
        buffer.area,
        &mut buffer,
        &Palette::new(ColorTier::NoColor),
    );
    let text = rows(&buffer).join("\n");
    let plain = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(plain.contains("Session limit"), "{width}x{height}: {text}");
    assert!(plain.contains(SCOPE), "{width}x{height}: {text}");
    assert!(rects.labels.intersection(rects.meter).is_empty());
    for amount in ["$3.42", "$20.00", "$1.50", "$15.08"] {
        assert!(price_count(&text, amount) > 0, "{text}");
    }
    insta::assert_snapshot!(format!("budget_session_scope_{width}x{height}"), text);
}
fn micro_header(width: u16, height: u16) {
    for (index, (actual, pending, max, expected)) in [
        (
            1,
            2,
            10,
            ["$0.000001", "$0.000002", "$0.000010", "$0.000007"],
        ),
        (1_000, 0, 2_000, ["$0.0010", "$0.00", "$0.0020", "$0.0010"]),
        (
            0,
            0,
            u64::MAX,
            [
                "$0.00",
                "$0.00",
                "$18446744073709.551615",
                "$18446744073709.551615",
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
        let tiny = DailySpendView {
            day: "2026-12-04".into(),
            actual: Some(actual),
            pending: Some(pending),
            max: Some(max),
            unknown_calls: 2,
            refusal: None,
        };
        let frozen = tiny.clone();
        let mut rects = budget::render(
            &tiny,
            Rect::new(0, 0, width, 1),
            &mut buffer,
            &Palette::new(ColorTier::NoColor),
        );
        let mut header = rows(&buffer).remove(0);
        assert!(
            header.contains("Session limit")
                || (header.starts_with("Resize to ") && header.ends_with(" cols for amounts.")),
            "{width}x{height}: {header}"
        );
        if let Some(dimensions) = header.split("Resize to ").nth(1) {
            assert!(
                !header.contains("$18446744073709"),
                "a narrow row must refuse whole amounts rather than clip one: {header}"
            );
            let required: u16 = dimensions
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            assert!(
                required > width,
                "resize guidance must request enough columns: {header}"
            );
            buffer = Buffer::empty(Rect::new(0, 0, required, height));
            rects = budget::render(
                &tiny,
                Rect::new(0, 0, required, 1),
                &mut buffer,
                &Palette::new(ColorTier::NoColor),
            );
            header = rows(&buffer).remove(0);
            assert!(
                !header.contains("Resize to"),
                "advertised width must fit all amounts: {header}"
            );
        }
        for amount in expected {
            assert!(
                price_count(&header, amount) > 0,
                "{width}x{height} missing complete {amount}: {header}"
            );
        }
        if actual == 1_000 {
            assert_eq!(
                price_count(&header, "$0.0010"),
                2,
                "actual and remaining keep canonical sub-cent precision: {header}"
            );
        }
        assert!(header.contains("2 unknown"), "{header}");
        assert!(rects.labels.intersection(rects.meter).is_empty());
        assert_eq!(tiny, frozen, "display must not alter exact ledger units");
        if index == 0 {
            insta::assert_snapshot!(format!("budget_micro_scope_{width}x{height}"), header);
        }
    }
}
#[test]
fn room_header_80x24() {
    room_header(80, 24);
}
#[test]
fn room_header_120x36() {
    room_header(120, 36);
}
#[test]
fn projection_label_80x24() {
    projection_label(80, 24);
}
#[test]
fn projection_label_120x36() {
    projection_label(120, 36);
}
#[test]
fn budget_scope_80x24() {
    budget_scope(80, 24);
}
#[test]
fn budget_scope_120x36() {
    budget_scope(120, 36);
}
#[test]
fn micro_header_80x24() {
    micro_header(80, 24);
}
#[test]
fn micro_header_120x36() {
    micro_header(120, 36);
}

fn reached_header(width: u16, height: u16, max_reached: bool) {
    let mut budget = view();
    if max_reached {
        budget.actual = budget.max;
    } else {
        budget.refusal = Some("The requested reservation exceeds available session funds.".into());
    }
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
    budget::render(
        &budget,
        Rect::new(0, 0, width, 1),
        &mut buffer,
        &Palette::new(ColorTier::NoColor),
    );
    let header = rows(&buffer).remove(0);
    if max_reached {
        assert!(
            header.contains("Session limit reached"),
            "{width}x{height}: {header}"
        );
    } else {
        assert!(
            header.contains("Session limit · step blocked"),
            "{width}x{height}: {header}"
        );
        assert!(
            !header.contains("reached") && !header.contains("exhausted"),
            "a blocked reservation does not mean actual spend hit the limit: {header}"
        );
    }
    assert!(
        !header.contains("DAILY_MAX_REACHED"),
        "raw enum leaked into human status: {header}"
    );
    for amount in if max_reached {
        ["$20.00", "$20.00", "$1.50", "$0.00"]
    } else {
        ["$3.42", "$20.00", "$1.50", "$15.08"]
    } {
        assert!(
            price_count(&header, amount) > 0,
            "missing {amount}: {header}"
        );
    }
    if max_reached {
        assert_eq!(
            price_count(&header, "$20.00"),
            2,
            "spent and limit must both remain complete: {header}"
        );
    }
    insta::assert_snapshot!(
        format!(
            "budget_reached_{}_{width}x{height}",
            if max_reached { "max" } else { "refusal" }
        ),
        header
    );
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
fn reached_max_header_80x24() {
    reached_header(80, 24, true);
}
#[test]
fn reached_max_header_120x36() {
    reached_header(120, 36, true);
}
#[test]
fn reached_refusal_header_80x24() {
    reached_header(80, 24, false);
}
#[test]
fn reached_refusal_header_120x36() {
    reached_header(120, 36, false);
}
#[test]
fn free_labels_80x24() {
    free_labels(80, 24);
}
#[test]
fn free_labels_120x36() {
    free_labels(120, 36);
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
#[test]
fn room_ledger_conversion_120x36() {
    ledger_projection_rounds_integral_units(120, 36);
}
