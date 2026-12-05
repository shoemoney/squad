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
    path::Path,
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
    record_titles: Vec<std::sync::Arc<str>>,
    pub(crate) line_starts: Vec<usize>,
    pub(crate) rows: Vec<Line<'static>>,
    width: Option<u16>,
    through: i64,
    offsets: std::sync::Arc<Vec<(usize, u64)>>,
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
        let mut lines = VecDeque::new();
        let previous = previous.filter(|page| page.through == through && prior_end.is_some());
        let known_total = previous.map(|page| page.total);
        let mut offsets = Vec::new();
        let mut total = 0;
        if let (Some(page), Some(end)) = (previous, prior_end) {
            let first = end.saturating_sub(TOURNAMENT_SCROLLBACK_LINES);
            let count = page.offsets.partition_point(|&(line, _)| line <= first);
            if let Some(&(line, offset)) = page.offsets.get(count.saturating_sub(1)) {
                reader.seek(SeekFrom::Start(offset))?;
                total = line;
            }
        }
        let mut checkpoints = BTreeMap::new();
        let mut header = String::new();
        'frames: loop {
            let offset = reader.stream_position()?;
            if reader.read_line(&mut header)? == 0 {
                break;
            }
            if let Some(frame) = header
                .strip_prefix("<!-- squad-event ")
                .and_then(|line| line.strip_suffix(" -->\n"))
            {
                let mut fields = frame.split_ascii_whitespace();
                let seq = number::<i64>(fields.next())?;
                if seq >= through {
                    break;
                }
                let id = fields.next().ok_or_else(invalid_frame)?;
                let bytes = number::<u64>(fields.next())?;
                let mut record = (&mut reader).take(bytes);
                let mut heading = String::new();
                record.read_line(&mut heading)?;
                let title: std::sync::Arc<str> = heading.trim().trim_start_matches("## ").into();
                let checkpoint = heading.starts_with("## Submission in progress ·");
                if heading.starts_with("## Tournament · Round ")
                    && heading.trim_end().ends_with(" · answering")
                {
                    checkpoints.clear();
                }
                let mut evidence = String::new();
                if is_tournament_record(&heading) {
                    if checkpoints.is_empty() && previous.is_none() {
                        offsets.push((total, offset));
                    }
                    record.read_to_string(&mut evidence)?;
                } else {
                    let remaining = i64::try_from(record.limit()).map_err(|_| invalid_frame())?;
                    record.get_mut().seek_relative(remaining)?;
                    record.set_limit(0);
                    heading.clear();
                }
                let displayed = if checkpoint {
                    apply_checkpoint(&mut checkpoints, &title, &evidence)?
                } else {
                    &evidence
                };
                for (index, line) in heading
                    .lines()
                    .chain(displayed.split_terminator('\n'))
                    .enumerate()
                {
                    let mut heading = index == 0 && line.starts_with("## ");
                    let mut rest = line;
                    loop {
                        if prior_end.is_some_and(|end| total == end) && known_total.is_some() {
                            break 'frames;
                        }
                        let mut split = rest.len().min(SCROLLBACK_SEGMENT_BYTES);
                        while !rest.is_char_boundary(split) {
                            split -= 1;
                        }
                        let (segment, next) = rest.split_at(split);
                        if prior_end.is_none_or(|end| total < end) {
                            if lines.len() == TOURNAMENT_SCROLLBACK_LINES {
                                lines.pop_front();
                            }
                            lines.push_back((segment.to_owned(), heading, title.clone()));
                        }
                        total += 1;
                        heading = false;
                        if next.is_empty() {
                            break;
                        }
                        rest = next;
                    }
                }
                if record.limit() != 0 {
                    return Err(invalid_frame());
                }
                let mut trailer = String::new();
                reader.read_line(&mut trailer)?;
                if trailer != format!("<!-- squad-end {id} -->\n") {
                    return Err(invalid_frame());
                }
            }
            header.clear();
        }
        let end = prior_end.unwrap_or(total).min(total);
        let mut source = Vec::with_capacity(lines.len());
        let mut headings = Vec::with_capacity(lines.len());
        let mut record_titles = Vec::with_capacity(lines.len());
        for (line, heading, title) in lines {
            source.push(line);
            headings.push(heading);
            record_titles.push(title);
        }
        let mut page = Self {
            first: end.saturating_sub(source.len()),
            end,
            total: known_total.unwrap_or(total),
            top: 0,
            source,
            headings,
            record_titles,
            rows: Vec::new(),
            line_starts: Vec::new(),
            width: None,
            through,
            offsets: previous
                .map_or_else(|| std::sync::Arc::new(offsets), |page| page.offsets.clone()),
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

/// Replay each attempt independently. Indexed pages restart at the preceding
/// round boundary so a seek cannot skip an earlier patch for an active attempt.
fn apply_checkpoint<'a>(
    checkpoints: &'a mut BTreeMap<String, String>,
    title: &str,
    evidence: &str,
) -> io::Result<&'a str> {
    let (key, offset, framed) =
        if let Some(metadata) = evidence.strip_prefix("<!-- squad-checkpoint ") {
            let (metadata, framed) = metadata.split_once(" -->\n\n").ok_or_else(invalid_frame)?;
            let (key, offset) = metadata
                .split_once(" replace-from ")
                .ok_or_else(invalid_frame)?;
            let offset = offset.parse::<usize>().map_err(|_| invalid_frame())?;
            (key, Some(offset), framed)
        } else {
            (title, None, evidence.strip_prefix('\n').unwrap_or(evidence))
        };
    let suffix = if let Some((fence, body)) = framed.split_once('\n')
        && let Some(fence) = fence.strip_suffix("markdown")
        && fence.starts_with("````")
    {
        body.strip_suffix(&format!("\n{fence}\n\n"))
            .ok_or_else(invalid_frame)?
    } else if offset.is_none() {
        framed
    } else {
        return Err(invalid_frame());
    };
    let text = checkpoints.entry(key.into()).or_default();
    if let Some(offset) = offset {
        if !text.is_char_boundary(offset) {
            return Err(invalid_frame());
        }
        text.truncate(offset);
    }
    text.push_str(suffix);
    Ok(text)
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
        for (seq, body) in [
            (
                1,
                "## Submission in progress · alpha · attempt 1\n\nFirst checkpoint\n",
            ),
            (
                2,
                "## Submission in progress · alpha · attempt 1\n\nSecond checkpoint\n",
            ),
        ] {
            write!(
                file,
                "<!-- squad-event {seq} fixture {} -->\n{body}<!-- squad-end fixture -->\n",
                body.len()
            )
            .unwrap();
        }
        let page = LogPage::open(file.path(), 3, None, None, 80).unwrap();
        assert_eq!(
            page.source
                .iter()
                .filter(|line| line.ends_with("checkpoint"))
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["First checkpoint", "First checkpoint", "Second checkpoint"]
        );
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
            [
                "one [REDACTED]",
                "separate",
                "one sk- trim",
                "separate append",
                "one"
            ]
        );
        let body = page
            .source
            .iter()
            .position(|line| line == "one sk- trim")
            .unwrap();
        page.top = page.line_starts[body];
        let title = page.archive_title(56).unwrap();
        assert!(title.starts_with("alpha · attempt 1"), "{title}");
        assert!(crate::text::display_width(&title) <= 56);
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
