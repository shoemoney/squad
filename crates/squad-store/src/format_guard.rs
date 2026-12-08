//! Read format headers without opening SQLite or creating WAL auxiliaries.
use std::{
    io::{Read, Seek, SeekFrom},
    path::Path,
};
fn error(e: std::io::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(e))
}
fn read_file(path: &Path) -> rusqlite::Result<Option<std::fs::File>> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    match options.open(path) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(error(e)),
    }
}
fn version(page: &[u8]) -> rusqlite::Result<()> {
    if page.len() < 64 || &page[..16] != b"SQLite format 3\0" {
        return Ok(());
    }
    let version = u32::from_be_bytes([page[60], page[61], page[62], page[63]]);
    if i64::from(version) > crate::schema::CURRENT_VERSION {
        return Err(rusqlite::Error::InvalidParameterName(
            "squad-newer-schema".into(),
        ));
    }
    Ok(())
}
/// Conservative fence: even an uncommitted future page-one WAL frame refuses.
/// Reading never configures SQLite, chmods files, checkpoints, or takes locks.
pub fn check(path: &Path) -> rusqlite::Result<()> {
    if path == Path::new(":memory:") {
        return Ok(());
    }
    let Some(mut file) = read_file(path)? else {
        return Ok(());
    };
    if file.metadata().map_err(error)?.len() == 0 {
        return Ok(());
    }
    let mut header = [0; 100];
    let count = file.read(&mut header).map_err(error)?;
    version(&header[..count])?;
    let mut name = path.as_os_str().to_owned();
    name.push("-wal");
    let Some(mut wal) = read_file(Path::new(&name))? else {
        return Ok(());
    };
    if wal.metadata().map_err(error)?.len() == 0 {
        return Ok(());
    }
    let mut wal_header = [0; 32];
    if wal.read_exact(&mut wal_header).is_err() {
        return Ok(());
    }
    let size =
        u32::from_be_bytes([wal_header[8], wal_header[9], wal_header[10], wal_header[11]]) as usize;
    if !(512..=65536).contains(&size) || !size.is_power_of_two() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut frame = [0; 24];
    loop {
        match wal.read_exact(&mut frame) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(error(e)),
        }
        if frame[8..16] != wal_header[16..24] {
            break;
        }
        if u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]) == 1 {
            let mut page = [0; 100];
            let count = wal.read(&mut page).map_err(error)?;
            version(&page[..count])?;
            if count < 100 {
                break;
            }
            wal.seek(SeekFrom::Current((size - 100) as i64))
                .map_err(error)?;
        } else {
            wal.seek(SeekFrom::Current(size as i64)).map_err(error)?;
        }
    }
    Ok(())
}

/// Fence a managed root before probes, index rebuilding, or legacy conversion.
pub fn check_directory(root: &Path) -> rusqlite::Result<()> {
    check(&root.join("squad.db"))?;
    for (folder, filename) in [("sessions", "squad.db"), ("deleted-sessions", "ledger.db")] {
        match std::fs::read_dir(root.join(folder)) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry.map_err(error)?;
                    if entry.file_type().map_err(error)?.is_dir() {
                        check(&entry.path().join(filename))?;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(error(e)),
        }
    }
    Ok(())
}
pub fn check_directory_for_user(root: &Path) -> crate::Result<()> {
    let check_path = |path: std::path::PathBuf| {
        check(&path).map_err(|error| crate::StoreError::from(error).at_path(&path))
    };
    check_path(root.join("squad.db"))?;
    for (folder, filename) in [("sessions", "squad.db"), ("deleted-sessions", "ledger.db")] {
        match std::fs::read_dir(root.join(folder)) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry.map_err(|e| crate::StoreError::from(error(e)))?;
                    if entry
                        .file_type()
                        .map_err(|e| crate::StoreError::from(error(e)))?
                        .is_dir()
                    {
                        check_path(entry.path().join(filename))?;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(crate::StoreError::from(error(e))),
        }
    }
    Ok(())
}
