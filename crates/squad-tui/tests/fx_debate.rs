use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Color,
};
use squad_tui::fx::debate::*;
use std::time::Duration;
fn presentation(level: Level, no_color: bool) -> Presentation {
    Presentation { level, no_color }
}
fn versus() -> VersusCard<'static> {
    VersusCard {
        a: Contender {
            name: "claude",
            wins: 4,
            losses: 2,
            color: Color::Yellow,
        },
        b: Contender {
            name: "gemini",
            wins: 2,
            losses: 3,
            color: Color::Cyan,
        },
        topic: "Can a terminal be a broadcast stage?",
        seed: 17,
    }
}
#[test]
fn scores_tug_and_lead_use_authoritative_values() {
    let s = ScoreSlam {
        scores: Scores { a: 8, b: 7 },
        colors: [Color::Yellow, Color::Cyan],
    };
    assert_eq!(s.sample(Duration::ZERO, Level::Full), Scores { a: 0, b: 0 });
    assert_eq!(s.sample(SCORE_DURATION, Level::Full), s.scores);
    assert_eq!(s.sample(Duration::ZERO, Level::Off), s.scores);
    assert!(s.is_done(SCORE_DURATION));
    let bar = TugBar {
        previous: Scores { a: 0, b: 0 },
        current: Scores {
            a: u32::MAX,
            b: u32::MAX,
        },
        colors: s.colors,
    };
    assert_eq!(bar.split(TUG_DURATION, Level::Full, 30), 15);
    assert!(bar.is_done(TUG_DURATION));
    let mut flip = LeadFlip {
        previous: Scores { a: 1, b: 2 },
        current: Scores { a: 3, b: 2 },
        color: Color::Yellow,
    };
    assert!(flip.triggered());
    assert!(flip.is_done(LEAD_DURATION));
    assert_eq!(
        flip.row_highlight(Duration::ZERO, presentation(Level::Full, false)),
        Some(Color::White)
    );
    flip.current = Scores { a: 2, b: 2 };
    assert!(!flip.triggered());
    flip.previous = Scores { a: 0, b: 0 };
    flip.current = Scores { a: 2, b: 1 };
    assert!(!flip.triggered());
    assert!(versus().is_done(VERSUS_DURATION));
}
#[test]
fn clips_to_nonzero_rect_and_tiny_buffers() {
    for size in [0, 1, 2, 3] {
        let mut b = Buffer::empty(Rect::new(10, 20, size, size));
        let area = b.area;
        versus().draw(
            area,
            &mut b,
            Duration::ZERO,
            presentation(Level::Full, false),
        );
        ScoreSlam {
            scores: Scores { a: 10, b: 0 },
            colors: [Color::Yellow, Color::Cyan],
        }
        .draw(
            area,
            &mut b,
            Duration::ZERO,
            presentation(Level::Full, false),
        );
    }
}
