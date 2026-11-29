//! Session selection happens before opening a room; runtime recovery is unchanged.
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use squad_core::room::RoomError;
use squad_protocol::ErrorCode;
use squad_store::room_lock::RoomLock;

#[derive(Debug)]
pub struct Session {
    pub id: String,
    pub data_dir: PathBuf,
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
    builder.create(path).map_err(unavailable)?;
    if !path.is_dir() {
        return Err(unavailable("application path must be a directory"));
    }
    Ok(())
}

/// `None` creates only for an interactive launch. `Some("")` means newest.
/// One-shot commands always select an existing session. Index writes serialize
/// selection/migration; the runtime retains its own per-session room lock.
pub fn select(root: &Path, resume: Option<&str>, interactive: bool) -> Result<Session, RoomError> {
    private_dir(root)?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let _index_lock = loop {
        match RoomLock::acquire(&root.join("sessions.lock")) {
            Ok(lock) => break lock,
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) => return Err(unavailable(error)),
        }
    };
    let mut index = Connection::open(root.join("sessions.db")).map_err(unavailable)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            root.join("sessions.db"),
            std::fs::Permissions::from_mode(0o600),
        )
        .map_err(unavailable)?;
    }
    index.execute_batch("PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS sessions(id TEXT PRIMARY KEY, opened INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS migration(done INTEGER PRIMARY KEY);").map_err(unavailable)?;
    let tx = index.transaction().map_err(unavailable)?;
    let migrated: bool = tx
        .query_row("SELECT EXISTS(SELECT 1 FROM migration)", [], |r| r.get(0))
        .map_err(unavailable)?;
    if !migrated {
        if root.join("squad.db").exists() {
            let _legacy_lock = RoomLock::acquire(&root.join("main.lock")).map_err(unavailable)?;
            let session = allocate(root)?;
            // VACUUM INTO includes committed WAL content in a consistent snapshot.
            // Keep the original untouched as an upgrade backup. Only the index
            // transaction publishes the copy; an interrupted copy is never selected.
            let legacy = Connection::open(root.join("squad.db")).map_err(unavailable)?;
            legacy
                .execute(
                    "VACUUM INTO ?",
                    [session.data_dir.join("squad.db").to_string_lossy().as_ref()],
                )
                .map_err(unavailable)?;
            private_database(&session.data_dir.join("squad.db"))?;
            tx.execute(
                "INSERT INTO sessions VALUES (?, ?)",
                rusqlite::params![session.id, chrono::Utc::now().timestamp_millis()],
            )
            .map_err(unavailable)?;
        }
        tx.execute("INSERT INTO migration VALUES (1)", [])
            .map_err(unavailable)?;
    }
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
            let mut message = String::from(
                "SESSION_NOT_FOUND: Unknown or ambiguous session (prefixes require at least 8 characters). Recent sessions:",
            );
            for (id, opened) in sessions.iter().take(5) {
                let date = chrono::DateTime::from_timestamp_millis(*opened)
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default();
                message.push_str(&format!(
                    "\n{id}  {date}  {}",
                    first_prompt(&root.join("sessions").join(id))
                        .unwrap_or_else(|_| "(prompt unavailable)".into())
                ));
            }
            return Err(RoomError::new(ErrorCode::SESSION_NOT_FOUND, message));
        };
        Session {
            id: id.clone(),
            data_dir: root.join("sessions").join(id),
        }
    };
    let opened = chrono::Utc::now()
        .timestamp_millis()
        .max(sessions.first().map_or(0, |(_, t)| t + 1));
    tx.execute(
        "UPDATE sessions SET opened=? WHERE id=?",
        rusqlite::params![opened, session.id],
    )
    .map_err(unavailable)?;
    tx.commit().map_err(unavailable)?;
    Ok(session)
}

fn allocate(root: &Path) -> Result<Session, RoomError> {
    let id = uuid::Uuid::now_v7().to_string();
    let data_dir = root.join("sessions").join(&id);
    private_dir(&root.join("sessions"))?;
    private_dir(&data_dir)?;
    Ok(Session { id, data_dir })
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
fn first_prompt(dir: &Path) -> Result<String, RoomError> {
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
