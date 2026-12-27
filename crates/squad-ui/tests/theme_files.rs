//! Theme files: what is refused, what is kept, and what the user is told.
use ratatui::layout::Size;
use squad_ui::{
    frame::theme_in,
    fx::{ColorTier, TerminalCaps},
    theme::{Theme, data},
};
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

#[test]
fn a_name_that_leaves_the_themes_folder_or_is_reserved_is_refused() {
    let dir = folder("names");
    // A real theme one level up, where `../x` would find it.
    std::fs::write(dir.join("x.toml"), "inherits = \"nord\"\n").unwrap();
    let long = "a".repeat(65);
    for name in ["../x", "", "auto", &long] {
        assert!(data::load(name, &dir).is_err(), "loaded {name:?}");
        assert!(data::starter(name, "nord", &dir).is_err(), "made {name:?}");
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("x.toml")).unwrap(),
        "inherits = \"nord\"\n"
    );
    assert_eq!(std::fs::read_dir(dir.join("themes")).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_theme_loads_again_and_is_never_overwritten() {
    let dir = folder("starter");
    for from in data::names(&dir)
        .iter()
        .filter(|n| data::builtin(n).is_some())
    {
        let name = format!("my-{from}");
        data::starter(&name, from, &dir).unwrap();
        data::load(&name, &dir).unwrap_or_else(|why| panic!("{from}: {why}"));
    }
    let path = dir.join("themes/my-nord.toml");
    std::fs::write(&path, "inherits = \"nord\" # edited\n").unwrap();
    assert!(data::starter("my-nord", "dracula", &dir).is_err());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "inherits = \"nord\" # edited\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_kind_of_mistake_names_the_file_line_and_reason() {
    for (source, expected) in [
        ("inherits = \"nord\"\naccent =\n", "bad.toml:2: "),
        (
            "inherits = 1\n",
            "bad.toml:1: inherits: expected built-in name",
        ),
        (
            "inherits = \"nope\"\n",
            "bad.toml:1: inherits: unknown built-in theme",
        ),
        (
            "inherits = \"nord\"\naccnt = \"#ffffff\"\n",
            "bad.toml:2: accnt: unknown theme role",
        ),
        (
            "inherits = \"nord\"\naccent = \"blue\"\n",
            "bad.toml:2: accent: expected #RRGGBB",
        ),
        (
            "inherits = \"nord\"\naccent = 3\n",
            "bad.toml:2: accent: expected hex string",
        ),
        (
            "inherits = \"nord\"\nmembers = [\"#ffffff\"]\n",
            "bad.toml:2: members: expected exactly 12",
        ),
        (
            "accent = \"#ffffff\"\n",
            "missing role (or specify inherits)",
        ),
        (
            "inherits = \"nord\"\nbackground = \"#555555\"\nsurface = \"#ffffff\"\n",
            "no readable foreground on",
        ),
    ] {
        let why = data::parse("bad", source, Path::new("bad.toml")).unwrap_err();
        assert!(why.contains(expected), "{source:?} gave {why:?}");
    }
}

#[test]
fn a_theme_that_only_clashes_in_256_colours_is_refused_with_its_line() {
    let source = "inherits = \"dracula\"\nbackground = \"#000010\"\n\
                  surface = \"#ffffff\"\ntext = \"#ffffff\"\n";
    let why = data::parse("clash", source, Path::new("clash.toml")).unwrap_err();
    assert_eq!(
        why,
        "clash.toml:4: text: no readable foreground on surface with 256 colours"
    );
}

#[test]
fn a_theme_based_on_mono_gives_every_name_the_same_colour() {
    let dir = folder("mono");
    data::starter("copied", "mono", &dir).unwrap();
    std::fs::write(dir.join("themes/inherited.toml"), "inherits = \"mono\"\n").unwrap();
    for name in ["copied", "inherited"] {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let palette = Theme::named(tier, name, &dir).unwrap().palette;
            for slot in 0..12 {
                assert_eq!(
                    palette.member("x", slot),
                    palette.member("x", 0),
                    "{name} {tier:?} slot {slot}"
                );
            }
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}
