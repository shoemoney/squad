use proptest::prelude::*;
use ratatui::{
    buffer::{Buffer, CellWidth},
    layout::Rect,
    style::Style,
    text::{Line, Span},
};
use squad_tui::{markdown, text};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

fn hostile() -> Vec<String> {
    [
        "",
        "世界한글カナ",
        "👩🏽‍💻👨‍👩‍👧‍👦🇺🇳🇯🇵",
        "e\u{301}a\u{308}",
        "שלום العربية\u{202e}abc\u{2066}def\u{2069}",
        "\u{200b}\u{200d}\u{feff}",
        "a\tb\r\nc",
        "x\x1b[2J\x1b]0;TITLE\x07\0\u{009b}2J\u{0085}y",
        "\r> Squad [Enter] Send\x08\x1b[H? help",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(["x".repeat(65_536)])
    .collect()
}

#[test]
fn footer_prefix_preserves_complete_graphemes() {
    for source in hostile() {
        let source = markdown::sanitize(&source).replace(['\n', '\t'], " ");
        for width in 0..32 {
            let prefix = text::help_prefix(&source, width);
            assert!(prefix.width() <= width);
            let prefix = if source.width() > width && width > 0 {
                prefix.strip_suffix('…').expect("visible omission")
            } else {
                &prefix
            };
            assert!(prefix.width() <= width, "{prefix:?} at {width}");
            assert!(
                source
                    .grapheme_indices(true)
                    .map(|(i, _)| i)
                    .chain([source.len()])
                    .any(|end| &source[..end] == prefix),
                "split grapheme: {prefix:?}"
            );
        }
    }
}

#[test]
fn middle_truncation_marks_omissions_without_splitting_either_end() {
    for source in hostile() {
        let source = markdown::sanitize(&source).replace(['\n', '\t'], " ");
        let boundaries = text::boundaries(&source);
        for width in 0..32 {
            let result = squad_tui::startup::shorten_middle(&source, width);
            assert!(result.width() <= width, "{result:?}");
            if width == 0 {
                assert!(result.is_empty());
            } else if source.width() <= width {
                assert_eq!(result, source);
            } else {
                let (prefix, suffix) = result.split_once('…').expect("visible omission");
                assert!(boundaries.contains(&prefix.len()));
                assert!(boundaries.contains(&(source.len() - suffix.len())));
                assert!(source.starts_with(prefix) && source.ends_with(suffix));
            }
        }
    }
}

#[test]
fn path_and_summary_helpers_bound_long_components_and_mark_omissions() {
    for source in hostile() {
        for width in [0, 1, 2, 5, 40, 80, 200] {
            let path = squad_tui::startup::wrap_path(&source, width);
            assert!(path.lines().all(|line| line.width() <= width));
            assert!(!path.chars().any(|c| c.is_control() && c != '\n'));
            let summary = squad_tui::widgets::contest_status::fit_summary(&source, width);
            assert!(summary.width() <= width);
            assert!(!summary.chars().any(char::is_control));
            for label in [
                text::help_prefix(&source, width),
                squad_tui::startup::shorten_middle(&source, width),
            ] {
                assert!(label.width() <= width);
                assert!(!label.chars().any(|c| c.is_control() || matches!(c,
                    '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')));
            }
        }
    }
    assert!(squad_tui::startup::wrap_path(&"界".repeat(100), 40).contains('…'));
    assert!(squad_tui::widgets::contest_status::fit_summary(&"界".repeat(100), 40).ends_with('…'));
}

#[test]
fn editor_rows_preserve_source_ranges_and_safe_bounded_cells() {
    assert_eq!(text::cursor_position(&[], 0), (0, 0));
    for source in hostile() {
        for width in [1, 2, 4, 40, 79, 80, 200, usize::MAX] {
            let rows = text::wrap(&source, width);
            let boundaries = text::boundaries(&source);
            for row in &rows {
                let mut column = 0;
                for cell in &row.cells {
                    assert_eq!(cell.column, column);
                    assert_eq!(cell.width, usize::from(cell.display.as_str().cell_width()));
                    assert!(boundaries.binary_search(&cell.source.start).is_ok());
                    assert!(boundaries.binary_search(&cell.source.end).is_ok());
                    assert!(!cell.display.chars().any(char::is_control));
                    column += cell.width;
                }
                assert!(column <= width);
            }
        }
    }
}

#[test]
fn markdown_rows_fit_even_when_one_grapheme_exceeds_the_viewport() {
    for source in hostile() {
        for width in [0, 1, 2, 4, 5, 40, 79, 80, 81, 100, 120, 200] {
            // Split styling *inside* a grapheme: layout must still treat it atomically.
            let spans = source
                .chars()
                .map(|c| Span::raw(c.to_string()))
                .collect::<Vec<_>>();
            for row in markdown::wrap_lines(&[Line::from(spans)], width) {
                assert!(row.width() <= width, "width={width}: {row:?}");
                assert!(!row.to_string().chars().any(|c| c.is_control()), "{row:?}");
            }
            for row in markdown::rendered_lines(&source, width.max(1)) {
                assert!(row.width() <= width.max(1), "width={width}: {row:?}");
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn arbitrary_unicode_layout_is_bounded(source in ".{0,256}", width in 1usize..201) {
        for row in markdown::wrap_lines(&[Line::raw(source.clone())], width) {
            prop_assert!(row.width() <= width);
            prop_assert!(!row.to_string().chars().any(|c| c.is_control()));
        }
        let clean = markdown::sanitize(&source).replace(['\n', '\t'], " ");
        let fitted = text::help_prefix(&clean, width);
        let mut buffer = Buffer::empty(Rect::new(0,0,1024,1));
        let (original_columns,_) = buffer.set_stringn(0,0,&clean,usize::MAX,Style::default());
        buffer.reset();
        let (fitted_columns,_) = buffer.set_stringn(0,0,&fitted,usize::MAX,Style::default());
        prop_assert!(usize::from(fitted_columns) <= width);
        let prefix = if usize::from(original_columns) > width {
            fitted.strip_suffix('…').expect("visible omission")
        } else { &fitted };
        prop_assert!(prefix.width() <= width);
        prop_assert!(clean.grapheme_indices(true).map(|(i, _)| i)
            .chain([clean.len()]).any(|end| &clean[..end] == prefix));
    }
}
