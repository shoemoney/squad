//! Session selection happens before opening a room; runtime recovery is unchanged.
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use squad_core::room::RoomError;
use squad_protocol::ErrorCode;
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

fn writer_scratch_name(name: &str) -> bool {
    name.strip_prefix(".squad-write-")
        .and_then(|v| v.split_once('-'))
        .is_some_and(|(pid, sequence)| {
            pid.parse::<u32>().is_ok() && sequence.parse::<u64>().is_ok()
        })
}
// Accept only the exact sibling scratch alias left by no-replace publication.
fn publication_alias(path: &Path) -> Result<Option<PathBuf>, RoomError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = match std::fs::symlink_metadata(path) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(unavailable(e)),
        };
        if meta.is_file() && !meta.file_type().is_symlink() && meta.nlink() == 2 {
            for entry in std::fs::read_dir(
                path.parent()
                    .ok_or_else(|| unavailable("Missing marker parent"))?,
            )
            .map_err(unavailable)?
            {
                let entry = entry.map_err(unavailable)?;
                if !writer_scratch_name(&entry.file_name().to_string_lossy()) {
                    continue;
                }
                let alias = std::fs::symlink_metadata(entry.path()).map_err(unavailable)?;
                if alias.is_file()
                    && !alias.file_type().is_symlink()
                    && alias.nlink() == 2
                    && alias.dev() == meta.dev()
                    && alias.ino() == meta.ino()
                {
                    return Ok(Some(entry.path()));
                }
            }
        }
    }
    Ok(None)
}
fn recovery_marker(path: &Path) -> Result<(), RoomError> {
    if publication_alias(path)?.is_some() {
        Ok(())
    } else {
        managed_file(path)
    }
}
fn finish_marker_publication(path: &Path) -> Result<(), RoomError> {
    if let Some(alias) = publication_alias(path)? {
        std::fs::remove_file(alias).map_err(unavailable)?;
        crash_checkpoint("publication:alias-removed");
        squad_store::document::sync_parent(path).map_err(unavailable)?;
    }
    managed_file(path)
}
fn restore_internal(name: &str) -> bool {
    writer_scratch_name(name)
        || matches!(
            name,
            ".deleted"
                | ".restore-destination"
                | ".cleanup-complete"
                | ".startup.lock"
                | ".startup-pending"
                | ".restore-origin"
                | ".restore-history"
                | "squad.db"
                | "squad.db-wal"
                | "squad.db-shm"
                | "squad.db-journal"
                | "main.lock"
        )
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
        ".cleanup-complete",
        ".restore-destination",
    ] {
        if leaf == ".restore-destination" {
            recovery_marker(&dir.join(leaf))?;
        } else {
            managed_file(&dir.join(leaf))?;
        }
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
pub fn select(root: &Path, resume: Option<&str>, interactive: bool) -> Result<Session, RoomError> {
    if !interactive
        && !root.join("sessions").exists()
        && !root.join("squad.db").exists()
        && !root.join("session-migration").exists()
        && !root.join("sessions.db").exists()
    {
        return Err(RoomError::new(
            ErrorCode::SESSION_NOT_FOUND,
            crate::onboarding::NO_SESSIONS,
        ));
    }
    squad_core::room::check_data_dir(root)?;
    private_dir(root)?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let _index_lock = loop {
        match SessionLease::acquire(&root.join("sessions.lock")) {
            Ok(lock) => break lock,
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                return Err(unavailable("session index is busy; retry shortly"));
            }
            Err(error) => return Err(data_error(root, error)),
        }
    };
    // Retry abandoned starts, including a discard interrupted between folder
    // removal and index removal. The receipt lives outside the removed folder.
    let mut abandoned = std::collections::BTreeSet::new();
    for id in session_folders(root)? {
        if managed_session(&root.join("sessions").join(&id)).is_err() {
            continue;
        }
        if root
            .join("sessions")
            .join(&id)
            .join(".startup-pending")
            .is_file()
        {
            abandoned.insert(id);
        }
    }
    for entry in std::fs::read_dir(root).map_err(|error| data_error(root, error))? {
        let entry = entry.map_err(|error| data_error(root, error))?;
        if let Some(id) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.strip_prefix(".startup-discard-"))
            && uuid::Uuid::parse_str(id).is_ok()
        {
            abandoned.insert(id.to_owned());
        }
    }
    for id in abandoned {
        let data_dir = root.join("sessions").join(&id);
        if managed_session(&data_dir).is_err() {
            continue;
        }
        discard_failed_start_locked(
            root,
            &Session {
                id,
                data_dir,
                notices: Vec::new(),
            },
        );
    }
    let mut notices = Vec::new();
    let mut index = open_index(root, &mut notices)?;
    migrate(root, &mut notices)?;
    let folders = session_folders(root)?;
    let indexed = index
        .prepare("SELECT id FROM sessions")
        .map_err(unavailable)?
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(unavailable)?
        .collect::<rusqlite::Result<std::collections::BTreeSet<_>>>()
        .map_err(unavailable)?;
    if !notices.is_empty() || folders != indexed {
        rebuild(root, &index, &folders, &mut notices)?;
    }
    for id in &folders {
        if managed_session(&root.join("sessions").join(id)).is_err() {
            continue;
        }
        if let Some(notice) = deletion_recovery_notice(&root.join("sessions").join(id), id) {
            notices.push(notice);
        }
    }
    // A first discovery may have had no readable timestamp to cache. Retry only
    // those unknown rows, so a healed store regains its actual recency without
    // reopening every healthy session on each launch.
    let unknown = {
        let mut query = index
            .prepare("SELECT id FROM sessions WHERE opened=0")
            .map_err(unavailable)?;
        query
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(unavailable)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(unavailable)?
    };
    for id in unknown {
        if managed_session(&root.join("sessions").join(&id)).is_err() {
            continue;
        }
        let restored =
            crate::export::open_readonly(&root.join("sessions").join(&id)).and_then(|db| {
                db.query_row("SELECT opened FROM session_meta LIMIT 1", [], |r| {
                    r.get::<_, i64>(0)
                })
            });
        if let Ok(opened) = restored
            && opened > 0
        {
            index
                .execute(
                    "UPDATE sessions SET opened=? WHERE id=? AND opened=0",
                    rusqlite::params![opened, id],
                )
                .map_err(unavailable)?;
        }
    }
    let tx = index.transaction().map_err(unavailable)?;
    let mut recent = tx
        .prepare("SELECT id, opened FROM sessions ORDER BY opened DESC, id DESC")
        .map_err(unavailable)?;
    let sessions = recent
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(unavailable)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(unavailable)?;
    drop(recent);
    let session = if interactive && resume.is_none() {
        let session = allocate(root)?;
        tx.execute(
            "INSERT INTO sessions VALUES (?, ?)",
            rusqlite::params![session.id, chrono::Utc::now().timestamp_millis()],
        )
        .map_err(unavailable)?;
        metadata(&session, chrono::Utc::now().timestamp_millis())?;
        session
    } else {
        let prefix = resume.unwrap_or("").to_ascii_lowercase();
        let matches: Vec<_> = sessions
            .iter()
            .filter(|(id, _)| prefix.is_empty() || (prefix.len() >= 8 && id.starts_with(&prefix)))
            .collect();
        let id = if prefix.is_empty() {
            matches.first().map(|(id, _)| id)
        } else if matches.len() == 1 {
            Some(&matches[0].0)
        } else {
            None
        };
        let Some(id) = id else {
            // Preserve successful migration even when the requested ID is invalid.
            tx.commit().map_err(unavailable)?;
            if sessions.is_empty() {
                return Err(RoomError::new(
                    ErrorCode::SESSION_NOT_FOUND,
                    if prefix.is_empty() {
                        crate::onboarding::NO_SESSIONS.to_owned()
                    } else {
                        format!(
                            "No such session: {prefix}. {}",
                            crate::onboarding::NO_SESSIONS
                        )
                    },
                ));
            }
            let reason = if prefix.len() < 8 {
                "Session prefixes need at least 8 characters."
            } else if matches.len() > 1 {
                "Ambiguous session id: use a longer prefix."
            } else {
                "No such session."
            };
            let mut message = format!(
                "{reason}\nFix: run squad sessions to list them all, or use one of the newest:"
            );
            for (id, opened) in sessions.iter().take(5) {
                let date = chrono::DateTime::from_timestamp_millis(*opened)
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default();
                message.push_str(&format!(
                    "\nsquad -r {id}  # {date}  {}",
                    first_prompt(&root.join("sessions").join(id))
                        .unwrap_or_else(|_| "(prompt unavailable)".into())
                ));
            }
            return Err(RoomError::new(ErrorCode::SESSION_NOT_FOUND, message));
        };
        Session {
            id: id.clone(),
            data_dir: root.join("sessions").join(id),
            notices: Vec::new(),
        }
    };
    let store_path = session.data_dir.join("squad.db");
    managed_session(&session.data_dir)?;
    if session.data_dir.exists() && !session.data_dir.is_dir() {
        return Err(data_error(
            &session.data_dir,
            "expected a session directory at this path",
        ));
    }
    if session.data_dir.is_dir() {
        squad_core::room::check_data_dir(&session.data_dir)?;
    }
    if store_path.exists() && !store_path.is_file() {
        return Err(data_error(
            &store_path,
            "expected a database file at this path",
        ));
    }
    if !session.data_dir.join("squad.db").is_file() {
        return Err(damaged(&session, "database file not found"));
    }
    validate_identity(&session)?;
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(session.data_dir.join("squad.db"))
        .map_err(|error| data_error(&session.data_dir, error))?;
    // Selection only needs a readable schema. Full integrity scans belong to doctor.
    // READ_WRITE lets SQLite rebuild a missing WAL shared-memory sidecar.
    Connection::open_with_flags(&store_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .and_then(|db| {
            db.busy_timeout(std::time::Duration::from_secs(5))?;
            db.query_row("SELECT count(*) FROM sqlite_schema", [], |r| {
                r.get::<_, i64>(0)
            })
        })
        .map_err(|error| store_failure(&session, error))?;
    if interactive {
        let opened = chrono::Utc::now()
            .timestamp_millis()
            .max(sessions.first().map_or(0, |(_, t)| t + 1));
        metadata(&session, opened)?;
        tx.execute(
            "UPDATE sessions SET opened=? WHERE id=?",
            rusqlite::params![opened, session.id],
        )
        .map_err(unavailable)?;
    }
    tx.commit().map_err(unavailable)?;
    let mut session = session;
    session.notices = notices;
    Ok(session)
}

// Session databases are authoritative; the index is a disposable cache.
fn open_index(root: &Path, notices: &mut Vec<String>) -> Result<Connection, RoomError> {
    let path = root.join("sessions.db");
    if path.exists() {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .map_err(|error| data_error(root, error))?;
    }
    if !path.exists() && root.join("sessions").exists() {
        notices.push("Session index: missing; rebuilding from session stores.".into());
    }
    let open = || -> rusqlite::Result<Connection> {
        let db = Connection::open(&path)?;
        let result: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if result != "ok" {
            return Err(rusqlite::Error::InvalidQuery);
        }
        db.execute_batch("PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS sessions(id TEXT PRIMARY KEY, opened INTEGER NOT NULL);")?;
        Ok(db)
    };
    let db = match open() {
        Ok(db) => db,
        Err(error) if access_failure(&error) => return Err(data_error(root, error)),
        Err(error) => {
            notices.push(format!(
                "Session index: corrupt or unavailable ({error}); rebuilding from session stores."
            ));
            for suffix in ["", "-wal", "-shm"] {
                let source = root.join(format!("sessions.db{suffix}"));
                if source.exists() {
                    std::fs::rename(
                        &source,
                        root.join(format!(
                            "sessions.db{suffix}.damaged-{}",
                            uuid::Uuid::now_v7()
                        )),
                    )
                    .map_err(unavailable)?;
                }
            }
            sync(root)?;
            open().map_err(unavailable)?
        }
    };
    private_database(&path)?;
    Ok(db)
}
fn sync(path: &Path) -> Result<(), RoomError> {
    std::fs::File::open(path)
        .and_then(|f| f.sync_all())
        .map_err(unavailable)?;
    #[cfg(test)]
    SYNC_TRACE.with(|trace| trace.borrow_mut().push(path.to_path_buf()));
    Ok(())
}
#[cfg(test)]
thread_local! { static SYNC_TRACE: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) }; }

