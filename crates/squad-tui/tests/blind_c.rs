#[path = "support/human_price.rs"]
mod human_price;
use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::fx::ColorTier;

fn screen(buffer: &Buffer) -> String {
    buffer
        .content
        .chunks(usize::from(buffer.area.width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn budget_header_never_turns_recorded_microdollars_into_zero() {
    use squad_tui::widgets::budget::{DailySpendView, render};
    for (amount, expected) in [
        (1, "$0.000001"),
        (100, "$0.00010"),
        (1_200, "$0.0012"),
        (9_999, "$0.01"),
    ] {
        let view = DailySpendView {
            actual: Some(amount),
            pending: Some(0),
            max: Some(amount),
            ..Default::default()
        };
        assert!(human_price::contains(&view.labels(), expected));
        let snapshot = squad_tui::session::DailySpendView {
            spent_usd: amount as f64 / 1_000_000.0,
            limit_usd: amount as f64 / 1_000_000.0,
            ..Default::default()
        };
        assert_eq!(human_price::count(&snapshot.label(), expected), 2);
        for width in [80, 120] {
            let area = Rect::new(0, 0, width, 1);
            let mut buffer = Buffer::empty(area);
            render(
                &view,
                area,
                &mut buffer,
                &squad_tui::theme::Theme::new(ColorTier::TrueColor).palette,
            );
            assert_eq!(human_price::count(&screen(&buffer), expected), 2);
        }
    }
}
