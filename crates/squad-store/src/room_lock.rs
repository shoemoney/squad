use fs2::FileExt;
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
/// The descriptor owns the advisory lock; dropping it releases the room.
pub struct RoomLock(File);
impl Drop for RoomLock {
    fn drop(&mut self) {
        // A concurrent fork can retain a duplicate until exec. Ownership ends here,
        // rather than when that last descriptor happens to close.
        let _ = FileExt::unlock(&self.0);
    }
}
impl RoomLock {
    pub fn acquire(path: &Path) -> std::io::Result<Self> {
        Self::lock(path, false)
    }
    /// Queue a short metadata critical section without a polling deadline.
    pub fn acquire_blocking(path: &Path) -> std::io::Result<Self> {
        Self::lock(path, true)
    }
    fn lock(path: &Path, blocking: bool) -> std::io::Result<Self> {
        let mut options = OpenOptions::new();
        options.create(true).truncate(false).read(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .mode(0o600)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let mut file = options.open(path)?;
        if !file.metadata()?.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Room lock must be a regular file.",
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        let acquired = if blocking {
            file.lock_exclusive()
        } else {
            file.try_lock_exclusive()
        };
        if let Err(error) = acquired {
            if error.kind() != std::io::ErrorKind::WouldBlock {
                return Err(error);
            }
            let mut pid = String::new();
            file.read_to_string(&mut pid)?;
            let pid = pid
                .trim()
                .parse::<u32>()
                .map(|n| n.to_string())
                .unwrap_or_else(|_| "unknown".into());
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                format!("Room main is already open in another squad process (pid {pid})."),
            ));
        }
        file.set_len(0)?;
        file.seek(SeekFrom::Start(0))?;
        write!(file, "{}", std::process::id())?;
        file.sync_all()?;
        Ok(Self(file))
    }
    pub fn file(&self) -> &File {
        &self.0
    }
}
