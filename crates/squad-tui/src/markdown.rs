//! Incremental, protocol-independent Markdown presentation.
//!
//! Call [`MarkdownRenderer::update`] before drawing. Drawing can then request only
//! [`MarkdownRenderer::visible_rows`]. A key identifies one message attempt; use a
//! different key for a retry/replacement. Width includes the two-cell side padding.

mod highlight;

use std::{borrow::Cow, ops::Range};

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::Widget,
};
use unicode_segmentation::UnicodeSegmentation;

use self::highlight::FenceHighlighter;

/// Top-level structural identity, independent of protocol and terminal widgets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Paragraph,
    Heading,
    Code { language: String },
    List,
    Quote,
    Table,
    Rule,
    Other,
}

/// A parsed block with separate styled-source and width-dependent row caches.
#[derive(Clone, Debug)]
pub struct MarkdownBlock {
    pub kind: BlockKind,
    /// UTF-8 offsets in the sanitized, LF-normalized source, never display cells.
    pub source_range: Range<usize>,
    pub finalized: bool,
    code: Option<String>,
    styled: Vec<Line<'static>>,
    unwrapped_width: usize,
    table: Option<Vec<Vec<Line<'static>>>>,
    indent: usize,
    details_end: usize,
    wrapped: Vec<Line<'static>>,
}

impl MarkdownBlock {
    /// Unwrapped code for copying, without the fence label or visual padding.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }
    pub(crate) fn row_count(&self) -> usize {
        self.wrapped.len()
    }
}

/// Counters useful for verifying that streaming and resizing reuse cached work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    pub parse_passes: usize,
    pub parsed_bytes: usize,
    pub wrapped_blocks: usize,
    pub highlighted_lines: usize,
}

/// One message's presentation cache. Own one instance per independently streamed reply.
#[derive(Default)]
pub struct MarkdownRenderer {
    key: String,
    source: String,
    complete: bool,
    width: usize,
    blocks: Vec<MarkdownBlock>,
    fence: FenceHighlighter,
    stats: CacheStats,
}

