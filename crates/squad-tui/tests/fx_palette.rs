use ratatui::style::{Color, Modifier};
use squad_tui::fx::{palette::*, *};
#[test]
fn canonical_members_and_default_body_in_every_tier() {
    for tier in [
        ColorTier::TrueColor,
        ColorTier::Indexed256,
        ColorTier::Ansi16,
        ColorTier::NoColor,
    ] {
        let palette = Palette::new(tier);
        assert_eq!(palette.body(), Color::Reset);
        assert_eq!(palette.member("me", 0), Color::Reset);
        for (slot, nick) in MEMBERS.iter().enumerate() {
            let expected = match tier {
                ColorTier::TrueColor => SIGNATURES[slot],
                ColorTier::Indexed256 => cube256(SIGNATURES[slot]),
                ColorTier::Ansi16 => ANSI_MEMBERS[slot],
                ColorTier::NoColor => Color::Reset,
            };
            assert_eq!(palette.member(nick, 11), expected);
        }
    }
}
#[test]
fn tier_palette_snapshot() {
    let snapshot = [
        ColorTier::TrueColor,
        ColorTier::Indexed256,
        ColorTier::Ansi16,
        ColorTier::NoColor,
    ]
    .into_iter()
    .map(|tier| {
        let p = Palette::new(tier);
        format!(
            "{tier:?}: {:?}; chrome={:?}; body={:?}",
            MEMBERS.map(|nick| p.member(nick, 0)),
            p.chrome(),
            p.body()
        )
    })
    .collect::<Vec<_>>()
    .join("\n");
    insta::assert_snapshot!(snapshot, @r"
TrueColor: [Rgb(224, 130, 90), Rgb(167, 139, 250), Rgb(25, 195, 154), Rgb(91, 155, 255), Rgb(230, 233, 239), Rgb(255, 79, 163), Rgb(172, 214, 76)]; chrome=Rgb(255, 210, 63); body=Reset
Indexed256: [Indexed(173), Indexed(141), Indexed(36), Indexed(69), Indexed(189), Indexed(205), Indexed(149)]; chrome=Indexed(221); body=Reset
Ansi16: [Yellow, Magenta, Green, Cyan, Blue, LightMagenta, LightRed]; chrome=Yellow; body=Reset
NoColor: [Reset, Reset, Reset, Reset, Reset, Reset, Reset]; chrome=Reset; body=Reset
");
}
#[test]
fn rgb_round_trip_and_short_hue_arc() {
    for color in SIGNATURES {
        if let Color::Rgb(r, g, b) = color {
            let Color::Rgb(r2, g2, b2) = Oklch::from_rgb(r, g, b).color() else {
                panic!()
            };
            for (a, b) in [(r, r2), (g, g2), (b, b2)] {
                assert!((i16::from(a) - i16::from(b)).abs() <= 1);
            }
        }
    }
    let mix = Oklch {
        l: 0.74,
        c: 0.15,
        h: 350.,
    }
    .mix(
        Oklch {
            l: 0.74,
            c: 0.15,
            h: 10.,
        },
        0.5,
    );
    assert!(mix.h < 0.001 || mix.h > 359.999);
    assert_eq!(mix.l, 0.74);
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        assert_eq!(interpolate(SIGNATURES[0], SIGNATURES[0], t), SIGNATURES[0]);
    }
}
#[test]
fn extra_slots_are_stable_distinct_and_perceptually_balanced() {
    let p = Palette::new(ColorTier::TrueColor);
    let again = Palette::new(ColorTier::TrueColor);
    let mut colors = Vec::new();
    for slot in 7..12 {
        let c = p.member("extra", slot);
        assert_eq!(c, again.member("extra", slot));
        assert!(!colors.contains(&c));
        colors.push(c);
        if let Color::Rgb(r, g, b) = c {
            let lch = Oklch::from_rgb(r, g, b);
            assert!((lch.l - 0.74).abs() < 0.003);
            assert!(lch.c <= 0.155);
        }
    }
    let p = Palette::new(ColorTier::Ansi16);
    let ansi: Vec<_> = (0..12).map(|slot| p.member("extra", slot)).collect();
    for (i, c) in ansi.iter().enumerate() {
        assert!(!ansi[..i].contains(c));
    }
}
#[test]
fn cube_mapping_and_reduced_gradients() {
    assert_eq!(cube256(Color::Rgb(0, 0, 0)), Color::Indexed(16));
    assert_eq!(cube256(Color::Rgb(255, 255, 255)), Color::Indexed(231));
    let p = Palette::new(ColorTier::Ansi16);
    let start = p.gradient(Color::Yellow, Color::Cyan, 0.25);
    let end = p.gradient(Color::Yellow, Color::Cyan, 0.75);
    assert_eq!(start.fg, Some(Color::Yellow));
    assert!(start.add_modifier.contains(Modifier::DIM));
    assert_eq!(end.fg, Some(Color::Cyan));
    assert!(end.add_modifier.contains(Modifier::BOLD));
    let nc = Palette::new(ColorTier::NoColor).gradient(Color::Yellow, Color::Cyan, 0.75);
    assert_eq!(nc.fg, None);
}

fn contrast_on(color: Color, background: (u8, u8, u8)) -> Option<f64> {
    to_rgb(color).map(|rgb| contrast_ratio(rgb, background))
}

