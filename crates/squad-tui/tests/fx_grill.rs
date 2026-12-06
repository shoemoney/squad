use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};
use std::time::Duration;
const GOLD: Color = Color::Rgb(255, 210, 63);
fn ms(t: u64) -> Duration {
    Duration::from_millis(t)
}
fn report(lines: &[&str], width: u16) -> Buffer {
    let mut b = Buffer::empty(Rect::new(0, 0, width, lines.len() as u16 + 5));
    b.set_style(b.area, Style::default().fg(Color::Rgb(150, 150, 150)));
    for (y, line) in lines.iter().enumerate() {
        b.set_stringn(
            0,
            y as u16,
            line,
            width as usize,
            Style::default().fg(Color::Rgb(150, 150, 150)),
        );
    }
    b
}
use squad_tui::fx::grill::{CompletionReason as Reason, GrillEffect, Level, Motion, Treatment};
fn effect(level: Level, nc: bool, replay: bool, treatment: Treatment) -> GrillEffect {
    GrillEffect::new(Motion::new(level, nc, replay), 1, treatment, GOLD)
}
#[test]
fn completion_reason_is_authoritative_and_failure_keeps_plan() {
    for reason in [Reason::Normal, Reason::Stopped, Reason::LeaderFailed] {
        let e = effect(
            Level::Full,
            false,
            false,
            Treatment::Complete {
                reason,
                survived_label: Rect::new(0, 0, 60, 5),
            },
        );
        let mut b = report(
            &[
                "FAILED · PLAN v2 last good plan",
                "Q: evidence? A: citation",
                "PASS · skipped griller",
            ],
            35,
        );
        let original = b.clone();
        e.apply(&mut b, ms(0));
        assert_eq!(b, original);
        assert!(e.is_done(ms(0)));
    }
}