fn marker(root: &Path, value: &str) -> Result<(), RoomError> {
    let temp = root.join("session-migration.tmp");
    std::fs::write(&temp, value).map_err(unavailable)?;
    private_database(&temp)?;
    sync(&temp)?;
    std::fs::rename(temp, root.join("session-migration")).map_err(unavailable)?;
    sync(root)
}
fn metadata(session: &Session, opened: i64) -> Result<(), RoomError> {
    // Allocation and legacy migration initialize metadata. Existing metadata
    // must agree before the writer open; never repair a conflicting identity.
    if session.data_dir.join("squad.db").exists() {
        let db = crate::export::open_readonly(&session.data_dir)
            .map_err(|error| store_failure(session, error))?;
        let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='session_meta')", [], |row| row.get(0)).map_err(|error| store_failure(session, error))?;
        drop(db);
        if exists {
            validate_identity(session)?;
        }
    }
    let db = squad_store::open(session.data_dir.join("squad.db"))
        .map_err(|error| store_failure(session, error))?;
    db.execute_batch("CREATE TABLE IF NOT EXISTS session_meta(id TEXT PRIMARY KEY, created INTEGER NOT NULL, opened INTEGER NOT NULL);").map_err(|error| store_failure(session, error))?;
    db.execute("INSERT INTO session_meta VALUES (?, ?, ?) ON CONFLICT(id) DO UPDATE SET opened=excluded.opened", rusqlite::params![session.id, opened, opened]).map_err(|error| store_failure(session, error))?;
    Ok(())
}
fn migrate(root: &Path, notices: &mut Vec<String>) -> Result<(), RoomError> {
    let state = root.join("session-migration");
    if !state.exists() && !root.join("squad.db").exists() {
        return Ok(());
    }
    let _lock = SessionLease::acquire(&root.join("main.lock")).map_err(unavailable)?;
    if !state.exists() {
        marker(root, &uuid::Uuid::now_v7().to_string())?;
    }
    let value = std::fs::read_to_string(&state).map_err(unavailable)?;
    let id = value
        .lines()
        .next()
        .ok_or_else(|| unavailable("invalid migration marker"))?;
    uuid::Uuid::parse_str(id).map_err(unavailable)?;
    cleanup_legacy_sidecars(root)?;
    if value.lines().nth(1) == Some("done") {
        return Ok(());
    }
    let source = root.join("squad.db");
    let backup = root.join("squad.db.pre-sessions");
    // Checkpoint before retirement so a crash between the individual renames
    // leaves a complete archive even if an old binary later creates a new DB.
    if source.exists() && !backup.exists() {
        let db = Connection::open(&source).map_err(unavailable)?;
        db.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(unavailable)?;
        let busy: i64 = db
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))
            .map_err(unavailable)?;
        if busy != 0 {
            return Err(unavailable("legacy database checkpoint is busy"));
        }
        drop(db);
        sync(&source)?;
        std::fs::rename(&source, &backup).map_err(unavailable)?;
        for suffix in ["-wal", "-shm"] {
            let from = root.join(format!("squad.db{suffix}"));
            if from.exists() {
                std::fs::rename(from, root.join(format!("squad.db.pre-sessions{suffix}")))
                    .map_err(unavailable)?;
            }
        }
    }
    sync(root)?;
    let session = Session {
        id: id.into(),
        data_dir: root.join("sessions").join(id),
        notices: Vec::new(),
    };
    private_dir(&root.join("sessions"))?;
    private_dir(&session.data_dir)?;
    let target = session.data_dir.join("squad.db");
    // Pending migration always retries the same destination, never allocates a
    // second session. It has not been published to the index yet.
    for suffix in ["-wal", "-shm", ""] {
        let path = session.data_dir.join(format!("squad.db{suffix}"));
        if path.exists() {
            std::fs::remove_file(path).map_err(unavailable)?;
        }
    }
    let legacy = Connection::open_with_flags(
        &backup,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(unavailable)?;
    legacy
        .execute("VACUUM INTO ?", [target.to_string_lossy().as_ref()])
        .map_err(unavailable)?;
    validate_copy(&target)?;
    private_database(&target)?;
    metadata(&session, chrono::Utc::now().timestamp_millis())?;
    // VACUUM INTO alone does not make its output durable. Publication requires
    // this exact file -> child directory -> sessions directory -> root order.
    sync(&target)?;
    sync(&session.data_dir)?;
    sync(&root.join("sessions"))?;
    sync(root)?;
    marker(root, &format!("{id}\ndone"))?;
    notices.push(format!(
        "Your previous room is now session {id} — resume it with: squad -r {id}"
    ));
    notices.push(
        "An older Squad binary would start a fresh, empty room and would not see these sessions."
            .into(),
    );
    Ok(())
}
// A crash after the database rename can leave its old sidecars behind. The
// TRUNCATE checkpoint above makes an empty WAL safe to discard. A nonempty WAL
// is preserved: without its original database we cannot prove it checkpointed.
fn cleanup_legacy_sidecars(root: &Path) -> Result<(), RoomError> {
    if root.join("squad.db").exists() || !root.join("squad.db.pre-sessions").exists() {
        return Ok(());
    }
    let wal = root.join("squad.db-wal");
    if wal.exists() && std::fs::metadata(&wal).map_err(unavailable)?.len() != 0 {
        return Err(unavailable(
            "legacy squad.db-wal contains data; restore its database before retrying migration",
        ));
    }
    for suffix in ["-wal", "-shm"] {
        let path = root.join(format!("squad.db{suffix}"));
        if path.exists() {
            std::fs::remove_file(path).map_err(unavailable)?;
        }
    }
    sync(root)
}
fn validate_copy(target: &Path) -> Result<(), RoomError> {
    let copy = Connection::open(target).map_err(unavailable)?;
    let integrity: String = copy
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(unavailable)?;
    if integrity != "ok" {
        return Err(unavailable("migration copy failed integrity_check"));
    }
    drop(copy);
    #[cfg(test)]
    SYNC_TRACE.with(|trace| trace.borrow_mut().push(PathBuf::from("integrity_check")));
    Ok(())
}
fn session_folders(root: &Path) -> Result<std::collections::BTreeSet<String>, RoomError> {
    let parent = root.join("sessions");
    if !managed_directory(&parent, false)? {
        return Ok(Default::default());
    }
    managed_directory(&root.join("deleted-sessions"), false)?;
    let mut folders = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(&parent).map_err(|error| data_error(&parent, error))? {
        let entry = entry.map_err(|error| data_error(&parent, error))?;
        let id = entry.file_name().to_string_lossy().into_owned();
        // Keep obstructing UUID paths visible so selection reports their path error.
        // Only truly missing entries should disappear from the disposable index.
        if uuid::Uuid::parse_str(&id).is_ok() {
            let kind = entry
                .file_type()
                .map_err(|error| data_error(&entry.path(), error))?;
            if kind.is_symlink() {
                folders.insert(id);
                continue;
            }
            if kind.is_dir() && managed_session(&entry.path()).is_err() {
                folders.insert(id);
                continue;
            }
            if kind.is_dir() {
                let receipt = entry.path().join(".deleted");
                managed_file(&receipt)?;
                // Interrupted retirement may leave the same ledger linked in
                // both locations. Its exclusive receipt already retires it.
                if receipt.exists() && is_deleted(&entry.path()) {
                    continue;
                }
                managed_session(&entry.path())?;
            }
            if !kind.is_dir() || !is_deleted(&entry.path()) {
                folders.insert(id);
            }
        }
    }
    Ok(folders)
}
fn rebuild(
    root: &Path,
    index: &Connection,
    folders: &std::collections::BTreeSet<String>,
    notices: &mut Vec<String>,
) -> Result<(), RoomError> {
    let tx = index.unchecked_transaction().map_err(unavailable)?;
    let previous = {
        let mut query = tx
            .prepare("SELECT id, opened FROM sessions")
            .map_err(unavailable)?;
        query
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(unavailable)?
            .collect::<rusqlite::Result<std::collections::BTreeMap<_, _>>>()
            .map_err(unavailable)?
    };
    tx.execute("DELETE FROM sessions", [])
        .map_err(unavailable)?;
    for id in folders {
        let dir = root.join("sessions").join(id);
        #[cfg(test)]
        SYNC_TRACE.with(|trace| trace.borrow_mut().push(PathBuf::from("store_open")));
        let opened = (|| -> rusqlite::Result<i64> {
            if managed_session(&dir).is_err() {
                return Err(rusqlite::Error::InvalidQuery);
            }
            let db = crate::export::open_readonly(&dir)?;
            db.query_row("SELECT opened FROM session_meta LIMIT 1", [], |r| r.get(0))
        })();
        let opened = match opened {
            Ok(opened) => opened,
            Err(error) => {
                notices.push(format!(
                    "Session {id} store is damaged or missing: {} ({error}). Fix: restore it from backup, or run a bare squad to start a new session.",
                    dir.join("squad.db").display()
                ));
                previous.get(id).copied().unwrap_or(0)
            }
        };
        #[cfg(test)]
        SYNC_TRACE.with(|trace| trace.borrow_mut().push(PathBuf::from("index_publish")));
        tx.execute(
            "INSERT INTO sessions VALUES (?, ?)",
            rusqlite::params![id, opened],
        )
        .map_err(unavailable)?;
    }
    tx.commit().map_err(unavailable)?;
    Ok(())
}

fn allocate(root: &Path) -> Result<Session, RoomError> {
    private_dir(&root.join("sessions"))?;
    loop {
        let id = uuid::Uuid::now_v7().to_string();
        if root.join("deleted-sessions").join(&id).exists() {
            continue;
        }
        let data_dir = root.join("sessions").join(&id);
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&data_dir) {
            Ok(()) => {
                crash_checkpoint("allocation:directory-created");
                return Ok(Session {
                    id,
                    data_dir,
                    notices: Vec::new(),
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(data_error(&data_dir, error)),
        }
    }
}
fn private_database(path: &Path) -> Result<(), RoomError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(unavailable)?;
    }
    Ok(())
}
/// One row of `squad sessions`.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: String,
    pub short_id: String,
    pub last_opened: String,
    #[serde(skip)]
    pub opened_millis: i64,
    pub messages: u64,
    pub first_prompt: String,
    pub name: String,
    pub mode: String,
    pub cost_micros: i64,
    pub damaged: bool,
    pub store_path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<String>,
}

/// Shortest prefix of at least 8 characters that no other id shares, so that
/// `squad -r <short-id>` always selects exactly one session.
pub fn short_id(id: &str, all: &[String]) -> String {
    id.char_indices()
        .skip(8)
        .map(|(n, _)| &id[..n])
        .find(|prefix| all.iter().filter(|other| other.starts_with(prefix)).count() == 1)
        .unwrap_or(id)
        .to_owned()
}

