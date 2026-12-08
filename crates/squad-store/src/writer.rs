//! One owning SQLite writer thread. Jobs never execute on executor threads.
use crate::{Result, StoreError};
use rusqlite::Connection;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
#[derive(Debug)]
pub enum RoomOpenError {
    Lock(std::io::Error),
    Store(StoreError),
}
impl std::fmt::Display for RoomOpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Lock(e) => e.fmt(f),
            Self::Store(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for RoomOpenError {}
impl From<StoreError> for RoomOpenError {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}
type Observer = Box<dyn FnMut(&Connection) -> Result<()> + Send>;
type Job = Box<dyn FnOnce(&mut Connection) + Send>;
enum Message {
    Job(Job),
    Close(mpsc::SyncSender<()>),
}
#[derive(Clone)]
pub struct Store {
    sender: Arc<mpsc::Sender<Message>>,
    vacuum_pending: Arc<AtomicBool>,
    path: Arc<std::path::PathBuf>,
    errors: Arc<std::sync::Mutex<Option<String>>>,
    upgrade_notice: Option<Arc<String>>,
    recovery_copy: Option<Arc<std::path::PathBuf>>,
    observer: Arc<std::sync::Mutex<Option<Observer>>>,
}
impl Store {
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        Self::with_lock(path.as_ref(), None)
    }
    /// The writer owns the lock until all queued jobs finish and SQLite closes.
    pub fn open_room(data_dir: &std::path::Path) -> std::result::Result<Self, RoomOpenError> {
        crate::format_guard::check(&data_dir.join("squad.db"))
            .map_err(|error| StoreError::from(error).at_path(&data_dir.join("squad.db")))
            .map_err(RoomOpenError::Store)?;
        crate::session_lifecycle::ensure_resumable(data_dir).map_err(RoomOpenError::Store)?;
        crate::open::private_dir(data_dir).map_err(RoomOpenError::Lock)?;
        let lock = crate::room_lock::RoomLock::acquire(&data_dir.join("main.lock"))
            .map_err(RoomOpenError::Lock)?;
        Self::with_lock(&data_dir.join("squad.db"), Some(lock)).map_err(RoomOpenError::Store)
    }
    fn with_lock(path: &std::path::Path, lock: Option<crate::room_lock::RoomLock>) -> Result<Self> {
        Self::connect(path, lock).map_err(|error| error.at_path(path))
    }
    fn connect(path: &std::path::Path, lock: Option<crate::room_lock::RoomLock>) -> Result<Self> {
        crate::format_guard::check(path)?;
        if path != std::path::Path::new(":memory:")
            && let Some(dir) = path.parent()
        {
            crate::session_lifecycle::ensure_resumable(dir)?;
        }
        let mut connection = crate::open(path)?;
        let upgrade_notice = crate::schema::migrate_with_notice(&mut connection)?;
        let pending_notice = crate::upgrade_notice::pending_upgrade_notice(&connection)?;
        if let Some(notice) = &pending_notice {
            crate::schema::show_upgrade_notice(&notice.text);
        }
        connection.execute_batch("INSERT OR IGNORE INTO room_meta VALUES ('main',2,1,1,1,NULL); INSERT OR IGNORE INTO vars(name,value) VALUES ('ROUNDS',10),('GRILL_ROUNDS',2),('CENSUS_PASSES',2);")?;
        let (sender, receiver) = mpsc::channel::<Message>();
        let vacuum_pending = Arc::new(AtomicBool::new(false));
        let retry_vacuum = vacuum_pending.clone();
        std::thread::Builder::new()
            .name("squad-writer".into())
            .spawn(move || {
                let room_lock = lock;
                let mut closed_by = None;
                while let Ok(message) = receiver.recv() {
                    match message {
                        Message::Job(job) => {
                            if retry_vacuum.load(Ordering::Acquire)
                                && connection.execute_batch("VACUUM").is_ok()
                            {
                                retry_vacuum.store(false, Ordering::Release);
                            }
                            job(&mut connection);
                        }
                        Message::Close(ack) => {
                            closed_by = Some(ack);
                            break;
                        }
                    }
                }
                // Closing the last connection checkpoints and removes the -wal file.
                drop(connection);
                drop(room_lock);
                if let Some(ack) = closed_by {
                    let _ = ack.send(());
                }
            })
            .map_err(|_| StoreError::Unavailable)?;
        Ok(Self {
            sender: Arc::new(sender),
            vacuum_pending,
            path: Arc::new(path.to_owned()),
            errors: Arc::default(),
            recovery_copy: upgrade_notice
                .as_ref()
                .map(|notice| Arc::new(notice.recovery_copy.clone())),
            upgrade_notice: pending_notice.map(|notice| Arc::new(notice.text)),
            observer: Arc::default(),
        })
    }
    /// Re-read durable facts and check the recovery file on every call.
    pub fn pending_upgrade_notice(
        &self,
    ) -> Result<Option<crate::upgrade_notice::PendingUpgradeNotice>> {
        self.call(|db| Ok(crate::upgrade_notice::pending_upgrade_notice(db)?))
    }
    /// Explicit Continue/Copy acknowledgment; errors leave the notice pending.
    pub fn acknowledge_upgrade_notice(&self) -> Result<()> {
        self.call(|db| Ok(crate::upgrade_notice::acknowledge_upgrade_notice(db)?))
    }
    pub fn recovery_copy(&self) -> Option<&std::path::Path> {
        self.recovery_copy
            .as_deref()
            .map(std::path::PathBuf::as_path)
    }
    pub fn upgrade_notice(&self) -> Option<&str> {
        self.upgrade_notice.as_deref().map(String::as_str)
    }
    /// Out-of-band diagnostic survives when the failed write cannot emit an event.
    pub fn errors(&self) -> Arc<std::sync::Mutex<Option<String>>> {
        self.errors.clone()
    }
    /// A failed cleanup remains queued for the next writer operation.
    pub fn vacuum_after_clear(&self) -> Result<()> {
        self.vacuum_pending.store(true, Ordering::Release);
        let pending = self.vacuum_pending.clone();
        self.call(move |db| {
            if pending.load(Ordering::Acquire) {
                db.execute_batch("VACUUM")?;
            }
            pending.store(false, Ordering::Release);
            Ok(())
        })
    }
    /// Run queued jobs, close SQLite so no `-wal`/`-shm` file is left behind, release
    /// the room lock, then return. Later calls on any clone fail as unavailable.
    pub fn close(&self) {
        let (ack, done) = mpsc::sync_channel(1);
        if self.sender.send(Message::Close(ack)).is_ok() {
            let _ = done.recv();
        }
    }
    /// Install a projection that follows committed changes on the single writer thread.
    pub fn observe(
        &self,
        observer: impl FnMut(&Connection) -> Result<()> + Send + 'static,
    ) -> Result<()> {
        let slot = self.observer.clone();
        self.call(move |connection| {
            let mut observer: Observer = Box::new(observer);
            observer(connection)?;
            *slot
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(observer);
            Ok(())
        })
    }
    pub fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let observer = self.observer.clone();
        let errors = self.errors.clone();
        self.sender
            .send(Message::Job(Box::new(move |connection| {
                let result = job(connection);
                if let Some(observer) = observer
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .as_mut()
                    && let Err(error) = observer(connection)
                {
                    *errors
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(error.to_string());
                }
                let _ = sender.send(result);
            })))
            .map_err(|_| StoreError::Unavailable)?;
        receiver
            .recv()
            .map_err(|_| StoreError::Unavailable)?
            .map_err(|error| {
                let error = error.at_path(&self.path);
                if matches!(error, StoreError::AtPath(..)) {
                    *self
                        .errors
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(error.to_string());
                }
                error
            })
    }
}
