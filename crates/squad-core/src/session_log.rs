//! Append-only human transcript projected from the room's committed events.
use crate::export::tournament::{
    checkpoint_evidence, embedded_ballot_evidence, evidence, interrupted_attempt,
    interrupted_evidence,
};
use squad_protocol::{EnvelopePayload, SquadConfig, WorkId, config::OpenRouterApiKey};
use squad_store::{Result, Store, StoreError};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Seek, SeekFrom, Write},
    path::Path,
    sync::LazyLock,
};

const TITLE: &str = "# Squad session log\n\n<!-- squad-log-format: 6 -->\n";
const FORMAT_LINE: &str = "<!-- squad-log-format: 6 -->\n";
const FRAME: &str = "<!-- squad-event ";
const PAGE_SIZE: i64 = 256;

fn log_error(_: std::io::Error) -> StoreError {
    StoreError::Domain(
        squad_protocol::ErrorCode::DATA_DIR_NOT_WRITABLE,
        "Could not write the session log (log.md).",
    )
}

pub(crate) fn install(store: &Store, config: &SquadConfig) -> Result<()> {
    let mut writer = Log::open(&config.data_dir.join("log.md")).map_err(log_error)?;
    let secret = config.openrouter_api_key.clone();
    let mut observed_changes = None;
    store.observe(move |db| {
        let changes = db.total_changes();
        if observed_changes != Some(changes) {
            writer.catch_up(db, &secret)?;
            observed_changes = Some(changes);
        }
        Ok(())
    })
}

#[derive(Default)]
struct Checkpoint {
    body: String,
    clean_tail: String,
    stable_body_bytes: usize,
    stable_clean_bytes: usize,
}

impl Checkpoint {
    fn append(
        &mut self,
        text: &str,
        secret: &OpenRouterApiKey,
        single_line_key: bool,
    ) -> Option<(usize, String)> {
        self.body.push_str(text);
        let raw_tail = &self.body[self.stable_body_bytes..];
        let clean = secret.redact_checkpoint(&plain(raw_tail));

        // Incomplete credentials may replace an earlier part of this tail.
        let common = clean
            .char_indices()
            .zip(self.clean_tail.chars())
            .take_while(|((_, new), old)| new == old)
            .map(|((offset, ch), _)| offset + ch.len_utf8())
            .last()
            .unwrap_or(0);
        let change = (common != self.clean_tail.len() || common < clean.len())
            .then(|| (self.stable_clean_bytes + common, clean[common..].to_owned()));

        // The sanitizers cannot revise a complete line unless a control
        // sequence, a multiline key, or a PEM block can span this boundary.
        // Leave such text in the tail for the full sanitizer on every append.
        // CRLF, closed escapes, and PEM markers can therefore keep this path
        // quadratic. Advancing across them needs a sanitizer-aware boundary.
        let mut frozen_clean = 0;
        if single_line_key && let Some(end) = raw_tail.rfind('\n') {
            let complete = &raw_tail[..=end];
            if !complete.contains("-----BEGIN ")
                && !complete.chars().any(|ch| {
                    (ch.is_control() && ch != '\n' && ch != '\t')
                        || crate::export::is_bidi_control(ch)
                })
            {
                let lines = complete.bytes().filter(|&b| b == b'\n').count();
                if let Some((newline, _)) = clean.match_indices('\n').nth(lines - 1) {
                    frozen_clean = newline + 1;
                    self.stable_body_bytes += complete.len();
                    self.stable_clean_bytes += frozen_clean;
                }
            }
        }
        self.clean_tail = clean;
        drop(self.clean_tail.drain(..frozen_clean));
        change
    }
}

