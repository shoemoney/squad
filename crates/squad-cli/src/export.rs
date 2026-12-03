//! Read-only store adapter: never calls Store::open (which configures a writer).
use crate::args::Export;
use rusqlite::{Connection, OpenFlags};
use std::{io::Write, path::Path};

pub fn open_readonly(data_dir: &Path) -> rusqlite::Result<Connection> {
    let db = Connection::open_with_flags(
        data_dir.join("squad.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(db)
}
pub fn run(
    data_dir: &Path,
    args: &Export,
    stdout: &mut dyn Write,
) -> Result<(), squad_core::room::RoomError> {
    let markdown = squad_core::room::export_offline(data_dir, "main", args.scope.clone(), args.id)?;
    if let Some(path) = &args.output {
        let markdown = squad_core::export::saved_document(
            &squad_core::export::StoreExportSource::new(data_dir.join("squad.db")),
            args.scope.clone(),
            args.id,
        )
        .map_err(|error| {
            squad_core::room::RoomError::new(
                squad_protocol::ErrorCode::INVALID_REFERENCE,
                error.to_string(),
            )
        })?;
        write_private(path, markdown.as_bytes()).map_err(|_| {
            squad_core::room::RoomError::new(
                squad_protocol::ErrorCode::DATA_DIR_NOT_WRITABLE,
                format!("Could not write export: {}.", path.display()),
            )
        })?;
        writeln!(stdout, "{}", path.display())
    } else {
        write!(stdout, "{}", squad_tui::markdown::sanitize(&markdown))
    }
    .map_err(|_| {
        squad_core::room::RoomError::new(
            squad_protocol::ErrorCode::UNAVAILABLE,
            "Could not write export output.",
        )
    })
}

pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let mut file = options.open(path)?;
    // Tighten an existing destination before private content reaches its inode.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    file.set_len(0)?;
    file.write_all(bytes)?;
    file.flush()
}

/// JSON paths must preserve the original filesystem name. json!(Path) panics
/// when serde rejects a non-Unicode path, so validate before writing an export.
pub(crate) fn json_path(path: &Path) -> Result<&str, crate::room_api::RoomError> {
    path.to_str().ok_or_else(|| crate::room_api::RoomError {
        code: squad_protocol::ErrorCode::INVALID_REFERENCE,
        message: "Could not export report. The report path is not valid UTF-8.".into(),
        retryable: false,
    })
}

#[cfg(all(test, unix))]
mod path_tests {
    #[test]
    fn private_export_tightens_existing_permissions_and_refuses_symlinks() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("report.md");
        std::fs::write(&path, "old longer content").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        super::write_private(&path, b"private").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"private");
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let link = root.path().join("link.md");
        symlink(&path, &link).unwrap();
        assert!(super::write_private(&link, b"replaced").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"private");
    }

    #[test]
    fn json_paths_return_a_clear_error_for_non_unicode_names() {
        use std::os::unix::ffi::OsStringExt;
        let path =
            std::path::PathBuf::from(std::ffi::OsString::from_vec(b"report-\xff.md".to_vec()));
        assert!(
            super::json_path(&path)
                .unwrap_err()
                .message
                .contains("path is not valid UTF-8")
        );
        assert_eq!(
            super::json_path(std::path::Path::new("résumé.md")).unwrap(),
            "résumé.md"
        );
    }
}
