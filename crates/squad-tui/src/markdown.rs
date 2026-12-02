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
use unicode_width::UnicodeWidthStr;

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
            let mut parsed = parse_blocks(&source[start..], start, &mut self.fence);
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
                    block.wrapped = wrap_lines_policy(
                        &block.styled,
                        width,
                        !matches!(block.kind, BlockKind::Code { .. }),
                    );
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
                    && old_width >= 5
                    && width >= 5
                    && block.unwrapped_width <= old_width.saturating_sub(4)
                    && block.unwrapped_width <= width.saturating_sub(4)
                {
                    continue;
                }
                block.wrapped = wrap_lines_policy(
                    &block.styled,
                    width,
                    !matches!(block.kind, BlockKind::Code { .. }),
                );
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

    pub fn row_count(&self) -> usize {
        self.blocks.iter().map(|block| block.wrapped.len()).sum()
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
    renderer.update("report", source, true, width.max(1));
    let rows = renderer.row_count();
    renderer.visible_rows(0..rows).lines
}

/// Render report Markdown while preserving native rows and semantic report colours.
pub fn rendered_report_lines(source: &[Line<'static>], width: usize) -> Vec<Line<'static>> {
    let has_markdown = source.iter().any(|line| {
        let text = line.to_string();
        let trimmed = text.trim_start();
        trimmed.starts_with('#')
            || trimmed.starts_with("- ")
            || trimmed.starts_with("> ")
            || trimmed.starts_with("+ ")
            || trimmed.starts_with('_')
            || text.contains(" _")
            || trimmed
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            || text.contains('*')
            || text.contains('`')
            || text.contains("](")
    });
    // Native tables and diagrams already carry their layout and semantic colours.
    if !has_markdown {
        return source.to_vec();
    }
    fn normalized(text: &str) -> String {
        text.chars()
            .filter(|c| {
                !c.is_whitespace() && !matches!(c, '#' | '*' | '_' | '`' | '|' | '│' | '•' | '-')
            })
            .collect()
    }
    let text = source
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    let mut renderer = MarkdownRenderer::new();
    renderer.update("report", &text, true, width.max(1));
    let mut cursors = vec![0; renderer.blocks.len()];
    let mut offset = 0;
    for original in source {
        let text = original.to_string();
        let needle = normalized(&text);
        let style = original
            .spans
            .iter()
            .find(|span| span.style != Style::default())
            .map_or(original.style, |span| original.style.patch(span.style));
        if !needle.is_empty() {
            for (index, block) in renderer.blocks.iter_mut().enumerate() {
                if !block.source_range.contains(&offset) {
                    continue;
                }
                let contents = block
                    .wrapped
                    .iter()
                    .map(ToString::to_string)
                    .collect::<String>();
                let contents = normalized(&contents);
                let start = cursors[index].min(contents.len());
                let Some(at) = contents[start..].find(&needle) else {
                    continue;
                };
                let from = start + at;
                let to = from + needle.len();
                cursors[index] = to;
                if style == Style::default() {
                    continue;
                }
                let mut position = 0;
                for row in &mut block.wrapped {
                    for span in &mut row.spans {
                        let end = position + normalized(&span.content).len();
                        if position < to && end > from {
                            span.style = span.style.patch(style);
                        }
                        position = end;
                    }
                }
            }
        }
        offset += text.len() + 1;
    }
    renderer.visible_rows(0..renderer.row_count()).lines
}

pub fn sanitize(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    sanitize_into(input, &mut output);
    output
}

fn sanitize_into(input: &str, output: &mut String) {
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' if chars.peek() == Some(&'\n') => {}
            '\r' => output.push('\n'),
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let mut escape = false;
                    for c in chars.by_ref() {
                        if c == '\u{9c}' || c == '\u{7}' || (escape && c == '\\') {
                            break;
                        }
                        escape = c == '\u{1b}';
                    }
                }
                Some(c) if (' '..='/').contains(&c) => {
                    for c in chars.by_ref() {
                        if ('0'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}' => {
                let mut escape = false;
                for c in chars.by_ref() {
                    if c == '\u{9c}' || c == '\u{7}' || (escape && c == '\\') {
                        break;
                    }
                    escape = c == '\u{1b}';
                }
            }
            '\u{9b}' => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            '\n' | '\t' => output.push(ch),
            c if c.is_control()
                || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') =>
                {}
            c => output.push(c),
        }
    }
}

