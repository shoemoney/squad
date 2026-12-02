use ratatui::{buffer::Buffer, layout::Rect, style::Style};
use squad_tui::{markdown, startup, text, widgets::contest_status};
use unicode_segmentation::UnicodeSegmentation;

#[test]
fn clipped_labels_cannot_overwrite_the_next_column_with_contextual_ligatures() {
    for source in [
        "ｶﾞ",
        "ｶﾟ",
        "ﾞ",
        "ﾟ",
        "aﾞ",
        "لا",
        "لآ",
        "א\u{200d}ל",
        "ᨕᨗ\u{200d}ᨐ",
        "ꓹꓼ",
        "ⵏ⵿ⴾ",
        "𐰲\u{200d}𐰃",
        "👩🏽‍💻🇺🇳",
    ] {
        for width in 1..9 {
            for fitted in [
                text::help_prefix(source, width),
                startup::shorten_middle(source, width),
                contest_status::fit_summary(source, width),
            ] {
                let mut buffer = Buffer::empty(Rect::new(0, 0, 32, 1));
                buffer[(width as u16, 0)].set_symbol("|");
                let (end, _) = buffer.set_stringn(0, 0, &fitted, usize::MAX, Style::default());
                assert!(
                    usize::from(end) <= width,
                    "{source:?} -> {fitted:?} occupies {end} cells, budget {width}"
                );
                assert_eq!(
                    buffer[(width as u16, 0)].symbol(),
                    "|",
                    "label overwrote adjacent column: {source:?}"
                );
                let mut original = Buffer::empty(Rect::new(0, 0, 32, 1));
                let (original_end, _) =
                    original.set_stringn(0, 0, source, usize::MAX, Style::default());
                if usize::from(original_end) > width {
                    assert!(
                        fitted.contains('…'),
                        "omission needs a marker: {source:?} -> {fitted:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn path_components_use_the_columns_written_by_the_buffer() {
    for width in 1..9 {
        for line in startup::wrap_path("لا/א\u{200d}ל/ꓹꓼ", width).lines() {
            let mut buffer = Buffer::empty(Rect::new(0, 0, 64, 1));
            let (end, _) = buffer.set_stringn(0, 0, line, usize::MAX, Style::default());
            assert!(
                usize::from(end) <= width,
                "{line:?} occupies {end} cells, budget {width}"
            );
        }
    }
}

#[test]
fn final_buffer_defence_never_retains_newline_tab_or_other_control_symbols() {
    for source in [
        "\n",
        "\t",
        "\r",
        "\0",
        "\x1b[2J",
        "\u{009b}2J",
        "\u{202e}",
        "a\nb",
    ] {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        buffer[(0, 0)].set_symbol(source);
        markdown::sanitize_buffer(&mut buffer);
        let symbol = buffer[(0, 0)].symbol();
        assert!(
            !symbol.chars().any(char::is_control),
            "unsafe residual cell: {symbol:?}"
        );
        let mut rendered = Buffer::empty(Rect::new(0, 0, 16, 1));
        let (end, _) = rendered.set_stringn(0, 0, symbol, usize::MAX, Style::default());
        assert!(
            end <= 1,
            "residual cell overwrites adjacent columns: {symbol:?}"
        );
    }
}

#[test]
fn cached_code_resize_measures_contextual_ligatures_per_written_grapheme() {
    let mut renderer = markdown::MarkdownRenderer::new();
    let source = "```\nلا\n```";
    renderer.update("ligature", source, true, 8);
    let parses = renderer.stats().parse_passes;
    for width in [5, 1, 80, 5] {
        renderer.update("ligature", source, true, width);
        assert_eq!(renderer.stats().parse_passes, parses);
        for line in renderer.visible_rows(0..usize::MAX).lines {
            let mut buffer = Buffer::empty(Rect::new(0, 0, 128, 1));
            let (end, _) = buffer.set_stringn(0, 0, line.to_string(), usize::MAX, Style::default());
            assert!(
                usize::from(end) <= width,
                "cached row uses {end} cells at width {width}: {line:?}"
            );
        }
    }
}

#[test]
fn oversized_indic_cluster_metadata_matches_its_visible_replacement() {
    let source = "क्".repeat(7) + "क";
    assert_eq!(source.graphemes(true).count(), 1);
    for width in 1..9 {
        for row in text::wrap(&source, width) {
            for cell in row.cells {
                let mut buffer = Buffer::empty(Rect::new(0, 0, 64, 1));
                let (end, _) =
                    buffer.set_stringn(0, 0, &cell.display, usize::MAX, Style::default());
                assert_eq!(
                    cell.width,
                    usize::from(end),
                    "replacement metadata at width {width}"
                );
            }
        }
    }
}
