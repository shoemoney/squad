use proptest::prelude::*;
use ratatui::text::Line;
use squad_tui::markdown::{self, MarkdownRenderer};
use unicode_width::UnicodeWidthStr;

fn document() -> BoxedStrategy<String> {
    prop::collection::vec(
        prop_oneof![
            ".{0,100}",
            Just("| 界 | e\u{301} |\n| --- | --- |\n| 👩‍💻 | <tag> |\n".into()),
            Just("- outer\n  - nested\n    1. 👩‍💻e\u{301}界\n".into()),
            Just("```rust\n/* comment */ let x = \"界\";\n```\n".into()),
            Just("<table><tr><td>界</td></tr></table>\n&#27;[31m\n".into()),
            Just("\u{1b}]0;hidden\u{7}visible\n".into()),
        ],
        0..12,
    )
    .prop_map(|parts| parts.join("\n\n"))
    .boxed()
}

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_markdown_viewport(source in document(), width in 0usize..160) {
        for row in markdown::rendered_lines(&source, width) {
            prop_assert!(row.width() <= width, "width={width} row={row:?}");
            prop_assert!(row.to_string().width() <= width);
            prop_assert!(!row.to_string().chars().any(char::is_control));
        }
        for row in markdown::wrap_lines(&[Line::raw(source)], width) {
            prop_assert!(row.width() <= width);
            prop_assert!(row.to_string().width() <= width);
            prop_assert!(!row.to_string().chars().any(char::is_control));
        }
    }
    #[test]
    fn property_sanitizer_is_safe_and_idempotent(source in ".{0,2048}") {
        let clean = markdown::sanitize(&source);
        prop_assert!(!clean.chars().any(|c| c.is_control() && c != '\n' && c != '\t'));
        prop_assert_eq!(markdown::sanitize(&clean), clean);
    }
    #[test]
    fn property_markdown_stream_matches_fresh(source in document(), fraction in 0usize..101, width in 1usize..100) {
        let mut end = source.len() * fraction / 100;
        while !source.is_char_boundary(end) { end -= 1; }
        let mut streamed = MarkdownRenderer::new();
        streamed.update("same", &source[..end], false, width);
        streamed.update("same", &source, true, width);
        let mut fresh = MarkdownRenderer::new();
        fresh.update("same", &source, true, width);
        prop_assert_eq!(streamed.visible_rows(0..usize::MAX), fresh.visible_rows(0..usize::MAX));
    }
    #[test]
    fn property_filename_components(source in ".{0,2048}") {
        let slug = squad_tui::save::slug(&source);
        prop_assert!(!slug.is_empty() && slug.len() <= 20);
        prop_assert!(slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'));
    }
}

#[test]
fn property_markdown_size_scaled_runtime() {
    for fragment in [
        "plain 界 e\u{301} ",
        "<tag>text</tag> ",
        "- item\n  - nested\n",
        "| A | B |\n| - | - |\n| x | y |\n",
    ] {
        squad_test_support::property::assert_linear(
            |size| {
                let source = fragment.repeat(size / fragment.len());
                std::hint::black_box(markdown::rendered_lines(&source, 80));
            },
            8192,
        );
    }
}

#[test]
fn regression_zero_width_thaana_letter_has_no_visible_rows() {
    // Minimal input shrunk from property_markdown_viewport: U+07B1, width 0.
    let source = "\u{07b1}";
    assert!(markdown::rendered_lines(source, 0).is_empty());
    assert!(markdown::rendered_report_lines(&[Line::raw(source)], 0).is_empty());
    assert!(markdown::wrap_lines(&[Line::raw(source)], 0).is_empty());
    let mut renderer = MarkdownRenderer::new();
    renderer.update("same", source, true, 1);
    assert!(renderer.row_count() > 0);
    renderer.update("same", source, true, 0);
    assert_eq!(renderer.row_count(), 0);
    renderer.update("same", source, true, 1);
    assert!(!renderer.visible_rows(0..usize::MAX).lines.is_empty());
}
