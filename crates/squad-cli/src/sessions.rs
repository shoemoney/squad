//! Session selection happens before opening a room; runtime recovery is unchanged.
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use squad_core::room::RoomError;
use squad_protocol::ErrorCode;
use squad_protocol::human_money::{Rounding, micros};
use squad_store::room_lock::RoomLock;

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub data_dir: PathBuf,
    pub notices: Vec<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct SavedMember {
    nick: String,
    model: String,
    effort: Option<squad_protocol::config::ReasoningEffort>,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct SavedRoster {
    members: Vec<SavedMember>,
    judge: String,
    judge_effort: squad_protocol::config::ReasoningEffort,
    paid: bool,
}

fn saved_roster(directory: &Path) -> Result<Option<SavedRoster>, RoomError> {
    match std::fs::read(directory.join("session-roster.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|_| unavailable("Saved session roster is unreadable. Choose another session or run squad to start a new one.")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(unavailable(error)),
    }
}

pub(crate) fn saved_paid_class(config: &squad_protocol::SquadConfig) -> Option<bool> {
    saved_roster(&config.data_dir)
        .ok()
        .flatten()
        .map(|roster| roster.paid)
}

/// The scan snapshot is provisional. Keep the active roster separately so
/// cancelling a model scan cannot turn its candidates into the resumed room.
pub(crate) fn remember_config(config: &squad_protocol::SquadConfig) -> Result<(), RoomError> {
    use std::io::Write;
    let snapshot = saved_resolution(&config.data_dir)?;
    if snapshot.is_none() && !config.data_dir.join("session-roster.json").exists() {
        return Ok(());
    }
    let previous = saved_roster(&config.data_dir)?;
    let unchanged = previous.as_ref().filter(|roster| {
        roster.judge == config.judge.model
            && roster.members.len() == config.agents.len()
            && roster
                .members
                .iter()
                .zip(&config.agents)
                .all(|(member, agent)| {
                    member.nick == agent.nick.as_str() && member.model == agent.model
                })
    });
    let paid = unchanged
        .map(|roster| roster.paid)
        .or_else(|| {
            snapshot.as_ref().map(|snapshot| {
                snapshot
                    .members
                    .iter()
                    .chain(std::iter::once(&snapshot.judge))
                    .any(|seat| {
                        (config
                            .agents
                            .iter()
                            .any(|agent| agent.model == seat.configured)
                            || config.judge.model == seat.configured)
                            && seat.model.as_ref().is_some_and(|model| !model.is_free())
                    })
            })
        })
        .unwrap_or(false);
    let roster = SavedRoster {
        members: config
            .agents
            .iter()
            .map(|agent| SavedMember {
                nick: agent.nick.to_string(),
                model: agent.model.clone(),
                effort: agent.reasoning_effort,
            })
            .collect(),
        judge: config.judge.model.clone(),
        judge_effort: config.judge.reasoning_effort,
        paid,
    };
    let bytes = serde_json::to_vec(&roster).map_err(unavailable)?;
    let temp = config
        .data_dir
        .join(format!(".session-roster-{}", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp).map_err(unavailable)?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(unavailable)?;
        squad_store::document::replace_synced(&temp, &config.data_dir.join("session-roster.json"))
            .map_err(unavailable)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

/// Resume the selected room's bindings before startup checks. Credentials,
/// limits and presentation preferences still come from the current launch.
pub fn restore_config(config: &mut squad_protocol::SquadConfig) -> Result<(), RoomError> {
    if let Some(roster) = saved_roster(&config.data_dir)? {
        let agents = roster
            .members
            .into_iter()
            .map(|member| {
                let nick = member.nick.parse().map_err(|_| {
                    unavailable(
                        "Invalid saved member name; choose another session or start a new one.",
                    )
                })?;
                let persona = config
                    .agents
                    .iter()
                    .find(|agent| agent.nick == nick)
                    .map(|agent| agent.persona.clone())
                    .unwrap_or_default();
                Ok(squad_protocol::config::AgentConfig {
                    nick,
                    model: member.model,
                    persona,
                    reasoning_effort: member.effort,
                })
            })
            .collect::<Result<Vec<_>, RoomError>>()?;
        config.agents = agents;
        config.judge.model = roster.judge;
        config.judge.reasoning_effort = roster.judge_effort;
        config
            .judge
            .conflict_fallbacks
            .retain(|nick| config.agents.iter().any(|agent| &agent.nick == nick));
        return Ok(());
    }
    let Some(snapshot) = saved_resolution(&config.data_dir)? else {
        return Ok(());
    };
    let agents = snapshot.members.iter().map(|seat| {
        let nick = seat.nick.parse().map_err(|_| unavailable("Saved session has an invalid member name. Choose another session or run squad to start a new one."))?;
        let previous = config.agents.iter().find(|agent| agent.nick == nick);
        Ok(squad_protocol::config::AgentConfig {
            nick,
            model: seat.configured.clone(),
            persona: previous.map(|agent| agent.persona.clone()).unwrap_or_default(),
            reasoning_effort: previous.and_then(|agent| agent.reasoning_effort),
        })
    }).collect::<Result<Vec<_>, RoomError>>()?;
    if agents.is_empty() {
        return Err(unavailable(
            "Saved session has no members. Choose another session or run squad to start a new one.",
        ));
    }
    config.agents = agents;
    config.judge.model = snapshot.judge.configured;
    config
        .judge
        .conflict_fallbacks
        .retain(|nick| config.agents.iter().any(|agent| &agent.nick == nick));
    Ok(())
}

pub(crate) fn saved_resolution(
    directory: &Path,
) -> Result<Option<squad_agents::resolver::ResolutionSnapshot>, RoomError> {
    let path = directory.join("squad.db");
    if !path.exists() {
        return Ok(None);
    }
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(unavailable)?;
    let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='startup_resolution')", [], |row| row.get(0)).map_err(unavailable)?;
    if !exists {
        return Ok(None);
    }
    let json: Option<String> = db
        .query_row(
            "SELECT snapshot_json FROM startup_resolution WHERE id=1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(unavailable)?;
    json.map(|json| serde_json::from_str(&json).map_err(|_| unavailable("Saved session model settings are unreadable. Choose another session or run squad to start a new one."))).transpose()
}

fn data_error(path: &Path, error: impl std::fmt::Display) -> RoomError {
    RoomError::new(
        ErrorCode::DATA_DIR_NOT_WRITABLE,
        format!(
            "Data directory is not writable: {}. Cause: {error}\nFix: use squad --data-dir <writable-directory>, or fix this path's owner and permissions.",
            path.display()
        ),
    )
}

fn unavailable(error: impl std::fmt::Display) -> RoomError {
    RoomError::new(ErrorCode::UNAVAILABLE, format!("Session storage: {error}"))
}

fn private_dir(path: &Path) -> Result<(), RoomError> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(path)
        .map_err(|error| data_error(path, error))?;
    if !path.is_dir() {
        return Err(unavailable("application path must be a directory"));
    }
    Ok(())
}

// Session and retirement paths are owned children of the chosen data root.
// Never treat a link to a different store as one of those children.
fn managed_directory(path: &Path, create: bool) -> Result<bool, RoomError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(true),
        Ok(_) => Err(data_error(
            path,
            "expected a directory, not a symbolic link or other file",
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && !create => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let mut builder = std::fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(path) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(error) => return Err(data_error(path, error)),
            }
            managed_directory(path, false)
        }
        Err(error) => Err(data_error(path, error)),
    }
}

fn managed_file(path: &Path) -> Result<(), RoomError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(data_error(
                    path,
                    "expected a regular file, not a symbolic link",
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.nlink() > 1 {
                    return Err(data_error(
                        path,
                        "session files must not be hard links to another store",
                    ));
                }
            }
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(data_error(path, error)),
    }
}

