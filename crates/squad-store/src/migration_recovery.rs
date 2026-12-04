//! Consistent, private recovery images, published before any upgrade DDL.
use rusqlite::{
    Connection, OpenFlags,
    backup::{Backup, StepResult},
};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

pub(crate) fn failure() -> rusqlite::Error {
    rusqlite::Error::InvalidParameterName("squad-migration-recovery".into())
}
fn io_error(error: std::io::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(error))
}
fn main_path(connection: &Connection) -> rusqlite::Result<Option<PathBuf>> {
    let bytes = connection.query_row(
        "SELECT file FROM pragma_database_list WHERE name='main'",
        [],
        |row| match row.get_ref(0)? {
            rusqlite::types::ValueRef::Text(value) => Ok(value.to_vec()),
            _ => Err(rusqlite::Error::InvalidQuery),
        },
    )?;
    if bytes.is_empty() {
        return Ok(None);
    }
    #[cfg(unix)]
    let name = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(bytes)
    };
    #[cfg(not(unix))]
    let name = OsString::from(String::from_utf8(bytes).map_err(|_| rusqlite::Error::InvalidQuery)?);
    Ok(Some(PathBuf::from(name)))
}

/// The caller holds BEGIN IMMEDIATE but has not changed any schema or rows.
/// Back up through a second read connection: SQLite rejects backup from the
/// connection holding a write transaction. The caller's lock prevents another
/// writer from committing between its version check and this WAL-aware image.
pub(crate) fn create(
    connection: &Connection,
    from: i64,
    to: i64,
    checkpoint: &mut impl FnMut(&str) -> rusqlite::Result<()>,
) -> rusqlite::Result<Option<PathBuf>> {
    let Some(source) = main_path(connection)? else {
        return Ok(None);
    };
    let parent = source.parent().unwrap_or(Path::new("."));
    // tempfile creates this exclusive sibling with mode 0600 from the start.
    let scratch = tempfile::Builder::new()
        .prefix(".squad-recovery-")
        .tempfile_in(parent)
        .map_err(io_error)?;
    checkpoint("copy_created")?;
    let reader = Connection::open_with_flags(
        &source,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    reader.busy_timeout(std::time::Duration::from_secs(5))?;
    let mut wal_name = source.as_os_str().to_owned();
    wal_name.push("-wal");
    let live_wal = match std::fs::metadata(Path::new(&wal_name)) {
        Ok(metadata) => metadata.len() > 32,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => return Err(io_error(error)),
    };
    if live_wal {
        // Committed WAL pages are part of the database. A main-file-only copy
        // would silently omit them, so use SQLite's consistent snapshot API.
        let mut destination = Connection::open_with_flags(
            scratch.path(),
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        destination.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL;")?;
        {
            let backup = Backup::new(&reader, &mut destination)?;
            loop {
                match backup.step(64)? {
                    StepResult::Done => {
                        checkpoint("copy_chunk")?;
                        break;
                    }
                    StepResult::More => checkpoint("copy_chunk")?,
                    _ => return Err(failure()),
                }
            }
        }
        destination.execute_batch("PRAGMA journal_mode=DELETE;")?;
        destination.close().map_err(|(_, error)| error)?;
    } else {
        // A closed/checkpointed beta store needs no page rewriting: preserve
        // its exact bytes, including the WAL-format header, for rollback.
        use std::io::{Read, Write};
        let mut input = std::fs::File::open(&source).map_err(io_error)?;
        let mut output = scratch.as_file();
        let mut buffer = [0_u8; 65536];
        loop {
            let count = input.read(&mut buffer).map_err(io_error)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count]).map_err(io_error)?;
            checkpoint("copy_chunk")?;
        }
        output.flush().map_err(io_error)?;
    }
    // Reopen the completed image independently before it can authorize DDL.
    // Read-only verification preserves a raw beta image byte for byte.
    let verified = Connection::open_with_flags(
        scratch.path(),
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    let version: i64 = verified.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let integrity: String = verified.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if version != from || integrity != "ok" {
        return Err(failure());
    }
    verified.close().map_err(|(_, error)| error)?;
    checkpoint("copy_verified")?;
    checkpoint("copy_complete")?;
    scratch.as_file().sync_all().map_err(io_error)?;
    checkpoint("copy_file_synced")?;
    let nonce = scratch
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix(".squad-recovery-"))
        .ok_or(rusqlite::Error::InvalidQuery)?;
    let mut filename = source
        .file_name()
        .ok_or(rusqlite::Error::InvalidQuery)?
        .to_os_string();
    filename.push(format!(".recovery-v{from}-before-v{to}-{nonce}.db"));
    let published = parent.join(filename);
    let file = scratch
        .persist_noclobber(&published)
        .map_err(|error| io_error(error.error))?;
    drop(file);
    checkpoint("copy_published")?;
    crate::document::sync_parent(&published).map_err(io_error)?;
    checkpoint("copy_directory_synced")?;
    Ok(Some(published))
}
