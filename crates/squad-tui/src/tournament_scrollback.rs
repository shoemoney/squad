//! The live view keeps the current round; earlier text is paged from the session log.
use crate::markdown::wrap_chrome_lines;
use ratatui::{
    style::Stylize,
    text::{Line, Span},
};
use std::{
    collections::{BTreeMap, VecDeque},
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom},
    ops::Range,
    path::Path,
    sync::Arc,
};

pub(crate) const TOURNAMENT_SCROLLBACK_LINES: usize = 256;
const SCROLLBACK_SEGMENT_BYTES: usize = 4096;
const CHECKPOINT_SPAN_LIMIT: usize = 256;

#[cfg(test)]
thread_local! {
    static RECORD_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The writer appends complete frames in commit order. Never evict evidence
/// until the boundary event's complete frame is available on disk.
pub(crate) fn log_covers(path: &Path, boundary: i64) -> io::Result<bool> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line = String::new();
    while reader.read_line(&mut line)? != 0 {
        if let Some(frame) = line
            .strip_prefix("<!-- squad-event ")
            .and_then(|line| line.strip_suffix(" -->\n"))
        {
            let mut fields = frame.split_ascii_whitespace();
            let seq = number::<i64>(fields.next())?;
            let id = fields.next().ok_or_else(invalid_frame)?;
            let bytes = number::<i64>(fields.next())?;
            if bytes < 0 || seq > boundary {
                return Ok(false);
            }
            reader.seek_relative(bytes)?;
            let mut trailer = String::new();
            reader.read_line(&mut trailer)?;
            if trailer != format!("<!-- squad-end {id} -->\n") {
                return Ok(false);
            }
            if seq == boundary {
                return Ok(true);
            }
        }
        line.clear();
    }
    Ok(false)
}

pub(crate) struct LogPage {
    pub(crate) first: usize,
    pub(crate) end: usize,
    pub(crate) total: usize,
    pub(crate) top: usize,
    source: Vec<String>,
    headings: Vec<bool>,
    record_titles: Vec<Arc<str>>,
    pub(crate) line_starts: Vec<usize>,
    pub(crate) rows: Vec<Line<'static>>,
    width: Option<u16>,
    through: i64,
    index: Arc<PageIndex>,
    #[cfg(test)]
    segments_visited: usize,
    #[cfg(test)]
    records_read: usize,
}

impl LogPage {
    pub(crate) fn open(
        path: &Path,
        through: i64,
        prior_end: Option<usize>,
        previous: Option<&Self>,
        width: u16,
    ) -> io::Result<Self> {
        #[cfg(test)]
        let read_start = RECORD_READS.get();
        let mut reader = BufReader::new(File::open(path)?);
        let previous = previous.filter(|page| page.through == through && prior_end.is_some());
        let (index, tail) = if let Some(page) = previous {
            (Arc::clone(&page.index), None)
        } else {
            let (index, tail) = index_log(&mut reader, through)?;
            (Arc::new(index), Some(tail))
        };
        let total = index.total;
        let end = prior_end.unwrap_or(total).min(total);
        let first = end.saturating_sub(TOURNAMENT_SCROLLBACK_LINES);
        let mut source = Vec::with_capacity(end - first);
        let mut headings = Vec::with_capacity(end - first);
        let mut record_titles = Vec::with_capacity(end - first);
        let mut title_key = None;
        let mut title: Arc<str> = "".into();
        let mut position = reader.stream_position()?;
        let mut source_reader = BufReader::new(File::open(path)?);
        index.read(
            &mut source_reader,
            through,
            first..end,
            tail.as_ref(),
            |line| {
                if title_key != Some(line.record) {
                    reader.seek(SeekFrom::Start(line.record.offset))?;
                    let mut heading = String::new();
                    if reader.read_line(&mut heading).map_err(invalid_log_text)? == 0 {
                        return Err(invalid_frame());
                    }
                    title = line.record.title(heading.trim().trim_start_matches("## "));
                    title_key = Some(line.record);
                    position = reader.stream_position()?;
                }
                let mut bytes = Vec::new();
                for span in &line.spans {
                    if position != span.start {
                        seek_from(&mut reader, position, span.start)?;
                    }
                    let start = bytes.len();
                    bytes.resize(start + (span.end - span.start) as usize, 0);
                    reader
                        .read_exact(&mut bytes[start..])
                        .map_err(invalid_log_text)?;
                    position = span.end;
                }
                let text = if line.heading && line.record.sequence.is_some() {
                    format!("## {title}")
                } else {
                    String::from_utf8(bytes).map_err(|_| invalid_frame())?
                };
                source.push(text);
                headings.push(line.heading);
                record_titles.push(Arc::clone(&title));
                Ok(())
            },
        )?;
        #[cfg(test)]
        let segments_visited = source.len() + if previous.is_none() { total } else { 0 };
        let mut page = Self {
            first,
            end,
            total,
            top: 0,
            source,
            headings,
            record_titles,
            rows: Vec::new(),
            line_starts: Vec::new(),
            width: None,
            through,
            index,
            #[cfg(test)]
            segments_visited,
            #[cfg(test)]
            records_read: RECORD_READS.get() - read_start,
        };
        page.reflow(width);
        Ok(page)
    }

    pub(crate) fn record_at_top(&self) -> Option<&str> {
        let source = self
            .line_starts
            .partition_point(|row| *row <= self.top)
            .checked_sub(1)?;
        self.record_titles.get(source).map(AsRef::as_ref)
    }

    pub(crate) fn archive_title(&self, width: u16) -> Option<String> {
        let record = self.record_at_top()?;
        let width = usize::from(width);
        let controls = " · PgUp/PgDn · Esc back";
        let record_width = width.saturating_sub(crate::text::display_width(controls) + 2);
        let shortened = if let Some((label, author_attempt)) = record.rsplit_once(" · ")
            && author_attempt.starts_with("attempt ")
            && let Some((label, author)) = label.rsplit_once(" · ")
        {
            let identity = format!("{author} · {author_attempt}");
            let label_width =
                record_width.saturating_sub(crate::text::display_width(&identity) + 3);
            let label = crate::widgets::menu::compact_text(label, label_width);
            if label.is_empty() {
                identity
            } else {
                format!("{identity} · {label}")
            }
        } else {
            crate::widgets::menu::compact_text(record, record_width)
        };
        Some(if crate::text::display_width(&shortened) <= record_width {
            format!("{shortened}{controls}")
        } else {
            crate::widgets::menu::compact_text(&shortened, width.saturating_sub(2))
        })
    }

    pub(crate) fn reflow(&mut self, width: u16) {
        if self.width == Some(width) {
            return;
        }
        self.width = Some(width);
        let source = self
            .line_starts
            .partition_point(|row| *row <= self.top)
            .saturating_sub(1);
        let start = self.line_starts.get(source).copied().unwrap_or(0);
        let cells = self
            .rows
            .get(start..self.top)
            .unwrap_or_default()
            .iter()
            .map(|row| row.width().saturating_sub(2))
            .sum::<usize>();
        self.rows.clear();
        self.line_starts.clear();
        for (text, heading) in self.source.iter().zip(&self.headings) {
            self.line_starts.push(self.rows.len());
            let text = if *heading {
                text.trim_start_matches("## ")
            } else {
                text
            };
            for mut row in wrap_chrome_lines(
                &[Line::raw(text.to_owned())],
                usize::from(width.saturating_sub(2)).max(1),
            ) {
                row.spans
                    .insert(0, Span::raw(if *heading { "▸ " } else { "│ " }));
                if *heading {
                    row = row.bold();
                }
                self.rows.push(row);
            }
        }
        let start = self.line_starts.get(source).copied().unwrap_or(0);
        let end = self
            .line_starts
            .get(source + 1)
            .copied()
            .unwrap_or(self.rows.len());
        let mut consumed = 0;
        self.top = start;
        for row in start..end {
            let count = self.rows[row].width().saturating_sub(2);
            self.top = row;
            consumed += count;
            if consumed > cells {
                break;
            }
        }
    }
}

// Regular evidence uses one source anchor per page. Checkpoint anchors
// point into the resolved text, with a bounded cache of recent source ranges.
#[derive(Default)]
struct PageIndex {
    anchors: Vec<RecordAnchor>,
    checkpoints: Vec<CheckpointView>,
    regular: usize,
    total: usize,
    cached_spans: usize,
    oldest_cached: usize,
}

#[derive(Clone, Copy, Default)]
struct RecordAnchor {
    frame: u64,
    part: RecordPart,
}

#[derive(Clone, Copy, Default)]
enum RecordPart {
    #[default]
    Heading,
    Body(usize),
}

type RecentLines = VecDeque<IndexedLine>;