/// Newest first. Opens no room and creates no session, but applies the same
/// migration and index repair as every other command.
pub fn list(root: &Path) -> Result<Vec<Summary>, RoomError> {
    list_impl(root, true, true)
}
/// JSON carries actionable damaged-store diagnostics in each row, never stderr.
pub fn list_json(root: &Path) -> Result<Vec<Summary>, RoomError> {
    list_impl(root, false, false)
}
/// Quiet callers receive the same data without human messages.
/// Human management keeps global repair notices; recovery rows carry their own diagnostics.
pub fn list_management(root: &Path) -> Result<Vec<Summary>, RoomError> {
    list_impl(root, false, true)
}
pub fn list_silent(root: &Path) -> Result<Vec<Summary>, RoomError> {
    list_impl(root, false, false)
}
fn list_impl(root: &Path, diagnostics: bool, progress: bool) -> Result<Vec<Summary>, RoomError> {
    match select(root, Some(""), false) {
        Ok(session) => {
            let recovery = if progress {
                recovery_entries(root).unwrap_or_default()
            } else {
                Vec::new()
            };
            for notice in session.notices {
                if progress
                    && !recovery
                        .iter()
                        .any(|row| notice.starts_with(&format!("Session {}", row.id)))
                {
                    eprintln!("{notice}");
                }
            }
        }
        Err(error) if error.code == ErrorCode::SESSION_NOT_FOUND => {
            if progress && root.join("sessions.db").exists() {
                eprintln!("{}", error.message);
            }
            if !root.join("sessions.db").exists() {
                return Ok(Vec::new());
            }
        }
        Err(error) if local_recovery_obstruction(root, &error) => {
            // A damaged row is already represented by recovery discovery.
            // Listing the guarded existing index must still work for its peers.
            managed_file(&root.join("sessions.db"))?;
        }
        Err(error) => return Err(error),
    }
    let index = Connection::open_with_flags(
        root.join("sessions.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(unavailable)?;
    let rows = index
        .prepare("SELECT id, opened FROM sessions ORDER BY opened DESC, id DESC")
        .map_err(unavailable)?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(unavailable)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(unavailable)?;
    let ids: Vec<String> = rows.iter().map(|(id, _)| id.clone()).collect();
    Ok(rows
        .into_iter()
        .map(|(id, opened)| {
            let dir = root.join("sessions").join(&id);
            if let Err(error) = managed_session(&dir) {
                return Summary {
                    short_id: short_id(&id,&ids), last_opened: String::new(), opened_millis:opened,
                    messages:0, first_prompt:"(prompt unavailable)".into(), name:"Unavailable session".into(), mode:"unknown".into(), cost_micros:0,
                    damaged:true, store_path:dir.join("squad.db"), diagnostic:Some(error.message), id,
                };
            }
            let damaged = crate::export::open_readonly(&dir)
                .and_then(|db| {
                    db.query_row("SELECT opened FROM session_meta LIMIT 1", [], |r| {
                        r.get::<_, i64>(0)
                    })
                })
                .is_err();
            if damaged && diagnostics {
                eprintln!(
                    "{}",
                    self::damaged(
                        &Session {
                            id: id.clone(),
                            data_dir: dir.clone(),
                            notices: Vec::new()
                        },
                        "store could not be read"
                    )
                    .message
                );
            }
            Summary {
                short_id: short_id(&id, &ids),
                last_opened: chrono::DateTime::from_timestamp_millis(opened)
                    .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                    .unwrap_or_default(),
                opened_millis: opened,
                damaged,
                diagnostic: deletion_recovery_notice(&dir, &id).or_else(|| damaged.then(|| format!(
                    "Session {id} store is damaged or missing: {}. Cause: store could not be read.\nRestore (recommended): restore this store from backup.\nStart fresh: run a bare squad to start a new session.",
                    dir.join("squad.db").display()
                ))),
                store_path: dir.join("squad.db"),
                messages: message_count(&dir),
                first_prompt: first_prompt(&dir).unwrap_or_else(|_| "(prompt unavailable)".into()),
                name: session_name(&dir),
                mode: session_mode(&dir),
                cost_micros: session_cost(&dir),
                id,
            }
        })
        .collect())
}

fn deletion_recovery_notice(dir: &Path, id: &str) -> Option<String> {
    squad_store::session_lifecycle::interrupted_deletion(dir).then(|| {
        format!("Session {id}: Interrupted session deletion.\nDeleted conversation text cannot be recovered.\n1. Restore session (recommended): squad sessions recover ID --action restore\n2. Finish deleting conversation and remaining files: squad sessions recover ID --action finish\nFind the full ID with squad sessions recover-list. Decide later: return to the shell; no changes are made.")
    })
}

fn is_deleted(dir: &Path) -> bool {
    squad_store::session_lifecycle::is_deleted(dir)
}
fn custom_name(dir: &Path) -> Option<String> {
    crate::export::open_readonly(dir)
        .and_then(|db| {
            db.query_row(
                "SELECT name FROM session_lifecycle WHERE singleton=1",
                [],
                |r| r.get::<_, Option<String>>(0),
            )
        })
        .ok()
        .flatten()
}
fn session_name(dir: &Path) -> String {
    custom_name(dir)
        .unwrap_or_else(|| first_prompt(dir).unwrap_or_else(|_| "(prompt unavailable)".into()))
}
fn session_mode(dir: &Path) -> String {
    crate::export::open_readonly(dir).and_then(|db| db.query_row(
        "SELECT CASE kind WHEN 'contest.setup' THEN json_extract(payload,'$.kind') WHEN 'debate.setup' THEN 'debate' WHEN 'tournament.setup' THEN 'tournament' ELSE 'chat' END FROM events WHERE kind IN ('contest.setup','debate.setup','tournament.setup','user.message') ORDER BY seq DESC LIMIT 1", [], |r| r.get::<_, String>(0)
    )).unwrap_or_else(|_| "chat".into())
}
fn session_cost(dir: &Path) -> i64 {
    crate::export::open_readonly(dir)
        .and_then(|db| {
            db.query_row(
                "SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily",
                [],
                |r| r.get(0),
            )
        })
        .unwrap_or(0)
}
pub fn files_location(root: &Path, id: &str) -> String {
    format!(
        "Session files: {}. Exports saved elsewhere remain at their chosen paths and are never removed.",
        root.join("sessions").join(id).display()
    )
}
/// Management commands require an explicit id; an empty shell variable must
/// never inherit the resume selector's intentional "newest session" shortcut.
pub fn select_named(root: &Path, prefix: &str) -> Result<Session, RoomError> {
    if prefix.is_empty() {
        return Err(RoomError::new(
            ErrorCode::SESSION_NOT_FOUND,
            "No session id supplied. Run squad sessions list and choose a UUID or unique prefix of at least 8 characters.",
        ));
    }
    select(root, Some(prefix), false)
}
fn prepare_writer(root: &Path) -> Result<(), RoomError> {
    crate::writer_version::observe(root, env!("CARGO_PKG_VERSION"), true)
        .map(|_| ())
        .map_err(|error| {
            RoomError::new(
                ErrorCode::DATA_DIR_NOT_WRITABLE,
                format!(
                    "Could not save data directory writer version. Session data was kept: {error}"
                ),
            )
        })
}
pub fn rename(root: &Path, prefix: &str, name: &str) -> Result<(), RoomError> {
    if name.trim().is_empty()
        || name.chars().any(char::is_control)
        || name.trim().chars().count() > 256
    {
        return Err(RoomError::new(
            ErrorCode::INVALID_COMMAND,
            "Session name must contain 1 to 256 characters and no control characters.",
        ));
    }
    let session = select_named(root, prefix)?;
    let _index_lock = SessionLease::acquire(&root.join("sessions.lock")).map_err(unavailable)?;
    managed_directory(&root.join("sessions"), false)?;
    managed_session(&session.data_dir)?;
    validate_identity(&session)?;
    if is_deleted(&session.data_dir) || !session.data_dir.join("squad.db").exists() {
        return Err(RoomError::new(
            ErrorCode::SESSION_NOT_FOUND,
            "No such session.",
        ));
    }
    prepare_writer(root)?;
    let mut db = squad_store::open(session.data_dir.join("squad.db")).map_err(unavailable)?;
    squad_store::schema::migrate(&mut db).map_err(unavailable)?;
    squad_store::session_lifecycle::rename(&db, name).map_err(unavailable)
}

const PENDING_DELETE: &str = squad_store::session_lifecycle::PENDING_DELETE_RECEIPT;

struct DeleteReceipt {
    path: PathBuf,
    file: std::fs::File,
    token: String,
    committed: bool,
}

impl DeleteReceipt {
    fn refusal(error: impl std::fmt::Display) -> RoomError {
        unavailable(format!(
            "Could not reserve session deletion; session data was kept. Existing receipts are never replaced. Cause: {error}\nKeep data (recommended): choose another session or leave this one unchanged.\nRecover: restore this session from backup before retrying deletion."
        ))
    }
    fn ensure_absent(dir: &Path) -> Result<(), RoomError> {
        match std::fs::symlink_metadata(dir.join(".deleted")) {
            Ok(_) => Err(Self::refusal("a deletion receipt already exists")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(Self::refusal(error)),
        }
    }
    fn claim(dir: &Path) -> Result<Self, RoomError> {
        use std::io::Write;
        Self::ensure_absent(dir)?;
        // Even a zero-byte reservation must have a readable, durable database
        // decision distinguishing it from a legacy final marker.
        let ready = crate::export::open_readonly(dir)
            .and_then(|db| {
                db.query_row(
                    "SELECT deleted FROM session_lifecycle WHERE singleton=1",
                    [],
                    |row| row.get::<_, bool>(0),
                )
            })
            .is_ok_and(|deleted| !deleted);
        if !ready {
            return Err(Self::refusal(
                "transactional deletion recovery is not ready",
            ));
        }
        let path = dir.join(".deleted");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
        }
        let file = options.open(&path).map_err(Self::refusal)?;
        crash_checkpoint("receipt:created");
        let mut receipt = Self {
            path,
            file,
            token: format!("{PENDING_DELETE}{}\n", uuid::Uuid::new_v4()),
            committed: false,
        };
        receipt
            .file
            .write_all(&receipt.token.as_bytes()[..1])
            .map_err(unavailable)?;
        crash_checkpoint("receipt:partial");
        receipt
            .file
            .write_all(&receipt.token.as_bytes()[1..])
            .map_err(unavailable)?;
        crash_checkpoint("receipt:written");
        receipt.file.sync_all().map_err(unavailable)?;
        crash_checkpoint("receipt:synced");
        sync(dir)?;
        Ok(receipt)
    }

    fn owns_path(&self) -> bool {
        let Ok(current) = std::fs::symlink_metadata(&self.path) else {
            return false;
        };
        if !current.is_file() || current.file_type().is_symlink() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let Ok(owned) = self.file.metadata() else {
                return false;
            };
            current.dev() == owned.dev() && current.ino() == owned.ino() && current.nlink() == 1
        }
        #[cfg(not(unix))]
        {
            std::fs::read(&self.path).is_ok_and(|bytes| bytes == self.token.as_bytes())
        }
    }
}

impl Drop for DeleteReceipt {
    fn drop(&mut self) {
        // Even a post-COMMIT SQLite error must retain the durable tombstone.
        if !self.committed
            && squad_store::session_lifecycle::delete_committed(
                self.path.parent().expect("receipt has a parent"),
            )
            .is_ok_and(|committed| !committed)
            && self.owns_path()
        {
            let _ = std::fs::remove_file(&self.path);
            let _ = sync(self.path.parent().expect("receipt has a parent"));
        }
    }
}

/// Retain the ledger under a retired UUID; a disposable index rebuild cannot
/// resurrect a tombstoned database. The room lease also excludes other processes.
pub fn delete(root: &Path, prefix: &str, with_files: bool) -> Result<String, RoomError> {
    crash_checkpoint("delete:before-selection");
    let session = select_named(root, prefix)?;
    let _index_lock = SessionLease::acquire(&root.join("sessions.lock")).map_err(unavailable)?;
    managed_directory(&root.join("sessions"), false)?;
    managed_session(&session.data_dir)?;
    let _room_lock = SessionLease::acquire(&session.data_dir.join("main.lock"))
        .map_err(|_| unavailable("Session is open in another room. Close it before deleting."))?;
    validate_identity(&session)?;
    let archive = root.join("deleted-sessions").join(&session.id);
    managed_directory(&root.join("deleted-sessions"), false)?;
    managed_directory(&archive, false)?;
    let ledger = archive.join("ledger.db");
    managed_file(&ledger)?;
    if ledger.exists() {
        return Err(unavailable(
            "Retained ledger already exists; it will not be replaced.",
        ));
    }
    // Preserve all preexisting receipts before any schema upgrade. The final
    // exclusive claim below still handles concurrent collisions.
    DeleteReceipt::ensure_absent(&session.data_dir)?;
    prepare_writer(root)?;
    let mut db = squad_store::open(session.data_dir.join("squad.db")).map_err(unavailable)?;
    squad_store::schema::migrate(&mut db).map_err(unavailable)?;
    let mut receipt = DeleteReceipt::claim(&session.data_dir)?;
    managed_directory(&root.join("deleted-sessions"), true)?;
    managed_directory(&archive, true)?;
    if !receipt.owns_path() {
        return Err(unavailable(
            "Session deletion receipt changed; session data was kept. Choose another session or restore this store from backup.",
        ));
    }
    squad_store::session_lifecycle::delete(&mut db).map_err(unavailable)?;
    crash_checkpoint("delete:sql-committed");
    receipt.committed = true;
    crash_checkpoint("delete:receipt-committed");
    let busy: i64 = db
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        .map_err(unavailable)?;
    if busy != 0 {
        return Err(unavailable(format!(
            "Session was deleted, but ledger cleanup is waiting for readers. Ledger and saved files are retained at {}.",
            session.data_dir.display()
        )));
    }
    drop(db);
    sync(&session.data_dir)?;
    crash_checkpoint("delete:source-synced");
    sync(&root.join("deleted-sessions"))?;
    sync(root)?;
    // link+unlink preserves the ledger without ever replacing an existing
    // destination. Persist the retained link before removing the original.
    std::fs::hard_link(session.data_dir.join("squad.db"), &ledger).map_err(|error| unavailable(format!(
        "Session was deleted, but ledger archiving failed. Ledger and saved files remain at {}. Cause: {error}. Run squad sessions to choose another session; repair this path before cleanup.", session.data_dir.display()
    )))?;
    crash_checkpoint("archive:linked");
    sync(&archive)?;
    crash_checkpoint("archive:synced");
    std::fs::remove_file(session.data_dir.join("squad.db")).map_err(unavailable)?;
    crash_checkpoint("archive:source-unlinked");
    sync(&session.data_dir)?;
    crash_checkpoint("delete:source-synced");
    // Remove sidecars only after the final connection was closed and checkpointed.
    for name in ["squad.db-wal", "squad.db-shm"] {
        let path = session.data_dir.join(name);
        if path.exists() {
            std::fs::remove_file(path).map_err(unavailable)?;
            crash_checkpoint("sidecar:removed");
        }
    }
    let index = Connection::open(root.join("sessions.db")).map_err(unavailable)?;
    index
        .execute("DELETE FROM sessions WHERE id=?", [&session.id])
        .map_err(unavailable)?;
    crash_checkpoint("delete:index-removed");
    if with_files {
        remove_session_tree(&session.data_dir).map_err(unavailable)?;
        crash_checkpoint("delete:directory-removed");
    }
    if !with_files {
        squad_store::document::write_private(
            &session.data_dir.join(".cleanup-complete"),
            b"",
            true,
        )
        .map_err(unavailable)?;
        sync(&session.data_dir)?;
        crash_checkpoint("delete:source-synced");
    }
    Ok(format!(
        "Deleted session {}. {} Billing totals, attempt identities, provider receipts, model billing details and unresolved holds retained at {} for billing corrections; conversation text was removed.",
        session.id,
        files_location(root, &session.id),
        archive.join("ledger.db").display()
    ))
}

fn message_count(dir: &Path) -> u64 {
    if !dir.join("squad.db").exists() {
        return 0;
    }
    crate::export::open_readonly(dir)
        .and_then(|db| {
            db.query_row(
                "SELECT COUNT(*) FROM events WHERE kind IN ('user.message','message.final')",
                [],
                |r| r.get::<_, i64>(0),
            )
        })
        .map_or(0, |n| n.max(0) as u64)
}

/// `<short-id>  <last opened>  <N messages>  <first prompt…>`, one line per session.
pub fn render(sessions: &[Summary]) -> String {
    if sessions.is_empty() {
        return "No sessions yet.\nFix: run squad in an interactive terminal to create one.\n"
            .into();
    }
    let mut text = String::new();
    for session in sessions {
        let opened = chrono::DateTime::from_timestamp_millis(session.opened_millis)
            .map(|d| {
                d.with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M")
                    .to_string()
            })
            .unwrap_or_default();
        let noun = if session.messages == 1 {
            "message"
        } else {
            "messages"
        };
        let prompt: String = if session.damaged {
            "DAMAGED — restore squad.db from backup or start a new session with squad".into()
        } else {
            session.name.chars().take(60).collect()
        };
        let ellipsis = if session.name.chars().count() > 60 {
            "…"
        } else {
            ""
        };
        text.push_str(&format!(
            "{}  {} {}  {}{}\n",
            opened, session.messages, noun, prompt, ellipsis
        ));
        if let Some(diagnostic) = &session.diagnostic
            && diagnostic.contains("Interrupted session deletion")
        {
            text.push_str(diagnostic);
            text.push('\n');
        }
    }
    text.push_str("Resume the latest with: squad -r. Use squad sessions --json for selection identifiers. A bare squad starts a new session.\n");
    text
}

/// The single line printed when the TUI exits.
pub fn exit_hint(short_id: &str) -> String {
    format!("Resume this session: squad -r {short_id} · start a new session: squad.")
}

fn first_prompt(dir: &Path) -> Result<String, RoomError> {
    managed_session(dir)?;
    if !dir.join("squad.db").exists() {
        return Ok("(no prompt)".into());
    }
    let db = crate::export::open_readonly(dir).map_err(unavailable)?;
    let prompt: Option<String> = db.query_row("SELECT json_extract(payload, '$.text') FROM events WHERE kind='user.message' AND json_extract(payload, '$.text') IS NOT NULL ORDER BY seq LIMIT 1", [], |r| r.get(0)).optional().map_err(unavailable)?;
    Ok(prompt
        .unwrap_or_else(|| "(no prompt)".into())
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect())
}

fn finish_startup_discard(root: &Path, session: &Session, receipt: &Path) {
    if let Ok(index) = Connection::open(root.join("sessions.db"))
        && index
            .execute("DELETE FROM sessions WHERE id=?", [&session.id])
            .is_ok()
    {
        let _ = std::fs::remove_file(receipt);
    }
}

/// Roll back a new interactive allocation only when it contains no events, attempts or budget records.
pub fn discard_failed_start(root: &Path, session: &Session) {
    let Ok(_index_lock) = SessionLease::acquire(&root.join("sessions.lock")) else {
        return;
    };
    discard_failed_start_locked(root, session);
}

// Caller holds sessions.lock, including discovery after it has waited for a
// concurrent index update. Never skip cleanup merely because that update raced it.
fn discard_failed_start_locked(root: &Path, session: &Session) {
    let receipt = root.join(format!(".startup-discard-{}", session.id));
    if receipt.is_file() && !session.data_dir.exists() {
        finish_startup_discard(root, session, &receipt);
        return;
    }
    // A copied empty store may carry the donor's startup marker. Refuse its
    // identity before creating locks or removing files; missing-database
    // discard receipts still use the separate interrupted-cleanup path below.
    if session.data_dir.join("squad.db").exists() && validate_identity(session).is_err() {
        return;
    }
    let Ok(_startup_lock) = SessionLease::acquire(&session.data_dir.join(".startup.lock")) else {
        return;
    };
    let Ok(_room_lock) = SessionLease::acquire(&session.data_dir.join("main.lock")) else {
        return;
    };
    if receipt.is_file() && !session.data_dir.join("squad.db").exists() {
        if std::fs::remove_dir_all(&session.data_dir).is_ok() {
            finish_startup_discard(root, session, &receipt);
        }
        return;
    }
    let empty = crate::export::open_readonly(&session.data_dir)
        .and_then(|db| {
            // Selection creates only session_meta. Logging/terminal failures can
            // happen before the room installs its schema.
            let application_tables: i64 = db.query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name NOT IN ('session_meta','sqlite_sequence')",
                [], |r| r.get(0))?;
            if application_tables == 0 { return Ok(true); }
            // Startup probes are billed before any room events are published.
            db.query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM events) AND NOT EXISTS (SELECT 1 FROM attempts) AND NOT EXISTS (SELECT 1 FROM spend_daily WHERE spent_micros > 0 OR reserved_micros > 0 OR unknown_calls > 0)",
                [], |r| r.get::<_, bool>(0))
        })
        .unwrap_or(false);
    if !empty {
        let _ = std::fs::remove_file(&receipt);
        return;
    }
    // Only a confirmed empty allocation gets a discard receipt. Never erase
    // an arbitrary missing/damaged store from discovery.
    if std::fs::write(&receipt, []).is_ok() && std::fs::remove_dir_all(&session.data_dir).is_ok() {
        finish_startup_discard(root, session, &receipt);
    }
}

/// Own a new allocation until interactive startup and shutdown succeed.
/// Every early return (logging, terminal or runtime failure) rolls it back.
pub struct StartupAllocation {
    root: PathBuf,
    session: Session,
    preserve: bool,
    startup_lease: std::sync::Arc<std::sync::Mutex<Option<SessionLease>>>,
}
impl StartupAllocation {
    pub fn new(root: &Path, session: &Session) -> Self {
        let startup_lease = SessionLease::acquire(&session.data_dir.join(".startup.lock")).ok();
        // Best effort: the ordinary destructor still cleans failed starts when
        // storage cannot record this fallback marker.
        let _ = std::fs::write(session.data_dir.join(".startup-pending"), []);
        Self {
            root: root.into(),
            session: session.clone(),
            preserve: false,
            startup_lease: std::sync::Arc::new(std::sync::Mutex::new(startup_lease)),
        }
    }
    pub fn exit_cleanup(&self) -> Box<dyn FnOnce() + Send> {
        let (root, session) = (self.root.clone(), self.session.clone());
        let lease = self.startup_lease.clone();
        Box::new(move || {
            lease
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
            discard_failed_start(&root, &session);
        })
    }
    pub fn preserve(&mut self) {
        let _ = std::fs::remove_file(self.session.data_dir.join(".startup-pending"));
        self.startup_lease
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        self.preserve = true;
    }
}
impl Drop for StartupAllocation {
    fn drop(&mut self) {
        self.startup_lease
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if !self.preserve {
            discard_failed_start(&self.root, &self.session);
        }
    }
}

