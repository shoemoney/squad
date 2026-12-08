//! Prepared message caches and a visible-row-only transcript painter.
//!
//! Reducers prepare/reflow outside drawing. Token batching and durable paging
//! belong to `crate::transcript`; this widget never reads a feed or a clock.
use crate::{
    fx::Palette,
    markdown::{MarkdownRenderer, sanitize, wrap_lines},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::Line,
    widgets::Widget,
};
use squad_protocol::{MessageId, UserMessage};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
};

// Hold the 500-message navigation workload without reparsing; longer histories
// evict least recently used layouts. Compacted style runs keep this affordable.
const LAYOUT_CACHE_MESSAGES: usize = 512;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Changing any presentation choice invalidates the associated wrapped height.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresentationKey {
    pub revision: u64,
    pub expanded: bool,
    pub scorecard_expanded: bool,
    pub rankings_expanded: bool,
    pub appendix_expanded: bool,
    pub pick_revision: u64,
    pub banner_mode: u8,
    pub font_fallback: bool,
    pub markdown_style: u64,
    pub report_revision: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptMessage {
    pub id: MessageId,
    pub author: String,
    pub human: bool,
    pub version: String,
    pub slot: usize,
    pub source: String,
    pub attempt: u32,
    pub complete: bool,
    pub status: String,
    pub quotes: Vec<String>,
    pub presentation: PresentationKey,
    /// Prepared static banner, scorecard, or collapsed-report rows. Their full
    /// wrapped height participates in the same lookup and anchor calculations.
    pub before_body: Vec<Line<'static>>,
    literal_lines: std::collections::BTreeSet<usize>,
    pub(crate) checkpoint: Option<(squad_protocol::WorkId, u32)>,
    /// Precomposed widget rows, already measured at the transcript body width.
    pub widget_rows: Vec<Line<'static>>,
    pub after_body: Vec<Line<'static>>,
}
impl TranscriptMessage {
    pub fn new(id: MessageId, author: impl Into<String>, source: impl Into<String>) -> Self {
        let author = author.into();
        let human = author == "me";
        Self {
            id,
            author,
            human,
            source: source.into(),
            version: String::new(),
            slot: 0,
            attempt: 1,
            complete: true,
            status: String::new(),
            quotes: vec![],
            presentation: PresentationKey::default(),
            before_body: vec![],
            literal_lines: Default::default(),
            checkpoint: None,
            widget_rows: vec![],
            after_body: vec![],
        }
    }
    /// Attribute literal model text at the left edge of every wrapped row.
    pub(crate) fn push_literal(&mut self, text: &str) {
        if !text.is_empty() {
            for line in text.split('\n') {
                self.literal_lines.insert(self.before_body.len());
                self.before_body.push(Line::raw(line.to_owned()));
            }
        }
    }
    pub fn from_user(message: &UserMessage, human_name: &str) -> Self {
        let mut view = Self::new(message.input.message_id, human_name, &message.body);
        view.human = true;
        view.quotes = message
            .resolved_quotes
            .iter()
            .map(|q| format!("{}: {}", q.author, q.text))
            .collect();
        view
    }
}
struct AnchorRows {
    source: String,
    width: usize,
    complete: bool,
    graphemes: usize,
    rows: Vec<usize>,
}
struct LiteralLayout {
    source: Line<'static>,
    width: usize,
    rows: Vec<Line<'static>>,
}

struct CachedMessage {
    model: TranscriptMessage,
    header: String,
    markdown: RefCell<Option<MarkdownRenderer>>,
    body_rows: usize,
    source_graphemes: usize,
    prefix: Vec<Line<'static>>,
    literal_layouts: std::collections::BTreeMap<usize, LiteralLayout>,
    suffix: Vec<Line<'static>>,
    source_rows: Vec<usize>,
    anchor_cache: Vec<AnchorRows>,
    height: usize,
    prepared_width: usize,
    stable_width_floor: Option<usize>,
}
impl CachedMessage {
    /// Evicted layouts retain exact heights and source anchors. If neither
    /// width wraps any source/styled line, those rows remain byte-identical.
    fn reflow(&mut self, width: usize) -> bool {
        if self.model.complete
            && self
                .stable_width_floor
                .is_some_and(|floor| self.prepared_width >= floor && width >= floor)
        {
            self.prepared_width = width;
            return false;
        }
        let cold = self.model.complete && self.markdown.get_mut().is_none();
        if cold {
            *self.markdown.get_mut() = Some(MarkdownRenderer::layout_only());
        }
        self.prepare(width);
        if cold {
            #[cfg(test)]
            assert_eq!(
                self.markdown
                    .get_mut()
                    .as_ref()
                    .expect("prepared height layout")
                    .stats()
                    .highlighted_lines,
                0,
                "cold reflow must not start syntax highlighting"
            );
            // Retain only the exact height/anchors. Paint rebuilds normal styles
            // lazily for visible cards and enters the unchanged bounded LRU.
            self.markdown.get_mut().take();
        }
        true
    }
    fn prepare(&mut self, width: usize) {
        self.header = sanitize(&self.model.author);
        for metadata in [&self.model.version, &self.model.status] {
            if !metadata.is_empty() {
                self.header.push_str(" · ");
                self.header.push_str(&sanitize(metadata));
            }
        }
        let markdown = self
            .markdown
            .get_mut()
            .get_or_insert_with(MarkdownRenderer::new);
        markdown.update(
            &format!("{}:{}", self.model.id, self.model.attempt),
            &self.model.source,
            self.model.complete,
            width,
        );
        let mut prefix = Vec::new();
        for quote in &self.model.quotes {
            prefix.extend(wrap_lines(
                &[Line::raw(format!("> {}", sanitize(quote)))],
                width,
            ));
        }
        if self.model.literal_lines.is_empty() {
            prefix.extend(wrap_lines(&self.model.before_body, width));
        } else {
            for (index, line) in self.model.before_body.iter().enumerate() {
                if !self.model.literal_lines.contains(&index) {
                    prefix.extend(wrap_lines(std::slice::from_ref(line), width));
                    continue;
                }
                let available = width.saturating_sub(2);
                let layout = self
                    .literal_layouts
                    .entry(index)
                    .or_insert_with(|| LiteralLayout {
                        source: Line::default(),
                        width: usize::MAX,
                        rows: Vec::new(),
                    });
                if layout.width != available || &layout.source != line {
                    layout.width = available;
                    layout.source = line.clone();
                    layout.rows = wrap_lines(std::slice::from_ref(line), available);
                    for row in &mut layout.rows {
                        row.spans.insert(0, ratatui::text::Span::raw("│ "));
                    }
                }
                prefix.extend(layout.rows.iter().cloned());
            }
        }
        self.literal_layouts
            .retain(|index, _| self.model.literal_lines.contains(index));
        prefix.extend(self.model.widget_rows.clone());
        self.prefix = prefix;
        self.suffix = wrap_lines(&self.model.after_body, width);
        // Source grapheme anchors use block-local wrapping rather than global
        // row ratios, so append-only tails cannot shift earlier block anchors.
        self.source_rows.clear();
        let source = markdown.source();
        let mut base = 0;
        let mut previous_end = 0;
        for (index, block) in markdown.blocks().iter().enumerate() {
            let start = block.source_range.start;
            let end = block.source_range.end;
            base += source[previous_end..start].graphemes(true).count();
            previous_end = end;
            let raw = &source[start..end];
            let reusable = self.anchor_cache.get(index).is_some_and(|cached| {
                cached.source == raw
                    && cached.width == width
                    && cached.complete == self.model.complete
                    && cached.rows.len() == block.row_count()
            });
            if !reusable {
                let (mut rows, graphemes) = anchor_source_rows(raw, width.saturating_sub(4).max(1));
                // Use the already parsed/styled block's actual row count. A second
                // Markdown renderer per block repeated fence highlighting and
                // could disagree with completion's reference reconciliation.
                rows.resize(block.row_count(), graphemes);
                let cache = AnchorRows {
                    source: raw.to_owned(),
                    width,
                    complete: self.model.complete,
                    graphemes,
                    rows,
                };
                if index < self.anchor_cache.len() {
                    self.anchor_cache[index] = cache;
                } else {
                    self.anchor_cache.push(cache);
                }
            }
            let cached = &self.anchor_cache[index];
            self.source_rows
                .extend(cached.rows.iter().map(|row| base + row));
            base += cached.graphemes;
        }
        self.anchor_cache.truncate(markdown.blocks().len());
        base += source[previous_end..].graphemes(true).count();
        self.source_rows.resize(markdown.row_count(), base);
        self.source_graphemes = base;
        self.body_rows = markdown.row_count();
        self.prepared_width = width;
        self.stable_width_floor = if self.model.complete
            && self.model.quotes.is_empty()
            && self.model.before_body.is_empty()
            && self.model.after_body.is_empty()
            && self.model.widget_rows.is_empty()
        {
            markdown
                .unwrapped_layout_width()
                .filter(|floor| *floor <= usize::from(u16::MAX))
                .map(|floor| floor.max(unwrapped_source_width(markdown.source()).saturating_add(4)))
        } else {
            None
        };
        if self.model.complete {
            self.anchor_cache = Vec::new();
        }
        self.height =
            self.header_rows() + self.prefix.len() + self.body_rows + self.suffix.len() + 1;
    }
    fn header_rows(&self) -> usize {
        usize::from(self.model.widget_rows.is_empty())
    }
    fn body_start(&self) -> usize {
        self.header_rows() + self.prefix.len()
    }
}
// The renderer source is sanitized and LF-normalized. ASCII without tabs needs
// only its byte length; other lines use the anchor's grapheme/tab width policy.
fn unwrapped_source_width(source: &str) -> usize {
    source
        .lines()
        .map(|line| {
            if line.is_ascii() && !line.contains('\t') {
                return line.len();
            }
            let mut cells = 0usize;
            for (_, grapheme) in crate::text::grapheme_indices(line) {
                let width = if grapheme == "\t" {
                    4 - cells % 4
                } else if grapheme.chars().any(char::is_control) {
                    1
                } else {
                    crate::text::grapheme_width(grapheme)
                };
                cells = cells.saturating_add(width);
            }
            cells
        })
        .max()
        .unwrap_or(0)
}

// The same greedy source-row policy as text::wrap, retaining only canonical
// grapheme offsets. Display strings/cell vectors are unnecessary for anchors.
fn anchor_source_rows(source: &str, width: usize) -> (Vec<usize>, usize) {
    let width = width.max(1);
    let mut rows = vec![0];
    let mut column = 0;
    let mut count = 0;
    for (index, (_, grapheme)) in crate::text::grapheme_indices(source).enumerate() {
        count = index + 1;
        if grapheme == "\n" || grapheme == "\r\n" {
            rows.push(count);
            column = 0;
            continue;
        }
        let control = grapheme != "\t" && grapheme.chars().any(char::is_control);
        let measured = if control { 1 } else { grapheme.width() };
        let mut cells = if grapheme == "\t" {
            4 - column % 4
        } else {
            measured
        };
        if column > 0 && column + cells > width {
            rows.push(index);
            column = 0;
            cells = if grapheme == "\t" { 4 } else { measured };
        }
        column += cells;
    }
    if column >= width {
        rows.push(count);
    }
    (rows, count)
}

/// Top-of-viewport identity and original-source grapheme, never a terminal byte/cell offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscriptAnchor {
    pub id: MessageId,
    pub source_grapheme: usize,
    pub row_in_header: Option<usize>,
}
#[derive(Default)]
pub struct TranscriptView {
    messages: Vec<CachedMessage>,
    layouts: RefCell<VecDeque<usize>>,
    indexes: HashMap<MessageId, usize>,
    heights: Vec<usize>,
    width: u16,
    #[cfg(test)]
    layout_builds: std::cell::Cell<usize>,
}
impl TranscriptView {
    pub fn new(width: u16) -> Self {
        Self {
            width,
            ..Self::default()
        }
    }
    pub fn len(&self) -> usize {
        self.messages.len()
    }
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
    pub fn total_rows(&self) -> usize {
        self.prefix(self.messages.len())
    }
    // Called only for prepared or visible messages. Keep an LRU of layouts;
    // source, row heights and canonical anchors survive eviction.
    fn touch_layout(&self, index: usize) {
        let mut layouts = self.layouts.borrow_mut();
        if let Some(pos) = layouts.iter().position(|i| *i == index) {
            layouts.remove(pos);
        }
        layouts.push_back(index);
        while layouts.len() > LAYOUT_CACHE_MESSAGES {
            let old = layouts.pop_front().expect("nonempty layout LRU");
            self.messages[old].markdown.borrow_mut().take();
        }
    }
    pub fn cache_stats(&self, id: MessageId) -> Option<crate::markdown::CacheStats> {
        self.indexes.get(&id).and_then(|i| {
            self.messages[*i]
                .markdown
                .borrow()
                .as_ref()
                .map(MarkdownRenderer::stats)
        })
    }
    pub fn message(&self, id: MessageId) -> Option<&TranscriptMessage> {
        self.indexes.get(&id).map(|i| &self.messages[*i].model)
    }
    pub(crate) fn append_checkpoint(&mut self, id: MessageId, text: &str) {
        if text.is_empty() {
            return;
        }
        let message_index = self.indexes[&id];
        let message = &mut self.messages[message_index];
        let old_height = message.height;
        let width = message.prepared_width.saturating_sub(2);
        if let Some(index) = message.model.literal_lines.pop_last() {
            let layout = message
                .literal_layouts
                .remove(&index)
                .expect("prepared checkpoint");
            message
                .prefix
                .truncate(message.prefix.len() - layout.rows.len());
            let mut tail = message
                .model
                .before_body
                .pop()
                .expect("checkpoint tail")
                .to_string();
            tail.push_str(text);
            message.model.push_literal(&tail);
            for (index, line) in message.model.before_body.iter().enumerate().skip(index) {
                let mut rows = wrap_lines(std::slice::from_ref(line), width);
                for row in &mut rows {
                    row.spans.insert(0, ratatui::text::Span::raw("│ "));
                }
                message.prefix.extend(rows.iter().cloned());
                message.literal_layouts.insert(
                    index,
                    LiteralLayout {
                        source: line.clone(),
                        width,
                        rows,
                    },
                );
            }
            message.height = message.header_rows()
                + message.prefix.len()
                + message.body_rows
                + message.suffix.len()
                + 1;
        }
        let mut node = message_index + 1;
        while node < self.heights.len() {
            self.heights[node] = self.heights[node] - old_height + message.height;
            node += node.isolate_lowest_one();
        }
    }
    /// Update in place: concurrent streams cannot reorder reserved cards. Call
    /// once per reducer batch; terminal outcomes may call immediately.
    pub fn upsert(&mut self, model: TranscriptMessage) {
        let model_id = model.id;
        if let Some(&i) = self.indexes.get(&model.id) {
            if self.messages[i].model == model {
                return;
            }
            let old_height = self.messages[i].height;
            self.messages[i].model = model;
            self.messages[i].prepare(usize::from(self.width.saturating_sub(1)));
            #[cfg(test)]
            self.layout_builds.set(self.layout_builds.get() + 1);
            let new_height = self.messages[i].height;
            let mut node = i + 1;
            while node < self.heights.len() {
                self.heights[node] = self.heights[node] - old_height + new_height;
                node += node.isolate_lowest_one();
            }
        } else {
            let i = self.messages.len();
            self.indexes.insert(model.id, i);
            let mut cached = CachedMessage {
                model,
                header: String::new(),
                markdown: RefCell::new(None),
                body_rows: 0,
                source_graphemes: 0,
                prefix: vec![],
                literal_layouts: Default::default(),
                suffix: vec![],
                source_rows: vec![],
                anchor_cache: vec![],
                height: 0,
                prepared_width: 0,
                stable_width_floor: None,
            };
            cached.prepare(usize::from(self.width.saturating_sub(1)));
            #[cfg(test)]
            self.layout_builds.set(self.layout_builds.get() + 1);
            self.messages.push(cached);
            // Append one Fenwick node, including the preceding covered range.
            if self.heights.is_empty() {
                self.heights.push(0);
            }
            let node = i + 1;
            let first = node - (node.isolate_lowest_one());
            let value = self.prefix(i) - self.prefix(first) + self.messages[i].height;
            self.heights.push(value);
        }
        self.touch_layout(self.indexes[&model_id]);
    }
    pub fn resize(&mut self, width: u16) {
        if self.width == width {
            return;
        }
        self.width = width;
        for i in 0..self.messages.len() {
            let reflowed = self.messages[i].reflow(usize::from(width.saturating_sub(1)));
            #[cfg(test)]
            if reflowed {
                self.layout_builds.set(self.layout_builds.get() + 1);
            }
            if reflowed && self.messages[i].markdown.borrow().is_some() {
                self.touch_layout(i);
            }
        }
        self.reindex();
    }
    /// Prepending durable pages preserves caller-held canonical anchors.
    pub fn prepend(&mut self, models: impl IntoIterator<Item = TranscriptMessage>) {
        let mut preceding = TranscriptView::new(self.width);
        for model in models {
            if !self.indexes.contains_key(&model.id) {
                preceding.upsert(model);
            }
        }
        preceding.messages.append(&mut self.messages);
        self.messages = preceding.messages;
        self.reindex();
    }
    pub fn retain(&mut self, mut keep: impl FnMut(MessageId) -> bool) {
        let old = self.messages.len();
        self.messages.retain(|m| keep(m.model.id));
        if old != self.messages.len() {
            self.reindex();
        }
    }
    pub(crate) fn order_by_key<K: Ord>(&mut self, key: impl Fn(&TranscriptMessage) -> K) {
        if !self
            .messages
            .is_sorted_by_key(|message| key(&message.model))
        {
            self.messages.sort_by_key(|message| key(&message.model));
            self.reindex();
        }
    }
    pub fn first_id(&self) -> Option<MessageId> {
        self.messages.first().map(|m| m.model.id)
    }
    pub fn start_row(&self, id: MessageId) -> Option<usize> {
        self.indexes.get(&id).map(|i| self.prefix(*i))
    }
    fn reindex(&mut self) {
        self.layouts.get_mut().clear();
        for i in 0..self.messages.len() {
            if self.messages[i].markdown.borrow().is_some() {
                self.touch_layout(i);
            }
        }
        self.indexes.clear();
        self.heights = vec![0; self.messages.len() + 1];
        for (i, message) in self.messages.iter().enumerate() {
            self.indexes.insert(message.model.id, i);
            let mut node = i + 1;
            while node < self.heights.len() {
                self.heights[node] += message.height;
                node += node.isolate_lowest_one();
            }
        }
    }
    fn prefix(&self, mut end: usize) -> usize {
        let mut sum = 0;
        while end > 0 {
            sum += self.heights[end];
            end &= end - 1;
        }
        sum
    }
    /// Binary lifting over cumulative heights, O(log messages).
    fn locate(&self, row: usize) -> (usize, usize) {
        let mut i = 0;
        let mut sum = 0;
        let mut step = self.messages.len().checked_next_power_of_two().unwrap_or(0);
        while step > 0 {
            let next = i + step;
            if next < self.heights.len() && sum + self.heights[next] <= row {
                sum += self.heights[next];
                i = next;
            }
            step >>= 1;
        }
        (i, row.saturating_sub(sum))
    }
    pub fn anchor_at(&self, row: usize) -> Option<TranscriptAnchor> {
        let (i, local) = self.locate(row.min(self.total_rows().saturating_sub(1)));
        let message = self.messages.get(i)?;
        let body = local.saturating_sub(message.body_start());
        Some(TranscriptAnchor {
            id: message.model.id,
            source_grapheme: message
                .source_rows
                .get(body)
                .copied()
                .unwrap_or(message.source_graphemes),
            row_in_header: (local < message.body_start()).then_some(local),
        })
    }
    /// Resolve a retained source anchor to the nearest containing visual row.
    /// Block-local raw wrapping approximates offsets around Markdown delimiters;
    /// exact rich-text provenance requires source offsets from MarkdownRenderer.
    /// Keep the original anchor across reflows instead of recapturing rounded rows.
    pub fn row_for_anchor(&self, anchor: TranscriptAnchor) -> Option<usize> {
        let &i = self.indexes.get(&anchor.id)?;
        let message = &self.messages[i];
        let local = anchor.row_in_header.map_or_else(
            || {
                message.body_start()
                    + message
                        .source_rows
                        .partition_point(|g| *g <= anchor.source_grapheme)
                        .saturating_sub(1)
            },
            |r| r.min(message.body_start().saturating_sub(1)),
        );
        Some(self.prefix(i) + local)
    }
}
#[derive(Clone, Debug, Default)]
pub struct TranscriptRects {
    pub cards: Vec<(MessageId, Rect)>,
    pub protected: Vec<Rect>,
    pub rails: Vec<Rect>,
    pub cursors: Vec<Rect>,
    pub seals: Vec<Rect>,
    pub rows_drawn: usize,
    pub messages_visited: usize,
}
/// Paint exactly the clipped visible rows, with zero overscan. A cold visible
/// layout is reconstructed once and enters the bounded LRU; cache hits do no
/// parsing or highlighting. No history-wide iteration occurs here.
pub fn render(
    view: &TranscriptView,
    top: usize,
    area: Rect,
    buf: &mut Buffer,
    palette: &Palette,
) -> TranscriptRects {
    let area = area.intersection(buf.area);
    let mut geometry = TranscriptRects::default();
    if area.is_empty() {
        return geometry;
    }
    let (mut index, mut local) = view.locate(top);
    let mut y = area.y;
    while y < area.bottom() && index < view.messages.len() {
        let message = &view.messages[index];
        geometry.messages_visited += 1;
        let take = (message.height - local).min(usize::from(area.bottom() - y));
        geometry.cards.push((
            message.model.id,
            Rect::new(area.x, y, area.width, take as u16),
        ));
        let color = palette.member(
            if message.model.human {
                "me"
            } else {
                &message.model.author
            },
            message.model.slot,
        );
        let body_start = message.body_start();
        view.touch_layout(index);
        let mut layout = message.markdown.borrow_mut();
        let markdown = layout.get_or_insert_with(|| {
            #[cfg(test)]
            view.layout_builds.set(view.layout_builds.get() + 1);
            let mut renderer = MarkdownRenderer::new();
            renderer.update(
                &format!("{}:{}", message.model.id, message.model.attempt),
                &message.model.source,
                message.model.complete,
                usize::from(view.width.saturating_sub(1)),
            );
            renderer
        });
        let body_end = body_start + message.body_rows;
        let visible_body_start = local.max(body_start);
        let visible_body_end = (local + take).min(body_end);
        markdown.render_rows_themed(
            visible_body_start.saturating_sub(body_start)
                ..visible_body_end.saturating_sub(body_start),
            Rect::new(
                area.x + 1,
                y + visible_body_start.saturating_sub(local) as u16,
                area.width.saturating_sub(1),
                visible_body_end.saturating_sub(visible_body_start) as u16,
            ),
            buf,
            palette,
        );
        for offset in 0..take {
            let row = local + offset;
            let row_y = y + offset as u16;
            let rail = Rect::new(area.x, row_y, 1, 1);
            buf.set_string(area.x, row_y, " ", Style::default().fg(color));
            geometry.rails.push(rail);
            if !message.model.complete && row + 1 == body_end {
                buf.set_string(area.x, row_y, "▌", Style::default().fg(color));
            }
            let content = Rect::new(area.x + 1, row_y, area.width.saturating_sub(1), 1);
            if row == 0 && message.header_rows() > 0 {
                Line::styled(
                    message.header.as_str(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                )
                .render(content, buf);
            } else if row < body_start {
                (&message.prefix[row - message.header_rows()]).render(content, buf);
            } else if row >= body_end && row - body_end < message.suffix.len() {
                (&message.suffix[row - body_end]).render(content, buf);
            }
            let mut protected_content = content;
            if !message.model.complete && row + 1 == body_end && content.width > 1 {
                let end = (content.x..content.right())
                    .rfind(|x| buf[(*x, row_y)].symbol() != " ")
                    .map_or(content.x, |x| {
                        x + unicode_width::UnicodeWidthStr::width(buf[(x, row_y)].symbol()) as u16
                    });
                if end < content.right() {
                    geometry.cursors.push(Rect::new(end, row_y, 1, 1));
                    protected_content.width = end - content.x;
                }
            }
            geometry.protected.push(protected_content);
            geometry.rows_drawn += 1;
        }
        y += take as u16;
        index += 1;
        local = 0;
    }
    geometry
}

#[cfg(test)]
mod anchor_tests {
    use super::anchor_source_rows;
    use unicode_segmentation::UnicodeSegmentation;

    #[test]
    fn lightweight_anchor_rows_match_source_layout_for_unicode_tabs_and_controls() {
        for source in [
            "",
            "1234",
            "a\tb\r\n世界 👩‍💻e\u{301}\n",
            "a\u{1b}b\u{200d}c",
            "\t\t\n\nlongwordwithoutbreaks",
        ] {
            for width in 1..20 {
                let expected = crate::text::wrap(source, width)
                    .iter()
                    .map(|row| source[..row.source_start].graphemes(true).count())
                    .collect::<Vec<_>>();
                let (actual, count) = anchor_source_rows(source, width);
                assert_eq!(actual, expected, "source={source:?} width={width}");
                assert_eq!(count, source.graphemes(true).count());
            }
        }
    }
}

#[cfg(test)]
mod layout_eviction_tests {
    use super::*;

    #[test]
    fn stable_resize_never_rebuilds_evicted_history_and_changes_invalidate_the_bound() {
        let mut view = TranscriptView::new(140);
        for n in 1..=LAYOUT_CACHE_MESSAGES + 8 {
            let id = format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap();
            view.upsert(TranscriptMessage::new(
                id,
                "claude",
                "**Hello** 世界\t👩‍💻\n\n```rust\nlet x = 1;\n```",
            ));
        }
        assert!(view.messages[0].markdown.borrow().is_none());
        let builds = view.layout_builds.get();
        let rows = view.total_rows();
        let anchor = view.anchor_at(rows / 2).unwrap();
        let anchored_row = view.row_for_anchor(anchor);
        for width in [139, 140, 120, 140] {
            view.resize(width);
            assert_eq!(
                view.layout_builds.get(),
                builds,
                "stable resize must not reparse cold history"
            );
            assert_eq!(view.total_rows(), rows);
            assert_eq!(view.row_for_anchor(anchor), anchored_row);
        }
        let first = view.messages[0].model.id;
        view.upsert(TranscriptMessage::new(
            first,
            "claude",
            "a long replacement paragraph ".repeat(20),
        ));
        let builds = view.layout_builds.get();
        view.resize(139);
        assert_eq!(
            view.layout_builds.get(),
            builds + 1,
            "replacement must invalidate its old width bound"
        );
        let builds = view.layout_builds.get();
        view.resize(15);
        assert!(
            view.layout_builds.get() > builds,
            "a real wrap change must reflow"
        );
        let area = Rect::new(0, 0, 15, 24);
        let palette = Palette::new(crate::fx::ColorTier::TrueColor);
        let mut fresh = TranscriptView::new(15);
        for message in &view.messages {
            fresh.upsert(message.model.clone());
        }
        assert_eq!(view.total_rows(), fresh.total_rows());
        for top in [
            0,
            view.total_rows() / 2,
            view.total_rows().saturating_sub(24),
        ] {
            let mut actual = Buffer::empty(area);
            let mut expected = Buffer::empty(area);
            render(&view, top, area, &mut actual, &palette);
            render(&fresh, top, area, &mut expected, &palette);
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn old_layouts_rebuild_identically_and_stay_bounded() {
        let mut view = TranscriptView::new(80);
        for n in 1..=LAYOUT_CACHE_MESSAGES + 8 {
            let id = format!("01900000-0000-7000-8000-{n:012x}").parse().unwrap();
            view.upsert(TranscriptMessage::new(
                id,
                "claude",
                "**Hello** 世界\t👩‍💻\n\n```rust\nlet x = 1;\n```",
            ));
        }
        let area = Rect::new(0, 0, 80, 24);
        let palette = Palette::new(crate::fx::ColorTier::TrueColor);
        for width in [80, 40, 140, 80] {
            view.resize(width);
            for i in 0..view.len() {
                let id = view.messages[i].model.id;
                let anchor = view.anchor_at(view.start_row(id).unwrap() + 3).unwrap();
                let mut expected = TranscriptView::new(width);
                expected.upsert(view.messages[i].model.clone());
                let mut actual = Buffer::empty(area);
                render(
                    &view,
                    view.start_row(id).unwrap(),
                    area,
                    &mut actual,
                    &palette,
                );
                // Clip to this card: later cards are intentionally absent in the oracle.
                let height = view.messages[i].height.min(24) as u16;
                let clipped = Rect::new(0, 0, 80, height);
                actual = Buffer::empty(clipped);
                let mut oracle = Buffer::empty(clipped);
                render(
                    &view,
                    view.start_row(id).unwrap(),
                    clipped,
                    &mut actual,
                    &palette,
                );
                render(&expected, 0, clipped, &mut oracle, &palette);
                assert_eq!(actual, oracle);
                assert_eq!(
                    view.row_for_anchor(anchor),
                    expected
                        .row_for_anchor(anchor)
                        .map(|row| row + view.start_row(id).unwrap())
                );
                assert!(
                    view.messages
                        .iter()
                        .filter(|m| m.markdown.borrow().is_some())
                        .count()
                        <= LAYOUT_CACHE_MESSAGES
                );
            }
        }
    }
}