impl MarkdownRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Temporary height/anchor preparation for an evicted layout. Its styles
    /// must never be painted; visible rows use a normal renderer.
    pub(crate) fn layout_only() -> Self {
        Self {
            fence: FenceHighlighter::layout_only(),
            ..Self::default()
        }
    }

    /// Parse only the revisable tail on append. Replacement invalidates all state;
    /// durable completion reconciles the whole message once (including references).
    /// Highlighting happens here, never in `visible_rows`.
    pub fn update(&mut self, attempt_key: &str, source: &str, complete: bool, width: usize) {
        // A matching sanitized prefix contains no pending terminal controls.
        // Copy it and sanitize only the appended suffix. If the raw prefix had
        // controls/CRLF, fall back to full sanitization (including split escapes).
        let source = if source == self.source {
            Cow::Borrowed(source)
        } else if !self.source.is_empty()
            && let Some(tail) = source.strip_prefix(&self.source)
        {
            let mut clean = String::with_capacity(source.len());
            clean.push_str(&self.source);
            sanitize_into(tail, &mut clean);
            Cow::Owned(clean)
        } else {
            Cow::Owned(sanitize(source))
        };
        let replaced = self.key != attempt_key
            || !source.starts_with(&self.source)
            || (self.complete && (source.as_ref() != self.source || !complete));
        if replaced {
            self.blocks.clear();
            self.fence.clear();
            self.source.clear();
            self.complete = false;
        }
        let changed = source.as_ref() != self.source || complete != self.complete;
        let old_width = self.width;
        let resized = old_width != width;
        if self.key != attempt_key {
            self.key = attempt_key.to_owned();
        }
        self.width = width;
        if changed {
            let start = if complete {
                // Reference definitions can resolve links in earlier blocks.
                self.blocks.clear();
                0
            } else {
                self.blocks.retain(|block| block.finalized);
                self.blocks.last().map_or(0, |block| block.source_range.end)
            };
            self.stats.parse_passes += 1;
            self.stats.parsed_bytes += source.len() - start;
            let section_depth = self.blocks.last().map_or(0, |block| block.details_end);
            let mut parsed = parse_blocks(&source[start..], start, &mut self.fence, section_depth);
            // A parser can temporarily emit an incomplete table row as a new
            // paragraph, then absorb it into the table on the next append. Keep
            // the whole contiguous group revisable until a blank-line boundary.
            let finalized_count = parsed
                .windows(2)
                .enumerate()
                .filter_map(|(index, pair)| {
                    let prefix = &source[..pair[1].source_range.start];
                    prefix
                        .lines()
                        .next_back()
                        .is_some_and(|line| line.trim().is_empty())
                        .then_some(index + 1)
                })
                .next_back()
                .unwrap_or(0);
            for (index, block) in parsed.iter_mut().enumerate() {
                block.finalized = complete || index < finalized_count;
                if !resized {
                    block.wrapped = layout_block(block, width);
                    self.stats.wrapped_blocks += 1;
                }
            }
            self.blocks.extend(parsed);
            self.source = source.into_owned();
            self.complete = complete;
        }
        if resized {
            for block in &mut self.blocks {
                // Padding is constant above five columns. If neither width wraps
                // a styled line, its cached cells and height are identical.
                if !changed
                    && block.table.is_none()
                    && block.indent == 0
                    && old_width >= 5
                    && width >= 5
                    && block.unwrapped_width <= old_width.saturating_sub(4)
                    && block.unwrapped_width <= width.saturating_sub(4)
                {
                    continue;
                }
                block.wrapped = layout_block(block, width);
                self.stats.wrapped_blocks += 1;
            }
        }
        self.stats.highlighted_lines = self.fence.highlighted_lines();
        if complete {
            // Durable rows own their styles. Incremental parser state is only
            // needed while appending; replacements start a fresh parser.
            self.fence.clear();
        }
    }

    /// Perform CPU work on Tokio's blocking pool. Spawn this future from the
    /// presentation worker and publish the returned cache when ready; the input
    /// loop and drawing can continue using their previous presentation.
    pub async fn prepare(
        mut self,
        attempt_key: String,
        source: String,
        complete: bool,
        width: usize,
    ) -> Result<Self, tokio::task::JoinError> {
        tokio::task::spawn_blocking(move || {
            self.update(&attempt_key, &source, complete, width);
            self
        })
        .await
    }

    /// Sanitized source remains independent of terminal wrapping.
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn blocks(&self) -> &[MarkdownBlock] {
        &self.blocks
    }

    pub fn stats(&self) -> CacheStats {
        self.stats
    }

    /// Width above which this layout cannot rewrap. Width-dependent tables and
    /// indentation deliberately fall back to normal reflow.
    pub(crate) fn unwrapped_layout_width(&self) -> Option<usize> {
        self.blocks.iter().try_fold(5usize, |width, block| {
            (block.table.is_none() && block.indent == 0)
                .then_some(width.max(block.unwrapped_width.saturating_add(4)))
        })
    }

    pub fn row_count(&self) -> usize {
        self.blocks.iter().map(|block| block.wrapped.len()).sum()
    }

    /// The saved reader stops at the last visible content, even when a code
    /// block or HTML section ends in blank presentation rows.
    pub fn reader_row_count(&self) -> usize {
        let trailing = self
            .blocks
            .iter()
            .rev()
            .flat_map(|block| block.wrapped.iter().rev())
            .take_while(|line| line.spans.iter().all(|span| span.content.trim().is_empty()))
            .count();
        self.row_count().saturating_sub(trailing)
    }

    /// Clone only requested cached rows. Out-of-range/empty ranges yield empty text.
    pub fn visible_rows(&self, rows: Range<usize>) -> Text<'static> {
        self.visible_rows_with_palette(rows, None)
    }
    /// Resolve semantic block roles at paint time, so live theme previews do not
    /// invalidate parsing, wrapping, source offsets or syntax-state caches.
    pub fn visible_rows_themed(
        &self,
        rows: Range<usize>,
        palette: &crate::fx::Palette,
    ) -> Text<'static> {
        self.visible_rows_with_palette(rows, Some(palette))
    }
    /// Paint borrowed spans through Ratatui's own line renderer. A single scratch
    /// vector is reused across the visible window; even Ratatui's internal span
    /// clones then borrow their strings instead of allocating owned copies.
    pub(crate) fn render_rows_themed(
        &self,
        rows: Range<usize>,
        area: Rect,
        buffer: &mut Buffer,
        palette: &crate::fx::Palette,
    ) {
        let mut offset = 0;
        let mut y = area.y;
        let mut scratch = Line::default();
        for block in &self.blocks {
            let end = offset + block.wrapped.len();
            if offset >= rows.end || y >= area.bottom() {
                break;
            }
            let start = rows.start.saturating_sub(offset);
            let stop = rows.end.saturating_sub(offset).min(block.wrapped.len());
            if start < stop {
                for source in &block.wrapped[start..stop] {
                    let color = (!palette.legacy)
                        .then(|| semantic_role(&block.kind, source))
                        .flatten()
                        .map(|role| palette.semantic(role));
                    let themed = |mut style: Style| {
                        if let Some(color) = color {
                            style.fg = Some(color);
                        }
                        if palette.tier == crate::fx::ColorTier::NoColor {
                            style = palette.mono_style(style);
                        }
                        style
                    };
                    scratch.style = themed(source.style);
                    scratch.alignment = source.alignment;
                    scratch.spans.clear();
                    scratch.spans.extend(
                        source
                            .spans
                            .iter()
                            .map(|span| Span::styled(span.content.as_ref(), themed(span.style))),
                    );
                    (&scratch).render(Rect::new(area.x, y, area.width, 1), buffer);
                    y += 1;
                    if y >= area.bottom() {
                        return;
                    }
                }
            }
            offset = end;
        }
    }
    fn visible_rows_with_palette(
        &self,
        rows: Range<usize>,
        palette: Option<&crate::fx::Palette>,
    ) -> Text<'static> {
        let mut offset = 0;
        let mut lines = Vec::new();
        for block in &self.blocks {
            let end = offset + block.wrapped.len();
            if offset >= rows.end {
                break;
            }
            if end > rows.start {
                let start = rows.start.saturating_sub(offset);
                let stop = rows.end.saturating_sub(offset).min(block.wrapped.len());
                if start < stop {
                    for source in &block.wrapped[start..stop] {
                        let mut line = source.clone();
                        if let Some(palette) = palette.filter(|p| !p.legacy) {
                            let role = semantic_role(&block.kind, &line);
                            if let Some(role) = role {
                                let color = palette.semantic(role);
                                line.style.fg = Some(color);
                                for span in &mut line.spans {
                                    span.style.fg = Some(color);
                                }
                            }
                        }
                        lines.push(line);
                    }
                }
            }
            offset = end;
        }
        Text::from(lines)
    }
}

