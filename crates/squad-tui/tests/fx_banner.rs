use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::banner::{Banner, BannerMode};
use squad_tui::fx::banner::{BannerCache, Boundaries, ColourTier, Entrance, Level, Palette, Phase};
use std::time::Duration;

const TIERS: [ColourTier; 4] = [
    ColourTier::TrueColor,
    ColourTier::Indexed256,
    ColourTier::Ansi16,
    ColourTier::NoColor,
];
const TIMES: [u64; 7] = [0, 120, 280, 600, 900, 1600, 1900];

fn frame(entrance: &Entrance, width: u16, height: u16, ms: u64) -> Buffer {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, height));
    buf.set_string(2, 0, "transcript above", ratatui::style::Style::default());
    buf.set_string(
        2,
        12,
        "protected reply stays put",
        ratatui::style::Style::default(),
    );
    entrance.render(
        &mut buf,
        Rect::new(0, 2, width, entrance.art.height() as u16),
        Duration::from_millis(ms),
        &[Rect::new(0, 12, width, 1)],
    );
    buf
}
#[test]
fn all_final_frames_equal_off_and_protect_message_glyphs() {
    let mut cache = BannerCache::default();
    for kind in [
        Banner::Opening,
        Banner::Round(3),
        Banner::FinalRound,
        Banner::Verdict,
        Banner::Census,
        Banner::Crosscheck,
        Banner::Survey,
        Banner::Probe,
    ] {
        for tier in TIERS {
            for width in [40, 80, 120] {
                let off = Entrance::new(
                    &mut cache,
                    kind,
                    BannerMode::On,
                    width,
                    Level::Off,
                    Palette {
                        tier,
                        ..Palette::default()
                    },
                );
                for level in [Level::Full, Level::Lite, Level::Off] {
                    let mut entrance = Entrance::new(
                        &mut cache,
                        kind,
                        BannerMode::On,
                        width,
                        level,
                        Palette {
                            tier,
                            ..Palette::default()
                        },
                    );
                    assert_eq!(frame(&entrance, width, 24, 1900), frame(&off, width, 24, 0));
                    assert_eq!(frame(&entrance, width, 24, 1917), frame(&off, width, 24, 0));
                    for ms in TIMES {
                        let mut buf = Buffer::filled(
                            Rect::new(0, 0, width, 24),
                            ratatui::buffer::Cell::new("x"),
                        );
                        let before = buf.clone();
                        entrance.render(
                            &mut buf,
                            Rect::new(0, 2, width, 10),
                            Duration::from_millis(ms),
                            &[Rect::new(1, 3, width - 2, 2)],
                        );
                        for y in 3..5 {
                            for x in 1..width - 1 {
                                assert_eq!(buf[(x, y)], before[(x, y)]);
                            }
                        }
                        assert_eq!(buf[(0, 1)], before[(0, 1)]);
                    }
                    entrance.settle();
                    assert_eq!(frame(&entrance, width, 24, 120), frame(&off, width, 24, 0));
                    assert!(entrance.is_done(Duration::ZERO));
                }
            }
        }
    }
}
#[test]
fn judging_is_the_only_verdict_boundary_and_replay_never_animates() {
    let mut cache = BannerCache::default();
    let mut boundaries = Boundaries::default();
    assert!(boundaries.entering_judging(
        "contest-a",
        &mut cache,
        120,
        Level::Full,
        Palette::default(),
        true
    ));
    assert!(!boundaries.entering_judging(
        "contest-a",
        &mut cache,
        120,
        Level::Full,
        Palette::default(),
        true
    ));
    assert_eq!(
        boundaries
            .get("contest-a:verdict")
            .unwrap()
            .phase(Duration::ZERO),
        Phase::Dim
    );
    boundaries.verdict_arrived("contest-a");
    assert_eq!(
        boundaries
            .get("contest-a:verdict")
            .unwrap()
            .phase(Duration::ZERO),
        Phase::Static
    );
    boundaries.verdict_arrived("never-judged");
    assert!(boundaries.get("never-judged:verdict").is_none());
    for kind in [
        Banner::Census,
        Banner::Crosscheck,
        Banner::Survey,
        Banner::Probe,
    ] {
        let key = format!("{kind:?}");
        assert!(boundaries.insert(
            &key,
            Entrance::new(
                &mut cache,
                kind,
                BannerMode::On,
                80,
                Level::Full,
                Palette::default()
            ),
            false
        ));
        assert!(!boundaries.insert(
            &key,
            Entrance::new(
                &mut cache,
                kind,
                BannerMode::On,
                80,
                Level::Full,
                Palette::default()
            ),
            true
        ));
        assert!(boundaries.get(&key).unwrap().is_done(Duration::ZERO));
    }
}
#[test]
fn live_modes_deduplicate_settle_on_output_and_resize_without_replay() {
    let mut cache = BannerCache::default();
    let mut boundaries = Boundaries::default();
    for kind in [
        Banner::Census,
        Banner::Crosscheck,
        Banner::Survey,
        Banner::Probe,
    ] {
        let key = kind.text();
        assert!(boundaries.insert(
            &key,
            Entrance::new(
                &mut cache,
                kind,
                BannerMode::On,
                120,
                Level::Full,
                Palette::default()
            ),
            true
        ));
        assert!(!boundaries.insert(
            &key,
            Entrance::new(
                &mut cache,
                kind,
                BannerMode::On,
                120,
                Level::Full,
                Palette::default()
            ),
            true
        ));
        assert!(!boundaries.get(&key).unwrap().is_done(Duration::ZERO));
        boundaries.output_started(&key);
        let entry = boundaries.get(&key).unwrap();
        let off = Entrance::new(
            &mut cache,
            kind,
            BannerMode::On,
            120,
            Level::Off,
            Palette::default(),
        );
        assert_eq!(frame(entry, 120, 40, 120), frame(&off, 120, 40, 0));
        let mut resized = Entrance::new(
            &mut cache,
            kind,
            BannerMode::On,
            120,
            Level::Full,
            Palette::default(),
        );
        resized.resize(&mut cache, 80, BannerMode::On);
        let narrow = Entrance::new(
            &mut cache,
            kind,
            BannerMode::On,
            80,
            Level::Off,
            Palette::default(),
        );
        assert!(resized.is_done(Duration::ZERO));
        assert_eq!(frame(&resized, 80, 24, 0), frame(&narrow, 80, 24, 0));
    }
}
