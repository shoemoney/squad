//! Deterministic contiguous quote matching, with original UTF-8 byte offsets.
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
fn normalized(text: &str) -> (String, Vec<(usize, usize)>) {
    let mut out = String::new();
    let mut spans = Vec::new();
    for (start, cluster) in text.grapheme_indices(true) {
        let end = start + cluster.len();
        for c in cluster.nfkc() {
            let c = match c {
                '‘' | '’' | '‚' | '‛' => '\'',
                '“' | '”' | '„' | '‟' => '"',
                '–' | '—' => '-',
                c => c,
            };
            if c.is_whitespace() {
                if out.is_empty() {
                    continue;
                }
                if out.ends_with(' ') {
                    if let Some(last) = spans.last_mut() {
                        let span: &mut (usize, usize) = last;
                        span.1 = end;
                    }
                    continue;
                }
                out.push(' ');
                spans.push((start, end));
            } else {
                out.push(c);
                for _ in 0..c.len_utf8() {
                    spans.push((start, end));
                }
            }
        }
    }
    if out.ends_with(' ') {
        out.pop();
        spans.pop();
    }
    (out, spans)
}
fn plain_span(quote: &str, source: &str, minimum: usize) -> Option<std::ops::Range<usize>> {
    let (quote, _) = normalized(quote);
    if quote.chars().count() < minimum || quote.contains("...") || quote.contains('…') {
        return None;
    }
    let (source, spans) = normalized(source);
    let start = source.find(&quote)?;
    let end = start + quote.len();
    Some(spans.get(start)?.0..spans.get(end - 1)?.1)
}

/// Strict evidence quotation, preserving case and returning original UTF-8 byte offsets.
pub fn verbatim(quote: &str, source: &str) -> Option<std::ops::Range<usize>> {
    span(quote, source, 12)
}
/// Census/Crosscheck historically allow short citations; keep that size contract.
pub fn citation_span(quote: &str, source: &str) -> Option<std::ops::Range<usize>> {
    // Existing short-citation contracts accept literal source punctuation, including ellipses.
    if !quote.is_empty()
        && let Some(start) = source.find(quote)
    {
        return Some(start..start + quote.len());
    }
    span(quote, source, 1)
}
fn span(quote: &str, source: &str, minimum: usize) -> Option<std::ops::Range<usize>> {
    if let Some(span) = plain_span(quote, source, minimum) {
        return Some(span);
    }
    let (visible, offsets) = markdown_text(source);
    let (quote, _) = markdown_text(quote);
    let matched = plain_span(&quote, &visible, minimum)?;
    Some(offsets.get(matched.start)?.0..offsets.get(matched.end - 1)?.1)
}

fn markdown_text(source: &str) -> (String, Vec<(usize, usize)>) {
    use pulldown_cmark::{Event, Parser, Tag};
    let mut omitted = vec![false; source.len()];
    for (event, range) in Parser::new(source).into_offset_iter() {
        let count = match event {
            Event::Start(Tag::Emphasis) => 1,
            Event::Start(Tag::Strong) => 2,
            Event::Code(_) => source[range.clone()]
                .bytes()
                .take_while(|byte| *byte == b'`')
                .count(),
            _ => continue,
        };
        if count == 0 || range.len() < count * 2 {
            continue;
        }
        let raw = &source.as_bytes()[range.clone()];
        let marker = raw[0];
        if !matches!(marker, b'*' | b'_' | b'`')
            || raw[..count].iter().any(|byte| *byte != marker)
            || raw[raw.len() - count..].iter().any(|byte| *byte != marker)
        {
            continue;
        }
        omitted[range.start..range.start + count].fill(true);
        omitted[range.end - count..range.end].fill(true);
    }
    let mut visible = String::new();
    let mut offsets = Vec::new();
    for (offset, ch) in source.char_indices() {
        if omitted[offset] {
            continue;
        }
        visible.push(ch);
        offsets.extend((offset..offset + ch.len_utf8()).map(|byte| (byte, byte + 1)));
    }
    (visible, offsets)
}
