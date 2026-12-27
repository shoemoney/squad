//! Theme files: what is refused, what is kept, and what the user is told.
use ratatui::layout::Size;
use squad_ui::{frame::theme_in, fx::TerminalCaps, theme::Theme};
use std::path::Path;

fn folder(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("squad-theme-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("themes")).unwrap();
    dir
}

/// The theme a 24-bit terminal gets when `name` is asked for.
fn chosen(name: &str, dir: &Path) -> Theme {
    let env = |key: &str| match key {
        "SQUAD_THEME" => Some(name.to_owned()),
        "COLORTERM" => Some("truecolor".into()),
        "TERM" => Some("xterm".into()),
        _ => None,
    };
    let caps = TerminalCaps::resolve(env, false, Size::new(80, 24)).unwrap();
    theme_in(caps, None, dir)
}

#[test]
fn a_wrong_name_or_a_broken_file_is_explained() {
    let dir = folder("notice");
    std::fs::write(
        dir.join("themes/bad.toml"),
        "inherits = \"dracula\"\naccnt = \"#ffffff\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("themes/torn.toml"),
        "inherits = \"nord\"\naccent = \n",
    )
    .unwrap();
    for (name, why) in [
        ("drcula", "no theme named \"drcula\""),
        ("bad", "bad.toml:2: accnt: unknown theme role"),
        ("torn", "torn.toml:2: "),
    ] {
        let theme = chosen(name, &dir);
        let notice = theme.notice.as_deref().expect(name);
        assert!(notice.contains(why), "{notice}");
        assert!(notice.contains("Using dark"), "{notice}");
        assert!(notice.contains("(recommended)"), "{notice}");
        assert!(!notice.contains('\n'), "{notice}");
        assert_eq!(theme.name(), "dark");
    }
    assert_eq!(chosen("nord", &dir).notice, None);
    std::fs::remove_dir_all(dir).unwrap();
}