struct Log {
    file: File,
    cursor: i64,
    active_checkpoints: BTreeMap<(WorkId, u32), Checkpoint>,
    reopened_at: i64,
}
impl Log {
    fn open(path: &Path) -> std::io::Result<Self> {
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).read(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
            if path.symlink_metadata().is_ok_and(|meta| !meta.is_file()) {
                return Err(std::io::Error::other("Session log is not a regular file"));
            }
        }
        let mut file = options.open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        let mut cursor = 0;
        let mut end = 0;
        let size = file.metadata()?.len();
        let mut input = BufReader::new(&file);
        let mut title = String::new();
        input.read_line(&mut title)?;
        if !TITLE.starts_with(&title) {
            return Err(std::io::Error::other("Unrecognized session log"));
        }
        if title == "# Squad session log\n" {
            let mut blank = String::new();
            input.read_line(&mut blank)?;
            if blank == "\n" {
                let mut format = String::new();
                input.read_line(&mut format)?;
                if format == FORMAT_LINE {
                    end = input.stream_position()?;
                } else if !matches!(
                    format.as_str(),
                    "<!-- squad-log-format: 2 -->\n"
                        | "<!-- squad-log-format: 3 -->\n"
                        | "<!-- squad-log-format: 4 -->\n"
                        | "<!-- squad-log-format: 5 -->\n"
                ) && format.starts_with("<!-- squad-log-format:")
                    && format.ends_with('\n')
                {
                    return Err(std::io::Error::other("Unrecognized session log format"));
                }
                // Older logs lack safe live checkpoints. Replay saved events once.
            }
        }
        if end > 0 {
            let mut line = String::new();
            loop {
                line.clear();
                if input.read_line(&mut line)? == 0 {
                    break;
                }
                let Some(header) = line
                    .strip_prefix(FRAME)
                    .and_then(|line| line.strip_suffix(" -->\n"))
                else {
                    if !line.ends_with('\n') {
                        break;
                    }
                    return Err(std::io::Error::other("Unrecognized session log record"));
                };
                let mut fields = header.split_ascii_whitespace();
                let Some(seq) = fields.next().and_then(|field| field.parse::<i64>().ok()) else {
                    break;
                };
                let Some(id) = fields
                    .next()
                    .and_then(|field| field.parse::<squad_protocol::EventId>().ok())
                else {
                    break;
                };
                let Some(length) = fields.next().and_then(|field| field.parse::<u64>().ok()) else {
                    break;
                };
                let Some(next) = input.stream_position()?.checked_add(length) else {
                    break;
                };
                if seq <= cursor || next > size || fields.next().is_some() {
                    break;
                }
                input.seek(SeekFrom::Start(next))?;
                let mut trailer = String::new();
                input.read_line(&mut trailer)?;
                if trailer != format!("<!-- squad-end {id} -->\n") {
                    break;
                }
                cursor = seq;
                end = input.stream_position()?;
            }
        }
        drop(input);
        file.set_len(end)?;
        file.seek(SeekFrom::Start(end))?;
        if end == 0 {
            file.write_all(TITLE.as_bytes())?;
            file.sync_data()?;
        }
        Ok(Self {
            file,
            cursor,
            active_checkpoints: BTreeMap::new(),
            reopened_at: cursor,
        })
    }

    fn catch_up(&mut self, db: &rusqlite::Connection, secret: &OpenRouterApiKey) -> Result<()> {
        // A valid header cannot contain a newline. Invalid saved values still
        // use the complete checkpoint sanitizer.
        let single_line_key = secret.authorization_header().is_ok();
        loop {
            let mut query =
                db.prepare_cached("SELECT seq FROM events WHERE seq>? ORDER BY seq LIMIT ?")?;
            let sequences = query
                .query_map((self.cursor, PAGE_SIZE), |row| row.get::<_, i64>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if sequences.is_empty() {
                return Ok(());
            }
            for seq in sequences {
                let event = squad_store::events::at(db, seq)?;
                let mut record = String::new();
                let mut checkpoint = None;
                if let EnvelopePayload::ContestReport(report) = &event.content
                    && let Some(chunk) = report.entry_checkpoint()
                {
                    let key = (chunk.generation.work_id, chunk.generation.attempt);
                    let mut entry = match self.active_checkpoints.remove(&key) {
                        Some(entry) => entry,
                        None if self.reopened_at > 0 || chunk.chunk_index > 1 => {
                            let mut entry = Checkpoint::default();
                            let body = checkpoint_body(db, seq, key.0, key.1)?;
                            let _ = entry.append(&body, secret, single_line_key);
                            entry
                        }
                        None => Checkpoint::default(),
                    };
                    if let Some((start, replacement)) =
                        entry.append(&chunk.text, secret, single_line_key)
                    {
                        let mut evidence = checkpoint_evidence(
                            &event.base.sender.to_string(),
                            chunk.generation.attempt,
                            &replacement,
                        );
                        if let Some(heading_end) = evidence.find('\n') {
                            evidence.insert_str(
                                heading_end + 1,
                                &format!(
                                    "<!-- squad-checkpoint {} {} replace-from {} -->\n",
                                    key.0, key.1, start
                                ),
                            );
                        }
                        record.push_str(&evidence);
                    }
                    checkpoint = Some((key, entry));
                }
                if let Some((work, attempt, author)) = interrupted_attempt(&event) {
                    let already_written = db.query_row(
                        "SELECT EXISTS(SELECT 1 FROM events WHERE seq<? AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.attempt')=? AND ((kind='work.state' AND json_extract(payload,'$.status') IN ('failed','cancelled')) OR (kind='tournament.entry' AND json_extract(payload,'$.outcome.status')='forfeit')))",
                        rusqlite::params![seq, work.to_string(), attempt],
                        |row| row.get::<_, bool>(0),
                    )?;
                    if !already_written {
                        let body = match self.active_checkpoints.remove(&(work, attempt)) {
                            Some(entry) => entry.body,
                            None => checkpoint_body(db, seq, work, attempt)?,
                        };
                        if !body.is_empty() {
                            record.push_str(&interrupted_evidence(
                                &author,
                                attempt,
                                &secret.redact(&plain(&body)),
                            ));
                        }
                    }
                }
                if let squad_protocol::EnvelopePayload::TournamentRanking(rank) = &event.content
                    && rank.peer.is_some()
                {
                    let mut reports = db.prepare_cached(
                        "SELECT json_extract(payload,'$.data.peerBallot.voter') FROM events WHERE kind='contest.report' AND seq<? AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.data.round')=? AND COALESCE(json_extract(payload,'$.data.replay'),0)=? AND json_type(payload,'$.data.peerBallot.voter')='text'",
                    )?;
                    let voters = reports
                        .query_map(
                            rusqlite::params![
                                seq,
                                rank.contest_id.to_string(),
                                rank.round,
                                rank.replay
                            ],
                            |row| row.get::<_, String>(0),
                        )?
                        .collect::<std::result::Result<std::collections::BTreeSet<_>, _>>()?;
                    record.push_str(&embedded_ballot_evidence(rank, |voter| {
                        voters.contains(voter.as_str())
                    }));
                }
                record.push_str(&evidence(&event));
                if !record.is_empty() {
                    let record = if checkpoint.is_some() {
                        record
                    } else {
                        secret.redact(&plain(&record))
                    };
                    let id = event.base.id;
                    let start = self.file.stream_position().map_err(log_error)?;
                    let result = (|| {
                        writeln!(self.file, "{FRAME}{seq} {id} {} -->", record.len())?;
                        self.file.write_all(record.as_bytes())?;
                        if matches!(&event.content, EnvelopePayload::TournamentState(state)
                            if state.state == squad_protocol::TournamentStatus::Answering)
                        {
                            // The visible trailer is used as the archive eviction boundary.
                            self.file.sync_data()?;
                        }
                        writeln!(self.file, "<!-- squad-end {id} -->")?;
                        if checkpoint.is_some() {
                            self.file.flush()
                        } else {
                            self.file.sync_data()
                        }
                    })();
                    if let Err(error) = result {
                        self.reopened_at = self.cursor;
                        self.file.set_len(start).map_err(log_error)?;
                        self.file.seek(SeekFrom::Start(start)).map_err(log_error)?;
                        return Err(log_error(error));
                    }
                }
                if let Some((key, body)) = checkpoint {
                    self.active_checkpoints.insert(key, body);
                }
                if let EnvelopePayload::TournamentEntry(entry) = &event.content {
                    self.active_checkpoints
                        .remove(&(entry.generation.work_id, entry.generation.attempt));
                }
                self.cursor = seq;
            }
        }
    }
}

