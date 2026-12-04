#[path = "support/human_price.rs"]
mod human_price;
#[path = "support/quota_fixture.rs"]
mod quota_fixture;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::app::App;
use std::time::Duration;

fn quoted(width: u16, height: u16, long: bool) -> (App, EventId) {
    let mut app =
        quota_fixture::app(squad_protocol::free_quota::now().timestamp_millis() + 60 * 60 * 1000);
    app.viewport_size = (width, height).into();
    let id = quota_fixture::quote(&mut app);
    if long {
        let mapping = (0..12)
            .map(|i| {
                format!(
                    "member{i}-vendor/paid-model-{i}-{}",
                    "long-identity-".repeat(20)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let EnvelopePayload::SystemNotice(notice) =
            &mut app.session.snapshot.events.last_mut().unwrap().content
        else {
            unreachable!()
        };
        notice.text = Text::diagnostic(format!(
            "Paid continuation quote: up to $123.46. Paid members: {mapping}. Final term: this exact quote only."
        ));
    }
    (app, id)
}
fn draw(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn approve(app: &mut App) {
    app.handle(
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn check_hidden(width: u16, height: u16) {
    let (mut app, _) = quoted(width, height, true);
    let visible = draw(&mut app, width, height);
    insta::assert_snapshot!(format!("quota_resize_{}x{}", width, height), visible);
    approve(&mut app);
    assert!(
        app.pending.is_none(),
        "hidden quote approved at {width}x{height}: {visible}"
    );
    assert!(visible.contains("Window too small"), "{visible}");
    assert!(
        visible.contains("needs") && visible.contains("Resize"),
        "{visible}"
    );
    assert!(
        visible.contains("Enter") && visible.contains("Esc"),
        "{visible}"
    );
    assert!(
        !visible.contains("$123."),
        "a blocked quote must not print a partial amount: {visible}"
    );
}
#[test]
fn quota_hidden_quote_60x10() {
    check_hidden(60, 10);
}
#[test]
fn quota_hidden_quote_80x10() {
    check_hidden(80, 10);
}
#[test]
fn quota_hidden_quote_80x15() {
    check_hidden(80, 15);
}
#[test]
fn quota_hidden_quote_60x20() {
    check_hidden(60, 20);
}
#[test]
fn quota_hidden_quote_40x24() {
    check_hidden(40, 24);
}
#[test]
fn quota_hidden_quote_80x24() {
    check_hidden(80, 24);
}
#[test]
fn quota_hidden_quote_120x36() {
    check_hidden(120, 36);
}
#[test]
fn complete_quota_quote_approves_its_identity_at_supported_sizes() {
    for (width, height) in [(80, 24), (120, 36)] {
        let (mut app, id) = quoted(width, height, false);
        let visible = draw(&mut app, width, height);
        assert!(
            human_price::contains(&visible, "$0.0010")
                && visible.contains("[c] Approve the exact displayed paid quote"),
            "{visible}"
        );
        approve(&mut app);
        assert!(
            matches!(app.pending,Some(Request::FreeQuotaPaid {quote_id:Some(actual),..}) if actual==id)
        );
    }
}
#[test]
fn quota_resize_blocks_quote_before_another_draw_and_larger_window_restores_it() {
    let (mut app, id) = quoted(120, 36, false);
    draw(&mut app, 120, 36);
    app.handle(Event::Resize(60, 10), Duration::ZERO);
    approve(&mut app);
    assert!(
        app.pending.is_none(),
        "resize must suspend approval before redraw"
    );
    app.handle(Event::Resize(120, 36), Duration::ZERO);
    let visible = draw(&mut app, 120, 36);
    assert!(human_price::contains(&visible, "$0.0010"));
    approve(&mut app);
    assert!(
        matches!(app.pending,Some(Request::FreeQuotaPaid {quote_id:Some(actual),..}) if actual==id)
    );
}

#[test]
fn a_quote_must_be_drawn_and_the_latest_quote_needs_its_own_draw() {
    let (mut app, _) = quoted(120, 36, false);
    approve(&mut app);
    assert!(
        app.pending.is_none(),
        "an unseen quote must not be accepted"
    );
    draw(&mut app, 120, 36);
    let latest = quota_fixture::quote(&mut app);
    approve(&mut app);
    assert!(
        app.pending.is_none(),
        "a newly arrived quote must not inherit an old disclosure"
    );
    draw(&mut app, 120, 36);
    approve(&mut app);
    assert!(
        matches!(app.pending,Some(Request::FreeQuotaPaid {quote_id:Some(id),..}) if id==latest)
    );
}
#[test]
fn a_large_window_exposes_every_paid_model_and_final_term_before_approval() {
    let (mut app, id) = quoted(200, 100, true);
    let visible = draw(&mut app, 200, 100);
    assert!(
        human_price::contains(&visible, "$123.46") && visible.contains("Final term:"),
        "{visible}"
    );
    let plain: String = visible
        .chars()
        .filter(|c| !c.is_whitespace() && !"│╭╮╰╯─┌┐└┘".contains(*c))
        .collect();
    for i in 0..12 {
        assert!(
            plain.contains(&format!(
                "member{i}-vendor/paid-model-{i}-{}",
                "long-identity-".repeat(20)
            )),
            "missing model {i}: {visible}"
        );
    }
    approve(&mut app);
    assert!(
        matches!(app.pending,Some(Request::FreeQuotaPaid {quote_id:Some(actual),..}) if actual==id)
    );
}

#[test]
fn quota_never_breaks_a_money_token_to_make_approval_fit() {
    for (width, height) in [(80, 24), (120, 36)] {
        let (mut app, _) = quoted(width, height, false);
        let amount = format!("${}.000001", "1234567890".repeat(20));
        let EnvelopePayload::SystemNotice(notice) =
            &mut app.session.snapshot.events.last_mut().unwrap().content
        else {
            unreachable!()
        };
        notice.text = Text::diagnostic(format!(
            "Paid continuation quote: up to {amount}. Final term: exact price."
        ));
        let visible = draw(&mut app, width, height);
        assert!(visible.contains("Window too small"), "{visible}");
        assert!(
            !visible.contains("$123"),
            "partial monetary token visible: {visible}"
        );
        approve(&mut app);
        assert!(app.pending.is_none());
        let visible = draw(&mut app, 400, 36);
        assert!(
            human_price::contains(&visible, &amount),
            "the full money token must occupy one row: {visible}"
        );
        approve(&mut app);
        assert!(matches!(
            app.pending,
            Some(Request::FreeQuotaPaid {
                quote_id: Some(_),
                ..
            })
        ));
    }
}

fn quota_padded_body_contract(width: u16, height: u16) {
    let (mut app, id) = quoted(width, height, false);
    // One cell wider than the themed panel's padded body, but narrower
    // than its border-only width. A border-only calculation split digits.
    let amount = format!("${}.000001", "7".repeat(usize::from(width - 11)));
    let EnvelopePayload::SystemNotice(notice) =
        &mut app.session.snapshot.events.last_mut().unwrap().content
    else {
        unreachable!()
    };
    notice.text = Text::diagnostic(format!(
        "Paid quote: up to {amount}\nFinal term: exact price."
    ));
    let visible = draw(&mut app, width, height);
    assert!(
        visible.contains("Window too small"),
        "{width}x{height}: {visible}"
    );
    assert!(
        !visible.contains("$777"),
        "partial monetary token: {visible}"
    );
    approve(&mut app);
    assert!(app.pending.is_none(), "clipped price was approved");
    let needed = visible
        .split("needs ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .trim_end_matches(';');
    let (needed_width, needed_height) = needed.split_once('×').unwrap();
    let needed_width: u16 = needed_width.parse().unwrap();
    let needed_height: u16 = needed_height.parse().unwrap();
    app.handle(Event::Resize(needed_width, needed_height), Duration::ZERO);
    let visible = draw(&mut app, needed_width, needed_height);
    assert!(
        human_price::contains(&visible, &amount),
        "advertised dimensions must show full amount: {visible}"
    );
    approve(&mut app);
    assert!(
        matches!(app.pending,Some(Request::FreeQuotaPaid {quote_id:Some(actual),..}) if actual==id)
    );
}

#[test]
fn quota_measures_actual_padded_body_80x24() {
    quota_padded_body_contract(80, 24);
}
#[test]
fn quota_measures_actual_padded_body_120x36() {
    quota_padded_body_contract(120, 36);
}

#[test]
fn partial_price_negatives_reject_digit_and_decimal_continuations() {
    for prefix in ["$123", "$777"] {
        for suffix in [".45", "4.12", ".000001"] {
            let clipped = format!("Window too small: {prefix}{suffix}");
            // Positive complete-token matching deliberately cannot detect this
            // partial prefix. No-partial-price guards must use raw matching.
            assert!(!human_price::contains(&clipped, prefix));
            assert!(clipped.contains(prefix));
        }
        assert!(!"Window too small: resize to read the quote".contains(prefix));
    }
}
