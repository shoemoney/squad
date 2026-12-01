//! Release sampling helper. Ordinary regression tests live alongside the search oracle below.
use squad_protocol::MessageId;
use squad_tui::search::{SearchDocument, SearchState};
use std::{hint::black_box, time::Instant};

fn documents() -> Vec<SearchDocument> {
    (1..=500).map(|n| SearchDocument {
        id: format!("01900000-0000-7000-8000-{n:012x}").parse::<MessageId>().unwrap(),
        source: "A realistic **answer** with evidence, 世界, e\u{301} and 👨‍👩‍👧‍👦.\n\n```rust\nlet result = 42;\n```\n\n".repeat(12),
        durable: true, collapsed: false,
    }).collect()
}
#[test]
#[ignore = "manual release measurement; run alone with --ignored --nocapture"]
fn long_session_search_samples() {
    let docs = documents();
    for query in ["evidence", "absent"] {
        let mut state = SearchState {
            query: query.into(),
            ..Default::default()
        };
        let mut samples = Vec::new();
        for _ in 0..100 {
            let start = Instant::now();
            state.refresh(black_box(&docs), false, None);
            black_box(&state.matches);
            samples.push(start.elapsed().as_secs_f64() * 1000.);
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "search query={query} messages=500 p99_ms={:.3} max_ms={:.3}",
            samples[98], samples[99]
        );
    }
}

#[test]
#[ignore = "manual release measurement; run alone with --ignored --nocapture"]
fn long_session_navigation_samples() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::{
        fx::{ColorTier, Palette},
        widgets::transcript::{TranscriptMessage, TranscriptView, render},
    };
    let docs = documents();
    for (width, height) in [(80, 24), (140, 42)] {
        let mut view = TranscriptView::new(width);
        for doc in &docs {
            view.upsert(TranscriptMessage::new(doc.id, "claude", &doc.source));
        }
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        let palette = Palette::new(ColorTier::TrueColor);
        let mut top = 0;
        for key in ["PgDn", "PgUp", "End"] {
            let mut samples = Vec::new();
            for _ in 0..1000 {
                let start = Instant::now();
                top = match key {
                    "PgDn" => (top + usize::from(height))
                        .min(view.total_rows().saturating_sub(usize::from(height))),
                    "PgUp" => top.saturating_sub(usize::from(height)),
                    _ => view.total_rows().saturating_sub(usize::from(height)),
                };
                buffer.reset();
                render(&view, top, area, &mut buffer, &palette);
                black_box(&buffer);
                samples.push(start.elapsed().as_secs_f64() * 1000.);
            }
            samples.sort_by(f64::total_cmp);
            println!(
                "navigation viewport={width}x{height} key={key} p99_ms={:.3} max_ms={:.3}",
                samples[989], samples[999]
            );
        }
    }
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
#[test]
fn wrapping_buffers_equal_original_after_resize_theme_and_edit() {
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::Color,
        widgets::{Paragraph, Widget},
    };
    use squad_tui::fx::{ColorTier, Palette, ThemeMode};
    let mut lines = vec![
        Line::from(vec![
            Span::styled("first e", Style::default().fg(Color::Red)),
            Span::raw("\u{301} 世界 👨‍👩‍👧‍👦\t hello  **words** and a-long-identifier"),
        ]),
        Line::raw("tabs\t\tend\nnext\r\nlast"),
        Line::raw("a\u{200b}b لا 🇺🇸 e\u{301}"),
        Line::raw(""),
    ];
    for edit in [false, true] {
        if edit {
            lines[0] = Line::raw("edited earlier source: \t  世界 e\u{301}  evidence");
        }
        for width in [1, 4, 5, 8, 15, 80, 140, 81, 80] {
            let expected = legacy_wrap_lines(&lines, width, true);
            let actual = squad_tui::markdown::wrap_lines(&lines, width);
            assert_eq!(actual.len(), expected.len(), "width={width} edit={edit}");
            for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Mono] {
                let area = Rect::new(0, 0, width as u16, 24);
                let palette = Palette::with_mode(ColorTier::TrueColor, mode);
                let mut left = Buffer::empty(area);
                let mut right = Buffer::empty(area);
                Paragraph::new(actual.clone()).render(area, &mut left);
                Paragraph::new(expected.clone()).render(area, &mut right);
                palette.finish_buffer(&mut left);
                palette.finish_buffer(&mut right);
                assert_eq!(left, right);
            }
        }
    }
}

#[test]
#[ignore = "paired release comparison of the original and optimized wrapper"]
fn wrapping_paired_samples() {
    let source = "A cached historical answer with **evidence**, 世界 and a grapheme-safe reply.\n\nfn answer() -> u32 { 42 }";
    let lines: Vec<_> = source.lines().map(Line::raw).collect();
    for width in [79, 139] {
        let mut before = Vec::new();
        let mut after = Vec::new();
        for _ in 0..100 {
            let start = Instant::now();
            for _ in 0..500 {
                black_box(legacy_wrap_lines(black_box(&lines), width, true));
            }
            before.push(start.elapsed().as_secs_f64() * 1000.);
            let start = Instant::now();
            for _ in 0..500 {
                black_box(squad_tui::markdown::wrap_lines(black_box(&lines), width));
            }
            after.push(start.elapsed().as_secs_f64() * 1000.);
        }
        before.sort_by(f64::total_cmp);
        after.sort_by(f64::total_cmp);
        println!(
            "wrap_500 width={width} before_median_ms={:.3} after_median_ms={:.3} before_p99_ms={:.3} after_p99_ms={:.3}",
            before[49], after[49], before[98], after[98]
        );
    }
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
        let expected = legacy_wrap_lines(&lines, width, true);
        proptest::prop_assert_eq!(actual.len(), expected.len());
        let area = Rect::new(0, 0, width as u16, actual.len() as u16);
        let mut left = Buffer::empty(area);
        let mut right = Buffer::empty(area);
        Paragraph::new(actual).render(area, &mut left);
        Paragraph::new(expected).render(area, &mut right);
        proptest::prop_assert_eq!(left, right);
    }
}

#[test]
#[ignore = "manual release measurement of cold layout reconstruction; run alone"]
fn evicted_history_navigation_samples() {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::{
        fx::{ColorTier, Palette},
        widgets::transcript::{TranscriptMessage, TranscriptView, render},
    };
    let docs = documents();
    let mut view = TranscriptView::new(140);
    let mut ids = Vec::new();
    for n in 1..=600 {
        let id = format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap();
        view.upsert(TranscriptMessage::new(id, "claude", &docs[0].source));
        ids.push(id);
    }
    let area = Rect::new(0, 0, 140, 42);
    let palette = Palette::new(ColorTier::TrueColor);
    let mut buffer = Buffer::empty(area);
    let mut samples = Vec::new();
    // Coprime stride: revisit only after 600 other cards, beyond the LRU bound.
    for n in 0..1200 {
        let top = view.start_row(ids[n * 53 % 600]).unwrap();
        let start = Instant::now();
        buffer.reset();
        render(&view, top, area, &mut buffer, &palette);
        black_box(&buffer);
        samples.push(start.elapsed().as_secs_f64() * 1000.);
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "cold_navigation messages=600 p99_ms={:.3} max_ms={:.3}",
        samples[1187], samples[1199]
    );
    assert!(
        samples[1187] < 8.,
        "cold layout reconstruction exceeds 8 ms p99"
    );
}
