//! Cell-level legacy style snapshots captured from ce0805709320be9636cb9aa8815affd5df54e662.
use squad_tui::{
    fx::{ColorTier, ThemeMode},
    theme::Theme,
};
include!("support/legacy_theme_contract.rs");
#[test]
fn original_dark_light_and_mono_cells_are_unchanged_at_every_colour_depth() {
    let expected: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("snapshots/legacy-theme-contract.json")).unwrap();
    for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Mono] {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
            ColorTier::NoColor,
        ] {
            let theme = Theme::with_mode(tier, mode);
            let key = format!("{mode:?}/{tier:?}");
            assert_eq!(legacy_theme_contract!(&theme), expected[&key], "{key}");
        }
    }
}
