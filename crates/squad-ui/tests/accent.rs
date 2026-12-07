//! The accent is a mid blue that reads on the dark background, and warning never looks like it.
use ratatui::style::Color;
use squad_ui::fx::{ColorTier, ThemeMode, palette::contrast_ratio};
use squad_ui::theme::Theme;

fn rgb(c: Color) -> (u8, u8, u8) {
    match c {
        Color::Rgb(r, g, b) => (r, g, b),
        other => panic!("expected true colour, got {other:?}"),
    }
}

#[test]
fn dark_accent_is_the_new_blue_and_readable() {
    let theme = Theme::with_mode(ColorTier::TrueColor, ThemeMode::Dark);
    let accent = rgb(theme.palette.chrome());
    assert_eq!(accent, (0x4A, 0x9E, 0xF5), "accent is #4A9EF5");
    let bg = rgb(theme.palette.background());
    let ratio = contrast_ratio(accent, bg);
    assert!(ratio >= 4.5, "accent contrast {ratio:.2}:1 on {bg:?}");
    // Reverse-video selection (dark text on the accent) stays readable.
    let on_accent = contrast_ratio((0, 0, 0), accent);
    assert!(on_accent >= 4.5, "dark text on accent {on_accent:.2}:1");
}

#[test]
fn warning_differs_from_accent_in_every_theme() {
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let theme = Theme::with_mode(ColorTier::TrueColor, mode);
        let accent = theme.accent().fg;
        let warning = theme.warning().fg;
        assert_ne!(accent, warning, "{mode:?}");
        let bg = rgb(theme.palette.background());
        for (name, style) in [("accent", theme.accent()), ("warning", theme.warning())] {
            let r = contrast_ratio(rgb(style.fg.unwrap()), bg);
            assert!(r >= 4.5, "{mode:?} {name} {r:.2}:1");
        }
    }
}
