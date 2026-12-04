#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{Terminal, backend::TestBackend};
use squad_tui::{app::App, fx::TerminalCaps};

fn check_refusal(width: u16, height: u16) {
    for (text, expected) in [
        (
            squad_store::accounting::daily_max_text(100, Some((99, 101))),
            vec!["$0.00011", "$0.000001"],
        ),
        (
            squad_store::accounting::daily_max_text(100, None),
            vec!["$0.00010"],
        ),
    ] {
        let mut app =
            App::new(TerminalCaps::resolve(|_| None, false, (width, height).into()).unwrap());
        app.guided.screen = None;
        app.session.last_error = Some(text);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, std::time::Duration::ZERO))
            .unwrap();
        let visible: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        for amount in expected {
            assert!(
                human_price::contains(&visible, amount),
                "missing {amount} at {width}x{height}: {visible}"
            );
        }
    }
}

#[test]
fn refusal_keeps_subcent_amounts_visible_80x24() {
    check_refusal(80, 24);
}

#[test]
fn refusal_keeps_subcent_amounts_visible_120x36() {
    check_refusal(120, 36);
}
