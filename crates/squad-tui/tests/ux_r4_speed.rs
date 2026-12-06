//! Release sampling helper. Ordinary regression tests live alongside the search oracle below.
use squad_protocol::MessageId;
use squad_tui::search::{SearchDocument, SearchState};

fn documents() -> Vec<SearchDocument> {
    (1..=500).map(|n| SearchDocument {
        id: format!("01900000-0000-7000-8000-{n:012x}").parse::<MessageId>().unwrap(),
        source: "A realistic **answer** with evidence, 世界, e\u{301} and 👨‍👩‍👧‍👦.\n\n```rust\nlet result = 42;\n```\n\n".repeat(12),
        durable: true, collapsed: false,
    }).collect()
}
// The original eager grapheme-boundary algorithm is the correctness oracle.
fn reference(documents: &[SearchDocument], query: &str) -> Vec<squad_tui::search::SearchMatch> {
    use unicode_segmentation::UnicodeSegmentation;
    let mut matches = Vec::new();
    if query.is_empty() {
        return matches;
    }
    for doc in documents.iter().filter(|doc| doc.durable) {
        let source = squad_tui::markdown::sanitize(&doc.source);
        let boundaries: Vec<usize> = source
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain(std::iter::once(source.len()))
            .collect();
        for (start, matched) in source.match_indices(query) {
            let end = start + matched.len();
            matches.push(squad_tui::search::SearchMatch {
                id: doc.id,
                bytes: start..end,
                graphemes: boundaries
                    .partition_point(|b| *b <= start)
                    .saturating_sub(1)
                    ..boundaries.partition_point(|b| *b < end),
                reveal: doc.collapsed,
            });
        }
    }
    matches
}