fn same_retired_link(source: &Path, ledger: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (
            std::fs::symlink_metadata(source),
            std::fs::symlink_metadata(ledger),
        ) {
            return a.is_file()
                && b.is_file()
                && a.nlink() == 2
                && b.nlink() == 2
                && a.dev() == b.dev()
                && a.ino() == b.ino();
        }
    }
    false
}
fn managed_recovery_session(root: &Path, id: &str, dir: &Path) -> Result<(), RoomError> {
    if managed_session(dir).is_ok() {
        return Ok(());
    }
    let archive = root.join("deleted-sessions").join(id);
    managed_directory(dir, false)?;
    managed_directory(&root.join("deleted-sessions"), false)?;
    managed_directory(&archive, false)?;
    if !same_retired_link(&dir.join("squad.db"), &archive.join("ledger.db")) {
        return managed_session(dir);
    }
    for leaf in [
        "main.lock",
        ".deleted",
        ".cleanup-complete",
        ".restore-destination",
        "squad.db-wal",
        "squad.db-shm",
    ] {
        managed_file(&dir.join(leaf))?;
    }
    if !squad_store::session_lifecycle::delete_committed(dir).map_err(unavailable)? {
        return Err(unavailable("Linked store is not retired; files kept."));
    }
    Ok(())
}

fn local_recovery_obstruction(root: &Path, error: &RoomError) -> bool {
    recovery_entries(root).is_ok_and(|rows| {
        rows.iter().any(|row| {
            row.label.starts_with("[Recovery] Unavailable:")
                && error
                    .message
                    .contains(&root.join("sessions").join(&row.id).display().to_string())
        })
    })
}

/// Recovery rows never open a retired conversation as a live room.
pub fn recovery_entries(
    root: &Path,
) -> Result<Vec<squad_tui::session_picker::SessionEntry>, RoomError> {
    let parent = root.join("sessions");
    if !managed_directory(&parent, false)? {
        return Ok(vec![]);
    }
    let mut rows = vec![];
    for item in std::fs::read_dir(parent).map_err(unavailable)? {
        let item = item.map_err(unavailable)?;
        let id = item.file_name().to_string_lossy().into_owned();
        if uuid::Uuid::parse_str(&id).is_err() {
            continue;
        }
        if let Err(error) = managed_recovery_session(root, &id, &item.path()) {
            rows.push(squad_tui::session_picker::SessionEntry {
                id,
                label: format!("[Recovery] Unavailable: {}. Leave this path unchanged; repair it from backup or manage another row.", error.message),
                unavailable: true,
            });
            continue;
        }
        let interrupted = squad_store::session_lifecycle::interrupted_deletion(&item.path());
        let retired = squad_store::session_lifecycle::delete_committed(&item.path())
            .is_ok_and(|value| value)
            || deletion_error_outcome(root, &id, String::new()).retired();
        if interrupted || (retired && !item.path().join(".cleanup-complete").exists()) {
            rows.push(squad_tui::session_picker::SessionEntry {
                id: id.clone(),
                label: if interrupted {
                    "[Recovery] Interrupted deletion: conversation retained"
                } else if restore_needs_new(root, &id) {
                    "[Recovery] Retired: Restore destination unavailable; cleanup pending"
                } else {
                    "[Recovery] Retired: remaining files / cleanup pending"
                }
                .into(),
                unavailable: true,
            });
        }
    }
    Ok(rows)
}

pub fn recover_session(root: &Path, prefix: &str, finish: bool) -> Result<String, RoomError> {
    recover_session_with(root, prefix, finish, &mut || Ok(()))
}
/// Explicitly abandon an unusable partial destination. Already moved files stay put.
pub fn recover_session_new(root: &Path, prefix: &str) -> Result<String, RoomError> {
    recover_session_inner(root, prefix, false, true, &mut || Ok(()))
}

pub const RESTORE_DESTINATION_UNVERIFIED: &str =
    "Restore destination could not be verified as a live, empty session created by this restore.";

fn restore_destination_error(id: &str) -> RoomError {
    unavailable(format!(
        "{RESTORE_DESTINATION_UNVERIFIED} Restore stopped; remaining files stay at the source. Files deleted from an earlier destination cannot be recovered. Deleted conversation text cannot be recovered. Spending ledger kept.\n1. Restore remaining files into a new session (recommended): squad sessions recover {id} --action restore-new\n2. Leave the files where they are: return to shell.\n3. Finish cleanup: squad sessions recover {id} --action finish\nCancel: no further action is taken."
    ))
}

fn read_restore_destination(root: &Path, id: &str) -> Result<Session, RoomError> {
    let marker = root.join("sessions").join(id).join(".restore-destination");
    recovery_marker(&marker)?;
    if std::fs::metadata(&marker).map_err(unavailable)?.len() != 36 {
        return Err(restore_destination_error(id));
    }
    let target = std::fs::read_to_string(marker).map_err(unavailable)?;
    uuid::Uuid::parse_str(&target).map_err(unavailable)?;
    Ok(Session {
        id: target.clone(),
        data_dir: root.join("sessions").join(target),
        notices: vec![],
    })
}

// Call only under the destination's room lease, before each move and final write.
fn validate_restore_destination(
    root: &Path,
    source_id: &str,
    target: &Session,
) -> Result<(), RoomError> {
    let check = || -> Result<(), RoomError> {
        if !managed_directory(&target.data_dir, false)?
            || is_deleted(&target.data_dir)
            || squad_store::session_lifecycle::interrupted_deletion(&target.data_dir)
            || root.join("deleted-sessions").join(&target.id).exists()
        {
            return Err(restore_destination_error(source_id));
        }
        validate_identity(target)?;
        if custom_name(&target.data_dir).as_deref() == Some("Restored files (conversation deleted)")
        {
            let source = root.join("sessions").join(source_id);
            for entry in std::fs::read_dir(source).map_err(unavailable)? {
                if !restore_internal(&entry.map_err(unavailable)?.file_name().to_string_lossy()) {
                    return Err(restore_destination_error(source_id));
                }
            }
        }
        let origin = target.data_dir.join(".restore-origin");
        recovery_marker(&origin)?;
        if std::fs::metadata(&origin).map_err(unavailable)?.len() != 36
            || std::fs::read_to_string(origin).map_err(unavailable)? != source_id
            || !matches!(
                custom_name(&target.data_dir).as_deref(),
                Some(
                    "Recovery destination (files may be incomplete)"
                        | "Restored files (conversation deleted)"
                )
            )
        {
            return Err(restore_destination_error(source_id));
        }
        let index = Connection::open_with_flags(
            root.join("sessions.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(unavailable)?;
        let indexed: bool = index
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sessions WHERE id=?)",
                [&target.id],
                |r| r.get(0),
            )
            .map_err(unavailable)?;
        let db = crate::export::open_readonly(&target.data_dir).map_err(unavailable)?;
        let empty: bool = db.query_row("SELECT NOT EXISTS(SELECT 1 FROM events) AND NOT EXISTS(SELECT 1 FROM work) AND NOT EXISTS(SELECT 1 FROM attempts) AND NOT EXISTS(SELECT 1 FROM spend_daily WHERE spent_micros > 0 OR reserved_micros > 0 OR unknown_calls > 0)", [], |r|r.get(0)).map_err(unavailable)?;
        if !indexed || !empty {
            return Err(restore_destination_error(source_id));
        }
        Ok(())
    };
    check().map_err(|_| restore_destination_error(source_id))
}

pub fn restore_needs_new(root: &Path, id: &str) -> bool {
    if uuid::Uuid::parse_str(id).is_err()
        || !root
            .join("sessions")
            .join(id)
            .join(".restore-destination")
            .exists()
    {
        return false;
    }
    let check = || -> Result<(), RoomError> {
        let target = read_restore_destination(root, id)?;
        managed_session(&target.data_dir)?;
        if !target.data_dir.is_dir() {
            return Err(restore_destination_error(id));
        }
        let Ok(_lease) = SessionLease::acquire(&target.data_dir.join("main.lock")) else {
            return Ok(());
        };
        validate_restore_destination(root, id, &target)
    };
    check().is_err()
}

fn recover_session_with(
    root: &Path,
    prefix: &str,
    finish: bool,
    checkpoint: &mut dyn FnMut() -> Result<(), RoomError>,
) -> Result<String, RoomError> {
    recover_session_inner(root, prefix, finish, false, checkpoint)
}
fn recover_session_inner(
    root: &Path,
    prefix: &str,
    finish: bool,
    restart: bool,
    checkpoint: &mut dyn FnMut() -> Result<(), RoomError>,
) -> Result<String, RoomError> {
    let matches: Vec<_> = recovery_entries(root)?
        .into_iter()
        .filter(|r| r.id.starts_with(prefix))
        .collect();
    if uuid::Uuid::parse_str(prefix).is_err() || matches.len() != 1 {
        return Err(unavailable(
            "Choose one full recovery session ID from squad sessions recover-list.",
        ));
    }
    let id = &matches[0].id;
    managed_recovery_session(root, id, &root.join("sessions").join(id))?;
    prepare_writer(root)?;
    let dir = root.join("sessions").join(id);
    use squad_store::session_lifecycle::{
        DeletionRecoveryChoice, interrupted_deletion, recover_deletion,
    };
    if interrupted_deletion(&dir) {
        validate_identity(&Session {
            id: id.clone(),
            data_dir: dir.clone(),
            notices: vec![],
        })?;
        recover_deletion(
            &dir,
            if finish {
                DeletionRecoveryChoice::FinishDeleting
            } else {
                DeletionRecoveryChoice::RestoreSession
            },
        )
        .map_err(unavailable)?;
        if !finish {
            return Ok(format!(
                "Restored session {id}; conversation, files and ledger kept."
            ));
        }
    }
    let _lease = SessionLease::acquire(&dir.join("main.lock")).map_err(unavailable)?;
    crash_checkpoint("restore:source-leased");
    finish_marker_publication(&dir.join(".restore-destination"))?;
    let archive = root.join("deleted-sessions").join(id);
    managed_directory(&root.join("deleted-sessions"), true)?;
    managed_directory(&archive, true)?;
    let ledger = archive.join("ledger.db");
    let source = dir.join("squad.db");
    if !same_retired_link(&source, &ledger) {
        managed_file(&ledger)?;
    }
    if source.exists() {
        if !squad_store::session_lifecycle::delete_committed(&dir).map_err(unavailable)? {
            return Err(unavailable(
                "Conversation is still live; rescan before choosing.",
            ));
        }
        let db = squad_store::open(&source).map_err(unavailable)?;
        let busy: i64 = db
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))
            .map_err(unavailable)?;
        if busy != 0 {
            return Err(unavailable(
                "Conversation deleted; close readers and choose Finish deleting again. Files and ledger kept.",
            ));
        }
        drop(db);
        if ledger.exists() {
            if !same_retired_link(&source, &ledger) {
                return Err(unavailable(
                    "Archive already exists; source and archive kept for inspection.",
                ));
            }
        } else {
            std::fs::hard_link(&source, &ledger).map_err(unavailable)?;
            crash_checkpoint("restore:archive-linked");
        }
        squad_store::document::sync_parent(&ledger).map_err(unavailable)?;
        std::fs::remove_file(&source).map_err(unavailable)?;
        crash_checkpoint("archive:source-unlinked");
        for sidecar in ["squad.db-wal", "squad.db-shm"] {
            let path = dir.join(sidecar);
            if path.exists() {
                std::fs::remove_file(path).map_err(unavailable)?;
                crash_checkpoint("sidecar:removed");
            }
        }
        sync(&dir)?;
    }
    let db = Connection::open_with_flags(&ledger, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(unavailable)?;
    let retired: bool = db
        .query_row(
            "SELECT deleted FROM session_lifecycle WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(unavailable)?;
    if !retired {
        return Err(unavailable("Retirement could not be verified; files kept."));
    }
    drop(db);
    checkpoint()?;
    if !finish {
        // A committed scrub is irreversible. Rehome remaining files in a fresh,
        // explicitly empty session, never unset a tombstone or copy old billing.
        let marker = dir.join(".restore-destination");
        managed_file(&marker)?;
        let history = dir.join(".restore-history");
        managed_file(&history)?;
        if history.exists() && std::fs::metadata(&history).map_err(unavailable)?.len() > 65_536 {
            return Err(unavailable(
                "Restore history is too large; remaining files kept. Leave files unchanged or repair the history from backup before retrying.",
            ));
        }
        let mut previous_destinations = match std::fs::read_to_string(&history) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(unavailable(error)),
        };
        if previous_destinations
            .lines()
            .any(|id| uuid::Uuid::parse_str(id).is_err())
        {
            return Err(unavailable(
                "Restore history is invalid; remaining files kept. Leave files unchanged or repair the history from backup before retrying.",
            ));
        }
        if restart && marker.exists() {
            if let Ok(previous) = read_restore_destination(root, id)
                && !previous_destinations.lines().any(|id| id == previous.id)
            {
                previous_destinations.push_str(&format!("{}\n", previous.id));
            }
            squad_store::document::write_private(&history, previous_destinations.as_bytes(), true)
                .map_err(unavailable)?;
        }
        let restored = if marker.exists() && !restart {
            read_restore_destination(root, id).map_err(|_| restore_destination_error(id))?
        } else {
            let fresh = select(root, None, true)?;
            crash_checkpoint("restore:allocated");
            rename(
                root,
                &fresh.id,
                "Recovery destination (files may be incomplete)",
            )?;
            squad_store::document::write_private(
                &fresh.data_dir.join(".restore-origin"),
                id.as_bytes(),
                true,
            )
            .map_err(unavailable)?;
            sync(&fresh.data_dir)?;
            squad_store::document::write_private(&marker, fresh.id.as_bytes(), true)
                .map_err(unavailable)?;
            sync(&dir)?;
            fresh
        };
        if !managed_directory(&restored.data_dir, false).unwrap_or(false) {
            return Err(restore_destination_error(id));
        }
        managed_session(&restored.data_dir).map_err(|_| restore_destination_error(id))?;
        let _destination_lease =
            SessionLease::acquire(&restored.data_dir.join("main.lock")).map_err(unavailable)?;
        finish_marker_publication(&restored.data_dir.join(".restore-origin"))?;
        validate_restore_destination(root, id, &restored)?;
        crash_checkpoint("restore:validated");
        let mut skipped = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(unavailable)? {
            let entry = entry.map_err(unavailable)?;
            let name = entry.file_name();
            let text = name.to_string_lossy();
            if restore_internal(&text) {
                skipped.push(text.into_owned());
                continue;
            }
            validate_restore_destination(root, id, &restored)?;
            crash_checkpoint("restore:validated");
            let target = restored.data_dir.join(&name);
            match std::fs::symlink_metadata(&target) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => {
                    return Err(unavailable(
                        "Restore destination contains a conflicting or unreadable file; both copies kept.",
                    ));
                }
            }
            std::fs::rename(entry.path(), target).map_err(unavailable)?;
            crash_checkpoint("restore:moved");
            sync(&restored.data_dir)?;
            sync(&dir)?;
            checkpoint()?;
        }
        validate_restore_destination(root, id, &restored)?;
        crash_checkpoint("restore:validated");
        let db = squad_store::open(restored.data_dir.join("squad.db")).map_err(unavailable)?;
        squad_store::session_lifecycle::rename(&db, "Restored files (conversation deleted)")
            .map_err(unavailable)?;
        drop(db);
        checkpoint()?;
        crash_checkpoint("restore:final-name");
        squad_store::document::write_private(&dir.join(".cleanup-complete"), b"", true)
            .map_err(unavailable)?;
        sync(&dir)?;
        return Ok(format!(
            "Restored files into new empty session {}. Deleted conversation text cannot be recovered; original billing ledger kept. Internal files kept: {}. {}",
            restored.id,
            skipped.join(", "),
            if previous_destinations.is_empty() {
                String::new()
            } else {
                format!(
                    "Earlier moves used session(s) {}; those destinations were left unchanged. This action restored only files remaining at the source.",
                    previous_destinations.lines().collect::<Vec<_>>().join(", ")
                )
            }
        ));
    }
    Connection::open(root.join("sessions.db"))
        .map_err(unavailable)?
        .execute("DELETE FROM sessions WHERE id=?", [id])
        .map_err(unavailable)?;
    remove_session_tree(&dir).map_err(unavailable)?;
    sync(&root.join("sessions"))?;
    Ok(format!(
        "Finished deleting {id}; session files removed, billing ledger retained."
    ))
}

