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

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    // mode() applies only on creation; tighten existing files without adding permissions.
    let mut file = options.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = file.metadata()?.permissions().mode() & 0o600;
        file.set_permissions(std::fs::Permissions::from_mode(mode))?;
    }
    file.write_all(bytes)?;
    file.flush()
}