#[test]
fn search_matches_and_rendered_anchors_equal_eager_reference() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::{
        fx::{ColorTier, Palette, ThemeMode},
        widgets::transcript::{TranscriptMessage, TranscriptView, render},
    };
    let mut docs = documents();
    docs.truncate(3);
    docs[0].source = "\x1b[31me\u{301} 世界 👨‍👩‍👧‍👦\r\n evidence evidence\t\0".into();
    docs[1].collapsed = true;
    docs[2].durable = false;
    for edit in [false, true] {
        if edit {
            docs[0].source = "edited **earlier** message e\u{301} evidence".into();
        }
        for query in [
            "", "absent", "evidence", "e", "\u{301}", "👩", "世界", "\n", " ",
        ] {
            let mut state = SearchState {
                query: query.into(),
                ..Default::default()
            };
            state.refresh(&docs, true, None);
            let expected = reference(&docs, query);
            assert_eq!(state.matches, expected, "edit={edit} query={query:?}");
            // Render at every returned canonical source anchor, across resize and theme changes.
            let mut cached = TranscriptView::new(80);
            for doc in &docs {
                cached.upsert(TranscriptMessage::new(doc.id, "claude", &doc.source));
            }
            for width in [80, 140, 81, 80] {
                cached.resize(width);
                let mut fresh = TranscriptView::new(width);
                for doc in &docs {
                    fresh.upsert(TranscriptMessage::new(doc.id, "claude", &doc.source));
                }
                for mode in [ThemeMode::Dark, ThemeMode::Light] {
                    let palette = Palette::with_mode(ColorTier::TrueColor, mode);
                    let area = Rect::new(0, 0, width, 24);
                    for (actual, expected) in state.matches.iter().zip(&expected).take(3) {
                        let anchor = squad_tui::widgets::transcript::TranscriptAnchor {
                            id: actual.id,
                            source_grapheme: actual.graphemes.start,
                            row_in_header: None,
                        };
                        let expected_anchor = squad_tui::widgets::transcript::TranscriptAnchor {
                            id: expected.id,
                            source_grapheme: expected.graphemes.start,
                            row_in_header: None,
                        };
                        let mut left = Buffer::empty(area);
                        let mut right = Buffer::empty(area);
                        render(
                            &cached,
                            cached.row_for_anchor(anchor).unwrap(),
                            area,
                            &mut left,
                            &palette,
                        );
                        render(
                            &fresh,
                            fresh.row_for_anchor(expected_anchor).unwrap(),
                            area,
                            &mut right,
                            &palette,
                        );
                        assert_eq!(left, right);
                    }
                }
            }
        }
    }
}

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
fn legacy_wrap_lines(lines: &[Line<'_>], width: usize, prose: bool) -> Vec<Line<'static>> {
    if width == 0 {
        return Vec::new();
    }
    let padding = if width >= 5 { 2 } else { 0 };
    let available = width - 2 * padding;
    let mut output = Vec::new();
    for line in lines {
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        let mut row = Vec::new();
        let mut cells = 0;
        let mut source_cells = 0;
        let mut soft_wrap = false;
        let mut span_index = 0;
        let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
        let words: std::collections::HashMap<usize, usize> = text
            .split_word_bound_indices()
            .filter(|(_, word)| !word.chars().all(char::is_whitespace))
            .map(|(offset, word)| (offset, word.width()))
            .collect();
        for (offset, grapheme) in text.grapheme_indices(true) {
            if let Some(word_width) = words.get(&offset)
                && *word_width <= available
                && cells + word_width > available
                && !row.is_empty()
            {
                if prose {
                    trim_delimiters(&mut row);
                }
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                soft_wrap = true;
            }
            while offset >= span_end && span_index + 1 < line.spans.len() {
                span_index += 1;
                span_end += line.spans[span_index].content.len();
            }
            let style = line
                .spans
                .get(span_index)
                .map_or(line.style, |span| line.style.patch(span.style));
            if grapheme == "\n" || grapheme == "\r\n" {
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                source_cells = 0;
                soft_wrap = false;
                continue;
            }
            let expanded;
            let grapheme = if grapheme == "\t" {
                expanded = " ".repeat(4 - source_cells % 4);
                expanded.as_str()
            } else {
                grapheme
            };
            // Expanded tab spaces may wrap individually; original graphemes never do.
            let parts: Vec<&str> = if grapheme.starts_with(' ') {
                grapheme.graphemes(true).collect()
            } else {
                vec![grapheme]
            };
            for part in parts {
                let size = UnicodeWidthStr::width(part);
                if cells + size > available && !row.is_empty() {
                    if prose {
                        trim_delimiters(&mut row);
                    }
                    output.push(padded(std::mem::take(&mut row), padding));
                    cells = 0;
                    soft_wrap = true;
                }
                if prose && soft_wrap && row.is_empty() && squad_tui::text::is_wrap_delimiter(part)
                {
                    continue;
                }
                row.push(Span::styled(part.to_owned(), style));
                cells += size;
                source_cells += size;
            }
        }
        output.push(padded(row, padding));
    }
    output
}

fn terminal_cells(text: &str) -> usize {
    text.graphemes(true)
        .map(|g| {
            g.width()
                + g.chars()
                    .filter(|c| matches!(c, '\u{ff9e}' | '\u{ff9f}'))
                    .count()
        })
        .sum()
}

// Independent eager policy oracle: consume terminal sequences from the entire
// logical string, retaining source styles before the historical HashMap wrapper.
fn safe_logical_lines(lines: &[Line<'_>]) -> Vec<Line<'static>> {
    lines
        .iter()
        .map(|line| {
            let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            let chars: Vec<_> = text.char_indices().collect();
            let mut spans = Vec::new();
            let mut i = 0;
            while i < chars.len() {
                let (offset, mut ch) = chars[i];
                i += 1;
                let mut csi = ch == '\u{9b}';
                let mut string = matches!(ch, '\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}');
                if ch == '\x1b' {
                    if i == chars.len() {
                        break;
                    }
                    let next = chars[i].1;
                    i += 1;
                    csi = next == '[';
                    string = matches!(next, ']' | 'P' | 'X' | '^' | '_');
                    if !csi && !string {
                        if (' '..='/').contains(&next) {
                            while i < chars.len() {
                                let c = chars[i].1;
                                i += 1;
                                if ('0'..='~').contains(&c) {
                                    break;
                                }
                            }
                        }
                        continue;
                    }
                }
                if csi {
                    while i < chars.len() {
                        let c = chars[i].1;
                        i += 1;
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                    continue;
                }
                if string {
                    let mut escape = false;
                    while i < chars.len() {
                        let c = chars[i].1;
                        i += 1;
                        if c == '\u{9c}' || c == '\x07' || (escape && c == '\\') {
                            break;
                        }
                        escape = c == '\x1b';
                    }
                    continue;
                }
                if ch == '\r' {
                    if chars.get(i).is_some_and(|(_, c)| *c == '\n') {
                        continue;
                    }
                    ch = '\n';
                }
                if ch != '\n' && ch != '\t' && unsafe_char(ch) {
                    continue;
                }
                let mut end = 0;
                let style = line
                    .spans
                    .iter()
                    .find_map(|span| {
                        end += span.content.len();
                        (offset < end).then_some(span.style)
                    })
                    .unwrap_or_default();
                spans.push(Span::styled(ch.to_string(), style));
            }
            let mut clean = Line::from(spans);
            clean.style = line.style;
            clean
        })
        .collect()
}

fn unsafe_char(c: char) -> bool {
    c.is_control()
        || matches!(c,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn policy_is_noop(lines: &[Line<'_>], width: usize) -> bool {
    let padding = if width >= 5 { 2 } else { 0 };
    let available = width - 2 * padding;
    lines.iter().all(|line| {
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        text == squad_tui::markdown::sanitize(&text)
            && text
                .split_word_bounds()
                .all(|word| terminal_cells(word) == word.width())
            && (width == 0
                || text
                    .graphemes(true)
                    .all(|g| matches!(g, "\t" | "\n" | "\r\n") || terminal_cells(g) <= available))
    })
}

fn assert_safe_rows(lines: &[Line<'_>], source: &[Line<'_>], width: usize) {
    let clean = safe_logical_lines(source);
    let clusters: Vec<String> = clean
        .iter()
        .flat_map(|line| {
            let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            text.graphemes(true).map(str::to_owned).collect::<Vec<_>>()
        })
        .collect();
    for line in lines {
        assert!(line.width() <= width, "overwide at {width}: {line:?}");
        assert!(
            line.spans
                .iter()
                .map(|span| terminal_cells(&span.content))
                .sum::<usize>()
                <= width,
            "overwide physical columns at {width}: {line:?}"
        );
        for span in &line.spans {
            assert!(!span.content.chars().any(unsafe_char), "unsafe: {span:?}");
            for g in span.content.graphemes(true) {
                assert!(
                    g == " " || g == "…" || clusters.iter().any(|s| s == g),
                    "split or invented cluster: {g:?}"
                );
            }
        }
    }
}

fn safe_wrap_lines(lines: &[Line<'_>], width: usize, prose: bool) -> Vec<Line<'static>> {
    if width == 0 {
        return Vec::new();
    }
    let padding = if width >= 5 { 2 } else { 0 };
    let available = width - 2 * padding;
    let mut output = Vec::new();
    let clean = safe_logical_lines(lines);
    for line in &clean {
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        let mut row = Vec::new();
        let mut cells = 0;
        let mut source_cells = 0;
        let mut soft_wrap = false;
        let mut span_index = 0;
        let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
        let words: std::collections::HashMap<usize, usize> = text
            .split_word_bound_indices()
            .filter(|(_, word)| !word.chars().all(char::is_whitespace))
            .map(|(offset, word)| (offset, terminal_cells(word)))
            .collect();
        for (offset, grapheme) in text.grapheme_indices(true) {
            if let Some(word_width) = words.get(&offset)
                && *word_width <= available
                && cells + word_width > available
                && !row.is_empty()
            {
                if prose {
                    trim_delimiters(&mut row);
                }
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                soft_wrap = true;
            }
            while offset >= span_end && span_index + 1 < line.spans.len() {
                span_index += 1;
                span_end += line.spans[span_index].content.len();
            }
            let style = line
                .spans
                .get(span_index)
                .map_or(line.style, |span| line.style.patch(span.style));
            if grapheme == "\n" || grapheme == "\r\n" {
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                source_cells = 0;
                soft_wrap = false;
                continue;
            }
            let expanded;
            let grapheme = if grapheme == "\t" {
                expanded = " ".repeat(4 - source_cells % 4);
                expanded.as_str()
            } else {
                grapheme
            };
            // Expanded tab spaces may wrap individually; original graphemes never do.
            let parts: Vec<&str> = if grapheme.starts_with(' ') {
                grapheme.graphemes(true).collect()
            } else {
                vec![grapheme]
            };
            for part in parts {
                let part = if terminal_cells(part) > available {
                    "…"
                } else {
                    part
                };
                let size = terminal_cells(part);
                if cells + size > available && !row.is_empty() {
                    if prose {
                        trim_delimiters(&mut row);
                    }
                    output.push(padded(std::mem::take(&mut row), padding));
                    cells = 0;
                    soft_wrap = true;
                }
                if prose && soft_wrap && row.is_empty() && squad_tui::text::is_wrap_delimiter(part)
                {
                    continue;
                }
                row.push(Span::styled(part.to_owned(), style));
                cells += size;
                source_cells += size;
            }
        }
        output.push(padded(row, padding));
    }
    output
}

fn padded(mut spans: Vec<Span<'static>>, padding: usize) -> Line<'static> {
    if padding > 0 {
        spans.insert(0, Span::raw(" ".repeat(padding)));
        spans.push(Span::raw(" ".repeat(padding)));
    }
    Line::from(spans)
}
fn trim_delimiters(row: &mut Vec<Span<'static>>) {
    while row
        .last()
        .is_some_and(|s| squad_tui::text::is_wrap_delimiter(&s.content))
    {
        row.pop();
    }
}
fn assert_wrapped_text_matches_safe_reference(lines: &[Line<'_>], width: usize) {
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        widgets::{Paragraph, Widget},
    };
    let actual = squad_tui::markdown::wrap_lines(lines, width);
    let expected = safe_wrap_lines(lines, width, true);
    let text_rows = |rows: &[Line<'_>]| {
        rows.iter()
            .map(|row| {
                row.spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        text_rows(&actual),
        text_rows(&expected),
        "width={width} source={lines:?}"
    );
    assert_safe_rows(&actual, lines, width);
    let area = Rect::new(0, 0, width as u16, expected.len() as u16);
    let mut left = Buffer::empty(area);
    let mut right = Buffer::empty(area);
    Paragraph::new(actual).render(area, &mut left);
    Paragraph::new(expected).render(area, &mut right);
    assert_eq!(left, right);
}

#[test]
fn soft_wrap_feff_tab_seed_9002242d_preserves_thirteen_rows() {
    // Fixed minimum from the retained proptest seed. FEFF occupies a row but
    // no terminal cells; the following expanded tab must still consume space.
    let lines = [Line::from(vec![
        Span::raw("0क़¡ः a0A0a\u{3fffe}\u{3fffe} \u{3fffe} \u{feff}"),
        Span::raw("\tͰ"),
    ])];
    assert_eq!(safe_wrap_lines(&lines, 1, true).len(), 13);
    assert_eq!(squad_tui::markdown::wrap_lines(&lines, 1).len(), 13);
    assert_wrapped_text_matches_safe_reference(&lines, 1);
}

proptest::proptest! {
    #[test]
    fn wrapping_matches_original_for_arbitrary_styled_unicode(
        spans in proptest::collection::vec(".{0,32}", 0..8), width in 0usize..160,
    ) {
        let line = Line::from(spans.into_iter().map(|s| Span::styled(s, Style::default())).collect::<Vec<_>>());
        let lines = [line];
        use ratatui::{buffer::Buffer, layout::Rect, widgets::{Paragraph, Widget}};
        let actual = squad_tui::markdown::wrap_lines(&lines, width);
        let expected = safe_wrap_lines(&lines, width, true);
        assert_safe_rows(&actual, &lines, width);
        assert_safe_rows(&expected, &lines, width);
        if policy_is_noop(&lines, width) {
            let legacy = legacy_wrap_lines(&lines, width, true);
            proptest::prop_assert_eq!(actual.len(), legacy.len());
            let area = Rect::new(0, 0, width as u16, actual.len() as u16);
            let mut left = Buffer::empty(area);
            let mut right = Buffer::empty(area);
            Paragraph::new(actual.clone()).render(area, &mut left);
            Paragraph::new(legacy).render(area, &mut right);
            proptest::prop_assert_eq!(left, right);
        }
        proptest::prop_assert_eq!(actual.len(), expected.len());
        let area = Rect::new(0, 0, width as u16, actual.len() as u16);
        let mut left = Buffer::empty(area);
        let mut right = Buffer::empty(area);
        Paragraph::new(actual).render(area, &mut left);
        Paragraph::new(expected).render(area, &mut right);
        proptest::prop_assert_eq!(left, right);
    }
}