pub fn cli_error_detail(error: &str) -> String {
    if error.contains("Interrupted session deletion") {
        "Interrupted deletion requires recovery; use squad sessions recover-list.".into()
    } else {
        error.replace("(recommended)", "")
    }
}

pub fn cli_outcome_notice(
    outcome: &squad_tui::session_picker::DeletionOutcome,
    id: &str,
    files: bool,
) -> String {
    use squad_tui::session_picker::DeletionOutcome::*;
    let id = if uuid::Uuid::parse_str(id).is_ok() {
        id
    } else {
        "ID"
    };
    let detail = match outcome {
        Kept(e) | Retired(e) | Unknown(e) => cli_error_detail(e),
        Deleted => String::new(),
    };
    let summary = match outcome {
        Deleted => format!(
            "Deleted session {id}; files {}; billing ledger kept.",
            if files { "deleted" } else { "kept" }
        ),
        Kept(_) => format!("Nothing deleted. {detail}"),
        Retired(_) => {
            format!("Conversation deleted; file cleanup pending; billing ledger kept. {detail}")
        }
        Unknown(_) => format!("Deletion status unknown. {detail}"),
    };
    format!(
        "{summary}\nDeleted conversation text cannot be recovered.\n1. Done (recommended): return to the shell.\n2. Manage/recover: squad sessions recover-list; squad sessions recover ID --action restore (or --action restore-new for an unavailable destination, or --action finish).\nExit: no further action is taken."
    )
}

/// Classify an error by durable retirement, never by a receipt's existence.
pub fn deletion_error_outcome(
    root: &Path,
    id: &str,
    error: String,
) -> squad_tui::session_picker::DeletionOutcome {
    use squad_tui::session_picker::DeletionOutcome;
    if uuid::Uuid::parse_str(id).is_err() {
        return DeletionOutcome::Unknown(error);
    }
    let dir = root.join("sessions").join(id);
    if managed_directory(&root.join("sessions"), false).is_err() || managed_session(&dir).is_err() {
        return DeletionOutcome::Unknown(error);
    }
    if let Ok(committed) = squad_store::session_lifecycle::delete_committed(&dir) {
        return if committed {
            DeletionOutcome::Retired(error)
        } else if squad_store::session_lifecycle::interrupted_deletion(&dir) {
            DeletionOutcome::Unknown(error)
        } else {
            DeletionOutcome::Kept(error)
        };
    }
    let archive_root = root.join("deleted-sessions");
    let archive = archive_root.join(id);
    let ledger = archive.join("ledger.db");
    let archived = managed_directory(&archive_root, false).is_ok()
        && managed_directory(&archive, false).is_ok()
        && managed_file(&ledger).is_ok()
        && Connection::open_with_flags(&ledger, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .and_then(|db| {
                db.query_row(
                    "SELECT deleted FROM session_lifecycle WHERE singleton=1",
                    [],
                    |row| row.get::<_, bool>(0),
                )
            })
            .unwrap_or(false);
    if archived
        && std::fs::symlink_metadata(&dir).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        DeletionOutcome::Deleted
    } else if archived {
        DeletionOutcome::Retired(error)
    } else {
        DeletionOutcome::Unknown(error)
    }
}

/// In-room navigation shares CLI selection and the recoverable session index.
pub struct Navigation {
    pub config: squad_protocol::SquadConfig,
    pub root: PathBuf,
}
impl squad_tui::session_picker::SessionNavigation for Navigation {
    fn open_new(
        &self,
        mut config: squad_protocol::SquadConfig,
    ) -> squad_tui::session::RoomFuture<'_, squad_tui::session_picker::NewSession> {
        Box::pin(async move {
            let snapshot = saved_resolution(&config.data_dir).map_err(|e| e.message)?
                .ok_or_else(|| "Current resolved roster is unavailable. Keep or Esc returns; reopen Sessions to try again.".to_owned())?;
            let session = select(&self.root, None, true).map_err(|e| e.message)?;
            let mut allocation = StartupAllocation::new(&self.root, &session);
            config.data_dir = session.data_dir.clone();
            let room =
                squad_core::room::RoomHandle::open_prepared_session(config.clone(), snapshot)
                    .await
                    .map_err(|e| e.message)?;
            if let Err(error) = remember_config(&config) {
                let _ = room.shutdown().await;
                return Err(error.message);
            }
            let room =
                std::sync::Arc::new(room) as std::sync::Arc<dyn squad_tui::session::RoomPort>;
            allocation.preserve();
            Ok((session.id, config, room))
        })
    }

    fn list(&self) -> Result<Vec<squad_tui::session_picker::SessionEntry>, String> {
        let recovery = recovery_entries(&self.root).map_err(|e| e.message)?;
        let recovery_ids: std::collections::BTreeSet<_> =
            recovery.iter().map(|r| r.id.clone()).collect();
        list_impl(&self.root, false, false)
            .map(|rows| {
                rows.into_iter()
                    .map(|row| squad_tui::session_picker::SessionEntry {
                        id: row.id,
                        label: format!(
                            "{} · {} · {} · ${}.{:06}",
                            row.name,
                            row.last_opened,
                            row.mode,
                            row.cost_micros / 1_000_000,
                            row.cost_micros % 1_000_000
                        ),
                        unavailable: row.damaged,
                    })
                    .filter(|row| !recovery_ids.contains(&row.id))
                    .chain(recovery)
                    .collect()
            })
            .map_err(|e| e.message)
    }
    fn rename(&self, id: &str, name: &str) -> Result<(), String> {
        rename(&self.root, id, name).map_err(|e| e.message)
    }
    fn delete(&self, id: &str, with_files: bool) -> Result<(), String> {
        delete(&self.root, id, with_files)
            .map(|_| ())
            .map_err(|e| e.message)
    }
    fn delete_outcome(&self, id: &str, files: bool) -> squad_tui::session_picker::DeletionOutcome {
        use squad_tui::session_picker::DeletionOutcome;
        match delete(&self.root, id, files) {
            Ok(_) => DeletionOutcome::Deleted,
            Err(error) => deletion_error_outcome(&self.root, id, error.message),
        }
    }
    fn was_retired(&self, id: &str) -> bool {
        deletion_error_outcome(&self.root, id, String::new()).retired()
    }
    fn needs_recovery(&self, id: &str) -> bool {
        recovery_entries(&self.root).is_ok_and(|rows| rows.iter().any(|row| row.id == id))
    }
    fn recover(&self, id: &str, finish: bool) -> Result<String, String> {
        recover_session(&self.root, id, finish)
            .map_err(|e| if e.message.starts_with(RESTORE_DESTINATION_UNVERIFIED) {
                "Restore destination unavailable; remaining files stay at the source. Choose Manage sessions / recovery for Restore into a new session, Leave files, or Esc to cancel. Deleted conversation text cannot be recovered; spending ledger kept.".into()
            } else { deletion_error_outcome(&self.root, id, e.message).notice(id, true) })
    }
    fn recover_new(&self, id: &str) -> Result<String, String> {
        recover_session_new(&self.root, id).map_err(|e| e.message)
    }
    fn title(&self, id: &str) -> Option<String> {
        custom_name(&self.root.join("sessions").join(id))
    }
    fn name(&self, id: &str) -> String {
        session_name(&self.root.join("sessions").join(id))
    }
    fn files_location(&self, id: &str) -> String {
        files_location(&self.root, id)
    }
    fn open(
        &self,
        id: &str,
    ) -> squad_tui::session::RoomFuture<'_, squad_tui::session_picker::OpenSession> {
        let id = id.to_owned();
        Box::pin(async move {
            let session = select(&self.root, Some(&id), false).map_err(|e| e.message)?;
            let mut config = self.config.clone();
            config.data_dir = session.data_dir;
            restore_config(&mut config).map_err(|e| e.message)?;
            let room = squad_core::room::RoomHandle::open(
                config.clone(),
                "main",
                squad_protocol::OpenMode::Interactive,
            )
            .await
            .map_err(|e| e.message)?;
            if let Err(error) = remember_config(&config) {
                let _ = room.shutdown().await;
                return Err(error.message);
            }
            if let Err(error) = select(&self.root, Some(&id), true) {
                let _ = room.shutdown().await;
                return Err(error.message);
            }
            Ok((
                config,
                std::sync::Arc::new(room) as std::sync::Arc<dyn squad_tui::session::RoomPort>,
            ))
        })
    }
}

#[inline]
fn crash_checkpoint(_label: &str) {
    #[cfg(test)]
    squad_store::crash_checkpoint(_label);
}

