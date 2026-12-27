//! Every built-in theme stays readable, and colours that mean different things look different.
use squad_ui::{fx::ColorTier, theme::Theme, theme::data};
use std::path::Path;

fn named(tier: ColorTier, name: &str) -> Theme {
    Theme::named(tier, name, Path::new("unused")).unwrap()
}

/// Every built-in theme that has colour.
fn coloured() -> Vec<String> {
    let mut names = data::names(Path::new("unused"));
    names.retain(|n| n != "mono");
    names
}

#[test]
fn added_and_removed_lines_differ_in_every_coloured_theme() {
    for name in coloured() {
        let palette = named(ColorTier::TrueColor, &name).palette;
        assert_ne!(
            palette.semantic("diff_added"),
            palette.semantic("diff_removed"),
            "{name}"
        );
    }
}