impl PageIndex {
    fn push_checkpoint(&mut self, view: CheckpointView) {
        self.cached_spans += view
            .source
            .recent
            .as_ref()
            .map_or(0, |spans| spans.ranges.len());
        self.checkpoints.push(view);
        while self.cached_spans > CHECKPOINT_SPAN_LIMIT {
            let recent = &mut self.checkpoints[self.oldest_cached].source.recent;
            if let Some(spans) = recent {
                let excess = self.cached_spans - CHECKPOINT_SPAN_LIMIT;
                let count = excess.min(spans.ranges.len());
                spans.evict_front(count);
                self.cached_spans -= count;
                if !spans.ranges.is_empty() {
                    break;
                }
                *recent = None;
            }
            self.oldest_cached += 1;
        }
    }

    fn read(
        &self,
        reader: &mut BufReader<File>,
        through: i64,
        range: Range<usize>,
        tail: Option<&RecentLines>,
        mut visit: impl FnMut(&IndexedLine) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut row = range.start;
        let mut added = 0;
        let first = self
            .checkpoints
            .partition_point(|view| view.rows.end <= row);
        if first > 0 {
            added = self.checkpoints[first - 1].added_after;
        }
        for view in &self.checkpoints[first..] {
            if row == range.end || view.rows.start >= range.end {
                break;
            }
            if row < view.rows.start {
                self.read_regular(
                    reader,
                    through,
                    row - added..view.rows.start - added,
                    tail,
                    &mut visit,
                )?;
                row = view.rows.start;
            }
            let end = view.rows.end.min(range.end);
            view.read(
                reader,
                row - view.rows.start..end - view.rows.start,
                &mut visit,
            )?;
            row = end;
            added = view.added_after;
        }
        if row < range.end {
            self.read_regular(
                reader,
                through,
                row - added..range.end - added,
                tail,
                &mut visit,
            )?;
        }
        Ok(())
    }

