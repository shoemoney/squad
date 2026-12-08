//! Audit the public semantic styles, including the three original themes.
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use squad_tui::{
    fx::{
        ColorTier,
        palette::{contrast_ratio, to_rgb},
    },
    theme::{Theme, data},
    widgets::menu::{Menu, OptionRow},
};

fn pair(theme: &Theme, name: &str, style: Style, minimum: f64) {
    let (fg, bg) = (style.fg.expect(name), style.bg.expect(name));
    if theme.is_mono() {
        // NO_COLOR/mono deliberately inherits BOTH colors, so the user's accessible
        // terminal pair is preserved. Never whitelist a single inherited channel.
        assert_eq!((fg, bg), (Color::Reset, Color::Reset), "{name}");
        return;
    }
    let (fg, bg) = (to_rgb(fg).expect(name), to_rgb(bg).expect(name));
    assert!(!style.add_modifier.contains(Modifier::DIM), "{name}");
    let ratio = contrast_ratio(fg, bg);
    assert!(
        ratio + 1e-8 >= minimum,
        "{} {name}: {fg:?} on {bg:?} = {ratio}",
        theme.name()
    );
}

#[test]
fn every_theme_semantic_pair_is_explicit_and_meets_contrast() {
    let names = data::names(std::path::Path::new("/unused"));
    assert_eq!(names.len(), 19);
    for name in names {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
            ColorTier::NoColor,
        ] {
            let theme = Theme::named(tier, &name, std::path::Path::new("/unused")).unwrap();
            for (label, style, minimum) in [
                ("body", theme.body(), 4.5),
                ("surface", theme.surface(), 4.5),
                ("quiet", theme.quiet_chrome(), 4.5),
                ("border", theme.border(), 3.0),
                ("accent", theme.accent(), 4.5),
                ("focus", theme.focus_label(), 3.0),
                ("event", theme.event_accent(), 3.0),
                ("chrome", theme.chrome(), 3.0),
                ("success", theme.success(), 3.0),
                ("warning", theme.warning(), 3.0),
                ("error", theme.error(), 3.0),
                ("selection", theme.selected(), 4.5),
            ] {
                pair(&theme, label, style, minimum);
            }
            for &role in data::ROLES
                .iter()
                .filter(|r| !["background", "surface", "selection"].contains(r))
            {
                pair(
                    &theme,
                    role,
                    theme.role_style(role),
                    if role == "border" { 3.0 } else { 4.5 },
                );
            }
            for slot in 0..12 {
                pair(&theme, "member", theme.author("member", slot), 4.5);
            }
            pair(&theme, "self", theme.author("me", 0), 4.5);
        }
    }
}

#[test]
fn selection_has_a_text_marker_in_every_theme_and_without_color() {
    for name in data::names(std::path::Path::new("/unused")) {
        for tier in [ColorTier::TrueColor, ColorTier::NoColor] {
            let theme = Theme::named(tier, &name, std::path::Path::new("/unused")).unwrap();
            let options = (0..3)
                .map(|i| OptionRow {
                    key: (b'a' + i) as char,
                    label: format!("Choice {i}"),
                    compact_label: None,
                    description: String::new(),
                    price: None,
                    action: i,
                })
                .collect();
            let mut menu = Menu::new(vec![], options, 0);
            menu.selected = 1;
            for expert in [false, true] {
                let mut buf = Buffer::empty(Rect::new(0, 0, 80, 24));
                menu.render(buf.area, &mut buf, &theme, expert);
                theme.palette.finish_buffer(&mut buf);
                let rows = (0..24)
                    .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
                    .collect::<Vec<_>>();
                assert!(
                    rows.iter()
                        .any(|row| row.contains("Choice 1") && row.contains('>')),
                    "{name}/{tier:?}/{expert}"
                );
                if let Some(expected) = theme.palette.selection() {
                    let (y, row) = rows
                        .iter()
                        .enumerate()
                        .find(|(_, row)| row.contains("Choice 1"))
                        .unwrap();
                    let x = row.find("Choice 1").unwrap();
                    for column in x..x + "Choice 1".len() {
                        let cell = &buf[(column as u16, y as u16)];
                        assert_eq!(
                            (cell.fg, cell.bg),
                            expected,
                            "{name}/{tier:?}/{expert}: selected label"
                        );
                    }
                }
                for cell in &buf.content {
                    if theme.is_mono() {
                        assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset));
                    } else {
                        assert!(
                            to_rgb(cell.fg).is_some() && to_rgb(cell.bg).is_some(),
                            "{name}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn every_builtin_is_a_concrete_custom_theme_parent_including_mono() {
    for name in data::names(std::path::Path::new("/unused")) {
        let parent = data::builtin(&name).unwrap();
        for role in data::ROLES {
            assert!(to_rgb(parent.color(role)).is_some(), "{name}/{role}");
        }
        let source = format!("inherits = {name:?}");
        let custom = data::parse("custom", &source, std::path::Path::new("custom.toml")).unwrap();
        for &role in data::ROLES
            .iter()
            .filter(|r| !["background", "surface", "selection"].contains(r))
        {
            assert!(
                to_rgb(custom.foreground(role, ColorTier::TrueColor)).is_some(),
                "{name}/{role}"
            );
        }
    }
}

#[test]
fn selection_background_is_distinct_from_neighbors_in_all_nineteen_themes() {
    let names = data::names(std::path::Path::new("/unused"));
    assert_eq!(names.len(), 19);
    for name in names {
        let theme =
            Theme::named(ColorTier::TrueColor, &name, std::path::Path::new("/unused")).unwrap();
        let selected = theme.selected();
        assert!(selected.add_modifier.contains(Modifier::BOLD));
        if theme.is_mono() {
            assert!(selected.add_modifier.contains(Modifier::REVERSED));
            continue;
        }
        let selection_bg = if selected.add_modifier.contains(Modifier::REVERSED) {
            selected.fg
        } else {
            selected.bg
        }
        .unwrap();
        let neighbor = theme.body().bg.unwrap();
        let ratio = contrast_ratio(to_rgb(selection_bg).unwrap(), to_rgb(neighbor).unwrap());
        assert!(
            ratio >= 2.0,
            "{name}: selected and ordinary backgrounds ratio {ratio}"
        );
    }
}
