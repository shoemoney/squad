//! The live view keeps the current round; earlier text is paged from the session log.
use crate::markdown::wrap_lines;
use ratatui::text::{Line, Span};
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead, BufReader, Read},
    path::Path,
};

pub(crate) const TOURNAMENT_SCROLLBACK_LINES: usize = 256;

pub(crate) struct LogPage {
    pub(crate) first: usize,
    pub(crate) end: usize,
    pub(crate) total: usize,
    pub(crate) top: usize,
    source: Vec<String>,
    pub(crate) line_starts: Vec<usize>,
    pub(crate) rows: Vec<Line<'static>>,
}

impl LogPage {
    pub(crate) fn open(
        path: &Path,
        through: i64,
        prior_end: Option<usize>,
        width: u16,
    ) -> io::Result<Self> {
        let mut reader = BufReader::new(File::open(path)?);
        let mut lines = VecDeque::new();
        let mut total = 0;
        let mut header = String::new();
        while reader.read_line(&mut header)? != 0 {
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
                let mut line = String::new();
                while record.read_line(&mut line)? != 0 {
                    if prior_end.is_none_or(|end| total < end) {
                        if lines.len() == TOURNAMENT_SCROLLBACK_LINES {
                            lines.pop_front();
                        }
                        if line.ends_with('\n') {
                            line.pop();
                        }
                        lines.push_back(std::mem::take(&mut line));
                    } else {
                        line.clear();
                    }
                    total += 1;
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
        let mut page = Self {
            first: end.saturating_sub(lines.len()),
            end,
            total,
            top: 0,
            source: lines.into(),
            rows: Vec::new(),
            line_starts: Vec::new(),
        };
        page.reflow(width);
        Ok(page)
    }

    pub(crate) fn reflow(&mut self, width: u16) {
        self.rows.clear();
        self.line_starts.clear();
        for text in &self.source {
            self.line_starts.push(self.rows.len());
            for mut row in wrap_lines(
                &[Line::raw(text.clone())],
                usize::from(width.saturating_sub(5)).max(1),
            ) {
                row.spans.insert(0, Span::raw("│ "));
                self.rows.push(row);
            }
        }
        self.top = self.top.min(self.rows.len().saturating_sub(1));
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
        fx::{ColorTier, Palette},
        session::{RoomSnapshot, Session},
    };
    use squad_protocol::*;
    use std::io::Write;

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
        let mut session = Session::default();
        session.full_log_path = Some(file.path().to_owned());
        let second_round_end = events.iter().position(|event| matches!(&event.content, EnvelopePayload::TournamentState(state) if state.round == 3)).unwrap();
        let palette = Palette::new(ColorTier::NoColor);
        for history in [&events[..second_round_end], &events[..]] {
            session.restore(RoomSnapshot {
                events: history.to_vec(),
                ..Default::default()
            });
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
        }
        let before = session.archived_tournament_through.unwrap().get();
        let mut page = LogPage::open(file.path(), before, None, 80).unwrap();
        assert!(page.first > 0);
        while page.first > 0 {
            assert!(page.source.len() <= TOURNAMENT_SCROLLBACK_LINES);
            page = LogPage::open(file.path(), before, Some(page.first), 80).unwrap();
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
