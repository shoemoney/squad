//! Every built-in theme stays readable, and colours that mean different things look different.
use ratatui::style::Color;
use squad_ui::{
    fx::ColorTier,
    fx::palette::{contrast_ratio, to_rgb},
    theme::Theme,
    theme::data,
};
use std::path::Path;

const DEPTHS: [ColorTier; 3] = [
    ColorTier::TrueColor,
    ColorTier::Indexed256,
    ColorTier::Ansi16,
];

fn named(tier: ColorTier, name: &str) -> Theme {
    Theme::named(tier, name, Path::new("unused")).unwrap()
}

/// Every built-in theme that has colour.
fn coloured() -> Vec<String> {
    let mut names = data::names(Path::new("unused"));
    names.retain(|n| n != "mono");
    names
}

fn readable(fg: Color, bg: Color, minimum: f64, what: &str) {
    let ratio = contrast_ratio(to_rgb(fg).unwrap(), to_rgb(bg).unwrap());
    assert!(ratio >= minimum, "{what}: {fg:?} on {bg:?} is {ratio:.2}:1");
}

#[test]
fn text_and_borders_are_readable_in_every_theme_at_every_colour_depth() {
    for name in coloured() {
        for tier in DEPTHS {
            let palette = named(tier, &name).palette;
            let at = |what: &str| format!("{name} {tier:?} {what}");
            for background in ["background", "surface"] {
                let bg = palette.data.background(background, tier);
                for role in data::ROLES.iter().filter(|r| {
                    !["background", "surface", "selection", "selection_text"].contains(r)
                }) {
                    let minimum = if *role == "border" { 3.0 } else { 4.5 };
                    readable(palette.semantic(role), bg, minimum, &at(role));
                }
                for slot in 0..12 {
                    readable(palette.member("x", slot), bg, 4.5, &at("member"));
                }
            }
            let (fg, bg) = palette.selection().unwrap();
            readable(fg, bg, 4.5, &at("selection"));
        }
    }
}

#[test]
fn added_and_removed_lines_and_errors_stand_out_in_every_coloured_theme() {
    for name in coloured() {
        for tier in DEPTHS {
            let palette = named(tier, &name).palette;
            for (a, b) in [("diff_added", "diff_removed"), ("error", "text")] {
                assert_ne!(
                    palette.semantic(a),
                    palette.semantic(b),
                    "{name} {tier:?} {a} and {b}"
                );
            }
        }
    }
}

#[test]
fn mono_has_no_colour_at_any_depth() {
    for tier in DEPTHS {
        let theme = named(tier, "mono");
        assert!(theme.is_mono());
        for role in data::ROLES {
            assert_eq!(theme.palette.semantic(role), Color::Reset, "{role}");
        }
    }
}

#[test]
fn the_contrast_maths_uses_what_a_basic_terminal_really_shows() {
    let ratio = contrast_ratio(to_rgb(Color::Green).unwrap(), (255, 255, 255));
    assert!(
        (2.0..2.3).contains(&ratio),
        "green on white is {ratio:.2}:1"
    );
    assert_eq!(to_rgb(Color::LightBlue), Some((92, 92, 255)));
}

#[test]
fn panels_stand_out_from_the_page_in_every_named_theme() {
    let differ = |name: &str, tier| {
        let data = named(tier, name).palette.data;
        assert_ne!(
            data.background("surface", tier),
            data.background("background", tier),
            "{name} {tier:?}"
        );
    };
    for (name, _, _) in data::BUILTINS {
        differ(name, ColorTier::TrueColor);
    }
    differ("one-dark", ColorTier::Indexed256);
}
