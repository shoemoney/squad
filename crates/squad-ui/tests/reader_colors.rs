//! The plan reader draws code, links and quote bars in the theme's own colours.
use ratatui::style::{Color, Modifier, Style};
use squad_ui::{fx::ColorTier, markdown::MarkdownRenderer, theme::Theme};

const PLAN: &str = "Run `squad` and read [the docs](https://example.com).\n\n> Keep it small.\n";

/// Each non-blank span's text and style, as the reader paints it.
fn painted(theme: &Theme) -> Vec<(String, Style)> {
    let mut reader = MarkdownRenderer::new();
    reader.update("plan", PLAN, true, 80);
    reader
        .visible_rows_themed(0..reader.row_count(), &theme.palette)
        .lines
        .into_iter()
        .flat_map(|line| {
            let base = line.style;
            line.spans
                .into_iter()
                .map(move |s| (s.content.to_string(), base.patch(s.style)))
        })
        .filter(|(text, _)| !text.trim().is_empty())
        .collect()
}

fn style_of(spans: &[(String, Style)], part: &str) -> Style {
    spans
        .iter()
        .find(|(text, _)| text.contains(part))
        .unwrap_or_else(|| panic!("{part:?} is missing from {spans:?}"))
        .1
}

#[test]
fn mono_reader_has_no_colour_and_keeps_the_meaning() {
    let dir = std::path::Path::new("unused");
    for theme in [
        Theme::named(ColorTier::TrueColor, "mono", dir).unwrap(),
        Theme::named(ColorTier::NoColor, "dracula", dir).unwrap(),
    ] {
        let spans = painted(&theme);
        for (text, style) in &spans {
            for colour in [style.fg, style.bg] {
                assert!(
                    matches!(colour, None | Some(Color::Reset)),
                    "{text:?}: {style:?}"
                );
            }
        }
        assert!(
            style_of(&spans, "squad")
                .add_modifier
                .contains(Modifier::BOLD)
        );
        assert!(style_of(&spans, "│").add_modifier.contains(Modifier::DIM));
        assert!(
            style_of(&spans, "the docs")
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }
}

#[test]
fn coloured_reader_uses_the_theme() {
    let dir = std::path::Path::new("unused");
    for name in ["light", "dark", "dracula"] {
        for tier in [
            ColorTier::TrueColor,
            ColorTier::Indexed256,
            ColorTier::Ansi16,
        ] {
            let theme = Theme::named(tier, name, dir).unwrap();
            let spans = painted(&theme);
            for (part, role) in [("squad", "code"), ("the docs", "link"), ("│", "dim_text")] {
                assert_eq!(
                    style_of(&spans, part).fg,
                    Some(theme.palette.semantic(role)),
                    "{name} {tier:?} {part}"
                );
            }
        }
    }
}