fn managed_session(dir: &Path) -> Result<(), RoomError> {
    managed_directory(dir, false)?;
    for leaf in [
        "squad.db",
        "squad.db-wal",
        "squad.db-shm",
        "squad.db-journal",
        "main.lock",
        ".deleted",
    ] {
        managed_file(&dir.join(leaf))?;
    }
    Ok(())
}

// A directory name is not authority to manage a copied store. Check before any
// writable SQLite open, especially before metadata can add a second identity.
fn validate_identity(session: &Session) -> Result<(), RoomError> {
    managed_session(&session.data_dir)?;
    let db = crate::export::open_readonly(&session.data_dir)
        .map_err(|error| store_failure(session, error))?;
    let mut query = db
        .prepare("SELECT id FROM session_meta LIMIT 2")
        .map_err(|error| store_failure(session, error))?;
    let ids = query
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|error| store_failure(session, error))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|error| store_failure(session, error))?;
    if ids.len() != 1 || ids[0] != session.id {
        return Err(damaged(
            session,
            "persisted session identity does not match its directory; restore the original store from backup or choose another session",
        ));
    }
    Ok(())
}

/// Create on first headless use, while explicit resume always requires a match.
pub fn select_or_create(root: &Path, resume: Option<&str>) -> Result<Session, RoomError> {
    match select(root, resume, false) {
        Err(error)
            if resume.is_none()
                && error.code == ErrorCode::SESSION_NOT_FOUND
                && session_folders(root)?.is_empty() =>
        {
            select(root, None, true)
        }
        result => result,
    }
}

