use proptest::prelude::*;
use squad_tui::theme::data;
use std::path::Path;

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_theme_configuration(name in ".{0,80}", source in prop_oneof![
        ".{0,2048}",
        squad_test_support::property::mutated(b"inherits = \"dark\"\nlight = false\ntext = \"#eeeeee\"\n")
            .prop_map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    ]) {
        if let Err(error) = data::parse(&name, &source, Path::new("synthetic-theme.toml")) {
            prop_assert!(!error.trim().is_empty());
        }
    }
    #[test]
    fn property_theme_inheritance_preserves_values(name in "[a-z]{1,20}", light in any::<bool>()) {
        let source = format!("inherits = \"dark\"\nlight = {light}\n");
        let parsed = data::parse(&name, &source, Path::new("synthetic-theme.toml")).unwrap();
        prop_assert_eq!(parsed.name, name);
        prop_assert_eq!(parsed.light, light);
        prop_assert_eq!(parsed.colors, data::builtin("dark").unwrap().colors);
    }
}
