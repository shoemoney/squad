use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::Color,
};
use squad_tui::fx::bubble::{Bubble, Level, Moment};
use std::time::Duration;

fn fixture(moment: Moment, level: Level, no_color: bool) -> (Buffer, Bubble, [Rect; 1]) {
    let area = Rect::new(0, 0, 28, 7);
    let mut buf = Buffer::empty(area);
    buf.set_string(3, 0, "claude", ratatui::style::Style::default());
    buf.set_string(
        3,
        1,
        "Readable 界 e\u{301}",
        ratatui::style::Style::default(),
    );
    buf.set_string(3, 2, "streaming text", ratatui::style::Style::default());
    buf.set_string(
        3,
        5,
        "412 tok · $0.0031 · 3.2s",
        ratatui::style::Style::default(),
    );
    let fx = Bubble {
        area,
        rail: Rect::new(1, 0, 1, 6),
        header: Rect::new(3, 0, 6, 1),
        footer: Rect::new(3, 5, 23, 1),
        cursor: Some(Position::new(17, 2)),
        tail: [
            Some(Position::new(16, 2)),
            Some(Position::new(15, 2)),
            Some(Position::new(14, 2)),
            Some(Position::new(13, 2)),
        ],
        status: Rect::new(21, 0, 5, 1),
        hue: Color::Rgb(224, 130, 90),
        text: Color::Rgb(230, 233, 239),
        error: Color::Red,
        level,
        no_color,
        moment,
    };
    (buf, fx, [Rect::new(3, 1, 14, 3)])
}

#[test]
fn static_settlement_and_protected_glyphs() {
    for moment in [
        Moment::Arrival,
        Moment::Streaming,
        Moment::Complete,
        Moment::Failure,
    ] {
        for level in [Level::Full, Level::Lite, Level::Off] {
            for no_color in [false, true] {
                let (base, fx, protected) = fixture(moment, level, no_color);
                for ms in (0..=400).step_by(13) {
                    let mut buf = base.clone();
                    fx.apply(Duration::from_millis(ms), &mut buf, &protected);
                    for y in 1..4 {
                        for x in 3..17 {
                            assert_eq!(buf[(x, y)].symbol(), base[(x, y)].symbol());
                        }
                    }
                }
                if let Some(duration) = fx.duration() {
                    let mut end = base.clone();
                    fx.apply(duration, &mut end, &protected);
                    let mut off = base.clone();
                    Bubble {
                        level: Level::Off,
                        ..fx
                    }
                    .apply(Duration::ZERO, &mut off, &protected);
                    assert_eq!(end, off);
                    assert!(fx.is_done(duration));
                } else {
                    assert!(!fx.is_done(Duration::MAX));
                }
            }
        }
    }
}

#[test]
fn tiny_clipped_rects_and_occupied_cursor_are_safe() {
    let (mut buf, mut fx, protected) = fixture(Moment::Streaming, Level::Full, false);
    fx.cursor = Some(Position::new(3, 1));
    fx.apply(Duration::ZERO, &mut buf, &protected);
    assert_eq!(buf[(3, 1)].symbol(), "R");
    fx.area = Rect::new(99, 99, 0, 0);
    fx.apply(Duration::MAX, &mut buf, &protected);
}