fn semantic_role(kind: &BlockKind, line: &Line<'_>) -> Option<&'static str> {
    match kind {
        BlockKind::Heading => Some("heading"),
        BlockKind::Code { language } if language == "diff" => {
            match line
                .spans
                .iter()
                .flat_map(|s| s.content.chars())
                .find(|c| !c.is_whitespace())
            {
                Some('+') => Some("diff_added"),
                Some('-') => Some("diff_removed"),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Remove ECMA-48 escape sequences and terminal controls before producing spans.
/// Keep tabs/newlines for layout and normalize CRLF. Safe for metadata as well.
/// Markdown drawn as rows, for surfaces that lay their own rows out: headings, emphasis, lists
/// and code come out styled, and no literal `#`, `**` or backticks reach the screen.
pub fn rendered_lines(source: &str, width: usize) -> Vec<Line<'static>> {
    let mut renderer = MarkdownRenderer::new();
    renderer.update("report", source, true, width);
    let rows = renderer.row_count();
    renderer.visible_rows(0..rows).lines
}

/// Render report Markdown without losing semantic row colours during parsing.
pub fn rendered_report_lines(source: &[Line<'_>], width: usize) -> Vec<Line<'static>> {
    // Keep semantic status rows separate while preserving source span styles.
    let mut out = Vec::new();
    let mut start = 0;
    for (index, line) in source.iter().enumerate() {
        if line.style.fg.is_none() || line.to_string().trim_start().starts_with('#') {
            continue;
        }
        out.extend(render_report_chunk(&source[start..index], width));
        out.extend(render_report_chunk(&source[index..=index], width));
        start = index + 1;
    }
    out.extend(render_report_chunk(&source[start..], width));
    out
}

fn render_report_chunk(source: &[Line<'_>], width: usize) -> Vec<Line<'static>> {
    let mut text = String::new();
    let mut styles: Vec<(Range<usize>, Style)> = Vec::new();
    for line in source {
        let raw = line.to_string();
        let mut span_index = 0;
        let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
        sanitize_chars(&raw, false, |offset, ch| {
            while offset >= span_end && span_index + 1 < line.spans.len() {
                span_index += 1;
                span_end += line.spans[span_index].content.len();
            }
            let style = line
                .spans
                .get(span_index)
                .map_or(line.style, |span| line.style.patch(span.style));
            let start = text.len();
            text.push(ch);
            if style != Style::default() {
                if let Some((range, previous)) = styles.last_mut()
                    && *previous == style
                    && range.end == start
                {
                    range.end = text.len();
                } else {
                    styles.push((start..text.len(), style));
                }
            }
        });
        text.push('\n');
    }
    parse_styled_blocks(&text, 0, &mut FenceHighlighter::default(), &styles, 0)
        .into_iter()
        .flat_map(|block| layout_block(&block, width))
        .collect()
}

pub fn sanitize(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    sanitize_into(input, &mut output);
    output
}

fn sanitize_into(input: &str, output: &mut String) {
    sanitize_chars(input, false, |_, ch| output.push(ch));
}

/// Make terminal controls visible in saved text without removing adjacent content.
pub fn sanitize_for_file(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    sanitize_chars(input, true, |_, ch| output.push(ch));
    output
}

fn is_terminal_control(ch: char) -> bool {
    ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

// Emit retained characters with their original byte offsets so styled text uses
// the same terminal-control parser as plain text, across every span boundary.
fn sanitize_chars(input: &str, escape_controls: bool, mut emit: impl FnMut(usize, char)) {
    let mut chars = input.char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '\n' | '\t' => emit(offset, ch),
            c if escape_controls && is_terminal_control(c) => {
                for escaped in c.escape_unicode() {
                    emit(offset, escaped);
                }
            }
            '\r' if chars.peek().is_some_and(|(_, c)| *c == '\n') => {}
            '\r' => emit(offset, '\n'),
            '\u{1b}' => match chars.next() {
                Some((_, '[')) => {
                    for (_, c) in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some((_, ']' | 'P' | 'X' | '^' | '_')) => {
                    let mut escape = false;
                    for (_, c) in chars.by_ref() {
                        if c == '\u{9c}' || c == '\u{7}' || (escape && c == '\\') {
                            break;
                        }
                        escape = c == '\u{1b}';
                    }
                }
                Some((_, c)) if (' '..='/').contains(&c) => {
                    for (_, c) in chars.by_ref() {
                        if ('0'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}' => {
                let mut escape = false;
                for (_, c) in chars.by_ref() {
                    if c == '\u{9c}' || c == '\u{7}' || (escape && c == '\\') {
                        break;
                    }
                    escape = c == '\u{1b}';
                }
            }
            '\u{9b}' => {
                for (_, c) in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            c if is_terminal_control(c) => {}
            c => emit(offset, c),
        }
    }
}

fn parse_blocks(
    source: &str,
    base: usize,
    fence: &mut FenceHighlighter,
    section_depth: usize,
) -> Vec<MarkdownBlock> {
    parse_styled_blocks(source, base, fence, &[], section_depth)
}

fn parse_styled_blocks(
    source: &str,
    base: usize,
    fence: &mut FenceHighlighter,
    source_styles: &[(Range<usize>, Style)],
    section_depth: usize,
) -> Vec<MarkdownBlock> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut blocks = Vec::new();
    let mut events = Vec::new();
    let mut event_styles = Vec::new();
    let mut depth = 0usize;
    let mut details_depth = section_depth;
    let mut start = 0;
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        if events.is_empty() {
            start = range.start;
        }
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
        // Entities can decode to control characters after source sanitization.
        let event = match event {
            Event::Text(text) => Event::Text(sanitize(&text).into()),
            Event::Html(text) => Event::Html(sanitize(&text).into()),
            Event::InlineHtml(text) => Event::InlineHtml(sanitize(&text).into()),
            Event::Code(text) => Event::Code(sanitize(&text).into()),
            event => event,
        };
        if let Event::Text(text) = &event
            && !source_styles.is_empty()
            && !text.is_empty()
            && source.get(range.clone()) == Some(text.as_ref())
        {
            // A parser text event may cross several source spans. Split only
            // byte-identical text: decoded entities retain their event mapping.
            let begin = base + range.start;
            let end = base + range.end;
            let mut cursor = begin;
            while cursor < end {
                let index = source_styles.partition_point(|(range, _)| range.end <= cursor);
                let (stop, style) = match source_styles.get(index) {
                    Some((range, style)) if range.contains(&cursor) => (end.min(range.end), *style),
                    Some((range, _)) => (end.min(range.start), Style::default()),
                    None => (end, Style::default()),
                };
                // Source styles come from complete sanitized characters.
                if let Some(part) = text.get(cursor - begin..stop - begin) {
                    events.push(Event::Text(part.to_owned().into()));
                    event_styles.push(style);
                }
                cursor = stop;
            }
        } else {
            if !source_styles.is_empty() {
                let source_offset = base + range.start;
                let index = source_styles.partition_point(|(range, _)| range.end <= source_offset);
                event_styles.push(
                    source_styles
                        .get(index)
                        .filter(|(range, _)| range.contains(&source_offset))
                        .map_or(Style::default(), |(_, style)| *style),
                );
            }
            events.push(event);
        }
        if depth == 0 {
            let kind = match &events[0] {
                Event::Start(Tag::Paragraph) => BlockKind::Paragraph,
                Event::Start(Tag::Heading { .. }) => BlockKind::Heading,
                Event::Start(Tag::CodeBlock(kind)) => BlockKind::Code {
                    language: match kind {
                        CodeBlockKind::Fenced(info) => info.to_string(),
                        _ => String::new(),
                    },
                },
                Event::Start(Tag::List(_)) => BlockKind::List,
                Event::Start(Tag::BlockQuote(_)) => BlockKind::Quote,
                Event::Start(Tag::Table(_)) => BlockKind::Table,
                Event::Rule => BlockKind::Rule,
                _ => BlockKind::Other,
            };
            let mut code_source = None;
            let styled = if let BlockKind::Code { language } = &kind {
                let code: String = events
                    .iter()
                    .filter_map(|event| match event {
                        Event::Text(s) => Some(s.as_ref()),
                        _ => None,
                    })
                    .collect();
                let lines = fence.render((base + start, 0), language, &code);
                code_source = Some(code);
                lines
            } else {
                render_events(&events, &event_styles, base + start, fence)
            };
            let indent = details_depth * 2;
            for event in &events {
                if let Event::Html(html) | Event::InlineHtml(html) = event {
                    let html = html.to_ascii_lowercase();
                    details_depth = details_depth
                        .saturating_add(html.matches("<details").count())
                        .saturating_sub(html.matches("</details").count())
                        .min(8);
                }
            }
            blocks.push(MarkdownBlock {
                kind: kind.clone(),
                source_range: base + start..base + range.end,
                finalized: false,
                code: code_source,
                // A tab expands by at most four cells; the conservative bound
                // avoids treating tab-containing lines as narrower than they are.
                unwrapped_width: styled
                    .iter()
                    .map(|line| {
                        let text = line.to_string();
                        crate::text::display_width(&text)
                            .saturating_add(text.matches('\t').count().saturating_mul(4))
                    })
                    .max()
                    .unwrap_or(0),
                table: matches!(kind, BlockKind::Table)
                    .then(|| table_cells(&events, &event_styles)),
                indent,
                details_end: details_depth,
                styled,
                wrapped: Vec::new(),
            });
            events.clear();
            event_styles.clear();
        }
    }
    blocks
}

fn html_text(html: &str) -> String {
    let mut out = String::new();
    let mut chars = html.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '<' {
            out.push(ch);
            continue;
        }
        let mut tag = String::new();
        let mut quote = None;
        for ch in chars.by_ref() {
            if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() && matches!(ch, '\'' | '"') {
                quote = Some(ch);
            } else if quote.is_none() && ch == '>' {
                break;
            }
            tag.push(ch);
        }
        let name = tag.trim().to_ascii_lowercase();
        let name = name.split_whitespace().next().unwrap_or("");
        match name {
            "summary" => out.push_str("\nSection: "),
            "/td" | "/th" => out.push_str(" │ "),
            "/summary" | "details" | "/details" | "p" | "/p" | "div" | "/div" | "br" | "br/"
            | "/tr" => out.push('\n'),
            _ => {}
        }
    }
    out
}

fn table_cells(events: &[Event<'_>], styles: &[Style]) -> Vec<Vec<Line<'static>>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut start = 0;
    for (index, event) in events.iter().enumerate() {
        match event {
            Event::Start(Tag::TableCell) => start = index + 1,
            Event::End(TagEnd::TableCell) => {
                let lines = render_events(
                    &events[start..index],
                    styles.get(start..index).unwrap_or(&[]),
                    0,
                    &mut FenceHighlighter::default(),
                );
                let mut spans = Vec::new();
                for (line_index, line) in lines.into_iter().enumerate() {
                    if line_index > 0 {
                        spans.push(Span::raw(" "));
                    }
                    spans.extend(line.spans);
                }
                row.push(Line::from(spans));
            }
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => rows.push(std::mem::take(&mut row)),
            _ => {}
        }
    }
    rows
}

fn layout_block(block: &MarkdownBlock, width: usize) -> Vec<Line<'static>> {
    let indent = block.indent.min(width.saturating_sub(5));
    let inner = width.saturating_sub(indent);
    let mut lines = if let Some(rows) = &block.table {
        layout_table(rows, inner)
    } else {
        wrap_lines_policy(
            &block.styled,
            inner,
            !matches!(block.kind, BlockKind::Code { .. }),
        )
    };
    if indent > 0 {
        for line in &mut lines {
            line.spans.insert(0, Span::raw(" ".repeat(indent)));
        }
    }
    lines
}

fn layout_table(rows: &[Vec<Line<'static>>], width: usize) -> Vec<Line<'static>> {
    let Some(headers) = rows.first() else {
        return Vec::new();
    };
    let widths: Vec<_> = (0..headers.len())
        .map(|col| {
            rows.iter()
                .filter_map(|row| row.get(col))
                .map(Line::width)
                .max()
                .unwrap_or(0)
        })
        .collect();
    let needed = widths.iter().sum::<usize>() + widths.len().saturating_sub(1) * 3;
    let bold_cell = |cell: &Line<'static>| {
        cell.spans
            .iter()
            .cloned()
            .map(|mut span| {
                span.style = span.style.add_modifier(Modifier::BOLD);
                span
            })
            .collect::<Vec<_>>()
    };
    if needed > width.saturating_sub(4) {
        if rows.len() == 1 {
            let mut spans = Vec::new();
            for (index, header) in headers.iter().enumerate() {
                if index > 0 {
                    spans.push(Span::raw(" · "));
                }
                spans.extend(bold_cell(header));
            }
            return wrap_lines_policy(&[Line::from(spans)], width, true);
        }
        let mut lines = Vec::new();
        for (index, row) in rows.iter().skip(1).enumerate() {
            if index > 0 {
                lines.push(Line::default());
            }
            for (label, value) in headers.iter().zip(row) {
                let mut spans = bold_cell(label);
                spans.push(Span::styled(
                    ": ",
                    Style::default().add_modifier(Modifier::BOLD),
                ));
                spans.extend(value.spans.iter().cloned());
                lines.push(Line::from(spans));
            }
        }
        return wrap_lines_policy(&lines, width, true);
    }
    rows.iter()
        .enumerate()
        .flat_map(|(index, row)| {
            let mut spans = Vec::new();
            for (col, (value, cells)) in row.iter().zip(&widths).enumerate() {
                if col > 0 {
                    spans.push(Span::raw(" │ "));
                }
                let padding = " ".repeat(cells.saturating_sub(value.width()));
                let numeric = index > 0
                    && value
                        .to_string()
                        .trim()
                        .trim_end_matches('%')
                        .parse::<f64>()
                        .is_ok();
                if numeric {
                    spans.push(Span::raw(padding.clone()));
                }
                spans.extend(if index == 0 {
                    bold_cell(value)
                } else {
                    value.spans.clone()
                });
                if !numeric {
                    spans.push(Span::raw(padding));
                }
            }
            wrap_lines_policy(&[Line::from(spans)], width, false)
        })
        .collect()
}

fn render_events(
    events: &[Event<'_>],
    event_styles: &[Style],
    offset: usize,
    fence: &mut FenceHighlighter,
) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut spans = Vec::new();
    let mut styles = vec![Style::default()];
    let mut lists: Vec<Option<u64>> = Vec::new();
    let mut quote_depth = 0;
    let mut cell = 0;
    let mut table_head = false;
    let flush = |lines: &mut Vec<Line<'static>>, spans: &mut Vec<Span<'static>>| {
        if !spans.is_empty() {
            lines.push(Line::from(std::mem::take(spans)));
        }
    };
    let mut events = events.iter().enumerate();
    while let Some((index, event)) = events.next() {
        if let Event::Start(Tag::CodeBlock(kind)) = event {
            flush(&mut lines, &mut spans);
            let language = match kind {
                CodeBlockKind::Fenced(info) => info.as_ref(),
                _ => "",
            };
            let mut code = String::new();
            for (_, event) in events.by_ref() {
                match event {
                    Event::Text(text) => code.push_str(text),
                    Event::End(TagEnd::CodeBlock) => break,
                    _ => {}
                }
            }
            let code_lines = fence.render((offset, index), language, &code);
            for mut line in code_lines {
                if quote_depth > 0 {
                    line.spans.insert(
                        0,
                        Span::styled(
                            "│ ".repeat(quote_depth),
                            Style::default().fg(crate::theme::legacy::QUIET),
                        ),
                    );
                }
                lines.push(line);
            }
            continue;
        }
        let semantic = event_styles.get(index).copied().unwrap_or_default();
        let style = styles.last().copied().unwrap_or_default().patch(semantic);
        match event {
            Event::Start(tag) => match tag {
                Tag::Emphasis => styles.push(style.add_modifier(Modifier::ITALIC)),
                Tag::Strong => styles.push(style.add_modifier(Modifier::BOLD)),
                Tag::Heading { level, .. } => {
                    let heading = style.add_modifier(Modifier::BOLD);
                    styles.push(match level {
                        pulldown_cmark::HeadingLevel::H1 => {
                            heading.add_modifier(Modifier::UNDERLINED)
                        }
                        pulldown_cmark::HeadingLevel::H2 => heading,
                        _ => heading.add_modifier(Modifier::ITALIC),
                    });
                }
                Tag::Strikethrough => styles.push(style.add_modifier(Modifier::CROSSED_OUT)),
                Tag::Link { .. } => styles.push(
                    style
                        .fg(crate::theme::legacy::LINK)
                        .add_modifier(Modifier::UNDERLINED),
                ),
                Tag::BlockQuote(_) => {
                    flush(&mut lines, &mut spans);
                    quote_depth += 1;
                }
                Tag::List(first) => {
                    flush(&mut lines, &mut spans);
                    lists.push(*first);
                }
                Tag::Item => {
                    flush(&mut lines, &mut spans);
                    if quote_depth > 0 {
                        spans.push(Span::styled(
                            "│ ".repeat(quote_depth),
                            Style::default().fg(crate::theme::legacy::QUIET),
                        ));
                    }
                    spans.push(Span::raw("  ".repeat(lists.len().saturating_sub(1))));
                    let marker = match lists.last_mut() {
                        Some(Some(number)) => {
                            let marker = format!("{number}. ");
                            *number += 1;
                            marker
                        }
                        _ => "• ".to_owned(),
                    };
                    spans.push(Span::raw(marker));
                }
                Tag::TableHead => {
                    table_head = true;
                    cell = 0;
                }
                Tag::TableRow => {
                    flush(&mut lines, &mut spans);
                    cell = 0;
                }
                Tag::TableCell => {
                    if cell > 0 {
                        spans.push(Span::styled(
                            " │ ",
                            Style::default().fg(crate::theme::legacy::QUIET),
                        ));
                    }
                    cell += 1;
                    styles.push(if table_head {
                        style.add_modifier(Modifier::BOLD)
                    } else {
                        style
                    });
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Heading(_)
                | TagEnd::Link
                | TagEnd::TableCell => {
                    styles.pop();
                }
                TagEnd::Paragraph | TagEnd::Item | TagEnd::TableRow => {
                    flush(&mut lines, &mut spans)
                }
                TagEnd::TableHead => {
                    flush(&mut lines, &mut spans);
                    table_head = false;
                }
                TagEnd::List(_) => {
                    flush(&mut lines, &mut spans);
                    lists.pop();
                }
                TagEnd::BlockQuote(_) => {
                    flush(&mut lines, &mut spans);
                    quote_depth -= 1;
                }
                _ => {}
            },
            Event::Html(text) | Event::InlineHtml(text) => {
                // HTML is presentation metadata, never terminal markup. Keep its
                // text, including summaries, and make block boundaries explicit.
                let clean = html_text(text);
                for (index, part) in clean.split('\n').enumerate() {
                    if index > 0 {
                        flush(&mut lines, &mut spans);
                    }
                    if !part.trim().is_empty() {
                        let summary = part.trim_start().starts_with("Section: ");
                        let text = if matches!(event, Event::Html(_)) && !summary {
                            format!("  {part}")
                        } else {
                            part.to_owned()
                        };
                        spans.push(Span::styled(
                            text,
                            if summary {
                                style.add_modifier(Modifier::BOLD)
                            } else {
                                style
                            },
                        ));
                    }
                }
            }
            Event::Text(text) => {
                if spans.is_empty() && quote_depth > 0 {
                    spans.push(Span::styled(
                        "│ ".repeat(quote_depth),
                        Style::default().fg(crate::theme::legacy::QUIET),
                    ));
                }
                spans.push(Span::styled(text.to_string(), style));
            }
            Event::Code(code) => {
                if spans.is_empty() && quote_depth > 0 {
                    spans.push(Span::styled(
                        "│ ".repeat(quote_depth),
                        Style::default().fg(crate::theme::legacy::QUIET),
                    ));
                }
                spans.push(Span::styled(
                    code.to_string(),
                    style.fg(crate::theme::legacy::CODE).patch(semantic),
                ));
            }
            Event::SoftBreak | Event::HardBreak => {
                lines.push(Line::from(std::mem::take(&mut spans)));
            }
            Event::Rule => spans.push(Span::styled(
                "────",
                Style::default().fg(crate::theme::legacy::QUIET),
            )),
            Event::TaskListMarker(done) => {
                spans.push(Span::raw(if *done { "[x] " } else { "[ ] " }))
            }
            _ => {}
        }
    }
    flush(&mut lines, &mut spans);
    lines
}

/// Greedy grapheme wrapping, shared by prose and code. Styling boundaries cannot
/// split an extended grapheme. Tabs use four-cell stops at the content origin.
pub fn wrap_lines(lines: &[Line<'_>], width: usize) -> Vec<Line<'static>> {
    wrap_safe_lines(lines, width, None)
}

/// Chrome uses the same safe column policy without document side padding.
pub(crate) fn wrap_chrome_lines(lines: &[Line<'_>], width: usize) -> Vec<Line<'static>> {
    wrap_safe_lines(lines, width, Some(0))
}

fn wrap_safe_lines(lines: &[Line<'_>], width: usize, padding: Option<usize>) -> Vec<Line<'static>> {
    if lines.iter().flat_map(|l| &l.spans).any(|span| {
        span.content
            .chars()
            .any(|c| crate::text::unsafe_control(c) && !matches!(c, '\n' | '\t'))
    }) {
        let clean: Vec<_> = lines
            .iter()
            .map(|line| {
                let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
                let mut clean = line.clone();
                clean.spans = Vec::new();
                let mut span_index = 0;
                let mut span_end = line.spans.first().map_or(0, |s| s.content.len());
                sanitize_chars(&text, false, |offset, ch| {
                    while offset >= span_end && span_index + 1 < line.spans.len() {
                        span_index += 1;
                        span_end += line.spans[span_index].content.len();
                    }
                    let style = line
                        .spans
                        .get(span_index)
                        .map_or(Style::default(), |s| s.style);
                    if let Some(last) = clean.spans.last_mut()
                        && last.style == style
                    {
                        last.content.to_mut().push(ch);
                    } else {
                        clean.spans.push(Span::styled(ch.to_string(), style));
                    }
                });
                clean
            })
            .collect();
        return wrap_lines_with_padding(&clean, width, true, padding, false);
    }
    wrap_lines_with_padding(lines, width, true, padding, false)
}
fn wrap_lines_policy(lines: &[Line<'_>], width: usize, prose: bool) -> Vec<Line<'static>> {
    wrap_lines_with_padding(lines, width, prose, None, true)
}

fn wrap_lines_with_padding(
    lines: &[Line<'_>],
    width: usize,
    prose: bool,
    padding: Option<usize>,
    document: bool,
) -> Vec<Line<'static>> {
    if width == 0 {
        return Vec::new();
    }
    let padding = padding.unwrap_or(if width >= 5 { 2 } else { 0 });
    let available = width - 2 * padding;
    let mut output = Vec::new();
    for line in lines {
        let text: String = line
            .spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect();
        let trimmed = text.trim_start();
        let marker = trimmed.split_whitespace().next().unwrap_or("");
        let hanging = if document
            && prose
            && (marker == "•"
                || marker
                    .strip_suffix('.')
                    .is_some_and(|n| n.parse::<u64>().is_ok()))
        {
            (text.len() - trimmed.len() + crate::text::display_width(marker) + 1).min(available / 2)
        } else {
            0
        };
        let mut row: Vec<Span<'static>> = Vec::new();
        let mut last_joinable = false;
        let mut cells = 0usize;
        let mut source_cells = 0usize;
        let mut soft_wrap = false;
        // Zero-width graphemes are still source content. Synthetic hanging
        // indentation alone must not prevent consuming leading wrap delimiters.
        let mut row_has_content = false;
        let mut span_index = 0;
        let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
        let mut words = text
            .split_word_bound_indices()
            .filter(|(_, word)| !word.chars().all(char::is_whitespace))
            .map(|(offset, word)| {
                // Reserve punctuation with its preceding word, while retaining
                // Unicode word boundaries (including CJK) and span styles.
                let punctuation = if document && prose {
                    text[offset + word.len()..]
                        .chars()
                        .take_while(|c| ",.;:!?)]}，。；：！？）》」』】\"'".contains(*c))
                        .map(|c| crate::text::display_width(&c.to_string()))
                        .sum()
                } else {
                    0
                };
                (offset, crate::text::display_width(word) + punctuation)
            })
            .peekable();
        for (offset, grapheme) in crate::text::grapheme_indices(&text) {
            while words.peek().is_some_and(|(start, _)| *start < offset) {
                words.next();
            }
            if let Some((start, word_width)) = words.peek()
                && *start == offset
                && *word_width <= available
                && cells.saturating_add(*word_width) > available
                && !row.is_empty()
            {
                if prose {
                    trim_delimiters(&mut row);
                }
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                row_has_content = false;
                soft_wrap = true;
                if hanging > 0 {
                    let row_indent = hanging.min(available.saturating_sub(*word_width));
                    row.push(Span::raw(" ".repeat(row_indent)));
                    cells = row_indent;
                }
            }
            while offset >= span_end && span_index + 1 < line.spans.len() {
                span_index += 1;
                span_end = span_end.saturating_add(line.spans[span_index].content.len());
            }
            let style = line
                .spans
                .get(span_index)
                .map_or(line.style, |span| line.style.patch(span.style));
            if grapheme == "\n" || grapheme == "\r\n" {
                output.push(padded(std::mem::take(&mut row), padding));
                cells = 0;
                source_cells = 0;
                row_has_content = false;
                soft_wrap = false;
                continue;
            }
            // Only a tab expands into multiple source graphemes. Keep ordinary
            // graphemes borrowed and avoid allocating a Vec for every character.
            let tab = grapheme == "\t";
            let parts = if tab { 4 - source_cells % 4 } else { 1 };
            let measured = if tab {
                1
            } else {
                crate::text::grapheme_width(grapheme)
            };
            // An indivisible cluster cannot fit in a one-cell content pane.
            // Show the omission explicitly rather than returning an overwide row.
            let part = if tab {
                " "
            } else if measured > available {
                "…"
            } else {
                grapheme
            };
            let size = if measured > available { 1 } else { measured };
            for _ in 0..parts {
                if cells.saturating_add(size) > available && !row.is_empty() {
                    if prose {
                        trim_delimiters(&mut row);
                    }
                    output.push(padded(std::mem::take(&mut row), padding));
                    cells = 0;
                    row_has_content = false;
                    soft_wrap = true;
                    if hanging > 0 {
                        let row_indent = hanging.min(available.saturating_sub(size));
                        row.push(Span::raw(" ".repeat(row_indent)));
                        cells = row_indent;
                    }
                }
                if prose && soft_wrap && !row_has_content && crate::text::is_wrap_delimiter(part) {
                    continue;
                }
                // Build ASCII style runs directly, avoiding per-grapheme
                // allocation churn. Preserve Unicode span boundaries: joining
                // them can change Ratatui clipping or contextual display width.
                if let Some(last) = row.last_mut()
                    && last.style == style
                    && last_joinable
                    && size > 0
                    && part.is_ascii()
                {
                    last.content.to_mut().push_str(part);
                } else {
                    row.push(Span::styled(part.to_owned(), style));
                }
                row_has_content = true;
                last_joinable = size > 0 && part.is_ascii();
                cells = cells.saturating_add(size);
                source_cells = source_cells.saturating_add(size);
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
    while let Some(last) = row.last_mut() {
        let end = last
            .content
            .grapheme_indices(true)
            .rev()
            .find(|(_, g)| !crate::text::is_wrap_delimiter(g))
            .map_or(0, |(start, g)| start + g.len());
        if end == 0 {
            row.pop();
        } else {
            if end < last.content.len() {
                last.content.to_mut().truncate(end);
            }
            break;
        }
    }
}

/// Final defence for terminal cells, including catalog labels, notices and paths.
/// Structured presenters sanitize complete strings before layout; this also
/// catches unsafe symbols from any presenter that bypasses those boundaries.
pub fn sanitize_buffer(buffer: &mut ratatui::buffer::Buffer) {
    for cell in &mut buffer.content {
        if !cell.symbol().chars().any(crate::text::unsafe_control) {
            continue;
        }
        // A cell is one already-laid-out grapheme. Preserving fragments of an
        // unsafe symbol could leave newlines/tabs or overwrite adjacent cells.
        // Complete external strings are sanitized before layout instead.
        cell.set_symbol("�");
    }
}

/// Separate the generated provenance section using Markdown structure, so a
/// literal heading inside a code block remains part of the readable result.
/// The saved source is never changed; these are presentation-only projections.
pub fn split_run_details(text: &str) -> (String, Option<String>) {
    let mut heading = None;
    let mut headings = Vec::new();
    for (event, range) in Parser::new_ext(text, Options::all()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some((range.start, level, String::new()))
            }
            Event::Text(value) | Event::Code(value) => {
                if let Some((_, _, title)) = &mut heading {
                    title.push_str(&value);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(value) = heading.take() {
                    headings.push(value);
                }
            }
            _ => {}
        }
    }
    // The writer appends its H2 after authored result sections. Prefer that
    // final boundary over an earlier authored heading with the same wording.
    let Some(index) = headings.iter().rposition(|(_, level, title)| {
        *level == pulldown_cmark::HeadingLevel::H2 && title.trim() == "Run details"
    }) else {
        return (text.to_owned(), None);
    };
    let start = headings[index].0;
    let end = headings[index + 1..]
        .iter()
        .find(|(_, level, _)| *level <= pulldown_cmark::HeadingLevel::H2)
        .map_or(text.len(), |(start, _, _)| *start);
    (
        format!("{}{}", &text[..start], &text[end..]),
        Some(text[start..end].to_owned()),
    )
}

/// HTML comments are metadata, including in older saved artifacts.
pub fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, comment)) = rest.split_once("<!--") {
        out.push_str(before);
        match comment.split_once("-->") {
            Some((_, after)) => rest = after,
            None => return out.trim_start().into(),
        }
    }
    out.push_str(rest);
    out.trim_start().into()
}

/// Strip block markers and empty punctuation from human result summaries.
pub fn plain_summary(text: &str) -> String {
    text.lines()
        .filter(|l| l.trim() != ".")
        .map(|line| {
            let mut text = line
                .trim_start()
                .trim_start_matches('#')
                .trim_start()
                .to_owned();
            // Compact summaries often prefix the model's heading with an owner label.
            for level in (1..=6).rev() {
                let marker = "#".repeat(level);
                for separator in [": ", " · "] {
                    text = text.replace(&format!("{separator}{marker} "), separator);
                }
            }
            text
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod paint_tests {
    #[test]
    fn hanging_indent_is_not_source_content_but_zero_width_graphemes_are() {
        for zero_width in ["\u{feff}", "\u{200d}", "\u{fe0f}", "\u{301}", "\u{200b}"] {
            let lines = [ratatui::text::Line::raw(format!("• aa \t{zero_width} b"))];
            let rows = super::wrap_lines_with_padding(&lines, 8, true, None, true);
            let text: Vec<_> = rows.iter().map(ToString::to_string).collect();
            assert_eq!(
                text,
                ["  • aa  ".to_owned(), format!("    {zero_width} b  ")]
            );
        }
    }

    #[test]
    fn height_preparation_matches_full_rows_without_syntax_work() {
        let source = "# Heading\n\n```rust\nlet x = \"世界 👩‍💻\";\n\tprintln!(\"{x}\");\n\n```\n\nTail **evidence**.\n";
        for width in [1, 5, 15, 40, 80, 140] {
            let mut full = super::MarkdownRenderer::new();
            let mut height = super::MarkdownRenderer::layout_only();
            full.update("fixture", source, true, width);
            height.update("fixture", source, true, width);
            assert!(full.stats().highlighted_lines > 0);
            assert_eq!(height.stats().highlighted_lines, 0);
            assert_eq!(height.row_count(), full.row_count());
            assert_eq!(height.reader_row_count(), full.reader_row_count());
            let plain = |renderer: &super::MarkdownRenderer| {
                renderer
                    .visible_rows(0..usize::MAX)
                    .lines
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            };
            assert_eq!(plain(&height), plain(&full));
        }
    }

    use super::*;
    use crate::{fx::ColorTier, theme::Theme};

    #[test]
    fn borrowed_paint_matches_owned_lines_in_every_theme_and_clip() {
        let source = "# Heading\n\n**bold** *italic* ~~strike~~ [link](https://example.invalid) `code` 世界 👩‍💻 e\u{301} ｶﾞ\n\n> quote\n\n- item\n\n| A | B |\n| - | - |\n| C | D |\n\n```diff\n+ added\n- removed\n context\n```\n\n```rust\nlet answer = 42;\n```";
        for name in crate::theme::data::names(std::path::Path::new("/dev/null")) {
            let theme = Theme::named(
                ColorTier::TrueColor,
                &name,
                std::path::Path::new("/dev/null"),
            )
            .unwrap();
            for width in [1, 4, 5, 28, 80, 140] {
                let mut renderer = MarkdownRenderer::new();
                renderer.update("paint", source, true, width);
                for top in [
                    0,
                    1,
                    renderer.row_count() / 2,
                    renderer.row_count(),
                    usize::MAX,
                ] {
                    let rows = top..top.saturating_add(9);
                    let area = Rect::new(2, 1, width as u16, 9);
                    let bounds = Rect::new(0, 0, width as u16 + 2, 10);
                    let mut actual = Buffer::empty(bounds);
                    let mut expected = actual.clone();
                    renderer.render_rows_themed(rows.clone(), area, &mut actual, &theme.palette);
                    let lines = renderer.visible_rows_themed(rows, &theme.palette);
                    for (i, mut line) in lines.lines.into_iter().enumerate() {
                        if theme.palette.tier == ColorTier::NoColor {
                            line.style = theme.palette.mono_style(line.style);
                            for span in &mut line.spans {
                                span.style = theme.palette.mono_style(span.style);
                            }
                        }
                        line.render(
                            Rect::new(area.x, area.y + i as u16, area.width, 1),
                            &mut expected,
                        );
                    }
                    assert_eq!(actual, expected, "theme={name} width={width} top={top}");
                }
            }
        }
    }
}

/// Clamp the viewport rather than the source length, retaining a full final page.
pub fn reader_top(requested: usize, rows: usize, height: usize) -> usize {
    requested.min(rows.saturating_sub(height.max(1)))
}

#[cfg(test)]
mod reader_tests {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #[test]
        fn final_page_never_blanks(rows in 0usize..100_000, height in 0usize..1000, requested in any::<usize>()) {
            let top = reader_top(requested, rows, height);
            prop_assert!(top <= rows.saturating_sub(height.max(1)));
            if rows > 0 { prop_assert!(top < rows); }
            let end = reader_top(usize::MAX, rows, height);
            prop_assert_eq!(end + height.max(1), rows.max(height.max(1)));
            prop_assert_eq!(reader_top(top.saturating_add(height), rows, height), top.saturating_add(height).min(end));
        }
    }
    proptest! {
        #[test]
        fn rendered_final_viewport_retains_text(length in 1usize..500, width in 1usize..130, height in 1usize..80) {
            let source = "A longwordwithoutbreaks and a sentence.\n\n".repeat(length);
            let mut renderer = MarkdownRenderer::new();
            renderer.update("property", &source, true, width);
            let top = reader_top(usize::MAX, renderer.reader_row_count(), height);
            let visible = renderer.visible_rows(top..(top + height).min(renderer.reader_row_count()));
            prop_assert!(!visible.lines.is_empty());
            prop_assert!(visible.lines.iter().any(|line| !line.to_string().trim().is_empty()));
            prop_assert!(visible.lines.iter().all(|line| line.width() <= width));
            prop_assert_eq!(top + visible.lines.len(), renderer.reader_row_count());
        }
    }
    #[test]
    fn list_continuations_hang_under_text_and_punctuation_stays_attached() {
        let rows = rendered_lines("- alpha beta gamma delta epsilon zeta\n", 20);
        assert!(rows[0].to_string().starts_with("  • alpha"));
        assert!(
            rows.iter()
                .skip(1)
                .all(|line| line.to_string().starts_with("    "))
        );
        let rows = rendered_lines("**A phrase** ending punctuation. Next phrase.", 22);
        assert!(
            rows.iter()
                .all(|line| !matches!(line.to_string().trim(), "." | "," | ";"))
        );
    }
    #[test]
    fn html_keeps_summary_and_content_without_tags() {
        let lines = rendered_lines(
            "<details>\n<summary>Evidence</summary>\n<p>Useful <b>body</b></p>\n</details>",
            80,
        );
        let text = lines
            .iter()
            .map(Line::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Section: Evidence"));
        assert!(text.contains("Useful body"));
        assert!(!text.contains('<'));
        let source = "<details>\n<summary>Evidence</summary>\n\n- Read this evidence with a hanging continuation.\n\n| A | B |\n| - | - |\n| Data | 42 |\n\n</details>";
        let mut streamed = MarkdownRenderer::new();
        for end in 1..=source.len() {
            streamed.update("html", &source[..end], false, 24);
            let mut fresh = MarkdownRenderer::new();
            fresh.update("html", &source[..end], false, 24);
            assert_eq!(
                streamed.visible_rows(0..usize::MAX),
                fresh.visible_rows(0..usize::MAX)
            );
        }
        streamed.update("html", source, true, 24);
        assert!(
            streamed
                .visible_rows(0..usize::MAX)
                .lines
                .iter()
                .any(|l| l.to_string().starts_with("    • Read"))
        );
    }
    #[test]
    fn tables_align_numbers_and_stack_wide_cells() {
        let source = "| Name | Score |\n| --- | --- |\n| Alice | 1 |\n| Bob | 123 |";
        let lines = rendered_lines(source, 80);
        assert!(
            lines[0]
                .spans
                .iter()
                .any(|s| s.style.add_modifier.contains(Modifier::BOLD))
        );
        assert!(lines[1].to_string().contains("Alice │     1"));
        assert!(lines[2].to_string().contains("Bob   │   123"));
        let wide = rendered_lines(
            "| Name | Description |\n| --- | --- |\n| Alice | This is a very long description that needs to wrap at narrow sizes without orphan pipes or separators |",
            80,
        );
        let text = wide
            .iter()
            .map(Line::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Name: Alice"));
        assert!(text.contains("Description:"));
        assert!(!text.contains('│'));
        assert!(wide.iter().all(|line| line.width() <= 80));
    }
}
