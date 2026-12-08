//! Shared grapheme layout. Width policy: Cargo.lock's unicode-width 0.2.3,
//! measured per extended grapheme as Ratatui writes cells, non-CJK widths
//! (ambiguous characters occupy one cell), four-cell tab stops.
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// ASCII extended graphemes are single bytes except CRLF. Keep the Unicode
/// segmenter for all other input, without running its state machine per ASCII byte.
pub(crate) fn grapheme_indices(text: &str) -> GraphemeIndices<'_> {
    if text.is_ascii() {
        GraphemeIndices::Ascii { text, offset: 0 }
    } else {
        GraphemeIndices::Unicode(text.grapheme_indices(true))
    }
}

pub(crate) enum GraphemeIndices<'a> {
    Ascii { text: &'a str, offset: usize },
    Unicode(unicode_segmentation::GraphemeIndices<'a>),
}

impl<'a> Iterator for GraphemeIndices<'a> {
    type Item = (usize, &'a str);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Unicode(unicode) => unicode.next(),
            Self::Ascii { text, offset } => {
                if *offset == text.len() {
                    return None;
                }
                let start = *offset;
                *offset += if text[start..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
                Some((start, &text[start..*offset]))
            }
        }
    }
}

/// Cells written by Ratatui for a line, without whole-string ligature folding
/// across grapheme boundaries. Callers lay out newlines and expand tabs first.
pub fn display_width(text: &str) -> usize {
    if text.is_ascii() {
        return text.bytes().filter(|byte| !byte.is_ascii_control()).count();
    }
    text.graphemes(true)
        .map(grapheme_width)
        .fold(0usize, usize::saturating_add)
}

/// Match Ratatui 0.30's extra cells for halfwidth dakuten/handakuten.
pub(crate) fn grapheme_width(grapheme: &str) -> usize {
    if grapheme.len() == 1 {
        return usize::from(!grapheme.as_bytes()[0].is_ascii_control());
    }
    grapheme.width().saturating_add(
        grapheme
            .chars()
            .filter(|c| matches!(c, '\u{ff9e}' | '\u{ff9f}'))
            .count(),
    )
}

pub fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn boundaries(text: &str) -> Vec<usize> {
    text.grapheme_indices(true)
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellGrapheme {
    /// Byte range in the original source, including both bytes of CRLF.
    pub source: Range<usize>,
    pub display: String,
    pub column: usize,
    pub width: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VisualRow {
    pub source_start: usize,
    pub source_end: usize,
    pub cells: Vec<CellGrapheme>,
}

/// Greedy wrapping preserves source ranges. A grapheme wider than the viewport
/// is displayed as an ellipsis, without splitting its source range.
pub fn wrap(text: &str, width: usize) -> Vec<VisualRow> {
    let width = width.max(1);
    let mut rows = vec![VisualRow::default()];
    let mut column = 0;
    for (start, grapheme) in text.grapheme_indices(true) {
        let end = start + grapheme.len();
        if grapheme == "\n" || grapheme == "\r\n" {
            rows.last_mut().unwrap().source_end = start;
            rows.push(VisualRow {
                source_start: end,
                source_end: end,
                cells: vec![],
            });
            column = 0;
            continue;
        }
        let control = grapheme != "\t" && grapheme.chars().any(unsafe_control);
        let measured = if control { 1 } else { grapheme_width(grapheme) };
        let mut cells = if grapheme == "\t" {
            4 - column % 4
        } else {
            measured
        };
        if column > 0 && column.saturating_add(cells) > width {
            rows.push(VisualRow {
                source_start: start,
                source_end: start,
                cells: vec![],
            });
            column = 0;
            cells = if grapheme == "\t" { 4 } else { measured };
        }
        let oversized = cells > width;
        cells = if oversized && grapheme != "\t" {
            1
        } else {
            cells.min(width)
        };
        let display = if grapheme == "\t" {
            " ".repeat(cells)
        } else if oversized {
            "…".into()
        } else if control {
            "�".into()
        } else {
            grapheme.into()
        };
        // Replacement glyphs can be narrower than the source cluster. Cursor
        // geometry must describe the visible glyph while retaining its source.
        cells = display_width(&display);
        let row = rows.last_mut().unwrap();
        row.cells.push(CellGrapheme {
            source: start..end,
            display,
            column,
            width: cells,
        });
        row.source_end = end;
        column = column.saturating_add(cells);
    }
    // Give the caret its own row when the last row is exactly full.
    if column >= width {
        rows.push(VisualRow {
            source_start: text.len(),
            source_end: text.len(),
            cells: vec![],
        });
    }
    rows
}

pub fn cursor_position(rows: &[VisualRow], byte: usize) -> (usize, usize) {
    if rows.is_empty() {
        return (0, 0);
    }
    let row_index = rows
        .iter()
        .rposition(|row| row.source_start <= byte)
        .unwrap_or(0);
    let column = rows[row_index]
        .cells
        .iter()
        .take_while(|cell| cell.source.start < byte)
        .map(|cell| cell.width)
        .fold(0usize, usize::saturating_add);
    (row_index, column)
}

pub fn byte_at_column(row: &VisualRow, column: usize) -> usize {
    row.cells
        .iter()
        .find(|cell| cell.column.saturating_add(cell.width) > column)
        .map_or(row.source_end, |cell| cell.source.start)
}

/// Delimiter whitespace may be consumed at prose soft wraps. Source/editor and
/// code layout deliberately keep every grapheme through `wrap` instead.
pub fn is_wrap_delimiter(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_whitespace() && c != '\n' && c != '\r')
}

/// Clip a footer prefix by terminal columns, preserving the help suffix.
pub fn help_prefix(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let clean = single_line(text);
    let text = clean.as_ref();
    if display_width(text) <= width {
        return text.into();
    }
    let mut used = 0usize;
    let mut prefix: String = text
        .graphemes(true)
        .take_while(|g| {
            used = used.saturating_add(grapheme_width(g));
            used < width
        })
        .collect();
    prefix.push('…');
    prefix
}

pub(crate) fn unsafe_control(c: char) -> bool {
    c.is_control()
        || matches!(c,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Preserve the fast path for trusted chrome, while treating external locators
/// and labels as one safe terminal line before measuring them.
pub(crate) fn single_line(text: &str) -> std::borrow::Cow<'_, str> {
    if text.chars().any(unsafe_control) {
        std::borrow::Cow::Owned(crate::markdown::sanitize(text).replace(['\n', '\t'], " "))
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod fast_grapheme_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn byte_cursor_matches_unicode_segmentation(bytes in prop::collection::vec(0u8..128, 0..1024)) {
            let text = String::from_utf8(bytes).unwrap();
            prop_assert_eq!(grapheme_indices(&text).collect::<Vec<_>>(), text.grapheme_indices(true).collect::<Vec<_>>());
        }
        #[test]
        fn unicode_fallback_preserves_every_boundary(text in any::<String>()) {
            prop_assert_eq!(grapheme_indices(&text).collect::<Vec<_>>(), text.grapheme_indices(true).collect::<Vec<_>>());
        }
    }
    #[test]
    fn ascii_never_constructs_a_unicode_segmenter() {
        assert!(matches!(
            grapheme_indices("plain ASCII\r\n"),
            GraphemeIndices::Ascii { .. }
        ));
        assert!(matches!(
            grapheme_indices("世界 é"),
            GraphemeIndices::Unicode(_)
        ));
    }
    #[test]
    fn crlf_stays_one_grapheme() {
        assert_eq!(
            grapheme_indices("a\r\nb").collect::<Vec<_>>(),
            [(0, "a"), (1, "\r\n"), (3, "b")]
        );
    }
}