fn damaged(session: &Session, cause: impl std::fmt::Display) -> RoomError {
    RoomError::new(
        ErrorCode::SESSION_NOT_FOUND,
        format!(
            "Session {} store is damaged or missing: {}. Cause: {cause}\nFix: restore this store from backup, or run a bare squad to start a new session.",
            session.id,
            session.data_dir.join("squad.db").display()
        ),
    )
}

fn access_failure(error: &rusqlite::Error) -> bool {
    match error {
        rusqlite::Error::InvalidPath(_) => true,
        rusqlite::Error::SqliteFailure(code, _) => matches!(
            code.code,
            rusqlite::ErrorCode::PermissionDenied
                | rusqlite::ErrorCode::ReadOnly
                | rusqlite::ErrorCode::CannotOpen
        ),
        _ => false,
    }
}

fn store_failure(session: &Session, error: rusqlite::Error) -> RoomError {
    if matches!(&error,rusqlite::Error::InvalidParameterName(name) if name=="squad-newer-schema") {
        return unavailable(
            squad_store::StoreError::from(error).at_path(&session.data_dir.join("squad.db")),
        );
    }
    if access_failure(&error) {
        return unavailable(format!(
            "Cannot access session {} database or WAL sidecars: {error}. Check their permissions and allow SQLite to recover the WAL, then retry.",
            session.id
        ));
    }
    if matches!(&error, rusqlite::Error::SqliteFailure(code, _) if matches!(code.code,
        rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked))
    {
        return unavailable(error);
    }
    damaged(session, error)
}

// Session metadata locks must be released at scope exit, even if a concurrent
// fork temporarily inherited their file description before exec. Closing just
// our descriptor leaves flock held by that child. Match core's RoomLease.
struct SessionLease(RoomLock);
impl SessionLease {
    fn acquire(path: &Path) -> std::io::Result<Self> {
        RoomLock::acquire(path).map(Self)
    }
}
impl Drop for SessionLease {
    fn drop(&mut self) {
        let _ = self.0.file().unlock();
    }
}

/// `None` creates only for an interactive launch. `Some("")` means newest.
/// One-shot commands always select an existing session. Index writes serialize
/// selection/migration; the runtime retains its own per-session room lock.
fn check_session_version(session: &Session) -> Result<(), RoomError> {
    let db =
        crate::export::open_readonly(&session.data_dir).map_err(|e| store_failure(session, e))?;
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| store_failure(session, e))?;
    if version > squad_store::schema::CURRENT_VERSION {
        return Err(store_failure(
            session,
            rusqlite::Error::InvalidParameterName("squad-newer-schema".into()),
        ));
    }
    Ok(())
}
fn preflight_resume_version(root: &Path, prefix: &str) -> Result<(), RoomError> {
    let prefix = prefix.to_ascii_lowercase();
    if !prefix.is_empty() && prefix.len() < 8 {
        return Ok(());
    }
    let mut candidates = Vec::new();
    for id in session_folders(root)? {
        if !prefix.is_empty() && !id.starts_with(prefix.as_str()) {
            continue;
        }
        let data_dir = root.join("sessions").join(&id);
        if squad_store::session_lifecycle::is_deleted(&data_dir) {
            continue;
        }
        let opened = crate::export::open_readonly(&data_dir)
            .and_then(|db| {
                db.query_row("SELECT opened FROM session_meta LIMIT 1", [], |row| {
                    row.get::<_, i64>(0)
                })
            })
            .unwrap_or(0);
        candidates.push((opened, id, data_dir));
    }
    candidates.sort();
    if (prefix.is_empty() || candidates.len() == 1)
        && let Some((_, id, data_dir)) = candidates.pop()
    {
        check_session_version(&Session {
            id,
            data_dir,
            notices: Vec::new(),
        })?;
    }
    Ok(())
}