    fn read_regular(
        &self,
        reader: &mut BufReader<File>,
        through: i64,
        range: Range<usize>,
        tail: Option<&RecentLines>,
        visit: &mut impl FnMut(&IndexedLine) -> io::Result<()>,
    ) -> io::Result<()> {
        if let Some(tail) = tail {
            let start = self.regular - tail.len();
            if range.start >= start {
                for line in tail.range(range.start - start..range.end - start) {
                    visit(line)?;
                }
                return Ok(());
            }
        }
        let first_page = range.start / TOURNAMENT_SCROLLBACK_LINES;
        let mut row = first_page * TOURNAMENT_SCROLLBACK_LINES;
        for page in first_page..range.end.div_ceil(TOURNAMENT_SCROLLBACK_LINES) {
            let anchor = self.anchors.get(page).ok_or_else(invalid_frame)?;
            let next = self.anchors.get(page + 1);
            let end = range.end.min((page + 1) * TOURNAMENT_SCROLLBACK_LINES);
            reader.seek(SeekFrom::Start(anchor.frame))?;
            let mut part = anchor.part;
            while row < end {
                let frame = read_frame(reader, through)?.ok_or_else(invalid_frame)?;
                if !is_tournament_record(&frame.heading) {
                    frame.check_trailer(reader)?;
                    continue;
                }
                let body = if frame.is_checkpoint() {
                    match frame.checkpoint_body(reader)? {
                        CheckpointBody::Patch { .. } => {
                            frame.check_trailer(reader)?;
                            continue;
                        }
                        CheckpointBody::Legacy(body) => body,
                    }
                } else {
                    frame.body.clone()
                };
                let location = frame.location();
                if matches!(part, RecordPart::Heading) {
                    if range.contains(&row) {
                        visit(&IndexedLine {
                            record: location,
                            heading: frame.heading.starts_with("## "),
                            spans: vec![frame.heading_span()],
                        })?;
                    }
                    row += 1;
                }
                if row < end {
                    let start = match part {
                        RecordPart::Heading => body.start,
                        RecordPart::Body(byte) => body.start + byte as u64,
                    };
                    let stop = match next {
                        Some(next) if next.frame == frame.offset => match next.part {
                            RecordPart::Body(byte) => body.start + byte as u64,
                            RecordPart::Heading => return Err(invalid_frame()),
                        },
                        _ => body.end,
                    };
                    if start > stop || stop > body.end {
                        return Err(invalid_frame());
                    }
                    let span = start..stop;
                    let text = read_source(reader, &span)?;
                    index_lines(&text, std::slice::from_ref(&span), location, |line, _| {
                        if range.contains(&row) {
                            visit(&line)?;
                        }
                        row += 1;
                        Ok(row < end)
                    })?;
                }
                frame.check_trailer(reader)?;
                part = RecordPart::Heading;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct RecordLocation {
    offset: u64,
    sequence: Option<i64>,
}

impl RecordLocation {
    fn title(self, title: &str) -> Arc<str> {
        if let Some(seq) = self.sequence
            && let Some(attribution) = title.strip_prefix("Submission in progress · ")
        {
            format!("Submission in progress [record #{seq}] · {attribution}").into()
        } else {
            title.into()
        }
    }
}

struct IndexedLine {
    record: RecordLocation,
    heading: bool,
    spans: Vec<Range<u64>>,
}

#[derive(Default)]
struct Checkpoint {
    frame: u64,
    first_frame: u64,
    regular_before: usize,
    title: Arc<str>,
    heading: Range<u64>,
    text: String,
    spans: CheckpointSpans,
}

struct CheckpointView {
    rows: Range<usize>,
    added_after: usize,
    heading: Range<u64>,
    anchors: Vec<usize>,
    source: CheckpointSource,
    bytes: usize,
}

// Keep recent contiguous coverage for the common case (including the
// initial view of an active submission). Older fragmented pages can replay
// the original patches without keeping an entry for each historical patch.
#[derive(Default)]
struct CheckpointSpans {
    start: usize,
    ranges: VecDeque<Range<u64>>,
}

impl CheckpointSpans {
    fn evict_front(&mut self, count: usize) {
        for span in self.ranges.drain(..count) {
            self.start += (span.end - span.start) as usize;
        }
    }
}

struct CheckpointSource {
    recent: Option<CheckpointSpans>,
    key: String,
    first: u64,
    last: u64,
}

impl CheckpointView {
    fn read(
        &self,
        reader: &mut BufReader<File>,
        range: Range<usize>,
        visit: &mut impl FnMut(&IndexedLine) -> io::Result<()>,
    ) -> io::Result<()> {
        let location = RecordLocation {
            offset: self.heading.start,
            sequence: None,
        };
        if range.start == 0 {
            visit(&IndexedLine {
                record: location,
                heading: true,
                spans: vec![self.heading.clone()],
            })?;
        }
        if range.end <= 1 {
            return Ok(());
        }
        let body = range.start.saturating_sub(1)..range.end - 1;
        let page = body.start / TOURNAMENT_SCROLLBACK_LINES;
        let start = *self.anchors.get(page).ok_or_else(invalid_frame)?;
        let end = self
            .anchors
            .get(body.end.div_ceil(TOURNAMENT_SCROLLBACK_LINES))
            .copied()
            .unwrap_or(self.bytes);
        let window = start..end;
        let mut spans = self.source.window(reader, window.clone())?;
        let mut text = Vec::with_capacity(window.len());
        for span in &spans {
            seek_to(reader, span.start)?;
            let base = text.len();
            text.resize(base + (span.end - span.start) as usize, 0);
            reader
                .read_exact(&mut text[base..])
                .map_err(invalid_log_text)?;
        }
        let text = std::str::from_utf8(&text).map_err(|_| invalid_frame())?;
        let mut row = page * TOURNAMENT_SCROLLBACK_LINES;
        index_lines(text, spans.make_contiguous(), location, |line, _| {
            if body.contains(&row) {
                visit(&line)?;
            }
            row += 1;
            Ok(row < body.end)
        })
    }
}

impl CheckpointSource {
    fn window(
        &self,
        reader: &mut BufReader<File>,
        window: Range<usize>,
    ) -> io::Result<VecDeque<Range<u64>>> {
        let mut spans = VecDeque::new();
        if let Some(recent) = &self.recent
            && window.start >= recent.start
        {
            let mut logical = recent.start;
            for span in &recent.ranges {
                append_overlap(&mut spans, &window, logical, span);
                logical += (span.end - span.start) as usize;
            }
            return Ok(spans);
        }

        reader.seek(SeekFrom::Start(self.first))?;
        let mut length = 0;
        loop {
            let frame = read_frame(reader, i64::MAX)?.ok_or_else(invalid_frame)?;
            if frame.offset > self.last {
                return Err(invalid_frame());
            }
            if frame.is_checkpoint()
                && let CheckpointBody::Patch { key, keep, suffix } =
                    frame.checkpoint_body(reader)?
                && key == self.key
            {
                if keep > length {
                    return Err(invalid_frame());
                }
                trim_spans(
                    &mut spans,
                    length.clamp(window.start, window.end) - keep.clamp(window.start, window.end),
                )?;
                append_overlap(&mut spans, &window, keep, &suffix);
                length = keep + (suffix.end - suffix.start) as usize;
            }
            frame.check_trailer(reader)?;
            if frame.offset == self.last {
                break;
            }
        }
        Ok(spans)
    }
}

fn append_overlap(
    spans: &mut VecDeque<Range<u64>>,
    window: &Range<usize>,
    logical: usize,
    source: &Range<u64>,
) {
    let start = logical.max(window.start);
    let end = (logical + (source.end - source.start) as usize).min(window.end);
    if start < end {
        spans.push_back(
            source.start + (start - logical) as u64..source.start + (end - logical) as u64,
        );
    }
}

fn trim_spans(spans: &mut VecDeque<Range<u64>>, mut remove: usize) -> io::Result<()> {
    while remove > 0 {
        let span = spans.back_mut().ok_or_else(invalid_frame)?;
        let len = (span.end - span.start) as usize;
        if remove < len {
            span.end -= remove as u64;
            break;
        }
        remove -= len;
        spans.pop_back();
    }
    Ok(())
}

struct Frame {
    offset: u64,
    seq: i64,
    heading: String,
    body: Range<u64>,
    trailer: String,
}

enum CheckpointBody {
    Patch {
        key: String,
        keep: usize,
        suffix: Range<u64>,
    },
    Legacy(Range<u64>),
}

impl Frame {
    fn is_checkpoint(&self) -> bool {
        self.heading.starts_with("## Submission in progress ·")
    }

    fn heading_span(&self) -> Range<u64> {
        let start = self.body.start - self.heading.len() as u64;
        start..start + self.heading.trim_end_matches(['\r', '\n']).len() as u64
    }

    fn location(&self) -> RecordLocation {
        RecordLocation {
            offset: self.heading_span().start,
            sequence: self.is_checkpoint().then_some(self.seq),
        }
    }

    fn title(&self) -> &str {
        self.heading.trim().trim_start_matches("## ")
    }

    fn starts_round(&self) -> bool {
        self.heading.starts_with("## Tournament · Round ")
            && self.heading.trim_end().ends_with(" · answering")
    }
    fn visit_lines(
        &self,
        body: &str,
        mut visit: impl FnMut(IndexedLine, RecordPart) -> io::Result<bool>,
    ) -> io::Result<()> {
        let location = self.location();
        if !visit(
            IndexedLine {
                record: location,
                heading: self.heading.starts_with("## "),
                spans: vec![self.heading_span()],
            },
            RecordPart::Heading,
        )? {
            return Ok(());
        }
        let fragment = if self.is_checkpoint() {
            legacy_fragment(body)
        } else {
            body
        };
        let start = self.body.start + (fragment.as_ptr() as usize - body.as_ptr() as usize) as u64;
        let span = start..start + fragment.len() as u64;
        index_lines(
            fragment,
            std::slice::from_ref(&span),
            location,
            |line, byte| visit(line, RecordPart::Body(byte)),
        )
    }
    fn check_trailer(&self, reader: &mut BufReader<File>) -> io::Result<()> {
        seek_to(reader, self.body.end)?;
        let mut trailer = String::new();
        reader.read_line(&mut trailer).map_err(invalid_log_text)?;
        if trailer != self.trailer {
            return Err(invalid_frame());
        }
        Ok(())
    }

    fn checkpoint_body(&self, reader: &mut BufReader<File>) -> io::Result<CheckpointBody> {
        let mut body = (&mut *reader).take(self.body.end - self.body.start);
        const PATCH_PREFIX: &str = "<!-- squad-checkpoint ";
        let mut prefix = [0; PATCH_PREFIX.len()];
        let prefix_len = prefix.len().min(body.limit() as usize);
        body.read_exact(&mut prefix[..prefix_len])
            .map_err(invalid_log_text)?;
        let patch = prefix == PATCH_PREFIX.as_bytes();
        let (key, frame_start) = if patch {
            let mut metadata = String::new();
            body.read_line(&mut metadata).map_err(invalid_log_text)?;
            let (key, keep) = parse_patch_metadata(&metadata)?;
            let mut separator = String::new();
            body.read_line(&mut separator).map_err(invalid_log_text)?;
            if separator != "\n" {
                return Err(invalid_frame());
            }
            (Some((key.to_owned(), keep)), self.body.end - body.limit())
        } else {
            (
                None,
                self.body.start + u64::from(prefix_len > 0 && prefix[0] == b'\n'),
            )
        };

        // The opening fence is backticks followed by "markdown". Stop as
        // soon as a legacy payload cannot be a fence, even on a huge line.
        if !patch {
            reader.seek_relative((frame_start - self.body.start) as i64 - prefix_len as i64)?;
        }
        let mut opening = (&mut *reader).take(self.body.end - frame_start);
        let mut backticks = 0u64;
        loop {
            let bytes = opening.fill_buf().map_err(invalid_log_text)?;
            let ticks = bytes.iter().take_while(|&&byte| byte == b'`').count();
            let at_end = ticks == bytes.len();
            opening.consume(ticks);
            backticks += ticks as u64;
            if !at_end || ticks == 0 {
                break;
            }
        }
        let mut marker = [0; b"markdown\n".len()];
        let fenced = backticks >= 4 && opening.limit() >= marker.len() as u64 && {
            opening.read_exact(&mut marker).map_err(invalid_log_text)?;
            marker == *b"markdown\n"
        };
        if fenced {
            let suffix_start = self.body.end - opening.limit();
            let closing_len = backticks + 3;
            if let Some(suffix_end) = self.body.end.checked_sub(closing_len)
                && suffix_end >= suffix_start
            {
                let closing = read_source(reader, &(suffix_end..self.body.end))?;
                if let Some(fence) = closing
                    .strip_prefix('\n')
                    .and_then(|text| text.strip_suffix("\n\n"))
                    && fence.bytes().all(|byte| byte == b'`')
                {
                    let suffix = suffix_start..suffix_end;
                    return Ok(match key {
                        Some((key, keep)) => CheckpointBody::Patch { key, keep, suffix },
                        None => CheckpointBody::Legacy(suffix),
                    });
                }
            }
        }
        if patch {
            return Err(invalid_frame());
        }
        Ok(CheckpointBody::Legacy(frame_start..self.body.end))
    }
}

fn seek_to(reader: &mut BufReader<File>, offset: u64) -> io::Result<()> {
    let position = reader.stream_position()?;
    seek_from(reader, position, offset)
}

fn seek_from(reader: &mut BufReader<File>, position: u64, offset: u64) -> io::Result<()> {
    if let Ok(delta) = i64::try_from(i128::from(offset) - i128::from(position)) {
        reader.seek_relative(delta)
    } else {
        reader.seek(SeekFrom::Start(offset)).map(drop)
    }
}

fn read_source(reader: &mut BufReader<File>, span: &Range<u64>) -> io::Result<String> {
    seek_to(reader, span.start)?;
    let len = span.end - span.start;
    let mut text = String::new();
    (&mut *reader)
        .take(len)
        .read_to_string(&mut text)
        .map_err(invalid_log_text)?;
    if text.len() as u64 != len {
        return Err(invalid_frame());
    }
    Ok(text)
}

fn read_frame(reader: &mut BufReader<File>, through: i64) -> io::Result<Option<Frame>> {
    #[cfg(test)]
    RECORD_READS.set(RECORD_READS.get() + 1);
    let mut header = String::new();
    loop {
        header.clear();
        let offset = reader.stream_position()?;
        if reader.read_line(&mut header).map_err(invalid_log_text)? == 0 {
            return Ok(None);
        }
        let Some(metadata) = header
            .strip_prefix("<!-- squad-event ")
            .and_then(|line| line.strip_suffix(" -->\n"))
        else {
            continue;
        };
        let mut fields = metadata.split_ascii_whitespace();
        let seq = number::<i64>(fields.next())?;
        if seq >= through {
            return Ok(None);
        }
        let id = fields.next().ok_or_else(invalid_frame)?;
        let bytes = number::<u64>(fields.next())?;
        let start = offset + header.len() as u64;
        let end = start.checked_add(bytes).ok_or_else(invalid_frame)?;
        let mut heading = String::new();
        (&mut *reader)
            .take(bytes)
            .read_line(&mut heading)
            .map_err(invalid_log_text)?;
        let trailer = format!("<!-- squad-end {id} -->\n");
        return Ok(Some(Frame {
            offset,
            seq,
            body: start + heading.len() as u64..end,
            heading,
            trailer,
        }));
    }
}

fn index_log(reader: &mut BufReader<File>, through: i64) -> io::Result<(PageIndex, RecentLines)> {
    let mut index = PageIndex::default();
    let mut tail = VecDeque::with_capacity(TOURNAMENT_SCROLLBACK_LINES);
    let mut checkpoints = BTreeMap::<String, Checkpoint>::new();
    while let Some(record) = read_frame(reader, through)? {
        if !is_tournament_record(&record.heading) {
            record.check_trailer(reader)?;
            continue;
        }
        let body = read_source(reader, &record.body)?;
        record.check_trailer(reader)?;
        if record.starts_round() {
            finish_round(&mut index, &mut checkpoints)?;
        }
        if record.is_checkpoint()
            && let Some((key, keep, suffix)) = checkpoint_patch(&body)?
        {
            let checkpoint = checkpoints
                .entry(key.to_owned())
                .or_insert_with(|| Checkpoint {
                    first_frame: record.offset,
                    ..Checkpoint::default()
                });
            let start =
                record.body.start + (suffix.as_ptr() as usize - body.as_ptr() as usize) as u64;
            checkpoint.replace(keep, suffix, start)?;
            checkpoint.frame = record.offset;
            checkpoint.regular_before = index.regular;
            checkpoint.title = record.title().into();
            checkpoint.heading = record.heading_span();
        } else {
            omit_repeated_settled_checkpoint(&mut checkpoints, record.title(), &body);
            record.visit_lines(&body, |line, part| {
                if index.regular.is_multiple_of(TOURNAMENT_SCROLLBACK_LINES) {
                    index.anchors.push(RecordAnchor {
                        frame: record.offset,
                        part,
                    });
                }
                index.regular += 1;
                if tail.len() == TOURNAMENT_SCROLLBACK_LINES {
                    tail.pop_front();
                }
                tail.push_back(line);
                Ok(true)
            })?;
        }
    }
    finish_round(&mut index, &mut checkpoints)?;
    index.total = index.regular + index.checkpoints.last().map_or(0, |view| view.added_after);
    Ok((index, tail))
}

fn finish_round(
    index: &mut PageIndex,
    checkpoints: &mut BTreeMap<String, Checkpoint>,
) -> io::Result<()> {
    let mut settled = std::mem::take(checkpoints).into_iter().collect::<Vec<_>>();
    settled.sort_unstable_by_key(|(_, checkpoint)| checkpoint.frame);
    for (key, mut checkpoint) in settled {
        let added = index.checkpoints.last().map_or(0, |view| view.added_after);
        let mut anchors = Vec::new();
        let mut count: usize = 0;
        index_lines(
            &checkpoint.text,
            std::slice::from_ref(&(0..checkpoint.text.len() as u64)),
            RecordLocation::default(),
            |_, byte| {
                if count.is_multiple_of(TOURNAMENT_SCROLLBACK_LINES) {
                    anchors.push(byte);
                }
                count += 1;
                Ok(true)
            },
        )?;
        checkpoint.spans.ranges.shrink_to_fit();
        let source = CheckpointSource {
            recent: Some(checkpoint.spans),
            key,
            first: checkpoint.first_frame,
            last: checkpoint.frame,
        };
        let start = checkpoint.regular_before + added;
        index.push_checkpoint(CheckpointView {
            rows: start..start + count + 1,
            added_after: added + count + 1,
            heading: checkpoint.heading,
            anchors,
            source,
            bytes: checkpoint.text.len(),
        });
    }
    Ok(())
}

// Older logs have no work ID on settled records. Drop a checkpoint
// only when one attempt matches both the attributed heading and the exact text.
fn omit_repeated_settled_checkpoint(
    checkpoints: &mut BTreeMap<String, Checkpoint>,
    title: &str,
    body: &str,
) {
    let attribution = if let Some((prefix, attempt)) = title.rsplit_once(" · attempt ")
        && attempt.parse::<u32>().is_ok()
        && let Some((label, author)) = prefix.rsplit_once(" · ")
        && (label.starts_with("Round ") || label == "Interrupted submission")
    {
        format!("{author} · attempt {attempt}")
    } else {
        return;
    };
    let Some((fence, remainder)) = body.trim_start_matches('\n').split_once('\n') else {
        return;
    };
    let Some(fence) = markdown_fence(fence) else {
        return;
    };
    let Some((text, _)) = remainder.split_once(&format!("\n{fence}\n")) else {
        return;
    };
    let same_author = |checkpoint: &Checkpoint| {
        checkpoint
            .title
            .strip_prefix("Submission in progress · ")
            .is_some_and(|saved| {
                saved.trim_start_matches('@') == attribution.trim_start_matches('@')
            })
    };
    let mut matching = checkpoints
        .iter()
        .filter(|(_, checkpoint)| same_author(checkpoint));
    if let Some((key, attempt)) = matching.next()
        && matching.next().is_none()
        && attempt.text == text
    {
        let key = key.clone();
        checkpoints.remove(&key);
    }
}

impl Checkpoint {
    fn replace(&mut self, keep: usize, suffix: &str, start: u64) -> io::Result<()> {
        if !self.text.is_char_boundary(keep) {
            return Err(invalid_frame());
        }
        let spans = &mut self.spans;
        if keep < spans.start {
            spans.ranges.clear();
            spans.start = keep;
        } else {
            trim_spans(&mut spans.ranges, self.text.len() - keep)?;
        }
        if !suffix.is_empty() {
            if spans.ranges.len() == CHECKPOINT_SPAN_LIMIT {
                spans.evict_front(1);
            }
            spans.ranges.push_back(start..start + suffix.len() as u64);
        }
        self.text.truncate(keep);
        self.text.push_str(suffix);
        Ok(())
    }
}

fn checkpoint_patch(body: &str) -> io::Result<Option<(&str, usize, &str)>> {
    let Some(metadata) = body.strip_prefix("<!-- squad-checkpoint ") else {
        return Ok(None);
    };
    let (metadata, frame) = metadata.split_once("\n\n").ok_or_else(invalid_frame)?;
    let (key, keep) = parse_patch_metadata(metadata)?;
    let suffix = fenced_fragment(frame).ok_or_else(invalid_frame)?;
    Ok(Some((key, keep, suffix)))
}

fn parse_patch_metadata(metadata: &str) -> io::Result<(&str, usize)> {
    let (key, keep) = metadata
        .trim_end_matches('\n')
        .strip_suffix(" -->")
        .and_then(|metadata| metadata.split_once(" replace-from "))
        .ok_or_else(invalid_frame)?;
    Ok((key, number(Some(keep))?))
}

fn legacy_fragment(body: &str) -> &str {
    let frame = body.strip_prefix('\n').unwrap_or(body);
    fenced_fragment(frame).unwrap_or(frame)
}

fn fenced_fragment(frame: &str) -> Option<&str> {
    let (fence, body) = frame.split_once('\n')?;
    let fence = markdown_fence(fence)?;
    body.strip_suffix(&format!("\n{fence}\n\n"))
}

fn markdown_fence(opening: &str) -> Option<&str> {
    opening
        .strip_suffix("markdown")
        .filter(|fence| fence.starts_with("````") && fence.bytes().all(|byte| byte == b'`'))
}

fn index_lines(
    text: &str,
    spans: &[Range<u64>],
    record: RecordLocation,
    mut emit: impl FnMut(IndexedLine, usize) -> io::Result<bool>,
) -> io::Result<()> {
    let size = spans.iter().try_fold(0u64, |total, span| {
        total.checked_add(span.end.checked_sub(span.start)?)
    });
    if size != Some(text.len() as u64) {
        return Err(invalid_frame());
    }
    let mut spans = spans.iter().peekable();
    let mut span_start = 0;
    let mut byte = 0;
    for line in text.split_terminator('\n') {
        let end = byte + line.len();
        loop {
            let mut segment_end = end.min(byte + SCROLLBACK_SEGMENT_BYTES);
            while !text.is_char_boundary(segment_end) {
                segment_end -= 1;
            }
            let start = byte;
            let mut ranges = Vec::new();
            while byte < segment_end {
                let span = spans.peek().ok_or_else(invalid_frame)?;
                let span_end = span_start + (span.end - span.start) as usize;
                if byte >= span_end {
                    spans.next();
                    span_start = span_end;
                    continue;
                }
                let part_end = span_end.min(segment_end);
                ranges.push(
                    span.start + (byte - span_start) as u64
                        ..span.start + (part_end - span_start) as u64,
                );
                byte = part_end;
            }
            if !emit(
                IndexedLine {
                    record,
                    heading: false,
                    spans: ranges,
                },
                start,
            )? {
                return Ok(());
            }
            if byte == end {
                break;
            }
        }
        byte += 1;
    }
    Ok(())
}

fn is_tournament_record(line: &str) -> bool {
    [
        "## Tournament ·",
        "## Round ",
        "Round ",
        "## Peer ballot ·",
        "## Judge ·",
        "## Interrupted submission ·",
        "## Submission in progress ·",
        "## Champion @",
        "Eliminated @",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn invalid_log_text(error: io::Error) -> io::Error {
    if matches!(
        error.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
    ) {
        invalid_frame()
    } else {
        error
    }
}

fn invalid_frame() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid session log record")
}

fn number<T: std::str::FromStr>(field: Option<&str>) -> io::Result<T> {
    field
        .and_then(|text| text.parse().ok())
        .ok_or_else(invalid_frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        composed::Composed,
        fx::{ColorTier, FeedOrigin, FxQueue, Palette},
        room_adapter::REOPEN_EVENT_PAGE_SIZE,
        session::Session,
    };
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_protocol::*;
    use std::io::{BufWriter, Write};
    use std::time::{Duration, Instant};

    fn record(events: &mut Vec<CommittedEnvelope>, content: EnvelopePayload) {
        let now = std::time::SystemTime::now().into();
        events.push(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id: EventId::new(),
                room_id: MainRoom::Main,
                correlation_id: EventId::new(),
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: now,
            },
            commit: CommitFields {
                seq: Cursor::new(events.len() as i64 + 1).unwrap(),
                accepted_at: now,
                commit_index: 0,
                commit_size: 1,
            },
            content,
        });
    }

    fn write_fixture_record(writer: &mut impl Write, sequence: i64, body: &str) {
        writeln!(
            writer,
            "<!-- squad-event {sequence} fixture {} -->\n{body}<!-- squad-end fixture -->",
            body.len()
        )
        .unwrap();
    }

    // Run alone on Linux so process-wide I/O and RSS counters describe this fixture.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "performance measurement using Linux process counters"]
    fn measure_large_tournament_scrollback() {
        fn counter(path: &str, field: &str) -> u64 {
            std::fs::read_to_string(path)
                .unwrap()
                .lines()
                .find_map(|line| line.strip_prefix(field))
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap()
        }

        fn measure<T>(label: &str, operation: impl FnOnce() -> T) -> T {
            let rss = counter("/proc/self/status", "VmRSS:");
            std::fs::write("/proc/self/clear_refs", "5").unwrap();
            let bytes = counter("/proc/self/io", "rchar:");
            let start = Instant::now();
            let result = operation();
            let elapsed = start.elapsed();
            let bytes = counter("/proc/self/io", "rchar:") - bytes;
            let peak = counter("/proc/self/status", "VmHWM:");
            eprintln!(
                "{label}: {elapsed:?}, {bytes} read bytes, {peak} KiB peak RSS ({rss} KiB before)"
            );
            result
        }

        const PATCHES: i64 = 50_000;
        const LINES: usize = 100_000;
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut writer = BufWriter::new(file.as_file());
        let line = format!("{}\n", "evidence ".repeat(64));
        let mut body = String::from("## Round 1\n");
        body.push_str(&line.repeat(LINES));
        write_fixture_record(&mut writer, 1, &body);
        drop(body);
        for patch in 0..PATCHES {
            let body = format!(
                "## Submission in progress · alpha · attempt 1\n<!-- squad-checkpoint fixture 1 replace-from {patch} -->\n\n````markdown\nx\n````\n\n"
            );
            write_fixture_record(&mut writer, patch + 2, &body);
        }
        write_fixture_record(
            &mut writer,
            PATCHES + 2,
            &format!("## Round 2\n{}", "later\n".repeat(255)),
        );
        writer.flush().unwrap();
        let through = PATCHES + 3;
        let latest = measure("index and open latest", || {
            LogPage::open(file.path(), through, None, None, 80).unwrap()
        });
        let regular = measure("page large record", || {
            LogPage::open(file.path(), through, Some(LINES - 16), Some(&latest), 80).unwrap()
        });
        assert!(
            regular
                .source
                .iter()
                .all(|row| row == line.trim_end_matches('\n'))
        );
        let checkpoint = measure("page patched record", || {
            LogPage::open(file.path(), through, Some(latest.first), Some(&latest), 80).unwrap()
        });
        assert!(checkpoint.source.iter().any(|row| row == &"x".repeat(4096)));
        let retained_spans = latest.index.cached_spans;
        assert!(retained_spans <= CHECKPOINT_SPAN_LIMIT);
        eprintln!("retained patch spans: {retained_spans}");
    }

    #[test]
    fn regular_page_reads_only_anchored_record_segments() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let segment = format!("é{}", "a".repeat(SCROLLBACK_SEGMENT_BYTES - 3));
        let large = format!("## Round 1\n{}\n", segment.repeat(900));
        write_fixture_record(&mut file, 1, &large);
        write_fixture_record(&mut file, 2, "## Judge · fixture\nLater verdict\n");
        let latest = LogPage::open(file.path(), 3, None, None, 80).unwrap();
        assert_eq!(latest.total, 903);

        // Damage the start of the same body, outside the requested page.
        let offset = format!(
            "<!-- squad-event 1 fixture {} -->\n## Round 1\n",
            large.len()
        )
        .len() as u64;
        file.as_file_mut().seek(SeekFrom::Start(offset)).unwrap();
        file.as_file_mut().write_all(&[0xff]).unwrap();

        let page = LogPage::open(file.path(), 3, Some(800), Some(&latest), 80).unwrap();
        assert_eq!(page.source.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert!(page.source.iter().all(|row| row == &segment));
        assert!(page.record_titles.iter().all(|title| &**title == "Round 1"));
    }

    #[test]
    fn checkpoint_replay_recovers_interleaved_replacements_older_than_the_cache() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let frame = |key: &str, keep: usize, fragment: &str| {
            format!(
                "## Submission in progress · {key} · attempt 1\n<!-- squad-checkpoint {key} replace-from {keep} -->\n\n````markdown\n{fragment}\n````\n\n"
            )
        };
        let fragment = "é\n";
        let count = CHECKPOINT_SPAN_LIMIT + 50;
        for n in 0..count {
            write_fixture_record(
                &mut file,
                n as i64 + 1,
                &frame("alpha", n * fragment.len(), fragment),
            );
        }
        write_fixture_record(&mut file, count as i64 + 1, &frame("beta", 0, "other"));
        write_fixture_record(
            &mut file,
            count as i64 + 2,
            &frame("alpha", 2, "\nreplacement\n"),
        );
        let through = count as i64 + 3;
        let latest = LogPage::open(file.path(), through, None, None, 80).unwrap();
        let checkpoint = &latest.index.checkpoints[1];
        let recent = checkpoint.source.recent.as_ref().unwrap();
        assert_eq!(recent.start, 2);
        assert_eq!(recent.ranges.len(), 1);
        assert_eq!(
            latest.source,
            [
                "## Submission in progress · beta · attempt 1",
                "other",
                "## Submission in progress · alpha · attempt 1",
                "é",
                "replacement",
            ]
        );
        let reopened =
            LogPage::open(file.path(), through, Some(latest.total), Some(&latest), 80).unwrap();
        assert_eq!(reopened.source, latest.source);
    }

    #[test]
    fn checkpoint_span_cache_is_bounded_across_rounds() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let mut sequence = 1;
        for round in 1..=CHECKPOINT_SPAN_LIMIT * 2 {
            write_fixture_record(
                &mut file,
                sequence,
                &format!("## Tournament · Round {round} · answering\n"),
            );
            write_fixture_record(
                &mut file,
                sequence + 1,
                &format!(
                    "## Submission in progress · alpha · attempt 1\n<!-- squad-checkpoint work replace-from 0 -->\n\n````markdown\nround {round}\n````\n\n"
                ),
            );
            sequence += 2;
        }
        let latest = LogPage::open(file.path(), sequence, None, None, 80).unwrap();
        assert_eq!(latest.index.checkpoints.len(), CHECKPOINT_SPAN_LIMIT * 2);
        assert_eq!(latest.index.cached_spans, CHECKPOINT_SPAN_LIMIT);
        assert!(latest.index.checkpoints[0].source.recent.is_none());
        let first = LogPage::open(file.path(), sequence, Some(3), Some(&latest), 80).unwrap();
        assert_eq!(
            first.source,
            [
                "## Tournament · Round 1 · answering",
                "## Submission in progress · alpha · attempt 1",
                "round 1",
            ]
        );
    }

    #[test]
    fn backward_page_seeks_past_the_log_prefix() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n").unwrap();
        for round in 1..=4 {
            let body = format!("## Round {round}\n{}", "fixture\n".repeat(255));
            writeln!(
                file,
                "<!-- squad-event {round} fixture {bytes} -->",
                bytes = body.len()
            )
            .unwrap();
            writeln!(file, "{body}<!-- squad-end fixture -->").unwrap();
        }
        let latest = LogPage::open(file.path(), 5, None, None, 80).unwrap();
        assert_eq!(latest.first, 768);
        file.as_file_mut().seek(SeekFrom::Start(0)).unwrap();
        file.as_file_mut().write_all(&[0xff]).unwrap();
        let previous =
            LogPage::open(file.path(), 5, Some(latest.first), Some(&latest), 80).unwrap();
        assert_eq!(previous.first, 512);
        assert_eq!(previous.source.first().unwrap(), "## Round 3");
    }

