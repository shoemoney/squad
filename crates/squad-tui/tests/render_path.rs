//! One test in its own executable isolates the process-wide allocation counter.
use ratatui::{buffer::Buffer, layout::Rect, text::Line};
use squad_protocol::MessageId;
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::transcript::{TranscriptMessage, TranscriptView, render},
};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::alloc::System;
#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;
fn id(n: usize) -> MessageId {
    format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap()
}
fn paint(view: &TranscriptView, area: Rect, palette: &Palette) -> Buffer {
    let mut buffer = Buffer::empty(area);
    render(
        view,
        view.total_rows().saturating_sub(area.height as usize),
        area,
        &mut buffer,
        palette,
    );
    buffer
}
fn oracle(view: &TranscriptView, model: &TranscriptMessage, area: Rect, palette: &Palette) {
    let mut fresh = TranscriptView::new(area.width);
    fresh.upsert(model.clone());
    let mut actual = Buffer::empty(area);
    render(
        view,
        view.start_row(model.id).unwrap(),
        area,
        &mut actual,
        palette,
    );
    let mut expected = Buffer::empty(area);
    render(&fresh, 0, area, &mut expected, palette);
    assert_eq!(actual, expected);
}
#[test]
fn unchanged_400_message_frame_and_cache_invalidation_contract() {
    let source = "# Plan\n\n**Evidence** 世界 e\u{301} and a detailed tournament plan.\n\n```rust\nfn answer() -> u32 { 42 }\n```\n\n".repeat(50);
    for (width, height) in [(80, 24), (140, 42)] {
        let mut view = TranscriptView::new(width);
        for n in 1..=400 {
            view.upsert(TranscriptMessage::new(id(n), "claude", &source));
        }
        let area = Rect::new(0, 0, width, height);
        let palette = Palette::new(ColorTier::TrueColor);
        let mut buffer = paint(&view, area, &palette);
        let stats: Vec<_> = (1..=400)
            .map(|n| view.cache_stats(id(n)).unwrap())
            .collect();
        let top = view.total_rows().saturating_sub(height as usize);
        let region = Region::new(ALLOCATOR);
        for _ in 0..100 {
            buffer.reset();
            render(&view, top, area, &mut buffer, &palette);
        }
        let counts = region.change();
        assert!(
            counts.allocations + counts.reallocations <= 100 * 32,
            "fixed frame budget: {counts:?}"
        );
        for n in 1..=400 {
            assert_eq!(
                stats[n - 1],
                view.cache_stats(id(n)).unwrap(),
                "unchanged/off-screen message {n}"
            );
        }
        let mut model = view.message(id(400)).unwrap().clone();
        model.source = "# Edited\n\nA different **answer**.".into();
        model.presentation.revision += 1;
        view.upsert(model.clone());
        assert!(view.cache_stats(model.id).unwrap().parse_passes > stats[399].parse_passes);
        oracle(&view, &model, area, &palette);
        let before = view.cache_stats(model.id).unwrap();
        view.resize(width - 7);
        let resized = Rect::new(0, 0, width - 7, height);
        assert_eq!(
            view.cache_stats(model.id).unwrap().parse_passes,
            before.parse_passes
        );
        oracle(&view, &model, resized, &palette);
        let theme = squad_tui::theme::Theme::named(
            ColorTier::TrueColor,
            "dracula",
            std::path::Path::new("/dev/null"),
        )
        .unwrap();
        let before = view.cache_stats(model.id).unwrap();
        oracle(&view, &model, resized, &theme.palette);
        assert_eq!(view.cache_stats(model.id).unwrap(), before);
        model.presentation.expanded = !model.presentation.expanded;
        model.before_body = vec![Line::raw("Collapsed report summary")];
        view.upsert(model.clone());
        oracle(&view, &model, resized, &theme.palette);
        assert_eq!(
            view.cache_stats(model.id).unwrap().parse_passes,
            before.parse_passes
        );
        model.complete = false;
        view.upsert(model.clone());
        let before = view.cache_stats(model.id).unwrap();
        model.source.push_str("\n\nNew **token**");
        view.upsert(model.clone());
        assert_eq!(
            view.cache_stats(model.id).unwrap().parse_passes,
            before.parse_passes + 1
        );
        oracle(&view, &model, resized, &theme.palette);
        for n in 1..400 {
            assert_eq!(
                view.cache_stats(id(n)).unwrap().parse_passes,
                stats[n - 1].parse_passes
            );
        }
    }
}