// The caller holds the session lease and has validated the UUID directory.
// Never follow a saved-file symlink while deleting that session's files.
fn remove_session_tree(path: &Path) -> std::io::Result<()> {
    if std::fs::symlink_metadata(path)?.file_type().is_dir() {
        for entry in std::fs::read_dir(path)? {
            remove_session_tree(&entry?.path())?;
        }
        std::fs::remove_dir(path)?;
    } else {
        std::fs::remove_file(path)?;
    }
    crash_checkpoint("cleanup:entry-removed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn recovery_finishes_a_crash_after_ledger_link_before_source_unlink() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        squad_store::session_lifecycle::delete(&mut db).unwrap();
        drop(db);
        std::fs::write(
            session.data_dir.join(".deleted"),
            squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
        )
        .unwrap();
        let archive = root.path().join("deleted-sessions").join(&session.id);
        std::fs::create_dir_all(&archive).unwrap();
        std::fs::hard_link(session.data_dir.join("squad.db"), archive.join("ledger.db")).unwrap();
        assert_eq!(recovery_entries(root.path()).unwrap().len(), 1);
        recover_session(root.path(), &session.id, true).unwrap();
        assert!(!session.data_dir.exists());
        assert!(archive.join("ledger.db").is_file());
    }

    #[test]
    fn recovery_menu_dispatches_real_restore_and_finish_at_both_sizes() {
        use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
        for (w, h) in [(80, 24), (120, 36)] {
            for retired in [false, true] {
                for finish in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let session = select(root.path(), None, true).unwrap();
                    let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                    squad_store::schema::migrate(&mut db).unwrap();
                    db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('original');").unwrap();
                    std::fs::write(session.data_dir.join("result.md"), "result").unwrap();
                    std::fs::write(
                        session.data_dir.join(".deleted"),
                        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
                    )
                    .unwrap();
                    if retired {
                        squad_store::session_lifecycle::delete(&mut db).unwrap();
                    }
                    drop(db);
                    let config = squad_protocol::SquadConfig::load_with_env(
                        &squad_protocol::config::LoadOptions {
                            env_file: Some("/dev/null".into()),
                            data_dir: Some(root.path().into()),
                            working_dir: root.path().into(),
                            config_dir: None,
                            default_data_dir: root.path().into(),
                        },
                        &std::collections::BTreeMap::from([(
                            "OPENROUTER_API_KEY".into(),
                            "synthetic".into(),
                        )]),
                    )
                    .unwrap();
                    let mut app = squad_tui::app::App::new(
                        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (w, h).into())
                            .unwrap(),
                    );
                    app.session_navigation = Some(std::sync::Arc::new(Navigation {
                        config,
                        root: root.path().into(),
                    }));
                    app.open_sessions();
                    let key = |app: &mut squad_tui::app::App, code| {
                        app.handle(
                            Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                            std::time::Duration::ZERO,
                        )
                    };
                    key(&mut app, KeyCode::Down);
                    key(&mut app, KeyCode::Enter);
                    assert!(matches!(
                        app.session_picker.as_ref().unwrap().edit,
                        squad_tui::session_picker::PickerEdit::Recovery { choice: 0 }
                    ));
                    key(&mut app, KeyCode::Esc);
                    assert!(session.data_dir.join("result.md").exists());
                    key(&mut app, KeyCode::Enter);
                    if finish {
                        key(&mut app, KeyCode::Down);
                    }
                    key(&mut app, KeyCode::Enter);
                    assert!(matches!(
                        app.session_picker.as_ref().unwrap().edit,
                        squad_tui::session_picker::PickerEdit::Outcome { choice: 0, .. }
                    ));
                    assert!(recovery_entries(root.path()).unwrap().is_empty());
                    if finish {
                        assert!(!session.data_dir.exists());
                    } else if retired {
                        let rows = list(root.path()).unwrap();
                        let restored = rows.iter().find(|r| r.id != session.id).unwrap();
                        assert_eq!(
                            std::fs::read_to_string(
                                root.path()
                                    .join("sessions")
                                    .join(&restored.id)
                                    .join("result.md")
                            )
                            .unwrap(),
                            "result"
                        );
                    } else {
                        let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                        assert_eq!(
                            db.query_row("SELECT count(*) FROM conversation", [], |r| r
                                .get::<_, i64>(0))
                                .unwrap(),
                            1
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "subprocess kill point"]
    fn restore_kill_child() {
        let root = PathBuf::from(std::env::var_os("SQUAD_RESTORE_KILL_ROOT").unwrap());
        let id = std::env::var("SQUAD_RESTORE_KILL_ID").unwrap();
        if std::env::var("SQUAD_RESTORE_KILL_POINT").unwrap() == "publication" {
            let marker = root.join("sessions").join(id).join(".restore-destination");
            std::fs::hard_link(
                &marker,
                marker
                    .parent()
                    .unwrap()
                    .join(format!(".squad-write-{}-0", std::process::id())),
            )
            .unwrap();
            #[cfg(unix)]
            {
                std::process::Command::new("/bin/kill")
                    .args(["-KILL", &std::process::id().to_string()])
                    .status()
                    .unwrap();
            }
            std::process::exit(73);
        }
        let mut step = 0;
        recover_session_with(&root, &id, false, &mut || {
            step += 1;
            if step == 3 {
                #[cfg(unix)]
                {
                    std::process::Command::new("/bin/kill")
                        .args(["-KILL", &std::process::id().to_string()])
                        .status()
                        .unwrap();
                }
                std::process::exit(73);
            }
            Ok(())
        })
        .unwrap();
    }
    fn kill_restore(root: &Path, id: &str, point: &str) {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "sessions::tests::restore_kill_child",
                "--ignored",
            ])
            .env("SQUAD_RESTORE_KILL_ROOT", root)
            .env("SQUAD_RESTORE_KILL_ID", id)
            .env("SQUAD_RESTORE_KILL_POINT", point)
            .status()
            .unwrap();
        assert!(!status.success());
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(status.signal(), Some(9));
        }
    }

    #[test]
    fn restore_after_final_rename_reuses_the_completed_destination() {
        let root = tempfile::tempdir().unwrap();
        let old = retired_recovery_fixture(root.path());
        std::fs::write(old.data_dir.join("result.md"), "saved").unwrap();
        kill_restore(root.path(), &old.id, "final");
        let target = read_restore_destination(root.path(), &old.id).unwrap();
        recover_session(root.path(), &old.id, false).unwrap();
        assert_eq!(
            read_restore_destination(root.path(), &old.id).unwrap().id,
            target.id
        );
        assert_eq!(
            std::fs::read_to_string(target.data_dir.join("result.md")).unwrap(),
            "saved"
        );
    }

    #[test]
    fn restore_marker_publication_kill_remains_actionable() {
        for action in 0..3 {
            let root = tempfile::tempdir().unwrap();
            let old = retired_recovery_fixture(root.path());
            std::fs::write(old.data_dir.join("result.md"), "saved").unwrap();
            let mut steps = 0;
            assert!(
                recover_session_with(root.path(), &old.id, false, &mut || {
                    steps += 1;
                    if steps == 2 {
                        Err(unavailable("kill"))
                    } else {
                        Ok(())
                    }
                })
                .is_err()
            );
            let initial = read_restore_destination(root.path(), &old.id).unwrap();
            // Reconstruct the first-publication boundary: no document has moved yet.
            std::fs::rename(
                initial.data_dir.join("result.md"),
                old.data_dir.join("result.md"),
            )
            .unwrap();
            kill_restore(root.path(), &old.id, "publication");
            assert!(
                recovery_entries(root.path())
                    .unwrap()
                    .iter()
                    .all(|r| !r.label.contains("Unavailable"))
            );
            match action {
                0 => recover_session(root.path(), &old.id, false),
                1 => recover_session_new(root.path(), &old.id),
                _ => recover_session(root.path(), &old.id, true),
            }
            .unwrap();
            if action == 2 {
                assert!(!old.data_dir.exists());
                assert!(!initial.data_dir.join("result.md").exists());
            } else {
                let destination = read_restore_destination(root.path(), &old.id).unwrap();
                assert_eq!(
                    std::fs::read_to_string(destination.data_dir.join("result.md")).unwrap(),
                    "saved"
                );
                assert!(!old.data_dir.join("result.md").exists());
                if action == 1 {
                    assert_ne!(destination.id, initial.id);
                    assert!(!initial.data_dir.join("result.md").exists());
                } else {
                    assert_eq!(destination.id, initial.id);
                }
            }
            let ledger = squad_store::open(
                root.path()
                    .join("deleted-sessions")
                    .join(&old.id)
                    .join("ledger.db"),
            )
            .unwrap();
            assert_eq!(
                squad_store::accounting::daily(&ledger, "2026-12-04")
                    .unwrap()
                    .spent_micros,
                42
            );
            assert_eq!(
                ledger
                    .query_row("SELECT count(*) FROM conversation", [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        }
    }

    #[test]
    fn session_tree_cleanup_keeps_symlink_targets() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("kept.md"), "outside").unwrap();
        let dir = root.path().join("session");
        std::fs::create_dir_all(dir.join("nested")).unwrap();
        std::fs::write(dir.join("nested/result.md"), "inside").unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.join("saved-link")).unwrap();
        remove_session_tree(&dir).unwrap();
        assert!(!dir.exists());
        assert_eq!(
            std::fs::read_to_string(outside.path().join("kept.md")).unwrap(),
            "outside"
        );
    }

    #[test]
    #[ignore = "SIGKILL matrix child"]
    fn lifecycle_crash_matrix_child() {
        let root = PathBuf::from(std::env::var_os("SQUAD_MATRIX_ROOT").unwrap());
        let id = std::env::var("SQUAD_MATRIX_ID").unwrap();
        let mode = std::env::var("SQUAD_MATRIX_MODE").unwrap();
        crash_checkpoint("navigation:before-allocation");
        let replacement = select(&root, None, true).unwrap();
        let mut db = squad_store::open(replacement.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        drop(db);
        crash_checkpoint("navigation:replacement-allocated");
        assert_ne!(replacement.id, id);
        match mode.as_str() {
            "keep" | "files" => {
                delete(&root, &id, mode == "files").unwrap();
            }
            "restore" | "retired" | "alias" | "alias-origin" => {
                recover_session(&root, &id, false).unwrap();
            }
            "new" | "retired-new" => {
                recover_session_new(&root, &id).unwrap();
            }
            "finish" => {
                recover_session(&root, &id, true).unwrap();
            }
            _ => unreachable!(),
        }
        crash_checkpoint("operation:output");
    }

    #[test]
    fn lifecycle_sigkill_every_checkpoint_reopens_and_remains_manageable() {
        use std::os::unix::process::ExitStatusExt;
        fn fixture(mode: &str) -> (tempfile::TempDir, Session) {
            let root = tempfile::tempdir().unwrap();
            let old = select(root.path(), None, true).unwrap();
            let mut db = squad_store::open(old.data_dir.join("squad.db")).unwrap();
            squad_store::schema::migrate(&mut db).unwrap();
            db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('original'); INSERT INTO spend_daily VALUES ('2026-12-04',42,0,0);").unwrap();
            drop(db);
            std::fs::write(old.data_dir.join("one.md"), "one").unwrap();
            std::fs::write(old.data_dir.join("two.md"), "two").unwrap();
            if matches!(mode, "restore" | "new" | "finish") {
                // Real receipt claim, interrupted before the retirement transaction.
                let receipt = DeleteReceipt::claim(&old.data_dir).unwrap();
                std::mem::forget(receipt);
            }
            if matches!(mode, "retired" | "retired-new" | "alias" | "alias-origin") {
                delete(root.path(), &old.id, false).unwrap();
                std::fs::remove_file(old.data_dir.join(".cleanup-complete")).unwrap();
                if matches!(mode, "retired-new" | "alias" | "alias-origin") {
                    let mut step = 0;
                    assert!(
                        recover_session_with(root.path(), &old.id, false, &mut || {
                            step += 1;
                            if step == 2 {
                                Err(unavailable("seed partial restore"))
                            } else {
                                Ok(())
                            }
                        })
                        .is_err()
                    );
                }
            }
            if mode == "alias" {
                let marker = old.data_dir.join(".restore-destination");
                std::fs::hard_link(&marker, old.data_dir.join(".squad-write-123-456")).unwrap();
            }
            if mode == "alias-origin" {
                let target = read_restore_destination(root.path(), &old.id).unwrap();
                std::fs::hard_link(
                    target.data_dir.join(".restore-origin"),
                    target.data_dir.join(".squad-write-123-456"),
                )
                .unwrap();
            }
            (root, old)
        }
        fn run(root: &Path, id: &str, mode: &str, stop: usize) -> std::process::ExitStatus {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "sessions::tests::lifecycle_crash_matrix_child",
                    "--ignored",
                ])
                .env("SQUAD_MATRIX_ROOT", root)
                .env("SQUAD_MATRIX_ID", id)
                .env("SQUAD_MATRIX_MODE", mode)
                .env("SQUAD_CRASH_TRACE", root.join("trace"))
                .env("SQUAD_CRASH_AT", stop.to_string())
                .output()
                .unwrap()
                .status
        }
        for mode in [
            "keep",
            "files",
            "restore",
            "new",
            "finish",
            "retired",
            "retired-new",
            "alias",
            "alias-origin",
        ] {
            let (baseline, old) = fixture(mode);
            assert!(
                run(baseline.path(), &old.id, mode, 0).success(),
                "baseline {mode}"
            );
            let trace = std::fs::read_to_string(baseline.path().join("trace")).unwrap();
            for (index, label) in trace.lines().enumerate() {
                let (root, old) = fixture(mode);
                let status = run(root.path(), &old.id, mode, index + 1);
                assert_eq!(status.signal(), Some(9), "{mode}: {label}");
                let killed_trace = std::fs::read_to_string(root.path().join("trace")).unwrap();
                assert_eq!(
                    killed_trace.lines().last(),
                    Some(label),
                    "wrong kill point for {mode}"
                );
                let recovery = recovery_entries(root.path()).unwrap();
                assert!(
                    recovery.iter().all(|r| !r.label.contains("Unavailable")),
                    "{mode}: {label}"
                );
                // Discovery must offer an executable recovery route, or a live/completed session.
                use squad_tui::session_picker::SessionNavigation;
                let config = squad_protocol::SquadConfig::load_with_env(
                    &squad_protocol::config::LoadOptions {
                        env_file: Some("/dev/null".into()),
                        config_dir: None,
                        data_dir: Some(root.path().into()),
                        working_dir: root.path().into(),
                        default_data_dir: root.path().into(),
                    },
                    &std::collections::BTreeMap::from([(
                        "OPENROUTER_API_KEY".into(),
                        "synthetic-no-calls".into(),
                    )]),
                )
                .unwrap();
                let nav = Navigation {
                    root: root.path().into(),
                    config,
                };
                let entries = nav.list().unwrap();
                assert!(entries.iter().filter(|r| r.id == old.id).count() <= 1);
                for (width, height) in [(80, 24), (120, 36)] {
                    let picker = squad_tui::session_picker::SessionPicker {
                        entries: entries.clone(),
                        ..Default::default()
                    };
                    let area = ratatui::layout::Rect::new(0, 0, width, height);
                    let mut buffer = ratatui::buffer::Buffer::empty(area);
                    squad_tui::session_picker::render(&picker, area, &mut buffer);
                    let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
                    assert!(
                        screen.contains("recommended") && screen.contains("Esc"),
                        "{mode}: {label}"
                    );
                }
                let rows = list_json(root.path()).unwrap();
                assert!(!rows.is_empty() || !recovery.is_empty(), "{mode}: {label}");
                let retired = squad_store::session_lifecycle::is_deleted(&old.data_dir)
                    || root
                        .path()
                        .join("deleted-sessions")
                        .join(&old.id)
                        .join("ledger.db")
                        .exists();
                if retired {
                    for entry in &entries {
                        let path = root.path().join("sessions").join(&entry.id);
                        if entry.id != old.id && path.join("squad.db").is_file()
                            && let Ok(db) = crate::export::open_readonly(&path)
                                && db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='spend_daily')", [], |r|r.get::<_,bool>(0)).unwrap() {
                                assert_eq!(
                                    squad_store::accounting::daily(&db, "2026-12-04")
                                        .unwrap()
                                        .spent_micros,
                                    42,
                                    "{mode}: {label}"
                                );
                        }
                    }
                }
                if recovery.iter().any(|r| r.id == old.id) {
                    recover_session(root.path(), &old.id, false).unwrap();
                }
                assert!(
                    recovery_entries(root.path())
                        .unwrap()
                        .iter()
                        .all(|r| r.id != old.id)
                );
                let dirs: Vec<_> = std::fs::read_dir(root.path().join("sessions"))
                    .unwrap()
                    .map(|e| e.unwrap().path())
                    .collect();
                for (name, content) in [("one.md", "one"), ("two.md", "two")] {
                    let copies: Vec<_> = dirs
                        .iter()
                        .map(|d| d.join(name))
                        .filter(|p| p.exists())
                        .collect();
                    assert!(copies.len() <= 1, "duplicate {mode}: {label}");
                    if mode != "files" && mode != "finish" {
                        assert_eq!(copies.len(), 1, "missing {mode}: {label}");
                    }
                    for copy in copies {
                        assert_eq!(std::fs::read_to_string(copy).unwrap(), content);
                    }
                }
                let ledger = root
                    .path()
                    .join("deleted-sessions")
                    .join(&old.id)
                    .join("ledger.db");
                let db = squad_store::open(if ledger.exists() {
                    ledger
                } else {
                    old.data_dir.join("squad.db")
                })
                .unwrap();
                assert_eq!(
                    squad_store::accounting::daily(&db, "2026-12-04")
                        .unwrap()
                        .spent_micros,
                    42
                );
                let text: i64 = db
                    .query_row("SELECT count(*) FROM conversation", [], |r| r.get(0))
                    .unwrap();
                assert_eq!(text, if retired { 0 } else { 1 }, "{mode}: {label}");
            }
            eprintln!(
                "SIGKILL {mode}: {} checkpoints\n{trace}",
                trace.lines().count()
            );
        }
    }

    fn retired_recovery_fixture(root: &Path) -> Session {
        let session = select(root, None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('erased'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',42,0,0);").unwrap();
        squad_store::session_lifecycle::delete(&mut db).unwrap();
        session
    }

    #[test]
    fn recovery_retry_refuses_retired_or_missing_destination_after_one_move() {
        for disruption in 0..6 {
            let root = tempfile::tempdir().unwrap();
            let old = retired_recovery_fixture(root.path());
            for name in ["a.md", "b.md"] {
                std::fs::write(old.data_dir.join(name), name).unwrap();
            }
            let mut calls = 0;
            assert!(
                recover_session_with(root.path(), &old.id, false, &mut || {
                    calls += 1;
                    if calls == 2 {
                        Err(unavailable("fault after first move"))
                    } else {
                        Ok(())
                    }
                })
                .is_err()
            );
            let target =
                std::fs::read_to_string(old.data_dir.join(".restore-destination")).unwrap();
            let target_dir = root.path().join("sessions").join(&target);
            match disruption {
                0 | 1 => {
                    delete(root.path(), &target, disruption == 1).unwrap();
                }
                2 => {
                    std::fs::remove_file(target_dir.join(".restore-origin")).unwrap();
                }
                3 => {
                    rename(root.path(), &target, "Now used for other work").unwrap();
                }
                4 => {
                    let mut db = squad_store::open(target_dir.join("squad.db")).unwrap();
                    squad_store::session_lifecycle::delete(&mut db).unwrap();
                }
                _ => {
                    std::fs::write(
                        target_dir.join(".deleted"),
                        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
                    )
                    .unwrap();
                }
            }
            let remaining: Vec<_> = ["a.md", "b.md"]
                .into_iter()
                .filter(|n| old.data_dir.join(n).exists())
                .collect();
            assert_eq!(remaining.len(), 1);
            let error = recover_session(root.path(), &old.id, false).unwrap_err();
            assert!(
                error.message.contains("new session (recommended)"),
                "{}",
                error.message
            );
            assert!(old.data_dir.join(remaining[0]).exists());
            assert!(!target_dir.join(remaining[0]).exists());
            if disruption <= 1 {
                assert!(!target_dir.join("squad.db").exists());
            }

            assert!(!old.data_dir.join(".cleanup-complete").exists());
            let notice = if disruption == 0 {
                let mut steps = 0;
                assert!(
                    recover_session_inner(root.path(), &old.id, false, true, &mut || {
                        steps += 1;
                        if steps == 2 {
                            Err(unavailable(
                                "fault after moving into replacement destination",
                            ))
                        } else {
                            Ok(())
                        }
                    })
                    .is_err()
                );
                recover_session(root.path(), &old.id, false).unwrap()
            } else {
                recover_session_new(root.path(), &old.id).unwrap()
            };
            let fresh = std::fs::read_to_string(old.data_dir.join(".restore-destination")).unwrap();
            assert_ne!(fresh, target);
            let fresh_dir = root.path().join("sessions").join(&fresh);
            assert_eq!(
                std::fs::read_to_string(fresh_dir.join(remaining[0])).unwrap(),
                remaining[0]
            );
            assert!(!is_deleted(&fresh_dir));
            let fresh_db = crate::export::open_readonly(&fresh_dir).unwrap();
            assert_eq!(
                fresh_db
                    .query_row(
                        "SELECT (SELECT count(*) FROM events)+(SELECT count(*) FROM work)",
                        [],
                        |r| r.get::<_, i64>(0)
                    )
                    .unwrap(),
                0
            );

            assert!(
                list_json(root.path())
                    .unwrap()
                    .iter()
                    .any(|r| r.id == fresh)
            );
            assert!(notice.contains(&target));
            assert!(
                !recovery_entries(root.path())
                    .unwrap()
                    .iter()
                    .any(|r| r.id == old.id)
            );
            let ledger = squad_store::open(
                root.path()
                    .join("deleted-sessions")
                    .join(&old.id)
                    .join("ledger.db"),
            )
            .unwrap();
            assert_eq!(
                ledger
                    .query_row("SELECT count(*) FROM conversation", [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                0
            );
            assert_eq!(
                squad_store::accounting::daily(&ledger, "2026-12-04")
                    .unwrap()
                    .spent_micros,
                42
            );
        }
    }

    #[test]
    fn recovery_new_destination_choice_and_leave_work_at_both_sizes() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
        use squad_tui::{
            app::App,
            fx::TerminalCaps,
            session_picker::{PickerEdit, render},
        };
        for (w, h) in [(80, 24), (120, 36)] {
            for choice in 0..4 {
                let root = tempfile::tempdir().unwrap();
                let old = retired_recovery_fixture(root.path());
                for name in ["a.md", "b.md"] {
                    std::fs::write(old.data_dir.join(name), name).unwrap();
                }
                let mut calls = 0;
                assert!(
                    recover_session_with(root.path(), &old.id, false, &mut || {
                        calls += 1;
                        if calls == 2 {
                            Err(unavailable("fault after first move"))
                        } else {
                            Ok(())
                        }
                    })
                    .is_err()
                );
                let previous = read_restore_destination(root.path(), &old.id).unwrap();
                delete(root.path(), &previous.id, false).unwrap();
                let remaining = ["a.md", "b.md"]
                    .into_iter()
                    .find(|n| old.data_dir.join(n).exists())
                    .unwrap();
                let config = squad_protocol::SquadConfig::load_with_env(
                    &squad_protocol::config::LoadOptions {
                        env_file: None,
                        data_dir: Some(root.path().into()),
                        working_dir: root.path().into(),
                        config_dir: None,
                        default_data_dir: root.path().into(),
                    },
                    &std::collections::BTreeMap::from([(
                        "OPENROUTER_API_KEY".into(),
                        "synthetic".into(),
                    )]),
                )
                .unwrap();
                let mut app =
                    App::new(TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap());
                app.session_navigation = Some(std::sync::Arc::new(Navigation {
                    root: root.path().into(),
                    config,
                }));
                app.open_sessions();
                let picker = app.session_picker.as_mut().unwrap();
                picker.keep_current = false;
                picker.selected = picker.entries.iter().position(|r| r.id == old.id).unwrap();
                let key = |app: &mut App, code| {
                    app.handle(
                        crossterm::event::Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                        std::time::Duration::ZERO,
                    )
                };
                key(&mut app, KeyCode::Enter);
                let area = ratatui::layout::Rect::new(0, 0, w, h);
                let mut buffer = ratatui::buffer::Buffer::empty(area);
                render(app.session_picker.as_ref().unwrap(), area, &mut buffer);
                let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
                assert!(
                    screen.contains("new session (recommended)")
                        && screen.contains("Leave the files")
                        && screen.contains("Esc: cancel")
                );
                if choice == 1 {
                    key(&mut app, KeyCode::Down);
                    key(&mut app, KeyCode::Down);
                }
                if choice == 3 {
                    key(&mut app, KeyCode::Down);
                }
                key(
                    &mut app,
                    if choice == 2 {
                        KeyCode::Esc
                    } else {
                        KeyCode::Enter
                    },
                );
                if choice == 0 {
                    assert!(matches!(
                        app.session_picker.as_ref().unwrap().edit,
                        PickerEdit::Outcome { choice: 0, .. }
                    ));
                    let fresh = read_restore_destination(root.path(), &old.id).unwrap();
                    assert_ne!(fresh.id, previous.id);
                    assert!(fresh.data_dir.join(remaining).exists());
                    assert!(!old.data_dir.join(remaining).exists());
                } else if choice == 3 {
                    assert!(!old.data_dir.exists());
                    assert!(
                        root.path()
                            .join("deleted-sessions")
                            .join(&old.id)
                            .join("ledger.db")
                            .exists()
                    );
                } else {
                    assert!(old.data_dir.join(remaining).exists());
                    assert_eq!(
                        read_restore_destination(root.path(), &old.id).unwrap().id,
                        previous.id
                    );
                    assert!(!old.data_dir.join(".cleanup-complete").exists());
                }
                assert!(!previous.data_dir.join(remaining).exists());
            }
        }
    }

    #[test]
    fn recovery_rechecks_destination_between_file_moves() {
        let root = tempfile::tempdir().unwrap();
        let old = retired_recovery_fixture(root.path());
        for name in ["a.md", "b.md"] {
            std::fs::write(old.data_dir.join(name), name).unwrap();
        }
        let mut calls = 0;
        let error = recover_session_with(root.path(), &old.id, false, &mut || {
            calls += 1;
            if calls == 2 {
                let target = read_restore_destination(root.path(), &old.id)?;
                let mut db =
                    squad_store::open(target.data_dir.join("squad.db")).map_err(unavailable)?;
                squad_store::session_lifecycle::delete(&mut db).map_err(unavailable)?;
            }
            Ok(())
        })
        .unwrap_err();
        assert!(error.message.contains("new session (recommended)"));
        assert_eq!(
            ["a.md", "b.md"]
                .iter()
                .filter(|n| old.data_dir.join(n).exists())
                .count(),
            1
        );
        assert!(!old.data_dir.join(".cleanup-complete").exists());
        recover_session_new(root.path(), &old.id).unwrap();
        assert!(
            !recovery_entries(root.path())
                .unwrap()
                .iter()
                .any(|r| r.id == old.id)
        );
    }

    #[test]
    fn recovery_obstructed_row_does_not_hide_healthy_or_other_recovery() {
        for obstruction in 0..3 {
            let root = tempfile::tempdir().unwrap();
            let healthy = select(root.path(), None, true).unwrap();
            let bad = retired_recovery_fixture(root.path());
            let other = retired_recovery_fixture(root.path());
            std::fs::write(other.data_dir.join("saved.md"), "kept").unwrap();
            let mut calls = 0;
            assert!(
                recover_session_with(root.path(), &other.id, false, &mut || {
                    calls += 1;
                    if calls == 2 {
                        Err(unavailable("fault after file move"))
                    } else {
                        Ok(())
                    }
                })
                .is_err()
            );
            match obstruction {
                0 => {
                    std::fs::remove_file(bad.data_dir.join("squad.db")).unwrap();
                    std::fs::create_dir(bad.data_dir.join("squad.db")).unwrap();
                }
                1 => {
                    std::fs::remove_dir_all(&bad.data_dir).unwrap();
                    std::fs::write(&bad.data_dir, "obstructed UUID path").unwrap();
                }
                _ => {
                    std::fs::remove_dir_all(&bad.data_dir).unwrap();
                    #[cfg(unix)]
                    std::os::unix::fs::symlink(&healthy.data_dir, &bad.data_dir).unwrap();
                    #[cfg(not(unix))]
                    std::fs::write(&bad.data_dir, "obstructed UUID path").unwrap();
                }
            }
            Connection::open(root.path().join("sessions.db"))
                .unwrap()
                .execute(
                    "UPDATE sessions SET opened=9223372036854775806 WHERE id=?",
                    [&bad.id],
                )
                .unwrap();
            let rows = recovery_entries(root.path()).unwrap();
            assert!(
                rows.iter()
                    .any(|r| r.id == bad.id && r.label.contains("Unavailable"))
            );
            assert!(rows.iter().any(|r| r.id == other.id));
            assert!(
                list_json(root.path())
                    .unwrap()
                    .iter()
                    .any(|r| r.id == healthy.id)
            );
            recover_session(root.path(), &other.id, false).unwrap();
            assert!(
                !recovery_entries(root.path())
                    .unwrap()
                    .iter()
                    .any(|r| r.id == other.id)
            );
            assert!(recover_session(root.path(), &bad.id, false).is_err());
            assert!(healthy.data_dir.join("squad.db").is_file());
        }
    }

    #[test]
    fn recovery_moves_database_prefixed_user_files_and_lists_internal_skips() {
        let root = tempfile::tempdir().unwrap();
        let old = retired_recovery_fixture(root.path());
        for name in [
            "squad.db-notes.md",
            "squad.db.backup",
            "ordinary.md",
            ".squad-write-notes.md",
        ] {
            std::fs::write(old.data_dir.join(name), name).unwrap();
        }
        std::fs::create_dir(old.data_dir.join("squad.db-reports")).unwrap();
        std::fs::write(
            old.data_dir.join("squad.db-reports/nested.md"),
            "nested document",
        )
        .unwrap();
        let mut calls = 0;
        assert!(
            recover_session_with(root.path(), &old.id, false, &mut || {
                calls += 1;
                if calls == 2 {
                    Err(unavailable("fault after first move"))
                } else {
                    Ok(())
                }
            })
            .is_err()
        );
        let message = recover_session(root.path(), &old.id, false).unwrap();
        let target = std::fs::read_to_string(old.data_dir.join(".restore-destination")).unwrap();
        let target_dir = root.path().join("sessions").join(target);
        for name in [
            "squad.db-notes.md",
            "squad.db.backup",
            "ordinary.md",
            ".squad-write-notes.md",
        ] {
            assert_eq!(
                std::fs::read_to_string(target_dir.join(name)).unwrap(),
                name
            );
            assert!(!old.data_dir.join(name).exists());
        }
        assert_eq!(
            std::fs::read_to_string(target_dir.join("squad.db-reports/nested.md")).unwrap(),
            "nested document"
        );
        assert!(!old.data_dir.join("squad.db-reports").exists());
        assert!(message.contains("Internal files kept:") && message.contains("main.lock"));
        assert!(recovery_entries(root.path()).unwrap().is_empty());
        let ledger = squad_store::open(
            root.path()
                .join("deleted-sessions")
                .join(&old.id)
                .join("ledger.db"),
        )
        .unwrap();
        assert_eq!(
            ledger
                .query_row("SELECT count(*) FROM conversation", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            squad_store::accounting::daily(&ledger, "2026-12-04")
                .unwrap()
                .spent_micros,
            42
        );
    }

    #[test]
    fn recovery_actions_change_real_rows_and_files_and_resume_between_steps() {
        for retired in [false, true] {
            for finish in [false, true] {
                for fault in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let session = select(root.path(), None, true).unwrap();
                    let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                    squad_store::schema::migrate(&mut db).unwrap();
                    db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('original'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',42,0,0);").unwrap();
                    std::fs::write(session.data_dir.join("a.md"), "A").unwrap();
                    std::fs::write(session.data_dir.join("b.md"), "B").unwrap();
                    std::fs::write(
                        session.data_dir.join(".deleted"),
                        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
                    )
                    .unwrap();
                    if retired {
                        squad_store::session_lifecycle::delete(&mut db).unwrap();
                    }
                    drop(db);
                    assert_eq!(recovery_entries(root.path()).unwrap().len(), 1);
                    let mut fired = false;
                    let mut calls = 0;
                    let result =
                        recover_session_with(root.path(), &session.id, finish, &mut || {
                            calls += 1;
                            if fault && !fired && calls == (if retired && !finish { 2 } else { 1 })
                            {
                                fired = true;
                                Err(unavailable(
                                    "injected between durable retirement/move and file cleanup",
                                ))
                            } else {
                                Ok(())
                            }
                        });
                    if fault && (retired || finish) {
                        assert!(result.is_err());
                        let archive = root
                            .path()
                            .join("deleted-sessions")
                            .join(&session.id)
                            .join("ledger.db");
                        assert!(archive.exists());
                        assert!(!session.data_dir.join("squad.db").exists());
                        if retired && !finish {
                            let destination = std::fs::read_to_string(
                                session.data_dir.join(".restore-destination"),
                            )
                            .unwrap();
                            let target = root.path().join("sessions").join(destination);
                            assert_eq!(
                                ["a.md", "b.md"]
                                    .iter()
                                    .filter(|name| target.join(name).exists())
                                    .count(),
                                1
                            );
                            assert_eq!(
                                ["a.md", "b.md"]
                                    .iter()
                                    .filter(|name| session.data_dir.join(name).exists())
                                    .count(),
                                1
                            );
                        } else {
                            assert!(
                                session.data_dir.join("a.md").exists()
                                    && session.data_dir.join("b.md").exists()
                            );
                        }
                        assert_eq!(recovery_entries(root.path()).unwrap().len(), 1);
                        recover_session(root.path(), &session.id, finish).unwrap();
                    } else {
                        result.unwrap();
                    }
                    assert!(recovery_entries(root.path()).unwrap().is_empty());
                    if finish {
                        assert!(!session.data_dir.exists());
                        let ledger = squad_store::open(
                            root.path()
                                .join("deleted-sessions")
                                .join(&session.id)
                                .join("ledger.db"),
                        )
                        .unwrap();
                        assert_eq!(
                            ledger
                                .query_row("SELECT count(*) FROM conversation", [], |r| r
                                    .get::<_, i64>(0))
                                .unwrap(),
                            0
                        );
                        assert_eq!(
                            squad_store::accounting::daily(&ledger, "2026-12-04")
                                .unwrap()
                                .spent_micros,
                            42
                        );
                    } else if retired {
                        let rows = list(root.path()).unwrap();
                        let restored = rows.iter().find(|r| r.id != session.id).unwrap();
                        let path = root.path().join("sessions").join(&restored.id);
                        assert_eq!(std::fs::read_to_string(path.join("a.md")).unwrap(), "A");
                        assert_eq!(std::fs::read_to_string(path.join("b.md")).unwrap(), "B");
                        assert!(!session.data_dir.join("squad.db").exists());
                        let old = Connection::open_with_flags(
                            root.path()
                                .join("deleted-sessions")
                                .join(&session.id)
                                .join("ledger.db"),
                            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                        )
                        .unwrap();
                        assert_eq!(
                            old.query_row("SELECT count(*) FROM conversation", [], |r| r
                                .get::<_, i64>(0))
                                .unwrap(),
                            0
                        );
                        assert_eq!(
                            squad_store::accounting::daily(&old, "2026-12-04")
                                .unwrap()
                                .spent_micros,
                            42
                        );
                    } else {
                        assert!(session.data_dir.join("a.md").exists());
                        let db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                        assert_eq!(
                            db.query_row("SELECT count(*) FROM conversation", [], |r| r
                                .get::<_, i64>(0))
                                .unwrap(),
                            1
                        );
                        assert!(!session.data_dir.join(".deleted").exists());
                    }
                }
            }
        }
    }

    #[test]
    fn deletion_outcomes_use_real_files_locks_and_committed_retirement() {
        use squad_tui::session_picker::{DeletionOutcome, SessionNavigation};
        for files in [false, true] {
            for (blocked, collision, interrupted) in [
                (false, false, false),
                (true, false, false),
                (false, true, false),
                (false, false, true),
            ] {
                let root = tempfile::tempdir().unwrap();
                let session = select(root.path(), None, true).unwrap();
                let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
                squad_store::schema::migrate(&mut db).unwrap();
                db.execute_batch("CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('keep until confirmed'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',42,0,0);").unwrap();
                std::fs::write(session.data_dir.join("result.md"), "saved file").unwrap();
                let config = squad_protocol::SquadConfig::load_with_env(
                    &squad_protocol::config::LoadOptions {
                        env_file: None,
                        data_dir: Some(root.path().into()),
                        working_dir: root.path().into(),
                        config_dir: None,
                        default_data_dir: root.path().into(),
                    },
                    &std::collections::BTreeMap::from([(
                        "OPENROUTER_API_KEY".into(),
                        "synthetic".into(),
                    )]),
                )
                .unwrap();
                let nav = Navigation {
                    config,
                    root: root.path().into(),
                };
                if collision {
                    let archive = root.path().join("deleted-sessions").join(&session.id);
                    std::fs::create_dir_all(&archive).unwrap();
                    std::fs::write(archive.join("ledger.db"), "do not replace").unwrap();
                }
                if interrupted {
                    std::fs::write(
                        session.data_dir.join(".deleted"),
                        squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
                    )
                    .unwrap();
                    assert!(squad_store::session_lifecycle::interrupted_deletion(
                        &session.data_dir
                    ));
                }
                let lock = blocked
                    .then(|| SessionLease::acquire(&session.data_dir.join("main.lock")).unwrap());
                let outcome = nav.delete_outcome(&session.id, files);
                if interrupted {
                    assert!(matches!(outcome, DeletionOutcome::Unknown(_)));
                    assert_eq!(
                        db.query_row("SELECT count(*) FROM conversation", [], |r| r
                            .get::<_, i64>(0))
                            .unwrap(),
                        1
                    );
                } else if blocked || collision {
                    assert!(matches!(outcome, DeletionOutcome::Kept(_)));
                    assert!(
                        outcome
                            .notice(&session.id, files)
                            .contains("Nothing deleted")
                    );
                    assert_eq!(
                        db.query_row("SELECT count(*) FROM conversation", [], |r| r
                            .get::<_, i64>(0))
                            .unwrap(),
                        1
                    );
                } else {
                    assert!(matches!(outcome, DeletionOutcome::Deleted));
                    assert_eq!(session.data_dir.join("result.md").exists(), !files);
                    let ledger = squad_store::open(
                        root.path()
                            .join("deleted-sessions")
                            .join(&session.id)
                            .join("ledger.db"),
                    )
                    .unwrap();
                    assert_eq!(
                        squad_store::accounting::daily(&ledger, "2026-12-04")
                            .unwrap()
                            .spent_micros,
                        42
                    );
                }
                drop(lock);
            }
        }
    }

    #[test]
    fn deletion_checkpoint_error_reports_retired_conversation_and_remaining_files() {
        use squad_tui::session_picker::{DeletionOutcome, SessionNavigation};
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        db.execute_batch(
            "CREATE TABLE conversation(text TEXT); INSERT INTO conversation VALUES ('original');",
        )
        .unwrap();
        std::fs::write(session.data_dir.join("result.md"), "retained").unwrap();
        let config = squad_protocol::SquadConfig::load_with_env(
            &squad_protocol::config::LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &std::collections::BTreeMap::from([("OPENROUTER_API_KEY".into(), "synthetic".into())]),
        )
        .unwrap();
        db.execute_batch("BEGIN; SELECT * FROM conversation;")
            .unwrap();
        let nav = Navigation {
            config,
            root: root.path().into(),
        };
        let outcome = nav.delete_outcome(&session.id, true);
        assert!(
            matches!(outcome, DeletionOutcome::Retired(_)),
            "{outcome:?}"
        );
        assert!(
            outcome.retired(),
            "discard the unsent draft after retirement"
        );
        assert!(
            outcome
                .notice(&session.id, true)
                .contains("Conversation deleted")
        );
        assert!(
            !outcome
                .notice(&session.id, true)
                .contains("Nothing deleted")
        );
        db.execute_batch("ROLLBACK").unwrap();
        assert!(session.data_dir.join("result.md").exists());
        assert_eq!(
            db.query_row("SELECT count(*) FROM conversation", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn picker_preserves_microdollars_and_separate_session_ledgers() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',1,0,0);").unwrap();
        let fresh = select(root.path(), None, true).unwrap();
        let mut fresh_db = squad_store::open(fresh.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut fresh_db).unwrap();
        assert_eq!(
            squad_store::accounting::daily(&db, "2026-12-04")
                .unwrap()
                .spent_micros,
            1
        );
        assert_eq!(
            squad_store::accounting::daily(&fresh_db, "2026-12-04")
                .unwrap()
                .spent_micros,
            0
        );
        drop(fresh_db);
        drop(db);
        let config = squad_protocol::SquadConfig::load_with_env(
            &squad_protocol::config::LoadOptions {
                env_file: Some("/dev/null".into()),
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-only".into(),
            )]),
        )
        .unwrap();
        let navigation = Navigation {
            config,
            root: root.path().into(),
        };
        let rows = squad_tui::session_picker::SessionNavigation::list(&navigation).unwrap();
        assert_eq!(rows.len(), 2);
        let spent = rows.iter().find(|row| row.id == session.id).unwrap();
        assert!(spent.label.ends_with(" · $0.000001"), "{}", spent.label);
        let empty = rows.iter().find(|row| row.id == fresh.id).unwrap();
        assert!(empty.label.ends_with(" · $0.000000"), "{}", empty.label);
    }

    #[test]
    fn deletion_receipt_requires_a_transactional_recovery_decision() {
        let root = tempfile::tempdir().unwrap();
        // Selection-only and older stores can predate the lifecycle table.
        let session = select(root.path(), None, true).unwrap();
        assert!(DeleteReceipt::claim(&session.data_dir).is_err());
        assert!(!session.data_dir.join(".deleted").exists());
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        assert!(DeleteReceipt::claim(&session.data_dir).is_ok());
    }

    #[test]
    fn exclusive_delete_receipt_conflict_preserves_rows_and_the_other_receipt() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        db.execute_batch("CREATE TABLE protected_payload(value TEXT); INSERT INTO protected_payload VALUES ('keep'); INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-03',42,0,0);").unwrap();
        drop(db);
        // The first attempt has exclusively claimed its reservation but has
        // not scrubbed. Replacing the pathname simulates another receipt owner.
        let first = DeleteReceipt::claim(&session.data_dir).unwrap();
        std::fs::remove_file(&first.path).unwrap();
        std::fs::write(&first.path, "DO_NOT_REPLACE_OR_REMOVE").unwrap();
        assert!(DeleteReceipt::claim(&session.data_dir).is_err());
        drop(first);
        assert_eq!(
            std::fs::read_to_string(session.data_dir.join(".deleted")).unwrap(),
            "DO_NOT_REPLACE_OR_REMOVE"
        );
        let db = crate::export::open_readonly(&session.data_dir).unwrap();
        assert_eq!(
            db.query_row("SELECT value FROM protected_payload", [], |row| row
                .get::<_, String>(0))
                .unwrap(),
            "keep"
        );
        assert_eq!(
            db.query_row("SELECT spent_micros FROM spend_daily", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            42
        );
        assert_eq!(
            db.query_row("SELECT deleted FROM session_lifecycle", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[test]
    fn resume_rejects_empty_saved_resolution_without_substituting_launch_roster() {
        let root = tempfile::tempdir().unwrap();
        let options = squad_protocol::config::LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().into()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let mut config = squad_protocol::SquadConfig::load_with_env(
            &options,
            &std::collections::BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                ("SQUAD_MODEL_LAUNCH".into(), "fixture/launch".into()),
                ("SQUAD_JUDGE_MODEL".into(), "fixture/judge".into()),
            ]),
        )
        .unwrap();
        let db = Connection::open(root.path().join("squad.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE startup_resolution (id INTEGER PRIMARY KEY, snapshot_json TEXT NOT NULL)",
        )
        .unwrap();
        let snapshot = serde_json::json!({
            "catalog": {"fetched_at": 0, "models": {}},
            "cached": false,
            "members": [],
            "judge": {"nick": "judge", "configured": "fixture/saved", "model": null, "error": null, "probes": [], "free": true},
            "diagnostics": []
        });
        db.execute(
            "INSERT INTO startup_resolution VALUES (1, ?1)",
            [snapshot.to_string()],
        )
        .unwrap();
        let error = restore_config(&mut config).unwrap_err();
        assert_eq!(error.code, ErrorCode::UNAVAILABLE);
        assert!(error.message.contains("Saved session has no members"));
        assert!(error.message.contains("Choose another session"));
        assert_eq!(config.agents.len(), 1);
        assert_eq!(config.agents[0].model, "fixture/launch");
        assert_eq!(config.judge.model, "fixture/judge");
    }
    #[cfg(unix)]
    #[test]
    fn session_lease_unlocks_while_an_inherited_descriptor_is_still_open() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("sessions.lock");
        let lock = SessionLease::acquire(&path).unwrap();
        // dup and fork both retain the same open file description. CLOEXEC
        // does not release a forked child's descriptor until that child execs.
        let inherited = lock.0.file().try_clone().unwrap();
        drop(lock);
        let replacement = SessionLease::acquire(&path);
        assert!(
            replacement.is_ok(),
            "scope exit must release the lease even before the inherited descriptor closes"
        );
        drop(inherited);
    }

    #[test]
    fn startup_discard_receipt_finishes_index_cleanup_after_folder_removal() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let receipt = root.path().join(format!(".startup-discard-{}", session.id));
        std::fs::write(&receipt, []).unwrap();
        std::fs::remove_dir_all(&session.data_dir).unwrap();
        assert!(list(root.path()).unwrap().is_empty());
        assert!(!receipt.exists());
    }

    #[test]
    fn review_live_startup_survives_discovery_before_room_lock() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let _allocation = StartupAllocation::new(root.path(), &session);
        let rows = list(root.path()).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(session.data_dir.exists());
    }

    #[test]
    fn hard_startup_exit_is_pruned_after_the_room_lock_is_released() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        // Simulate a dead owner: its marker survives, but no startup lease does.
        std::fs::write(session.data_dir.join(".startup-pending"), []).unwrap();
        let lock = RoomLock::acquire(&session.data_dir.join("main.lock")).unwrap();
        assert_eq!(
            list(root.path()).unwrap().len(),
            1,
            "live startup is retained"
        );
        drop(lock);
        assert!(
            list(root.path()).unwrap().is_empty(),
            "dead empty startup cannot be resumed"
        );
        assert!(!session.data_dir.exists());
    }

    #[test]
    fn rebuild_keeps_bad_stores_and_missing_metadata_visible() {
        let root = tempfile::tempdir().unwrap();
        let good = select(root.path(), None, true).unwrap();
        let broken = allocate(root.path()).unwrap();
        std::fs::write(broken.data_dir.join("squad.db"), b"bad sqlite").unwrap();
        let missing = allocate(root.path()).unwrap();
        drop(squad_store::open(missing.data_dir.join("squad.db")).unwrap());
        std::fs::remove_file(root.path().join("sessions.db")).unwrap();
        let recovered = select(root.path(), Some(""), false).unwrap();
        assert_eq!(recovered.id, good.id);
        for dir in [&broken.data_dir, &missing.data_dir] {
            assert!(
                recovered
                    .notices
                    .iter()
                    .any(|n| n.contains(&dir.display().to_string())
                        && n.contains("damaged")
                        && n.contains("Fix: restore")),
                "{:?}",
                recovered.notices
            );
        }
        let rows = list(root.path()).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows.iter().filter(|row| row.damaged).count(), 2);
    }
    #[test]
    fn normal_select_reuses_index_and_folder_changes_rebuild() {
        let root = tempfile::tempdir().unwrap();
        let first = select(root.path(), None, true).unwrap();
        let second = select(root.path(), None, true).unwrap();
        SYNC_TRACE.with(|t| t.borrow_mut().clear());
        assert_eq!(select(root.path(), None, false).unwrap().id, second.id);
        SYNC_TRACE.with(|t| assert!(!t.borrow().contains(&PathBuf::from("store_open"))));
        std::fs::remove_dir_all(second.data_dir).unwrap();
        assert_eq!(select(root.path(), None, false).unwrap().id, first.id);
        let added = allocate(root.path()).unwrap();
        metadata(&added, i64::MAX).unwrap();
        assert_eq!(select(root.path(), None, false).unwrap().id, added.id);
    }
    #[test]
    fn migration_notice_explains_older_binary_behavior() {
        let root = tempfile::tempdir().unwrap();
        drop(squad_store::open(root.path().join("squad.db")).unwrap());
        let session = select(root.path(), Some(""), false).unwrap();
        assert!(session.notices.iter().any(|n| {
            n.contains("older Squad binary would start a fresh, empty room")
                && n.contains("would not see these sessions")
        }));
        assert!(
            session
                .notices
                .iter()
                .any(|n| n.contains(&format!("squad -r {}", session.id)))
        );
    }
    #[test]
    fn interrupted_rename_cleans_empty_sidecars_but_preserves_data() {
        for nonempty in [false, true] {
            let root = tempfile::tempdir().unwrap();
            drop(squad_store::open(root.path().join("squad.db.pre-sessions")).unwrap());
            marker(root.path(), &uuid::Uuid::now_v7().to_string()).unwrap();
            let bytes = if nonempty {
                &b"uncheckpointed"[..]
            } else {
                &b""[..]
            };
            std::fs::write(root.path().join("squad.db-wal"), bytes).unwrap();
            std::fs::write(root.path().join("squad.db-shm"), b"sidecar").unwrap();
            let result = select(root.path(), Some(""), false);
            if nonempty {
                assert!(result.is_err());
                assert_eq!(
                    std::fs::read(root.path().join("squad.db-wal")).unwrap(),
                    bytes
                );
                assert!(root.path().join("squad.db-shm").exists());
            } else {
                result.unwrap();
                assert!(!root.path().join("squad.db-wal").exists());
                assert!(!root.path().join("squad.db-shm").exists());
            }
        }
    }
    #[test]
    fn migration_validates_and_syncs_before_publication() {
        let root = tempfile::tempdir().unwrap();
        drop(squad_store::open(root.path().join("squad.db")).unwrap());
        SYNC_TRACE.with(|t| t.borrow_mut().clear());
        let session = select(root.path(), Some(""), false).unwrap();
        let expected = vec![
            PathBuf::from("integrity_check"),
            session.data_dir.join("squad.db"),
            session.data_dir.clone(),
            root.path().join("sessions"),
            root.path().to_owned(),
        ];
        SYNC_TRACE.with(|t| {
            let trace = t.borrow();
            let start = trace.iter().position(|p| p == &expected[0]).unwrap();
            assert_eq!(&trace[start..start + expected.len()], expected.as_slice());
            assert!(
                trace
                    .iter()
                    .position(|p| p == Path::new("index_publish"))
                    .unwrap()
                    > start + expected.len()
            );
        });
    }
    #[test]
    fn invalid_copy_is_rejected() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("squad.db");
        std::fs::write(&path, b"broken sqlite database").unwrap();
        assert!(validate_copy(&path).is_err());
    }
    #[test]
    fn missing_migration_source_is_never_created_empty() {
        let root = tempfile::tempdir().unwrap();
        marker(root.path(), &uuid::Uuid::now_v7().to_string()).unwrap();
        assert!(select(root.path(), Some(""), false).is_err());
        assert!(!root.path().join("squad.db.pre-sessions").exists());
    }
    #[test]
    fn interrupted_rename_reuses_migration_id() {
        let root = tempfile::tempdir().unwrap();
        drop(squad_store::open(root.path().join("squad.db.pre-sessions")).unwrap());
        let id = uuid::Uuid::now_v7().to_string();
        marker(root.path(), &id).unwrap();
        let session = select(root.path(), Some(""), false).unwrap();
        assert_eq!(session.id, id);
        assert!(!root.path().join("squad.db").exists());
        assert_eq!(select(root.path(), Some(""), false).unwrap().id, id);
    }
}