#[test]
fn every_palette_entry_meets_wcag_contrast_against_its_background() {
    for (mode, background) in [
        (ThemeMode::Dark, DARK_BACKGROUND),
        (ThemeMode::Light, LIGHT_BACKGROUND),
    ] {
        for tier in [ColorTier::TrueColor, ColorTier::Indexed256] {
            let palette = Palette::with_mode(tier, mode);
            for (name, color, minimum) in palette.audit_entries() {
                // Dim/default-foreground roles have no colour of their own to measure.
                let Some(ratio) = contrast_on(color, background) else {
                    continue;
                };
                assert!(
                    ratio >= minimum,
                    "{mode:?}/{tier:?} {name} = {color:?}: {ratio:.2}:1 < {minimum}:1"
                );
            }
        }
    }
}

#[test]
fn ansi16_light_uses_only_hues_that_survive_a_white_background() {
    let palette = Palette::with_mode(ColorTier::Ansi16, ThemeMode::Light);
    for (name, color, minimum) in palette.audit_entries() {
        let Some(ratio) = contrast_on(color, LIGHT_BACKGROUND) else {
            continue;
        };
        assert!(ratio >= minimum, "{name} = {color:?}: {ratio:.2}:1");
    }
}

#[test]
fn light_palette_members_are_distinct_and_never_reset() {
    let palette = Palette::with_mode(ColorTier::TrueColor, ThemeMode::Light);
    let colors: Vec<_> = (0..12).map(|slot| palette.member("extra", slot)).collect();
    for (i, c) in colors.iter().enumerate() {
        assert!(matches!(c, Color::Rgb(..)));
        assert!(!colors[..i].contains(c), "slot {i} repeats {c:?}");
    }
}

#[test]
fn adapted_colours_are_readable_on_white_in_every_colour_tier() {
    let odd = [
        Color::Rgb(255, 210, 63),
        Color::Rgb(230, 233, 239),
        Color::Rgb(255, 255, 255),
        Color::Yellow,
        Color::LightCyan,
        Color::White,
        Color::Gray,
        Color::Indexed(226),
        Color::Indexed(250),
    ];
    for tier in [ColorTier::TrueColor, ColorTier::Indexed256] {
        let palette = Palette::with_mode(tier, ThemeMode::Light);
        for color in odd {
            let adapted = palette.adapt(color);
            let ratio = contrast_ratio(to_rgb(adapted).unwrap(), LIGHT_BACKGROUND);
            assert!(
                ratio >= TEXT_CONTRAST,
                "{tier:?} {color:?} -> {adapted:?} {ratio:.2}"
            );
            if tier == ColorTier::Indexed256 {
                assert!(matches!(adapted, Color::Indexed(_)));
            }
        }
    }
    let palette = Palette::with_mode(ColorTier::Ansi16, ThemeMode::Light);
    for color in odd {
        assert!(!matches!(
            palette.adapt(color),
            Color::Rgb(..) | Color::Indexed(_)
        ));
        assert!(!matches!(
            palette.adapt(color),
            Color::Yellow | Color::White | Color::Gray | Color::LightCyan
        ));
    }
}

#[test]
fn rgb_never_leaves_a_terminal_that_cannot_show_it() {
    use ratatui::{buffer::Buffer, layout::Rect};
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        for tier in [ColorTier::Indexed256, ColorTier::Ansi16] {
            let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 1));
            buffer[(0, 0)]
                .set_fg(Color::Rgb(10, 200, 30))
                .set_bg(Color::Rgb(5, 5, 5));
            Palette::with_mode(tier, mode).finish_buffer(&mut buffer);
            for cell in &buffer.content {
                assert!(!matches!(cell.fg, Color::Rgb(..)), "{mode:?}/{tier:?} fg");
                assert!(!matches!(cell.bg, Color::Rgb(..)), "{mode:?}/{tier:?} bg");
            }
        }
    }
}

#[test]
fn mono_strips_every_colour_but_keeps_modifiers() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer[(0, 0)]
        .set_fg(Color::Red)
        .set_bg(Color::Rgb(1, 2, 3))
        .modifier = Modifier::BOLD | Modifier::REVERSED;
    Palette::with_mode(ColorTier::TrueColor, ThemeMode::Mono).finish_buffer(&mut buffer);
    assert_eq!(buffer[(0, 0)].fg, Color::Reset);
    assert_eq!(buffer[(0, 0)].bg, Color::Reset);
    assert!(
        buffer[(0, 0)]
            .modifier
            .contains(Modifier::REVERSED | Modifier::BOLD)
    );
}

#[test]
fn light_ansi16_avoids_the_hues_xterm_draws_faintly_on_white() {
    let palette = Palette::with_mode(ColorTier::Ansi16, ThemeMode::Light);
    let mut used: Vec<_> = (0..12).map(|slot| palette.member("extra", slot)).collect();
    used.extend(Role::ALL.iter().map(|role| palette.role(*role)));
    used.push(palette.chrome());
    for color in used {
        assert!(
            matches!(
                color,
                Color::Red | Color::Blue | Color::Magenta | Color::Reset | Color::DarkGray
            ),
            "{color:?} washes out on a white background in xterm's own 16-colour table"
        );
    }
}