fn parse_blocks(source: &str, base: usize, fence: &mut FenceHighlighter) -> Vec<MarkdownBlock> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut blocks = Vec::new();
    let mut events = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    let mut parser = Parser::new_ext(source, options)
        .into_offset_iter()
        .peekable();
    while let Some((event, mut range)) = parser.next() {
        // pulldown-cmark emits block HTML one line at a time. Treat the whole
        // run as one block so multi-line comments cannot leak their tail.
        let event = if let Event::Html(text) = event {
            let mut html = text.to_string();
            while matches!(parser.peek(), Some((Event::Html(_), _))) {
                if let Some((Event::Html(next), next_range)) = parser.next() {
                    html.push_str(&next);
                    range.end = next_range.end;
                }
            }
            Event::Html(html.into())
        } else {
            event
        };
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
        events.push(event);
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
                let mut lines = vec![Line::styled(
                    if language.is_empty() {
                        "Code".to_owned()
                    } else {
                        language.to_string()
                    },
                    Style::default().fg(crate::theme::legacy::QUIET),
                )];
                lines.extend(fence.render((base + start, 0), language, &code));
                code_source = Some(code);
                lines
            } else {
                render_events(&events, base + start, fence)
            };
            blocks.push(MarkdownBlock {
                kind,
                source_range: base + start..base + range.end,
                finalized: false,
                code: code_source,
                // A tab expands by at most four cells; the conservative bound
                // avoids treating tab-containing lines as narrower than they are.
                unwrapped_width: styled
                    .iter()
                    .map(|line| {
                        let text = line.to_string();
                        text.width() + 4 * text.matches('\t').count()
                    })
                    .max()
                    .unwrap_or(0),
                styled,
                wrapped: Vec::new(),
            });
            events.clear();
        }
    }
    blocks
}

fn render_events(
    events: &[Event<'_>],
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
            let mut code_lines = vec![Line::styled(
                if language.is_empty() {
                    "Code".to_owned()
                } else {
                    language.to_string()
                },
                Style::default().fg(crate::theme::legacy::QUIET),
            )];
            code_lines.extend(fence.render((offset, index), language, &code));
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
        let style = *styles.last().unwrap_or(&Style::default());
        match event {
            Event::Start(tag) => match tag {
                Tag::Emphasis => styles.push(style.add_modifier(Modifier::ITALIC)),
                Tag::Strong | Tag::Heading { .. } => {
                    styles.push(style.add_modifier(Modifier::BOLD))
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
            Event::Html(html) | Event::InlineHtml(html) => {
                let text = html_text(html);
                for (index, line) in text.trim().lines().enumerate() {
                    if index > 0 {
                        flush(&mut lines, &mut spans);
                    }
                    if !line.is_empty() {
                        spans.push(Span::styled(line.to_owned(), style));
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
                    style.fg(crate::theme::legacy::CODE),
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
    wrap_lines_policy(lines, width, true)
}
fn wrap_lines_policy(lines: &[Line<'_>], width: usize, prose: bool) -> Vec<Line<'static>> {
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
        let mut row: Vec<Span<'static>> = Vec::new();
        let mut last_joinable = false;
        let mut cells = 0;
        let mut source_cells = 0;
        let mut soft_wrap = false;
        let mut span_index = 0;
        let mut span_end = line.spans.first().map_or(0, |span| span.content.len());
        let mut words = text
            .split_word_bound_indices()
            .filter(|(_, word)| !word.chars().all(char::is_whitespace))
            .map(|(offset, word)| (offset, word.width()))
            .peekable();
        for (offset, grapheme) in text.grapheme_indices(true) {
            while words.peek().is_some_and(|(start, _)| *start < offset) {
                words.next();
            }
            if let Some((start, word_width)) = words.peek()
                && *start == offset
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
            // Only a tab expands into multiple source graphemes. Keep ordinary
            // graphemes borrowed and avoid allocating a Vec for every character.
            let tab = grapheme == "\t";
            let parts = if tab { 4 - source_cells % 4 } else { 1 };
            let part = if tab { " " } else { grapheme };
            for _ in 0..parts {
                let size = UnicodeWidthStr::width(part);
                if cells + size > available && !row.is_empty() {
                    if prose {
                        trim_delimiters(&mut row);
                    }
                    output.push(padded(std::mem::take(&mut row), padding));
                    cells = 0;
                    soft_wrap = true;
                }
                if prose && soft_wrap && row.is_empty() && crate::text::is_wrap_delimiter(part) {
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
                last_joinable = size > 0 && part.is_ascii();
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
        if !cell.symbol().chars().any(|c| c.is_control() || matches!(c,
            '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')) {
            continue;
        }
        let clean = sanitize(cell.symbol());
        cell.set_symbol(if clean.is_empty() { " " } else { &clean });
    }
}

/// HTML comments are metadata, including in older saved artifacts.
/// HTML wrappers are not terminal text; retain their readable inner content.
fn html_text(html: &str) -> String {
    fn tag_end(text: &str) -> Option<usize> {
        let name = text.strip_prefix('/').unwrap_or(text);
        let name = name
            .strip_prefix('!')
            .or_else(|| name.strip_prefix('?'))
            .unwrap_or(name);
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return None;
        }
        let end = name
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | ':'))
            .unwrap_or(name.len());
        if !name[end..].starts_with(|c: char| c.is_whitespace() || matches!(c, '/' | '>' | '?')) {
            return None;
        }
        let mut quote = None;
        for (index, c) in text.char_indices() {
            if quote == Some(c) {
                quote = None;
            } else if quote.is_none() {
                match c {
                    '\'' | '"' => quote = Some(c),
                    '>' => return Some(index + 1),
                    '<' => return None,
                    _ => {}
                }
            }
        }
        None
    }
    let source = without_comments(html);
    let mut rest = source.as_str();
    let mut out = String::new();
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(end) = tag_end(after) {
            rest = &after[end..];
        } else {
            out.push('<');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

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