    #[test]
    fn two_hundred_thousand_records_retain_one_page_and_sparse_anchors() {
        const LOG_PATH: &str = "SQUAD_ARCHIVE_NO_TEMP_TEST_LOG";
        let Some(path) = std::env::var_os(LOG_PATH) else {
            let root = tempfile::tempdir().unwrap();
            let log = root.path().join("log.md");
            let mut writer = BufWriter::new(File::create(&log).unwrap());
            for sequence in 1..=200_000 {
                let record = format!("## Round {sequence}\n");
                write!(
                    writer,
                    "<!-- squad-event {sequence} fixture {} -->\n{record}<!-- squad-end fixture -->\n",
                    record.len()
                ).unwrap();
            }
            writer.flush().unwrap();
            let unavailable = root.path().join("no-temp-directory");
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tournament_scrollback::tests::two_hundred_thousand_records_retain_one_page_and_sparse_anchors",
                    "--nocapture",
                ])
                .env(LOG_PATH, log)
                .env("TMPDIR", &unavailable)
                .env("TMP", &unavailable)
                .env("TEMP", &unavailable)
                .status().unwrap();
            assert!(status.success());
            assert!(!unavailable.exists());
            return;
        };
        assert!(!std::env::temp_dir().is_dir());
        let path = Path::new(&path);
        let page = LogPage::open(path, 200_001, None, None, 80).unwrap();
        assert_eq!(page.total, 200_000);
        assert_eq!(page.source.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.headings.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.record_titles.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.rows.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(
            page.index.anchors.len(),
            200_000usize.div_ceil(TOURNAMENT_SCROLLBACK_LINES)
        );
        let previous = LogPage::open(path, 200_001, Some(page.first), Some(&page), 80).unwrap();
        assert!(Arc::ptr_eq(&page.index, &previous.index));
        assert_eq!(previous.source.last().unwrap(), "## Round 199744");
        assert_eq!(previous.segments_visited, TOURNAMENT_SCROLLBACK_LINES);
    }

    #[test]
    fn mismatched_checkpoint_spans_are_invalid() {
        let error = index_lines(
            "abc",
            std::slice::from_ref(&(0..2)),
            RecordLocation::default(),
            |_, _| Ok(true),
        )
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "Invalid session log record");
    }

    #[test]
    fn damaged_log_text_or_trailer_reports_invalid_session_log_record() {
        let file = tempfile::NamedTempFile::new().unwrap();
        for bytes in [
            &b"<!-- squad-event 1 fixture 11 -->\n## Round 1\n<!-- squad-end different -->\n"[..],
            &b"<!-- squad-event 1 fixture 13 -->\n## Round 1\n\xff\n<!-- squad-end fixture -->\n"[..],
        ] {
            std::fs::write(file.path(), bytes).unwrap();
            let error = LogPage::open(file.path(), 2, None, None, 80).err().unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert_eq!(error.to_string(), "Invalid session log record");
        }
    }

    #[test]
    fn paging_a_checkpoint_truncated_after_its_first_suffix_reports_invalid_record() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let work = WorkId::new();
        let mut first_suffix_end = 0;
        for (sequence, offset, suffix) in [(1, 0, "First suffix"), (2, 12, "Second suffix")] {
            let body = format!(
                "## Submission in progress · alpha · attempt 1\n<!-- squad-checkpoint {work} 1 replace-from {offset} -->\n\n````markdown\n{suffix}\n````\n\n"
            );
            let header = format!("<!-- squad-event {sequence} fixture {} -->\n", body.len());
            if sequence == 1 {
                first_suffix_end =
                    (header.len() + body.find(suffix).unwrap() + suffix.len()) as u64;
            }
            writeln!(file, "{header}{body}<!-- squad-end fixture -->").unwrap();
        }
        let tail = format!("## Round 2\n{}", "Later evidence\n".repeat(255));
        write!(
            file,
            "<!-- squad-event 3 fixture {} -->\n{tail}<!-- squad-end fixture -->\n",
            tail.len()
        )
        .unwrap();

        let latest = LogPage::open(file.path(), 4, None, None, 80).unwrap();
        assert_eq!(latest.first, 2);
        file.as_file().set_len(first_suffix_end).unwrap();
        let mut reader = BufReader::new(File::open(file.path()).unwrap());
        let error = latest
            .index
            .read(&mut reader, 4, 0..latest.first, None, |_| Ok(()))
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "Invalid session log record");

        let error = LogPage::open(file.path(), 4, Some(latest.first), Some(&latest), 80)
            .err()
            .unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "Invalid session log record");
    }

    #[test]
    fn three_part_settled_title_omits_the_redundant_checkpoint() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let work = WorkId::new();
        let checkpoint = format!(
            "## Submission in progress · alpha · attempt 1\n<!-- squad-checkpoint {work} 1 replace-from 0 -->\n\n````markdown\nSame submission\n````\n\n"
        );
        let settled = "## Round 1 · alpha · attempt 1\n\n````markdown\nSame submission\n````\n\n";
        for (index, record) in [checkpoint.as_str(), settled].into_iter().enumerate() {
            write!(
                file,
                "<!-- squad-event {} fixture {} -->\n{record}<!-- squad-end fixture -->\n",
                index + 1,
                record.len()
            )
            .unwrap();
        }

        let page = LogPage::open(file.path(), 3, None, None, 80).unwrap();
        assert!(
            page.source
                .iter()
                .any(|line| line == "## Round 1 · alpha · attempt 1")
        );
        assert_eq!(
            page.source
                .iter()
                .filter(|line| *line == "Same submission")
                .count(),
            1
        );
    }

    #[test]
    fn live_exchange_includes_the_saved_judge_ruling() {
        let contest = ContestId::new();
        let invocation = EventId::new();
        let case = CaseId::new();
        let unique = "The judge preferred the cantilever because inspectors can reach it.";
        let mut events = Vec::new();
        record(
            &mut events,
            EnvelopePayload::CaseOpened(CaseOpened {
                case_id: case,
                judge_invocation_id: invocation,
                work_id: None,
                judge_model: Text::new("fixture/judge").unwrap(),
                material: CaseMaterial::Tournament {
                    material: TournamentCaseMaterial {
                        prompt: "Design a bridge".into(),
                        round: 2,
                        entries: Vec::new(),
                    },
                },
                debate_id: None,
                contest_id: Some(contest),
            }),
        );
        record(
            &mut events,
            EnvelopePayload::CaseRuling(CaseRuling {
                completed: CompletedGeneration {
                    generation: GenerationIdentity {
                        work_id: WorkId::new(),
                        message_id: MessageId::new(),
                        trigger_event_id: invocation,
                        attempt: 1,
                    },
                    model: Text::new("fixture/judge").unwrap(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                },
                case_id: case,
                judge_invocation_id: invocation,
                in_reply_to_event_id: invocation,
                content: Text::new(unique).unwrap(),
            }),
        );
        let cards = crate::widgets::tournament::exchange::cards(
            &events,
            false,
            None,
            &Default::default(),
            None,
        );
        let ruling = &cards[0];
        assert_eq!(ruling.before_body[0].to_string(), "Judge · fixture/judge");
        assert_eq!(ruling.before_body[1].to_string(), unique);
    }

    #[test]
    fn archive_resize_keeps_an_exact_wrapped_row_boundary() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let body = "## Round 1\nabcdefghijklmnopqrstuvwxyz\n";
        write!(
            file,
            "<!-- squad-event 1 fixture {} -->\n{body}<!-- squad-end fixture -->\n",
            body.len()
        )
        .unwrap();
        let mut page = LogPage::open(file.path(), 2, None, None, 12).unwrap();
        page.top = page.line_starts[1] + 1;
        page.reflow(7);
        assert_eq!(page.rows[page.top].to_string(), "│ klmno");
        assert_eq!(page.record_at_top(), Some("Round 1"));
    }

    #[test]
    fn archived_checkpoint_frames_are_visible_in_commit_order() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n\n<!-- squad-log-format: 5 -->").unwrap();
        // Format 5's writer emitted suffixes like these without the work ID or
        // offsets. The first two belong to one work item, the third to another.
        let fragments = ["Prefix [REDACTED]", "sk- restored", "Independent work"];
        for (index, fragment) in fragments.iter().enumerate() {
            let body = format!(
                "## Submission in progress · alpha · attempt 1\n\n````markdown\n{fragment}\n````\n\n"
            );
            write!(
                file,
                "<!-- squad-event {} fixture {} -->\n{body}<!-- squad-end fixture -->\n",
                index + 1,
                body.len()
            )
            .unwrap();
        }
        let page = LogPage::open(file.path(), 4, None, None, 80).unwrap();
        let (records, remainder) = page.source.as_chunks::<2>();
        assert!(remainder.is_empty());
        assert_eq!(records.len(), fragments.len());
        for (index, (record, fragment)) in records.iter().zip(fragments).enumerate() {
            assert_eq!(
                record[0],
                format!(
                    "## Submission in progress [record #{}] · alpha · attempt 1",
                    index + 1
                )
            );
            assert_eq!(record[1], fragment);
        }
    }

    #[test]
    fn paging_replays_interleaved_appends_replacements_and_deletions() {
        use std::io::Write;
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n\n<!-- squad-log-format: 6 -->").unwrap();
        let alpha = WorkId::new();
        let beta = WorkId::new();
        let mut frames = vec!["## Tournament · Round 1 · 2 left · answering\n".to_owned()];
        for (work, nick, attempt, offset, suffix) in [
            (alpha, "alpha", 1, 0, "one [REDACTED]"),
            (beta, "beta", 2, 0, "separate"),
            (alpha, "alpha", 1, 4, "sk- trim"),
            (beta, "beta", 2, 8, " append"),
            (alpha, "alpha", 1, 3, ""),
        ] {
            frames.push(format!(
                "## Submission in progress · {nick} · attempt {attempt}\n<!-- squad-checkpoint {work} {attempt} replace-from {offset} -->\n\n````markdown\n{suffix}\n````\n\n"
            ));
        }
        frames.push(format!("## Round 2\n{}", "later evidence\n".repeat(255)));
        for (index, body) in frames.iter().enumerate() {
            writeln!(
                file,
                "<!-- squad-event {} fixture {} -->\n{body}<!-- squad-end fixture -->",
                index + 1,
                body.len()
            )
            .unwrap();
        }
        let latest = LogPage::open(file.path(), 8, None, None, 56).unwrap();
        let mut page =
            LogPage::open(file.path(), 8, Some(latest.first), Some(&latest), 56).unwrap();
        assert_eq!(
            page.source
                .iter()
                .filter(|line| !line.is_empty() && !line.starts_with("## "))
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["separate append", "one"]
        );
        let body = page.source.iter().position(|line| line == "one").unwrap();
        page.top = page.line_starts[body];
        let title = page.archive_title(56).unwrap();
        assert!(title.starts_with("alpha · attempt 1"), "{title}");
        assert!(crate::text::display_width(&title) <= 56);
    }

    #[tokio::test]
    async fn writer_generated_checkpoints_are_indexed_once_and_page_within_a_round() {
        use serde_json::json;
        use squad_core::{RoomHandle, router::envelope};
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

        let root = tempfile::tempdir().unwrap();
        let mut config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-placeholder".into())]),
        )
        .unwrap();
        let author: MemberNick = "writer".parse().unwrap();
        config.agents = vec![config::AgentConfig {
            nick: author.clone(),
            model: "fixture/model".into(),
            persona: String::new(),
            reasoning_effort: None,
        }];
        config.judge.model = "fixture/model".into();
        let store = squad_store::Store::open(root.path().join("squad.db")).unwrap();
        let contest = ContestId::new();
        let mut events = Vec::new();
        for (round, count) in [(1, 500), (2, 1_000)] {
            events.push((
                Actor::System,
                EnvelopePayload::TournamentState(TournamentState {
                    contest_id: contest,
                    state: TournamentStatus::Answering,
                    state_version: u64::from(round),
                    round,
                    replay: 0,
                    survivors: vec![author.clone(), "reader".parse().unwrap()],
                    eliminated: Vec::new(),
                    terminal_reason: None,
                }),
            ));
            let generation = GenerationIdentity {
                work_id: WorkId::new(),
                message_id: MessageId::new(),
                trigger_event_id: EventId::new(),
                attempt: 1,
            };
            let mut submission = String::new();
            for index in 0..count {
                let delta = Delta {
                    generation: generation.clone(),
                    chunk_index: index,
                    text: (0..4)
                        .map(|line| format!("entry {round}/{index:04}/{line}\n"))
                        .collect(),
                    round: Some(round),
                    contest_id: Some(contest),
                    debate_id: None,
                    case_id: None,
                    step_id: None,
                };
                submission.push_str(&delta.text);
                events.push((
                    Actor::Member(author.clone()),
                    EnvelopePayload::ContestReport(ContestReport {
                        contest_id: contest,
                        step_id: StepId::new(),
                        artifact_event_ids: vec![],
                        skipped_work_ids: vec![],
                        data: json!({"tournamentEntryChunk":delta}),
                    }),
                ));
            }
            if round == 1 {
                events.push((
                    Actor::Member(author.clone()),
                    EnvelopePayload::TournamentEntry(TournamentEntry {
                        generation,
                        contest_id: contest,
                        round,
                        replay: 0,
                        entrant: author.clone(),
                        outcome: DebateTurnOutcome::Completed {
                            content: submission,
                            model: Text::new("fixture/model").unwrap(),
                            finish_reason: FinishReason::Stop,
                            usage: None,
                        },
                    }),
                ));
            }
            events.push((
                Actor::System,
                EnvelopePayload::ContestReport(ContestReport {
                    contest_id: contest,
                    step_id: StepId::new(),
                    artifact_event_ids: vec![],
                    skipped_work_ids: vec![],
                    data: json!({"round": round, "peerBallot": TournamentBallot {
                        voter: "reader".parse().unwrap(),
                        labels: vec![],
                        response: None,
                        failure: Some(format!("fixture ballot {round}")),
                    }}),
                }),
            ));
        }
        let end = events.len() as i64 + 1;
        let request = EventId::new();
        store
            .commit(
                request,
                "me".into(),
                request.to_string(),
                move |tx, group| {
                    for (actor, payload) in events {
                        group.push(tx, envelope(request, actor, vec![Recipient::Me], payload))?;
                    }
                    Ok(group.accepted(request))
                },
            )
            .unwrap();
        store.close();
        let mock = MockServer::start().await;
        Mock::given(path("/api/v1/models"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":[{
                "id":"fixture/model",
                "context_length":100000,
                "top_provider":{"max_completion_tokens":8192},
                "pricing":{"prompt":"0","completion":"0"}
            }]})))
            .mount(&mock)
            .await;
        Mock::given(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "choices":[{"message":{"content":"Ping."}}],
                "usage":{"prompt_tokens":8,"completion_tokens":2,"total_tokens":10,"cost":0.0}
            })))
            .mount(&mock)
            .await;
        let room = RoomHandle::open_with_client(
            config,
            "main",
            OpenMode::OneShot,
            squad_agents::openrouter::OpenRouterClient::new(
                &format!("{}/api/v1/", mock.uri()),
                "fixture-placeholder",
            )
            .unwrap(),
        )
        .await
        .unwrap();
        let log = room.full_log_path();
        let first_round = LogPage::open(&log, 504, None, None, 80).unwrap();
        let latest = LogPage::open(&log, end, None, None, 80).unwrap();
        assert_eq!(
            std::fs::read_to_string(&log)
                .unwrap()
                .matches("<!-- squad-checkpoint ")
                .count(),
            1_500
        );
        assert!(first_round.records_read <= 504);
        assert!(latest.records_read <= end as usize);
        assert!(first_round.segments_visited <= 2_020 + TOURNAMENT_SCROLLBACK_LINES);
        assert!(latest.segments_visited <= 6_040 + TOURNAMENT_SCROLLBACK_LINES);
        assert!(latest.source.iter().any(|line| line == "entry 2/0999/3"));
        let ballot = first_round.total - 1;
        let near_ballot = LogPage::open(&log, end, Some(ballot + 1), Some(&latest), 80).unwrap();
        assert!(near_ballot.segments_visited <= TOURNAMENT_SCROLLBACK_LINES);
        assert!(
            near_ballot
                .source
                .iter()
                .any(|line| line.contains("fixture ballot 1"))
        );
        assert_eq!(
            near_ballot
                .source
                .iter()
                .filter(|line| *line == "entry 1/0499/3")
                .count(),
            1
        );
        let paged_up =
            LogPage::open(&log, end, Some(near_ballot.first), Some(&near_ballot), 80).unwrap();
        assert!(paged_up.segments_visited <= TOURNAMENT_SCROLLBACK_LINES);
        assert!(paged_up.source.iter().any(|line| line == "entry 1/0420/3"));
        assert!(!paged_up.source.iter().any(|line| line == "entry 1/0499/3"));
        room.shutdown().await.unwrap();
    }

    #[test]
    fn backward_page_includes_the_full_saved_judge_ruling() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n").unwrap();
        let ruling = "Only this saved ruling explains why the cantilever was cut.";
        for (seq, body) in [
            (1, format!("## Judge · fixture/judge\n\n    {ruling}\n")),
            (
                2,
                format!("## Round 2\n{}", "later submission\n".repeat(255)),
            ),
        ] {
            write!(
                file,
                "<!-- squad-event {seq} fixture {} -->\n{body}<!-- squad-end fixture -->\n",
                body.len()
            )
            .unwrap();
        }
        let latest = LogPage::open(file.path(), 3, None, None, 80).unwrap();
        assert!(!latest.source.iter().any(|line| line.contains(ruling)));
        let previous =
            LogPage::open(file.path(), 3, Some(latest.first), Some(&latest), 80).unwrap();
        assert_eq!(
            previous
                .source
                .iter()
                .filter(|line| line.contains(ruling))
                .count(),
            1
        );
        assert_eq!(previous.source[0], "## Judge · fixture/judge");
    }

    #[test]
    fn an_incomplete_log_frame_cannot_enable_archive_eviction() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n").unwrap();
        assert!(!log_covers(file.path(), 2).unwrap());
        write!(file, "<!-- squad-event 2 fixture 5 -->\nbody\n<!-- squad-").unwrap();
        assert!(!log_covers(file.path(), 2).unwrap());
        writeln!(file, "end fixture -->").unwrap();
        assert!(log_covers(file.path(), 2).unwrap());
    }

    #[test]
    fn large_saved_bracket_keeps_current_text_and_pages_round_one() {
        let id = ContestId::new();
        let roster = (0..12)
            .map(|member| format!("member{member}").parse::<MemberNick>().unwrap())
            .collect::<Vec<_>>();
        let mut events = Vec::new();
        record(
            &mut events,
            EnvelopePayload::TournamentSetup(TournamentSetup {
                entry_tokens: None,
                jury: TournamentJury::Peers,
                contest_id: id,
                prompt_message_id: MessageId::new(),
                prompt: "Offline saved bracket".into(),
                entrants: roster.clone(),
                judge_model: String::new(),
                total_rounds: 11,
            }),
        );
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "# Squad session log\n").unwrap();
        for round in 1..=11 {
            let remaining = 13 - round as usize;
            record(
                &mut events,
                EnvelopePayload::TournamentState(TournamentState {
                    contest_id: id,
                    state: TournamentStatus::Answering,
                    state_version: u64::from(round),
                    round,
                    replay: 0,
                    survivors: roster[..remaining].to_vec(),
                    eliminated: roster[remaining..].to_vec(),
                    terminal_reason: None,
                }),
            );
            let state = events.last().unwrap();
            writeln!(
                file,
                "<!-- squad-event {} {} 0 -->\n<!-- squad-end {} -->",
                state.commit.seq.get(),
                state.base.id,
                state.base.id
            )
            .unwrap();
            for member in &roster[..remaining] {
                let body = format!(
                    "Round {round} @{member}\n{}\n{}\nRound 3 · cut @lookalike\nTAIL {round}/{member}",
                    "unchanged long offline fixture text\n".repeat(24),
                    "橋".repeat(91)
                );
                record(
                    &mut events,
                    EnvelopePayload::TournamentEntry(TournamentEntry {
                        generation: GenerationIdentity {
                            work_id: WorkId::new(),
                            attempt: 1,
                            message_id: MessageId::new(),
                            trigger_event_id: EventId::new(),
                        },
                        contest_id: id,
                        round,
                        replay: 0,
                        entrant: member.clone(),
                        outcome: DebateTurnOutcome::Completed {
                            content: body.clone(),
                            model: Text::new("fixture/model").unwrap(),
                            finish_reason: FinishReason::Stop,
                            usage: None,
                        },
                    }),
                );
                let event = events.last().unwrap();
                let bytes = format!("{body}\n");
                writeln!(
                    file,
                    "<!-- squad-event {} {} {} -->",
                    event.commit.seq.get(),
                    event.base.id,
                    bytes.len()
                )
                .unwrap();
                writeln!(file, "{bytes}<!-- squad-end {} -->", event.base.id).unwrap();
            }
        }
        file.flush().unwrap();
        let mut archive_boundary = None;
        let second_round_end = events.iter().position(|event| matches!(&event.content, EnvelopePayload::TournamentState(state) if state.round == 3)).unwrap();
        let palette = Palette::new(ColorTier::NoColor);
        for (rounds, history) in [(2, &events[..second_round_end]), (11, &events[..])] {
            let mut saved = tempfile::NamedTempFile::new().unwrap();
            for event in history {
                serde_json::to_writer(&mut saved, event).unwrap();
                writeln!(saved).unwrap();
            }
            let reopen = || {
                let mut replay = Session::default();
                replay.full_log_path = Some(file.path().to_owned());
                let mut cues = FxQueue::new();
                let mut reader =
                    serde_json::Deserializer::from_reader(BufReader::new(saved.reopen().unwrap()))
                        .into_iter::<CommittedEnvelope>();
                loop {
                    let page = reader
                        .by_ref()
                        .take(REOPEN_EVENT_PAGE_SIZE)
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();
                    if page.is_empty() {
                        break;
                    }
                    for event in page {
                        if event.commit.seq == history.last().unwrap().commit.seq {
                            continue;
                        }
                        replay.reduce(
                            FeedItem::Committed(event),
                            FeedOrigin::Replay,
                            Duration::ZERO,
                            &mut cues,
                        );
                        assert!(
                            replay
                                .snapshot
                                .events
                                .iter()
                                .filter(|event| matches!(
                                    event.content,
                                    EnvelopePayload::TournamentEntry(_)
                                ))
                                .count()
                                <= 12
                        );
                    }
                }
                replay
            };
            let area = Rect::new(0, 0, 80, 24);
            let mut buffer = Buffer::empty(area);
            let mut update = Duration::ZERO;
            let mut redraw = Duration::ZERO;
            const SAMPLES: u32 = 30;
            let mut session = reopen();
            for sample in 0..SAMPLES {
                if sample != 0 {
                    session = reopen();
                }
                let mut composed = Composed::default();
                composed.prepare(&session, 80, &palette);
                let mut cues = FxQueue::new();
                let started = Instant::now();
                session.reduce(
                    FeedItem::Committed(history.last().unwrap().clone()),
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut cues,
                );
                composed.prepare(&session, 80, &palette);
                update += started.elapsed();
                let top = composed.transcript.total_rows().saturating_sub(24);
                crate::widgets::transcript::render(
                    &composed.transcript,
                    top,
                    area,
                    &mut buffer,
                    &palette,
                );
                let started = Instant::now();
                for _ in 0..100 {
                    composed.prepare(&session, 80, &palette);
                    crate::widgets::transcript::render(
                        &composed.transcript,
                        top,
                        area,
                        &mut buffer,
                        &palette,
                    );
                }
                redraw += started.elapsed();
            }
            eprintln!(
                "{rounds} rounds: redraw {:?}; committed entry update {:?}",
                redraw / (100 * SAMPLES),
                update / SAMPLES
            );
            let view = &session.tournaments[&id];
            let retained = session
                .snapshot
                .events
                .iter()
                .filter(|event| matches!(event.content, EnvelopePayload::TournamentEntry(_)))
                .count();
            assert_eq!(retained, 13 - view.current_round as usize);
            assert!(
                view.rounds
                    .iter()
                    .filter(|round| round.number < view.current_round)
                    .all(|round| round.entries.is_empty())
            );
            let mut composed = Composed::default();
            composed.prepare(&session, 80, &palette);
            let prepared = composed.prepared_tournament_cards;
            for _ in 0..100 {
                composed.prepare(&session, 80, &palette);
            }
            assert_eq!(composed.prepared_tournament_cards, prepared);
            archive_boundary = session.archived_tournament_through;
        }
        let before = archive_boundary.unwrap().get();
        let mut page = LogPage::open(file.path(), before, None, None, 80).unwrap();
        assert!(page.first > 0);
        while page.first > 0 {
            assert!(page.source.len() <= TOURNAMENT_SCROLLBACK_LINES);
            page = LogPage::open(file.path(), before, Some(page.first), Some(&page), 80).unwrap();
        }
        assert!(page.source.iter().any(|line| line == "Round 1 @member0"));
        assert!(page.source.iter().any(|line| line == "TAIL 1/member0"));
        assert!(page.source.iter().any(|line| line == &"橋".repeat(91)));
        assert!(
            page.rows
                .iter()
                .any(|line| line.to_string().starts_with("│ ")
                    && line.to_string().contains("Round 3 · cut @lookalike"))
        );
        assert!(
            page.rows
                .iter()
                .all(|line| line.to_string().starts_with("│ "))
        );
    }
}