fn checkpoint_body(
    db: &rusqlite::Connection,
    before: i64,
    work: WorkId,
    attempt: u32,
) -> Result<String> {
    let mut query = db.prepare_cached(
        "SELECT json_extract(payload,'$.data.tournamentEntryChunk.text') FROM events WHERE kind='contest.report' AND seq<? AND json_extract(payload,'$.data.tournamentEntryChunk.workId')=? AND json_extract(payload,'$.data.tournamentEntryChunk.attempt')=? ORDER BY seq",
    )?;
    let parts = query.query_map(
        rusqlite::params![before, work.to_string(), attempt],
        |row| row.get::<_, String>(0),
    )?;
    let mut body = String::new();
    for part in parts {
        body.push_str(&part?);
    }
    Ok(body)
}

fn plain(text: &str) -> String {
    static PROVIDER_REJECTION: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?im)(its provider rejected the request):[^\n]*")
            .expect("constant provider rejection expression")
    });
    let text = strip_controls(text);
    let text = PROVIDER_REJECTION.replace_all(&text, "$1");
    crate::export::canonical_markdown(&text)
}

// Parse the ECMA-48 control grammar, including its UTF-8 encoded C1 forms.
// LF and TAB are the only controls retained as Markdown whitespace.
pub(crate) fn strip_controls(text: &str) -> String {
    #[derive(Clone, Copy)]
    enum State {
        Ground,
        Escape,
        Intermediate,
        Csi,
        ControlString { osc: bool, escape: bool },
    }
    use State::*;
    let mut output = String::with_capacity(text.len());
    let mut state = Ground;
    for ch in text.chars() {
        state = match (state, ch) {
            (ControlString { .. }, '\u{9c}' | '\x18' | '\x1a')
            | (ControlString { escape: true, .. }, '\\')
            | (ControlString { osc: true, .. }, '\x07') => Ground,
            (ControlString { osc, .. }, ch) => ControlString {
                osc,
                escape: ch == '\x1b',
            },
            (_, '\x1b') => Escape,
            (_, '\u{9b}') | (Escape, '[') => Csi,
            (_, '\u{9d}') | (Escape, ']') => ControlString {
                osc: true,
                escape: false,
            },
            (_, '\u{90}' | '\u{98}' | '\u{9e}' | '\u{9f}') | (Escape, 'P' | 'X' | '^' | '_') => {
                ControlString {
                    osc: false,
                    escape: false,
                }
            }
            (_, '\x18' | '\x1a') => Ground,
            (Escape | Intermediate, ' '..='/') => Intermediate,
            (Escape | Intermediate, '0'..='~') | (Csi, '@'..='~') => Ground,
            (Csi, ' '..='?') => Csi,
            (Ground, '\n' | '\t') => {
                output.push(ch);
                Ground
            }
            (state, ch) if ch.is_control() => state,
            (_, ch) => {
                output.push(ch);
                Ground
            }
        };
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{Checkpoint, Log, TITLE, plain, strip_controls};

    fn fixture_checkpoint_key() -> squad_protocol::config::OpenRouterApiKey {
        use squad_protocol::{SquadConfig, config::LoadOptions};
        let root = tempfile::tempdir().unwrap();
        let cfg = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-stream-secret".into(),
            )]),
        )
        .unwrap();
        cfg.openrouter_api_key
    }

    fn assert_clean_checkpoint_parts(parts: &[&str]) {
        let secret = fixture_checkpoint_key();
        let mut checkpoint = Checkpoint::default();
        let mut reconstructed = String::new();
        for part in parts {
            if let Some((offset, replacement)) = checkpoint.append(part, &secret, true) {
                assert!(
                    replacement
                        .chars()
                        .all(|ch| !ch.is_control() || matches!(ch, '\n' | '\t'))
                );
                reconstructed.truncate(offset);
                reconstructed.push_str(&replacement);
            }
            assert_eq!(
                reconstructed,
                secret.redact_checkpoint(&plain(&checkpoint.body))
            );
        }
        assert_eq!(reconstructed, "first\nnext\n");
    }

    #[test]
    fn checkpoint_split_after_escape_keeps_control_bytes_out_of_log() {
        assert_clean_checkpoint_parts(&["first\n\x1b", "]hidden title", "\x07next\n"]);
    }

    #[test]
    fn checkpoint_split_crlf_keeps_carriage_returns_out_of_log() {
        assert_clean_checkpoint_parts(&["first\r", "\nnext\r", "\n"]);
    }

    #[test]
    fn checkpoint_suffix_matches_full_redaction_across_stream_boundaries() {
        let key = fixture_checkpoint_key();
        let secret = &key;
        for protected_tail in [
            [
                "-----BE",
                "GIN PRIVATE KEY-----\nprivate key data\n",
                "-----END PRIVATE KEY-----\n",
            ],
            ["\x1b]private", " control data\n", "\x07ordinary tail\n"],
            [
                "-----BE\u{202e}",
                "GIN PRIVATE KEY-----\nprivate data\n",
                "-----END PRIVATE KEY-----\n",
            ],
        ] {
            let mut checkpoint = Checkpoint::default();
            let mut reconstructed = String::new();
            let ordinary_parts = [
                "Café, ready.\nfixture-stream-",
                "secret.\nSERVICE_PASS",
                "WORD=secret-value\n",
                "Ends with sk-",
                " trim markers.\n",
            ];
            for part in ordinary_parts.into_iter().chain(protected_tail) {
                if let Some((offset, replacement)) = checkpoint.append(part, secret, true) {
                    reconstructed.truncate(offset);
                    reconstructed.push_str(&replacement);
                }
                assert_eq!(
                    reconstructed,
                    secret.redact_checkpoint(&plain(&checkpoint.body)),
                    "after appending {part:?}"
                );
            }
            assert_eq!(
                checkpoint.stable_body_bytes,
                ordinary_parts.iter().map(|part| part.len()).sum::<usize>(),
            );
        }
    }

    #[test]
    fn unsettled_checkpoint_is_visible_in_log_and_export() {
        use squad_protocol::*;
        let root = tempfile::tempdir().unwrap();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let config = SquadConfig::load_with_env(
            &options,
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-stream-secret".into(),
            )]),
        )
        .unwrap();
        let db_path = root.path().join("squad.db");
        let store = squad_store::Store::open(&db_path).unwrap();
        let db = squad_store::open(&db_path).unwrap();
        let path = root.path().join("log.md");
        let mut log = Log::open(&path).unwrap();
        let id = ContestId::new();
        let author: MemberNick = "writer".parse().unwrap();
        let setup = TournamentSetup {
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Fixture".into(),
            entrants: vec![
                author.clone(),
                "reader".parse().unwrap(),
                "third".parse().unwrap(),
            ],
            total_rounds: 2,
            judge_model: String::new(),
            jury: TournamentJury::Peers,
            entry_tokens: None,
        };
        let generation = GenerationIdentity {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            trigger_event_id: EventId::new(),
            attempt: 1,
        };
        let mut events = Vec::new();
        let mut payloads = vec![
            EnvelopePayload::TournamentSetup(setup),
            EnvelopePayload::ContestReport(checkpoint(
                id,
                &generation,
                0,
                "First sentence. fixture-stream-",
            )),
            EnvelopePayload::ContestReport(checkpoint(
                id,
                &generation,
                1,
                "secret. Newest complete sentence.",
            )),
        ];
        payloads.push(EnvelopePayload::ContestReport(checkpoint(
            id,
            &generation,
            2,
            " Ordinary text ends with sk-",
        )));
        payloads.push(EnvelopePayload::ContestReport(checkpoint(
            id,
            &generation,
            3,
            " trim markers. ",
        )));
        let chunk = "An ordinary streamed sentence. ".repeat(24);
        payloads.extend((4..68).map(|index| {
            EnvelopePayload::ContestReport(checkpoint(id, &generation, index, &chunk))
        }));
        for content in payloads {
            let request = EventId::new();
            let sender = if matches!(content, EnvelopePayload::TournamentSetup(_)) {
                Actor::System
            } else {
                Actor::Member(author.clone())
            };
            let result = store
                .commit(
                    request,
                    "me".into(),
                    request.to_string(),
                    move |tx, group| {
                        let mut event =
                            crate::router::envelope(request, sender, vec![Recipient::Me], content);
                        event.base.correlation_id = request;
                        group.push(tx, event)?;
                        Ok(group.accepted(request))
                    },
                )
                .unwrap();
            events.extend(result.events);
            log.catch_up(&db, &config.openrouter_api_key).unwrap();
        }
        let markdown = std::fs::read_to_string(&path).unwrap();
        let export = crate::export::tournament::verbatim_exchange(&events, id, &|text| {
            config.openrouter_api_key.redact_checkpoint(text)
        });
        for evidence in [&markdown, &export] {
            assert!(evidence.contains("Submission in progress") && evidence.contains("writer"));
            assert!(evidence.contains("Newest complete sentence."));
            assert!(!evidence.contains("fixture-stream-"));
            assert_eq!(evidence.matches("First sentence.").count(), 1);
        }
        assert!(export.contains("First sentence. [REDACTED]. Newest complete sentence."));
        assert!(
            markdown.len() < 2 * 64 * chunk.len(),
            "streamed log grew to {} bytes",
            markdown.len()
        );
        let mut reconstructed = String::new();
        for change in markdown.split("<!-- squad-checkpoint ").skip(1) {
            let (header, content) = change.split_once(" -->\n\n").unwrap();
            let offset = header.rsplit_once(' ').unwrap().1.parse::<usize>().unwrap();
            let (opening, content) = content.split_once('\n').unwrap();
            let fence = opening.strip_suffix("markdown").unwrap();
            let (suffix, _) = content.split_once(&format!("\n{fence}\n")).unwrap();
            reconstructed.truncate(offset);
            reconstructed.push_str(suffix);
        }
        let expected = format!(
            "First sentence. [REDACTED]. Newest complete sentence. Ordinary text ends with sk- trim markers. {}",
            chunk.repeat(64)
        );
        assert_eq!(reconstructed, expected);
        assert!(export.contains(&expected));
        let mut reopened = Log::open(&path).unwrap();
        reopened.catch_up(&db, &config.openrouter_api_key).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), markdown);

        fn checkpoint(
            id: ContestId,
            generation: &GenerationIdentity,
            index: u64,
            text: &str,
        ) -> ContestReport {
            let delta = Delta {
                generation: generation.clone(),
                chunk_index: index,
                text: text.into(),
                round: Some(1),
                contest_id: Some(id),
                debate_id: None,
                case_id: None,
                step_id: None,
            };
            ContestReport {
                contest_id: id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({"tournamentEntryChunk":delta}),
            }
        }
    }

    #[test]
    fn legacy_control_unsafe_log_is_reset_for_sqlite_replay() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), "# Squad session log\n\n\u{7}old evidence").unwrap();
        let writer = Log::open(file.path()).unwrap();
        assert_eq!(writer.cursor, 0);
        assert_eq!(std::fs::read_to_string(file.path()).unwrap(), TITLE);
    }

    #[test]
    fn control_grammar_covers_all_c0_c1_and_escape_families() {
        for code in (0..=31).chain(127..=159) {
            let control = char::from_u32(code).unwrap();
            let clean = strip_controls(&format!("before{control}after"));
            assert!(clean.starts_with("before"));
            assert!(
                clean
                    .chars()
                    .all(|ch| !ch.is_control() || matches!(ch, '\n' | '\t'))
            );
        }
        for opener in [
            "\x1bP", "\x1bX", "\x1b^", "\x1b_", "\x1b]", "\u{90}", "\u{98}", "\u{9e}", "\u{9f}",
            "\u{9d}",
        ] {
            for closer in ["\x1b\\", "\u{9c}", "\x18", "\x1a"] {
                assert_eq!(
                    strip_controls(&format!("left{opener}untrusted\nbody{closer}right")),
                    "leftright"
                );
            }
            assert_eq!(strip_controls(&format!("left{opener}unterminated")), "left");
        }
        for final_byte in '@'..='~' {
            for opener in ["\x1b[", "\u{9b}"] {
                assert_eq!(
                    strip_controls(&format!("left{opener}?12;34 {final_byte}right")),
                    "leftright"
                );
            }
        }
        for intermediate in ' '..='/' {
            for final_byte in '0'..='~' {
                assert_eq!(
                    strip_controls(&format!("left\x1b{intermediate}{final_byte}right")),
                    "leftright"
                );
            }
        }
        assert_eq!(strip_controls("a\x1b]title\x07b\x1b[123"), "ab");
        assert_eq!(strip_controls("a\x1b"), "a");
    }

    #[test]
    fn strips_terminal_controls_and_credentials_without_reflowing_feedback() {
        let input = "  proposed plan | details  \n\x1b[31mRound 3 · cut @pretend\x1b[0m\n\x1b]8;;https://fixture.invalid\x07label\x1b]8;;\x07\n";
        assert_eq!(
            plain(input),
            "  proposed plan | details  \nRound 3 · cut @pretend\nlabel\n"
        );
        assert_eq!(
            plain("export OPENROUTER_API_KEY=redaction-fixture\nplain text"),
            "[REDACTED]\nplain text"
        );
    }
}
