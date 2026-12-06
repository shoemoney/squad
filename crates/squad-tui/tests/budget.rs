use ratatui::{buffer::Buffer, layout::Rect};
use squad_protocol::BudgetStateEvent;
use squad_tui::{
    fx::{ColorTier, Palette, meter::Heat},
    widgets::budget::{DailySpendView, render},
};
fn event() -> BudgetStateEvent {
    BudgetStateEvent {
        spent_usd: 3.42,
        reserved_usd: 1.5,
        limit_usd: 20.,
        estimated_usd: 0.,
        unresolved_attempts: 1,
        day: "2026-11-24".into(),
        unknown_calls: 1,
    }
}
#[test]
fn snapshots_replace_reservations_and_recompute_heat() {
    let mut e = event();
    let view = DailySpendView::from(&e);
    assert_eq!(view.remaining(), Some(15_080_000));
    assert!(view.labels().starts_with("Session limit: ~$3.42"));
    assert_eq!(view, DailySpendView::from(&e));
    e.spent_usd = 18.;
    e.reserved_usd = 0.;
    e.unknown_calls = 0;
    assert_eq!(DailySpendView::from(&e).heat(), Some(Heat::Hot));
    e.limit_usd = 40.;
    assert_eq!(DailySpendView::from(&e).heat(), Some(Heat::Normal));
    e.day = "2026-11-25".into();
    e.spent_usd = 0.;
    assert_eq!(DailySpendView::from(&e).actual, Some(0));
    e.spent_usd = f64::NAN;
    assert!(DailySpendView::from(&e).labels().contains("unavailable"));
}

#[test]
fn heat_uses_actual_and_refusal_retains_exact_contract_and_inflight_notice() {
    let mut e = event();
    e.unknown_calls = 0;
    e.limit_usd = 20.;
    e.spent_usd = 14.99;
    e.reserved_usd = 10.;
    assert_eq!(DailySpendView::from(&e).heat(), Some(Heat::Normal));
    for (actual, heat) in [(15., Heat::Warm), (18., Heat::Hot), (20., Heat::Max)] {
        e.spent_usd = actual;
        assert_eq!(DailySpendView::from(&e).heat(), Some(heat));
    }
    let view = DailySpendView::from(&e);
    let mut buf = Buffer::empty(Rect::new(0, 0, 80, 5));
    let rects = render(&view, buf.area, &mut buf, &Palette::new(ColorTier::NoColor));
    let text: String = (rects.refusal.y..rects.refusal.bottom())
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .map(|p| buf[p].symbol())
        .collect();
    assert!(!text.contains("DAILY_MAX_REACHED"));
    assert!(text.contains("Session limit reached"));
    assert!(text.contains("Session limit of $20.00 reached."));
    assert!(text.contains("SQUAD_DAILY_MAX_USD"));
    assert!(text.contains("In-flight calls continue."));
    let previous = view.spend().unwrap();
    e.day = "2026-11-25".into();
    assert_ne!(previous.day, DailySpendView::from(&e).spend().unwrap().day);
}

fn full_widget(view: &DailySpendView, width: u16, height: u16) -> Vec<String> {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    render(view, buf.area, &mut buf, &Palette::new(ColorTier::NoColor));
    buf.content
        .chunks(usize::from(width))
        .map(|row| {
            row.iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}
fn reached_maximum_matches_header(width: u16, height: u16) {
    let view = DailySpendView {
        day: "2026-12-04".into(),
        actual: Some(14_999),
        pending: Some(0),
        max: Some(14_999),
        ..Default::default()
    };
    let frozen = view.clone();
    let rows = full_widget(&view, width, height);
    let all = rows.join(" ");
    assert!(
        rows[0].contains("$0.015 / $0.015") || rows[0].contains("$0.015/$0.015"),
        "{all}"
    );
    assert!(
        all.contains("Session limit of $0.015 reached."),
        "reached notice must reuse the header maximum: {all}"
    );
    assert!(
        !all.contains("$0.02"),
        "same maximum changed between rows: {all}"
    );
    assert_eq!(view, frozen);
}
fn repeated_remaining_matches_header(width: u16, height: u16) {
    for (maximum, expected) in [(50_000, "$0.02"), (40_001, "$0.010003")] {
        let view = DailySpendView {
            day: "2026-12-04".into(),
            actual: Some(14_999),
            pending: Some(14_999),
            max: Some(maximum),
            ..Default::default()
        };
        let frozen = view.clone();
        let rows = full_widget(&view, width, height);
        let all = rows.join(" ");
        let header_left = rows[0]
            .split("remaining ")
            .nth(1)
            .or_else(|| rows[0].split("left ").nth(1))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        assert_eq!(header_left, expected, "{all}");
        assert!(
            rows.iter().skip(2).any(|row| row.contains(expected)),
            "lower row must reuse the complete header balance {expected}: {all}"
        );
        if maximum == 40_001 {
            assert!(
                !all.contains("Remaining $0.01 ·"),
                "lower row independently rounded the balance: {all}"
            );
        }
        assert_eq!(view, frozen);
    }
}
#[test]
fn reached_maximum_reuses_header_80x24() {
    reached_maximum_matches_header(80, 24);
}
#[test]
fn remaining_reuses_header_80x24() {
    repeated_remaining_matches_header(80, 24);
}
