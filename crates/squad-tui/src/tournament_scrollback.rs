//! The live view keeps the current round; earlier text is paged from the session log.
use crate::markdown::wrap_chrome_lines;
use ratatui::{
    style::Stylize,
    text::{Line, Span},
};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
    sync::Arc,
};

pub(crate) const TOURNAMENT_SCROLLBACK_LINES: usize = 256;
const SCROLLBACK_SEGMENT_BYTES: usize = 4096;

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
}

impl LogPage {
    pub(crate) fn open(
        path: &Path,
        through: i64,
        prior_end: Option<usize>,
        previous: Option<&Self>,
        width: u16,
    ) -> io::Result<Self> {
        let mut reader = BufReader::new(File::open(path)?);
        let previous = previous.filter(|page| page.through == through && prior_end.is_some());
        let index = if let Some(page) = previous {
            Arc::clone(&page.index)
        } else {
            Arc::new(index_log(&mut reader, through)?)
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
        index.read(first..end, |line| {
            if title_key != Some(line.record) {
                reader.seek(SeekFrom::Start(line.record.offset))?;
                let mut heading = String::new();
                reader.read_line(&mut heading)?;
                title = line.record.title(heading.trim().trim_start_matches("## "));
                title_key = Some(line.record);
                position = reader.stream_position()?;
            }
            let mut bytes = Vec::new();
            for span in &line.spans {
                if position != span.start {
                    reader.seek(SeekFrom::Start(span.start))?;
                }
                let start = bytes.len();
                bytes.resize(start + (span.end - span.start) as usize, 0);
                reader.read_exact(&mut bytes[start..])?;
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
        })?;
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

// Both the segment byte ranges and sparse page anchors live in unnamed
// temporary files. The archive retains one rendered page and no historic text.
struct PageIndex {
    segments: File,
    anchors: File,
    total: usize,
}

impl PageIndex {
    fn read(
        &self,
        range: Range<usize>,
        mut visit: impl FnMut(IndexedLine) -> io::Result<()>,
    ) -> io::Result<()> {
        if range.is_empty() {
            return Ok(());
        }
        let page = range.start / TOURNAMENT_SCROLLBACK_LINES;
        let mut anchors = &self.anchors;
        anchors.seek(SeekFrom::Start(page as u64 * 8))?;
        let mut bytes = [0; 8];
        anchors.read_exact(&mut bytes)?;
        let mut index = BufReader::new(&self.segments);
        index.seek(SeekFrom::Start(u64::from_le_bytes(bytes)))?;
        let start = page * TOURNAMENT_SCROLLBACK_LINES;
        let mut json = Vec::new();
        for row in start..range.end {
            json.clear();
            index.read_until(b'\n', &mut json)?;
            if row >= range.start {
                visit(serde_json::from_slice(&json).map_err(|_| invalid_frame())?)?;
            }
        }
        Ok(())
    }
}

struct IndexWriter {
    segments: BufWriter<File>,
    anchors: BufWriter<File>,
    total: usize,
    offset: u64,
}

impl IndexWriter {
    fn push(&mut self, line: IndexedLine) -> io::Result<()> {
        if self.total.is_multiple_of(TOURNAMENT_SCROLLBACK_LINES) {
            self.anchors.write_all(&self.offset.to_le_bytes())?;
        }
        let json = serde_json::to_vec(&line).map_err(io::Error::other)?;
        self.segments.write_all(&json)?;
        self.segments.write_all(b"\n")?;
        self.offset += json.len() as u64 + 1;
        self.total += 1;
        Ok(())
    }

    fn finish(self) -> io::Result<PageIndex> {
        Ok(PageIndex {
            segments: self
                .segments
                .into_inner()
                .map_err(io::IntoInnerError::into_error)?,
            anchors: self
                .anchors
                .into_inner()
                .map_err(io::IntoInnerError::into_error)?,
            total: self.total,
        })
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

#[derive(serde::Serialize, serde::Deserialize)]
struct IndexedLine {
    record: RecordLocation,
    heading: bool,
    spans: Vec<Range<u64>>,
}

#[derive(Default)]
struct Checkpoint {
    frame: u64,
    title: Arc<str>,
    heading: Range<u64>,
    text: String,
    spans: Vec<Range<u64>>,
}

struct LogRecord {
    frame: u64,
    seq: i64,
    heading: String,
    heading_span: Range<u64>,
    body: String,
    body_start: u64,
}

impl LogRecord {
    fn title(&self) -> &str {
        self.heading.trim().trim_start_matches("## ")
    }

    fn is_checkpoint(&self) -> bool {
        self.heading.starts_with("## Submission in progress ·")
    }

    fn starts_round(&self) -> bool {
        self.heading.starts_with("## Tournament · Round ")
            && self.heading.trim_end().ends_with(" · answering")
    }
}

fn read_record(reader: &mut BufReader<File>, through: i64) -> io::Result<Option<LogRecord>> {
    let mut header = String::new();
    loop {
        header.clear();
        let frame = reader.stream_position()?;
        if reader.read_line(&mut header)? == 0 {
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
        let start = reader.stream_position()?;
        let mut payload = (&mut *reader).take(bytes);
        let mut heading = String::new();
        payload.read_line(&mut heading)?;
        let tournament = is_tournament_record(&heading);
        let mut body = String::new();
        if tournament {
            payload.read_to_string(&mut body)?;
        } else {
            let remaining = i64::try_from(payload.limit()).map_err(|_| invalid_frame())?;
            payload.get_mut().seek_relative(remaining)?;
            payload.set_limit(0);
        }
        if payload.limit() != 0 {
            return Err(invalid_frame());
        }
        let mut trailer = String::new();
        reader.read_line(&mut trailer)?;
        if trailer != format!("<!-- squad-end {id} -->\n") {
            return Err(invalid_frame());
        }
        if tournament {
            return Ok(Some(LogRecord {
                frame,
                seq,
                body_start: start + heading.len() as u64,
                heading_span: start..start + heading.trim_end_matches(['\r', '\n']).len() as u64,
                heading,
                body,
            }));
        }
    }
}

fn index_log(reader: &mut BufReader<File>, through: i64) -> io::Result<PageIndex> {
    let mut index = IndexWriter {
        segments: BufWriter::new(tempfile::tempfile()?),
        anchors: BufWriter::new(tempfile::tempfile()?),
        total: 0,
        offset: 0,
    };
    let mut resolved = BTreeMap::new();
    let mut round_end = None;
    while let Some(record) = read_record(reader, through)? {
        if round_end.is_some_and(|end| record.frame >= end) {
            resolved.clear();
            round_end = None;
        }
        if record.is_checkpoint() && checkpoint_patch(&record.body)?.is_some() {
            if round_end.is_none() {
                let (end, checkpoints) = resolve_checkpoints(reader, through, &record)?;
                round_end = Some(end);
                resolved = checkpoints;
            }
            if let Some(checkpoint) = resolved.remove(&record.frame) {
                let location = RecordLocation {
                    offset: checkpoint.heading.start,
                    sequence: None,
                };
                index.push(IndexedLine {
                    record: location,
                    heading: true,
                    spans: vec![checkpoint.heading],
                })?;
                index_lines(&checkpoint.text, &checkpoint.spans, location, |line| {
                    index.push(line)
                })?;
            }
        } else {
            let body = if record.is_checkpoint() {
                legacy_fragment(&record.body)
            } else {
                &record.body
            };
            let location = RecordLocation {
                offset: record.heading_span.start,
                sequence: record.is_checkpoint().then_some(record.seq),
            };
            let heading = record.heading.trim_end_matches(['\r', '\n']);
            index_lines(
                heading,
                std::slice::from_ref(&record.heading_span),
                location,
                |mut line| {
                    line.heading = heading.starts_with("## ")
                        && line
                            .spans
                            .first()
                            .is_some_and(|span| span.start == location.offset);
                    index.push(line)
                },
            )?;
            let start =
                record.body_start + (body.as_ptr() as usize - record.body.as_ptr() as usize) as u64;
            let span = start..start + body.len() as u64;
            index_lines(body, std::slice::from_ref(&span), location, |line| {
                index.push(line)
            })?;
        }
    }
    index.finish()
}

// On the first patch, resolve attempts through the end of this round. Then
// seek back once and emit each surviving attempt at its last patch in commit order.
fn resolve_checkpoints(
    reader: &mut BufReader<File>,
    through: i64,
    first: &LogRecord,
) -> io::Result<(u64, BTreeMap<u64, Checkpoint>)> {
    let resume = reader.stream_position()?;
    let mut checkpoints = BTreeMap::<String, Checkpoint>::new();
    let mut current = Some(first);
    let mut next;
    let end = loop {
        let Some(record) = current else {
            break reader.stream_position()?;
        };
        if record.starts_round() {
            break record.frame;
        }
        if record.is_checkpoint()
            && let Some((key, keep, suffix)) = checkpoint_patch(&record.body)?
        {
            let checkpoint = checkpoints.entry(key.to_owned()).or_default();
            let start = record.body_start
                + (suffix.as_ptr() as usize - record.body.as_ptr() as usize) as u64;
            checkpoint.replace(keep, suffix, start)?;
            checkpoint.frame = record.frame;
            checkpoint.title = record.title().into();
            checkpoint.heading = record.heading_span.clone();
        } else {
            omit_repeated_settled_checkpoint(&mut checkpoints, record.title(), &record.body);
        }
        next = read_record(reader, through)?;
        current = next.as_ref();
    };
    reader.seek(SeekFrom::Start(resume))?;
    Ok((
        end,
        checkpoints
            .into_values()
            .map(|checkpoint| (checkpoint.frame, checkpoint))
            .collect(),
    ))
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
        let mut remove = self.text.len() - keep;
        while remove > 0 {
            let span = self.spans.last_mut().ok_or_else(invalid_frame)?;
            let len = (span.end - span.start) as usize;
            if remove < len {
                span.end -= remove as u64;
                break;
            }
            remove -= len;
            self.spans.pop();
        }
        self.text.truncate(keep);
        self.text.push_str(suffix);
        if !suffix.is_empty() {
            self.spans.push(start..start + suffix.len() as u64);
        }
        Ok(())
    }
}

fn checkpoint_patch(body: &str) -> io::Result<Option<(&str, usize, &str)>> {
    let Some(metadata) = body.strip_prefix("<!-- squad-checkpoint ") else {
        return Ok(None);
    };
    let (metadata, frame) = metadata.split_once(" -->\n\n").ok_or_else(invalid_frame)?;
    let (key, keep) = metadata
        .split_once(" replace-from ")
        .ok_or_else(invalid_frame)?;
    let keep = number(Some(keep))?;
    let suffix = fenced_fragment(frame).ok_or_else(invalid_frame)?;
    Ok(Some((key, keep, suffix)))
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
    mut emit: impl FnMut(IndexedLine) -> io::Result<()>,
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
            emit(IndexedLine {
                record,
                heading: false,
                spans: ranges,
            })?;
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
    use std::io::Write;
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
    fn fifty_thousand_records_retain_one_page_and_sparse_disk_anchors() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut writer = BufWriter::new(file.as_file());
        for sequence in 1..=50_000 {
            let record = format!("## Round {sequence}\n");
            write!(
                writer,
                "<!-- squad-event {sequence} fixture {} -->\n{record}<!-- squad-end fixture -->\n",
                record.len()
            )
            .unwrap();
        }
        writer.flush().unwrap();

        let page = LogPage::open(file.path(), 50_001, None, None, 80).unwrap();
        assert_eq!(page.total, 50_000);
        assert_eq!(page.source.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.headings.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.record_titles.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(page.rows.len(), TOURNAMENT_SCROLLBACK_LINES);
        assert_eq!(
            page.index.anchors.metadata().unwrap().len(),
            8 * 50_000usize.div_ceil(TOURNAMENT_SCROLLBACK_LINES) as u64
        );
        let previous =
            LogPage::open(file.path(), 50_001, Some(page.first), Some(&page), 80).unwrap();
        assert!(Arc::ptr_eq(&page.index, &previous.index));
        assert_eq!(previous.source.last().unwrap(), "## Round 49744");
        assert_eq!(previous.segments_visited, TOURNAMENT_SCROLLBACK_LINES);
    }

    #[test]
    fn mismatched_checkpoint_spans_are_invalid() {
        let checkpoint = Checkpoint {
            text: "abc".into(),
            spans: std::iter::once(0..2).collect(),
            ..Checkpoint::default()
        };
        let error = index_lines(
            &checkpoint.text,
            &checkpoint.spans,
            RecordLocation::default(),
            |_| Ok(()),
        )
        .unwrap_err();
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
