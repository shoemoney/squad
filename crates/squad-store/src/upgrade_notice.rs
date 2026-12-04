//! Durable disclosure facts. Reading or rendering never acknowledges a notice.
use rusqlite::{Connection, OptionalExtension};
use std::path::PathBuf;

/// Pending facts plus a fresh filesystem check. Missing copies are never offered
/// as usable paths. `text` includes the shared numbered rollback walkthrough.
#[derive(Clone, Debug)]
pub struct PendingUpgradeNotice {
    pub from_version: i64,
    pub to_version: i64,
    pub created_at: String,
    pub recovery_copy: Option<PathBuf>,
    pub recovery_problem: Option<String>,
    pub text: String,
}

pub fn pending_upgrade_notice(db: &Connection) -> rusqlite::Result<Option<PendingUpgradeNotice>> {
    let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='upgrade_notice_pending')", [], |r| r.get(0))?;
    if !exists {
        return Ok(None);
    }
    let facts = db.query_row("SELECT from_version,to_version,recovery_path,copy_error,created_at FROM upgrade_notice_pending WHERE singleton=1", [], |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,Option<Vec<u8>>>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,String>(4)?))).optional()?;
    let Some((from_version, to_version, bytes, mut recovery_problem, created_at)) = facts else {
        return Ok(None);
    };
    let path = bytes.map(decode_path).transpose()?;
    let recovery_copy = match path {
        Some(path) => match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => Some(path),
            Ok(_) => {
                recovery_problem = Some("Recovery copy is no longer a regular file. Keep this session unchanged and locate your recovery copy before rollback.".into());
                None
            }
            Err(error) => {
                recovery_problem = Some(format!(
                    "Recovery copy is unavailable ({error}). Keep this session unchanged and locate your recovery copy before rollback."
                ));
                None
            }
        },
        None => None,
    };
    let detail = match &recovery_copy {
        Some(path) => format!("Recovery copy: {:?}.", path.as_os_str()),
        None => recovery_problem
            .clone()
            .unwrap_or_else(|| "Recovery copy is unavailable.".into()),
    };
    let text = format!(
        "Session upgraded from saved-data version {from_version} to {to_version}. {detail}\n{}",
        crate::schema::ROLLBACK_STEPS
    );
    Ok(Some(PendingUpgradeNotice {
        from_version,
        to_version,
        created_at,
        recovery_copy,
        recovery_problem,
        text,
    }))
}

/// Only an explicit user action should call this. Repeating it is harmless.
pub fn acknowledge_upgrade_notice(db: &Connection) -> rusqlite::Result<()> {
    let exists: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='upgrade_notice_pending')", [], |r| r.get(0))?;
    if exists {
        db.execute("DELETE FROM upgrade_notice_pending WHERE singleton=1", [])?;
    }
    Ok(())
}

pub(crate) fn record(
    db: &Connection,
    from: i64,
    to: i64,
    path: &std::path::Path,
) -> rusqlite::Result<()> {
    db.execute("INSERT INTO upgrade_notice_pending(singleton,from_version,to_version,recovery_path,copy_error,created_at) VALUES(1,?1,?2,?3,NULL,strftime('%Y-%m-%dT%H:%M:%fZ','now')) ON CONFLICT(singleton) DO NOTHING", rusqlite::params![from,to,path.as_os_str().as_encoded_bytes()])?;
    Ok(())
}
fn decode_path(bytes: Vec<u8>) -> rusqlite::Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Ok(std::ffi::OsString::from_vec(bytes).into())
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes)
            .map(PathBuf::from)
            .map_err(|_| rusqlite::Error::InvalidQuery)
    }
}
