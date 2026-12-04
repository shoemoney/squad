//! A blocked next step does not mean actual spending has reached its limit.
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::BudgetStateEvent;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::budget::{self, DailySpendView},
};
const SCOPE: &str = "Applies to this session only; resets each local calendar day. New sessions have separate ledgers.";
fn draw(view: &DailySpendView, size: (u16, u16)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|frame| {
            budget::render(
                view,
                frame.area(),
                frame.buffer_mut(),
                &Palette::new(ColorTier::NoColor),
            );
        })
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(size.0))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn normalize(screen: &str) -> String {
    screen.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn event(spent: f64, held: f64) -> BudgetStateEvent {
    BudgetStateEvent {
        day: "2026-12-04".into(),
        spent_usd: spent,
        reserved_usd: held,
        limit_usd: 2.5,
        estimated_usd: 0.34,
        unresolved_attempts: 0,
        unknown_calls: 0,
    }
}
fn blocked(size: (u16, u16)) {
    let mut view = DailySpendView::from(&event(0.18, 2.));
    // Use the real fresh refusal producer; never invent a synthetic error body.
    let refusal = squad_store::accounting::preview_refusal_with_held(
        0.34, 500_000, 2_500_000, 180_000, 2_000_000,
    );
    view.refusal = Some(refusal.clone());
    let frozen = view.clone();
    let screen = normalize(&draw(&view, size));
    assert!(screen.contains("Session limit · step blocked"), "{screen}");
    for forbidden in ["reached", "exhausted", "DAILY_MAX_REACHED"] {
        assert!(
            !screen.contains(forbidden),
            "low actual spend was called exhausted: {screen}"
        );
    }
    assert!(
        screen.contains("remaining $0.32") || screen.contains("left $0.32"),
        "{screen}"
    );
    assert!(
        screen.contains("$0.18") && screen.contains("$2.00") && screen.contains("$2.50"),
        "{screen}"
    );
    assert!(
        screen.contains("This step may cost up to $0.50"),
        "{screen}"
    );
    assert!(
        screen.contains("Already held for other work $2.00; available now $0.32."),
        "{screen}"
    );
    assert!(
        screen
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .contains(
                &SCOPE
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
            ),
        "{screen}"
    );
    assert!(
        screen.contains("Raise SQUAD_DAILY_MAX_USD, choose cheaper models, or go back."),
        "{screen}"
    );
    assert_eq!(
        view, frozen,
        "rendering must not change balances or refusal authority"
    );
    assert_eq!(view.refusal.as_deref(), Some(refusal.as_str()));
}
fn actual_max(size: (u16, u16)) {
    let view = DailySpendView::from(&event(2.5, 0.));
    let frozen = view.clone();
    let screen = normalize(&draw(&view, size));
    assert!(
        screen.contains("Session limit reached"),
        "actual maximum may say reached: {screen}"
    );
    assert!(
        !screen.contains("DAILY_MAX_REACHED"),
        "raw enum identifier leaked: {screen}"
    );
    assert!(
        screen
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .contains(
                &SCOPE
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect::<String>()
            ),
        "{screen}"
    );
    assert!(
        screen.contains("remaining $0.00") || screen.contains("left $0.00"),
        "{screen}"
    );
    assert_eq!(view, frozen);
}
#[test]
fn blocked_step_is_not_reached_80x24() {
    blocked((80, 24));
}
#[test]
fn blocked_step_is_not_reached_120x36() {
    blocked((120, 36));
}
#[test]
fn actual_max_is_reached_without_raw_code_80x24() {
    actual_max((80, 24));
}
#[test]
fn actual_max_is_reached_without_raw_code_120x36() {
    actual_max((120, 36));
}
