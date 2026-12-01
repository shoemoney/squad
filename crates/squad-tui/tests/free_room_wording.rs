use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::{Actor, Model, Nick, Text};
use squad_tui::{app::App, fx::TerminalCaps, ui};
use std::time::Duration;

fn model(nick: Actor, price: &str) -> Model {
    Model {
        nick,
        requested_slug: Text::new("fixture/model").unwrap(),
        resolved_slug: Text::new("fixture/model").unwrap(),
        roster_order: None,
        context_length: 4096,
        pricing: serde_json::json!({"prompt":price,"completion":"0","request":"0"}),
        resolved_at: "2026-11-30T00:00:00Z".parse().unwrap(),
    }
}
fn app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, true, (80, 24).into()).unwrap());
    let nick = Nick::new("alpha").unwrap();
    app.session.snapshot.context.roster = vec![nick.clone()];
    app.session.snapshot.models = vec![model(Actor::Member(nick), "0")];
    app.session.snapshot.daily_spend.limit_usd = 0.;
    app
}
fn screen(app: &mut App) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(80)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
}
#[test]
fn all_free_room_keeps_no_charge_wording_while_replies_run() {
    let mut app = app();
    for calls in [0, 2] {
        app.session.snapshot.daily_spend.unknown_calls = calls;
        let rows = screen(&mut app);
        let text = rows.join("\n");
        assert!(text.contains("Free models: no charge"), "{text}");
        assert_eq!(text.contains("2 replies in progress"), calls == 2, "{text}");
        assert!(!text.contains("No paid budget"));
        assert!(!text.contains("unknown"));
        assert!(!text.contains("accounting"));
        assert!(!text.contains("budget terms"));
        assert!(!app.accounting_visible());
    }
}
#[test]
fn mixed_room_keeps_existing_budget_and_accounting_wording() {
    let mut app = app();
    app.session
        .snapshot
        .models
        .push(model(Actor::Member(Nick::new("beta").unwrap()), "0.01"));
    app.session.snapshot.daily_spend.unknown_calls = 2;
    let rows = screen(&mut app);
    let text = rows.join("\n");
    assert!(
        text.contains("No paid budget · 2 calls awaiting accounting"),
        "{text}"
    );
    // Check the complete advice across its wrapping at 80 columns.
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(
            "Cost unknown: pending is a held reserve, unknown counts calls without a final cost."
        ),
        "{text}"
    );
    assert!(
        flat.contains("Use /help participants for the budget terms before another run."),
        "{text}"
    );
    assert!(!text.contains("Free models: no charge"));
    assert!(app.accounting_visible());
}
#[test]
fn free_member_header_does_not_invent_a_judge_seat() {
    let mut app = app();
    for separate_judge in [false, true] {
        if separate_judge {
            app.session.snapshot.models.push(model(Actor::Judge, "0"));
        }
        let rows = screen(&mut app);
        assert!(rows[0].contains("SQUAD · FREE: alpha"), "{}", rows[0]);
        assert!(!rows[0].contains("judge"), "{}", rows[0]);
    }
}
