//! Append-only human transcript projected from the room's committed events.
use crate::export::tournament::evidence;
use squad_protocol::{SquadConfig, config::OpenRouterApiKey};
use squad_store::{Result, Store, StoreError};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, Seek, SeekFrom, Write},
    path::Path,
    sync::LazyLock,
};

const TITLE: &str = "# Squad session log\n\n";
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

struct Log {
    file: File,
    cursor: i64,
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
                end = input.stream_position()?;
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
        Ok(Self { file, cursor })
    }

    fn catch_up(&mut self, db: &rusqlite::Connection, secret: &OpenRouterApiKey) -> Result<()> {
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
                let record = evidence(&event);
                if !record.is_empty() {
                    let record = secret.redact(&plain(&record));
                    let id = event.base.id;
                    let start = self.file.stream_position().map_err(log_error)?;
                    let result = (|| {
                        writeln!(self.file, "{FRAME}{seq} {id} {} -->", record.len())?;
                        self.file.write_all(record.as_bytes())?;
                        writeln!(self.file, "<!-- squad-end {id} -->")?;
                        self.file.sync_data()
                    })();
                    if let Err(error) = result {
                        self.file.set_len(start).map_err(log_error)?;
                        self.file.seek(SeekFrom::Start(start)).map_err(log_error)?;
                        return Err(log_error(error));
                    }
                }
                self.cursor = seq;
            }
        }
    }
}

fn plain(text: &str) -> String {
    static ANSI: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?s)(?:\x1b\]|\x{9d}).*?(?:\x07|\x1b\\|\x{9c}|$)|(?:\x1b[P_X^]|[\x{90}\x{98}\x{9e}\x{9f}]).*?(?:\x1b\\|\x{9c}|$)|(?:\x1b\[|\x{9b})[0-?]*[ -/]*[@-~]|\x1b[ -/]*[@-Z\\-_]")
            .expect("constant terminal control expression")
    });
    static SECRETS: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?im)^(?:\s*export[ \t]+)?[A-Z0-9_]*(?:API_KEY|ACCESS_TOKEN|PASSWORD|SECRET|PRIVATE_KEY)[A-Z0-9_]*[ \t]*=.*$|\bsk-(?:or-v1-|proj-)?[0-9a-z_-]{16,}|\bBearer[ \t]+[0-9a-z._~+/-]{12,}")
            .expect("constant credential expression")
    });
    let text = ANSI.replace_all(text, "");
    SECRETS.replace_all(&text, "[REDACTED]").into_owned()
}

#[cfg(test)]
mod tests {
    use super::plain;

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
