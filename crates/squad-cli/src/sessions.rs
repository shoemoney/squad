//! Session selection happens before opening a room; runtime recovery is unchanged.
use std::path::{Path, PathBuf};

use crate::failure::{PublicCause, PublicPhrase};
use rusqlite::{Connection, OptionalExtension};
#[derive(Clone)]
pub struct RoomError {
    pub code: ErrorCode,
    pub message: String,
    pub public_cause: Option<PublicCause>,
}
impl RoomError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            public_cause: None,
        }
    }
    fn public(code: ErrorCode, cause: PublicCause) -> Self {
        Self {
            code,
            message: cause.report(),
            public_cause: Some(cause),
        }
    }
    fn fixed(code: ErrorCode, phrase: PublicPhrase) -> Self {
        Self::public(code, PublicCause::fixed(phrase))
    }
}
impl std::fmt::Display for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.public_cause {
            Some(cause) => f.write_str(&cause.report()),
            None => write!(
                f,
                "{}; private session diagnostic withheld",
                format_args!("{:?}", self.code)
            ),
        }
    }
}
impl std::fmt::Debug for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RoomError")
            .field("code", &self.code)
            .finish_non_exhaustive()
    }
}
impl std::error::Error for RoomError {}
impl From<squad_core::room::RoomError> for RoomError {
    fn from(error: squad_core::room::RoomError) -> Self {
        Self::new(error.code, error.message)
    }
}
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    resume_tournament_peer_as: Option<squad_protocol::MemberNick>,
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
pub(crate) fn remember_config(
    config: &squad_protocol::SquadConfig,
) -> Result<(), squad_core::room::RoomError> {
    remember_config_typed(config)
        .map_err(|error| squad_core::room::RoomError::new(error.code, error.message))
}
fn remember_config_typed(config: &squad_protocol::SquadConfig) -> Result<(), RoomError> {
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
        resume_tournament_peer_as: config.resume_tournament_peer_as.clone(),
    };
    write_saved_roster(&config.data_dir, &roster)
}

fn write_saved_roster(directory: &Path, roster: &SavedRoster) -> Result<(), RoomError> {
    use std::io::Write;
    let bytes = serde_json::to_vec(roster).map_err(unavailable)?;
    let temp = directory.join(format!(".session-roster-{}", uuid::Uuid::new_v4()));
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
        squad_store::document::replace_synced(&temp, &directory.join("session-roster.json"))
            .map_err(unavailable)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

fn saved_member_nick(
    directory: &Path,
    nick: &str,
) -> Result<squad_protocol::MemberNick, RoomError> {
    nick.parse().map_err(|_| {
        if matches!(nick, "judge" | "peers") {
            let id = directory.file_name().and_then(|name| name.to_str()).unwrap_or("<session-id>");
            unavailable(format!("Saved member @{nick} uses a Tournament selector. Rename member: squad sessions rename-member {id} {nick} reviewer. You can choose another unused name."))
        } else {
            unavailable("Saved session has an invalid member name. Choose another session or run squad to start a new one.")
        }
    })
}

fn rename_saved_member(directory: &Path, old: &str, new: &str) -> Result<(), RoomError> {
    let new = new
        .parse::<squad_protocol::MemberNick>()
        .map_err(|error| RoomError::new(ErrorCode::INVALID_COMMAND, error.to_string()))?;
    let mut roster = if let Some(roster) = saved_roster(directory)? {
        roster
    } else {
        let snapshot =
            saved_resolution(directory)?.ok_or_else(|| unavailable("No saved roster."))?;
        let paid = snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
            .any(|seat| seat.model.as_ref().is_some_and(|model| !model.is_free()));
        SavedRoster {
            members: snapshot
                .members
                .into_iter()
                .map(|seat| SavedMember {
                    nick: seat.nick,
                    model: seat.configured,
                    effort: None,
                })
                .collect(),
            judge: snapshot.judge.configured,
            judge_effort: squad_protocol::config::ReasoningEffort::High,
            paid,
            resume_tournament_peer_as: None,
        }
    };
    if roster
        .members
        .iter()
        .any(|member| member.nick == new.as_str())
    {
        return Err(RoomError::new(
            ErrorCode::INVALID_COMMAND,
            "That member name is already in use. Choose another name.",
        ));
    }
    if !matches!(old, "judge" | "peers")
        && !roster
            .resume_tournament_peer_as
            .as_ref()
            .is_some_and(|alias| alias.as_str() == old)
    {
        return Err(RoomError::new(
            ErrorCode::INVALID_COMMAND,
            "This repair renames a reserved Tournament selector or its saved replacement.",
        ));
    }
    let member = roster
        .members
        .iter_mut()
        .find(|member| member.nick == old)
        .ok_or_else(|| {
            RoomError::new(
                ErrorCode::INVALID_COMMAND,
                "The reserved member is absent from the saved roster.",
            )
        })?;
    member.nick = new.to_string();
    if old == "peers"
        || roster
            .resume_tournament_peer_as
            .as_ref()
            .is_some_and(|alias| alias.as_str() == old)
    {
        roster.resume_tournament_peer_as = Some(new);
    }
    write_saved_roster(directory, &roster)
}

/// Repair a reserved nickname or rename its saved replacement in a closed session.
pub fn rename_member(root: &Path, prefix: &str, old: &str, new: &str) -> Result<(), RoomError> {
    let session = select_named(root, prefix)?;
    let _lock = SessionLease::acquire(&session.data_dir.join("main.lock"))
        .map_err(|_| unavailable("Close this session before renaming its member."))?;
    validate_identity(&session)?;
    rename_saved_member(&session.data_dir, old, new)
}

/// Resume the selected room's bindings before startup checks. Credentials,
/// limits and presentation preferences still come from the current launch.
pub fn restore_config(config: &mut squad_protocol::SquadConfig) -> Result<(), RoomError> {
    config.resume_tournament_peer_as = None;
    if let Some(roster) = saved_roster(&config.data_dir)? {
        let agents = roster
            .members
            .into_iter()
            .map(|member| {
                let nick = saved_member_nick(&config.data_dir, &member.nick)?;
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
        config.resume_tournament_peer_as = roster.resume_tournament_peer_as;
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
    let agents = snapshot
        .members
        .iter()
        .map(|seat| {
            let nick = saved_member_nick(&config.data_dir, &seat.nick)?;
            let previous = config.agents.iter().find(|agent| agent.nick == nick);
            Ok(squad_protocol::config::AgentConfig {
                nick,
                model: seat.configured.clone(),
                persona: previous
                    .map(|agent| agent.persona.clone())
                    .unwrap_or_default(),
                reasoning_effort: previous.and_then(|agent| agent.reasoning_effort),
            })
        })
        .collect::<Result<Vec<_>, RoomError>>()?;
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

fn data_error(_path: &Path, _error: impl std::fmt::Display) -> RoomError {
    RoomError::fixed(ErrorCode::DATA_DIR_NOT_WRITABLE, PublicPhrase::DataStorage)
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

fn damaged(session: &Session, _cause: impl std::fmt::Display) -> RoomError {
    RoomError::public(
        ErrorCode::SESSION_NOT_FOUND,
        PublicCause::session(session, PublicPhrase::DamagedSession),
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
    if matches!(&error, rusqlite::Error::InvalidParameterName(name) if name == "squad-newer-schema")
    {
        return RoomError::public(
            ErrorCode::UNAVAILABLE,
            PublicCause::newer_store(&session.data_dir.join("squad.db")),
        );
    }
    let issue = if access_failure(&error) {
        Some(PublicPhrase::SessionAccess)
    } else if matches!(&error,rusqlite::Error::SqliteFailure(code,_) if matches!(code.code,rusqlite::ErrorCode::DatabaseBusy|rusqlite::ErrorCode::DatabaseLocked))
    {
        Some(PublicPhrase::SessionDatabaseBusy)
    } else {
        None
    };
    if let Some(issue) = issue {
        return RoomError::public(ErrorCode::UNAVAILABLE, PublicCause::session(session, issue));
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
fn format_preflight_error(path: &Path, error: squad_store::StoreError) -> RoomError {
    use squad_store::StoreError;
    let (path, cause) = match &error {
        StoreError::AtPath(path, cause) => (path.as_path(), cause.as_ref()),
        cause => (path, cause),
    };
    match cause {
        StoreError::Sql(rusqlite::Error::InvalidParameterName(name))
            if name == "squad-newer-schema" =>
        {
            RoomError::public(ErrorCode::UNAVAILABLE, PublicCause::newer_store(path))
        }
        StoreError::Sql(rusqlite::Error::ToSqlConversionFailure(error))
            if error.downcast_ref::<std::io::Error>().is_some_and(|io| {
                matches!(
                    io.kind(),
                    std::io::ErrorKind::PermissionDenied
                        | std::io::ErrorKind::NotADirectory
                        | std::io::ErrorKind::IsADirectory
                )
            }) =>
        {
            data_error(path, error)
        }
        _ => unavailable(error),
    }
}

/// Inspect formats before any root probe or selection bookkeeping. An explicit
/// compatible session remains usable beside other, newer sessions.
pub fn preflight_format(
    root: &Path,
    resume: Option<&str>,
    allow_new: bool,
) -> Result<(), RoomError> {
    let root_store = root.join("squad.db");
    squad_store::format_guard::check(&root_store)
        .map_err(|error| format_preflight_error(&root_store, error.into()))?;
    match resume {
        Some(prefix) if !prefix.is_empty() => preflight_resume_version(root, prefix),
        _ if allow_new => Ok(()),
        _ => squad_store::format_guard::check_directory_for_user(root)
            .map_err(|error| format_preflight_error(root, error)),
    }
}
pub fn select(root: &Path, resume: Option<&str>, interactive: bool) -> Result<Session, RoomError> {
    preflight_format(root, resume, interactive && resume.is_none())?;
    if !interactive
        && !root.join("sessions").exists()
        && !root.join("squad.db").exists()
        && !root.join("session-migration").exists()
        && !root.join("sessions.db").exists()
    {
        return Err(RoomError::fixed(
            ErrorCode::SESSION_NOT_FOUND,
            PublicPhrase::NoSessions,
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
    resume_deletion_cleanup(root)?;
    // Retry abandoned starts, including a discard interrupted between folder
    // removal and index removal. The receipt lives outside the removed folder.
    let mut abandoned = std::collections::BTreeSet::new();
    for id in session_folders(root)? {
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
            let phrase = if sessions.is_empty() && prefix.is_empty() {
                PublicPhrase::NoSessions
            } else if prefix.len() < 8 {
                PublicPhrase::ShortSelector
            } else if matches.len() > 1 {
                PublicPhrase::AmbiguousSelector
            } else {
                PublicPhrase::NoSuchSession
            };
            return Err(RoomError::fixed(ErrorCode::SESSION_NOT_FOUND, phrase));
        };
        Session {
            id: id.clone(),
            data_dir: root.join("sessions").join(id),
            notices: Vec::new(),
        }
    };
    let store_path = session.data_dir.join("squad.db");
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
    check_session_version(&session)?;
    if interactive {
        squad_store::session_lifecycle::ensure_resumable(&session.data_dir).map_err(unavailable)?;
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
    if session.data_dir.join("squad.db").is_file() {
        check_session_version(session)?;
    }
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
                return Err(data_error(
                    &entry.path(),
                    "session directory must not be a symbolic link",
                ));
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
pub fn list_silent(root: &Path) -> Result<Vec<Summary>, RoomError> {
    list_impl(root, false, false)
}
fn list_impl(root: &Path, diagnostics: bool, progress: bool) -> Result<Vec<Summary>, RoomError> {
    match select(root, Some(""), false) {
        Ok(session) => {
            for notice in session.notices {
                if progress {
                    crate::failure::write_notice(&notice);
                }
            }
        }
        Err(error) if error.code == ErrorCode::SESSION_NOT_FOUND => {
            if progress && root.join("sessions.db").exists() {
                if let Some(cause) = &error.public_cause {
                    crate::failure::write_public_failure(error.code, cause);
                } else {
                    crate::failure::write_failure(error.code, "");
                }
            }
            if !root.join("sessions.db").exists() {
                return Ok(Vec::new());
            }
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
            let damaged = crate::export::open_readonly(&dir)
                .and_then(|db| {
                    db.query_row("SELECT opened FROM session_meta LIMIT 1", [], |r| {
                        r.get::<_, i64>(0)
                    })
                })
                .is_err();
            if damaged && diagnostics {
                crate::failure::write_public_failure(
                    ErrorCode::UNAVAILABLE,
                    &PublicCause::session(
                        &Session {
                            id: id.clone(),
                            data_dir: dir.clone(),
                            notices: Vec::new(),
                        },
                        PublicPhrase::DamagedSession,
                    ),
                );
            }
            Summary {
                short_id: short_id(&id, &ids),
                last_opened: chrono::DateTime::from_timestamp_millis(opened)
                    .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                    .unwrap_or_default(),
                opened_millis: opened,
                damaged,
                diagnostic: deletion_recovery_notice(&dir, &id).or_else(|| {
                    damaged.then(|| {
                        PublicCause::session(
                            &Session {
                                id: id.clone(),
                                data_dir: dir.clone(),
                                notices: Vec::new(),
                            },
                            PublicPhrase::DamagedSession,
                        )
                        .report()
                    })
                }),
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
        format!(
            "Session {id}: {}",
            squad_store::session_lifecycle::recovery_message(dir)
        )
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
    let dir = root.join("sessions").join(id);
    let enumeration_warning = || {
        format!(
            "Exports saved elsewhere are never removed. Recovery copies could not be counted at {}. Inspect this directory before claiming all conversation copies were removed.",
            dir.display()
        )
    };
    let mut copies = Vec::new();
    match std::fs::read_dir(&dir) {
        Ok(entries) => {
            for entry in entries {
                let Ok(entry) = entry else {
                    return enumeration_warning();
                };
                if entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("squad.db.recovery-v")
                    || entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".squad-recovery-")
                {
                    copies.push(entry.path());
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => {
            return enumeration_warning();
        }
    }
    copies.sort();
    let command = if copies.is_empty() {
        String::new()
    } else {
        format!(
            " Remove only these recovery copies with:\nrm -i -- {}\n",
            copies
                .iter()
                .map(|path| format!("'{}'", path.to_string_lossy().replace('\'', "'\\''")))
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    format!(
        "Recovery copies can contain earlier conversations. Keeping session files keeps those copies. Exports saved elsewhere are never removed. {} recovery copies remain at {} and are kept indefinitely until explicitly removed.{} Session files: {}.",
        copies.len(),
        dir.display(),
        command,
        dir.display()
    )
}

/// Management commands require an explicit id; an empty shell variable must
/// never inherit the resume selector's intentional "newest session" shortcut.
pub fn select_named(root: &Path, prefix: &str) -> Result<Session, RoomError> {
    if prefix.is_empty() {
        return Err(RoomError::fixed(
            ErrorCode::SESSION_NOT_FOUND,
            PublicPhrase::MissingSelector,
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
        return Err(RoomError::fixed(
            ErrorCode::INVALID_COMMAND,
            PublicPhrase::InvalidSessionName,
        ));
    }
    let session = select_named(root, prefix)?;
    squad_store::session_lifecycle::ensure_resumable(&session.data_dir).map_err(unavailable)?;
    let _index_lock = SessionLease::acquire(&root.join("sessions.lock")).map_err(unavailable)?;
    managed_directory(&root.join("sessions"), false)?;
    managed_session(&session.data_dir)?;
    validate_identity(&session)?;
    if is_deleted(&session.data_dir) || !session.data_dir.join("squad.db").exists() {
        return Err(RoomError::fixed(
            ErrorCode::SESSION_NOT_FOUND,
            PublicPhrase::NoSuchSession,
        ));
    }
    prepare_writer(root)?;
    let mut db = squad_store::open(session.data_dir.join("squad.db")).map_err(unavailable)?;
    squad_store::schema::migrate_with_notice(&mut db).map_err(unavailable)?;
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
            Ok(_) => {
                let mut error = Self::refusal("a deletion receipt already exists");
                if squad_store::session_lifecycle::interrupted_deletion(dir) {
                    error.message.push('\n');
                    error
                        .message
                        .push_str(&squad_store::session_lifecycle::recovery_message(dir));
                }
                Err(error)
            }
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
        let mut receipt = Self {
            path,
            file,
            token: format!("{PENDING_DELETE}{}\n", uuid::Uuid::new_v4()),
            committed: false,
        };
        receipt
            .file
            .write_all(receipt.token.as_bytes())
            .map_err(unavailable)?;
        receipt.file.sync_all().map_err(unavailable)?;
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

pub fn recover(root: &Path, prefix: &str, action: &str) -> Result<String, RoomError> {
    recover_with_files(root, prefix, action, false)
}
pub fn recover_with_files(
    root: &Path,
    prefix: &str,
    action: &str,
    with_files: bool,
) -> Result<String, RoomError> {
    if with_files && action != "finish" {
        return Err(unavailable(
            "--with-files requires --action finish. Choose restore (recommended), finish, or later.",
        ));
    }
    preflight_format(root, Some(prefix), false)?;
    if prefix.len() < 8 {
        return Err(unavailable(
            "Choose a session UUID or a unique prefix of at least eight characters.",
        ));
    }
    let mut candidates = session_folders(root)?;
    for folder in ["sessions", "deleted-sessions"] {
        if let Ok(entries) = std::fs::read_dir(root.join(folder)) {
            for entry in entries {
                let entry = entry.map_err(unavailable)?;
                let id = entry.file_name().to_string_lossy().into_owned();
                if uuid::Uuid::parse_str(&id).is_ok() {
                    candidates.insert(id);
                }
            }
        }
    }
    let matches = candidates
        .into_iter()
        .filter(|id| id.starts_with(&prefix.to_ascii_lowercase()))
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err(unavailable(
            "Choose one interrupted session from squad sessions.",
        ));
    }
    let id = &matches[0];
    let dir = root.join("sessions").join(id);
    squad_store::format_guard::check(&dir.join("squad.db")).map_err(unavailable)?;
    let archive = root.join("deleted-sessions").join(id);
    let committed = if dir.join("squad.db").exists() {
        squad_store::session_lifecycle::delete_committed(&dir).map_err(unavailable)?
    } else {
        archive.join("ledger.db").is_file()
    };
    if committed {
        if action == "later" {
            return Ok("Left retained files unchanged. Choose another session or exit.".into());
        }
        if action != "finish" {
            return Err(unavailable(
                "Committed deletion cannot restore the scrubbed conversation. Keep retained files (recommended), finish cleanup with --action finish [--with-files], or choose --action later.",
            ));
        }
        managed_directory(&root.join("deleted-sessions"), true)?;
        managed_directory(&archive, true)?;
        squad_store::document::write_private(
            &archive.join("cleanup.intent"),
            if with_files {
                b"with-files\n"
            } else {
                b"keep-files\n"
            },
            true,
        )
        .map_err(unavailable)?;
        resume_cleanup_one(root, id, &mut |_| Ok(()))?;
        return Ok(format!(
            "Finished committed deletion cleanup. {}",
            files_location(root, id)
        ));
    }
    let session = Session {
        id: id.clone(),
        data_dir: dir.clone(),
        notices: Vec::new(),
    };
    validate_identity(&session)?;
    use squad_store::session_lifecycle::DeletionRecoveryChoice as Choice;
    let choice = match action {
        "restore" => Choice::RestoreSession,
        "finish" => Choice::FinishDeleting,
        "later" => Choice::DecideLater,
        _ => {
            return Err(unavailable(
                "Choose restore (recommended), finish, or later.",
            ));
        }
    };
    squad_store::session_lifecycle::recover_deletion_with_intent(&dir, choice, || {
        let io = |error: RoomError| std::io::Error::other(error.to_string());
        let archive = root.join("deleted-sessions").join(id);
        managed_directory(&root.join("deleted-sessions"), true).map_err(io)?;
        managed_directory(&archive, true).map_err(io)?;
        let intent = archive.join("cleanup.intent");
        managed_file(&intent).map_err(io)?;
        if with_files {
            squad_store::document::write_private(&intent, b"with-files\n", true)?;
        } else if !intent.exists() {
            squad_store::document::write_private(&intent, b"keep-files\n", false)?;
        }
        Ok(())
    })
    .map_err(unavailable)?;
    if choice == Choice::RestoreSession {
        let path = root
            .join("deleted-sessions")
            .join(id)
            .join("cleanup.intent");
        match std::fs::remove_file(&path) {
            Ok(()) => squad_store::document::sync_parent(&path).map_err(unavailable)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(unavailable(e)),
        }
    }
    if choice == Choice::FinishDeleting {
        resume_cleanup_one(root, id, &mut |_| Ok(()))?;
    }
    Ok(match choice {
        Choice::RestoreSession => format!(
            "Restored session {id}; deletion canceled. Resume with squad --data-dir '{}' -r {id}.",
            root.to_string_lossy().replace('\'', "'\\''")
        ),
        Choice::FinishDeleting => format!(
            "Finished deleting {id}. Billing evidence retained. {}",
            files_location(root, id)
        ),
        Choice::DecideLater => "Left unchanged. Choose another session or exit.".into(),
    })
}

fn resume_deletion_cleanup(root: &Path) -> Result<(), RoomError> {
    let mut ids = std::collections::BTreeSet::new();
    for folder in ["sessions", "deleted-sessions"] {
        match std::fs::read_dir(root.join(folder)) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry.map_err(unavailable)?;
                    let id = entry.file_name().to_string_lossy().into_owned();
                    if uuid::Uuid::parse_str(&id).is_ok() {
                        ids.insert(id);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(unavailable(e)),
        }
    }
    for id in ids {
        resume_cleanup_one(root, &id, &mut |_| Ok(()))?;
    }
    Ok(())
}
fn cleanup_regular_file(path: &Path) -> Result<(), RoomError> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(unavailable(
            "Cleanup expected a regular file; keep remaining data and inspect this path.",
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(unavailable(e)),
    }
}
fn resume_cleanup_one(
    root: &Path,
    id: &str,
    checkpoint: &mut impl FnMut(&str) -> Result<(), RoomError>,
) -> Result<(), RoomError> {
    resume_cleanup_steps(root,id,checkpoint).map_err(|mut error| {
        let labelled=error.message.contains("(recommended)");
        error.message=format!("Deletion cleanup for {id} did not finish at {}. {}",root.join("sessions").join(id).display(),error.message);
        if !labelled {
            let quoted=format!("'{}'",root.to_string_lossy().replace('\'',"'\\''"));
            error.message.push_str(&format!("\n1. Keep remaining data (recommended): cancel this attempt until the cause is fixed.\n2. Retry after fixing the cause: squad --data-dir {quoted} sessions list\n3. Decide later: exit or choose another data directory."));
        }
        error
    })
}
fn resume_cleanup_steps(
    root: &Path,
    id: &str,
    checkpoint: &mut impl FnMut(&str) -> Result<(), RoomError>,
) -> Result<(), RoomError> {
    let dir = root.join("sessions").join(id);
    let archive = root.join("deleted-sessions").join(id);
    managed_directory(&archive, false)?;
    managed_directory(&dir, false)?;
    let intent = archive.join("cleanup.intent");
    let local = dir.join(".delete-intent");
    managed_file(&intent)?;
    managed_file(&local)?;
    let mut legacy_intent = false;
    let value = match std::fs::read(&intent).or_else(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            std::fs::read(&local)
        } else {
            Err(e)
        }
    }) {
        Ok(value) => value,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if (dir.join("squad.db").is_file()
                && squad_store::session_lifecycle::delete_committed(&dir)
                    .is_ok_and(|deleted| deleted))
                || (dir.is_dir()
                    && archive.join("ledger.db").is_file()
                    && !archive.join("cleanup.complete").is_file())
            {
                legacy_intent = true;
                eprintln!(
                    "Committed deletion cleanup for {id}: no saved file-removal intent survives. Keep remaining saved files (recommended): squad sessions recover {id} --action finish. Remove remaining files: squad sessions recover {id} --action finish --with-files. Decide later: squad sessions recover {id} --action later. Root: {}",
                    root.display()
                );
                b"keep-files\n".to_vec()
            } else {
                return Ok(());
            }
        }
        Err(e) => return Err(unavailable(e)),
    };
    if value != b"with-files\n" && value != b"keep-files\n" {
        return Err(unavailable(
            "Deletion cleanup intent is damaged. Keep remaining files (recommended); restore the cleanup intent from backup or cancel; no files were removed.",
        ));
    }
    let ledger = archive.join("ledger.db");
    cleanup_regular_file(&ledger)?;
    squad_store::format_guard::check(&ledger)
        .map_err(|error| unavailable(squad_store::StoreError::from(error).at_path(&ledger)))?;
    let source = dir.join("squad.db");
    cleanup_regular_file(&source)?;
    #[cfg(unix)]
    if source.exists() {
        use std::os::unix::fs::MetadataExt;
        let a = std::fs::metadata(&source).map_err(unavailable)?;
        if ledger.exists() {
            let b = std::fs::metadata(&ledger).map_err(unavailable)?;
            if a.dev() != b.dev() || a.ino() != b.ino() {
                return Err(unavailable(
                    "Retained ledger differs from cleanup source; keep both and cancel cleanup for inspection.",
                ));
            }
        } else if a.nlink() != 1 {
            return Err(unavailable(
                "Cleanup source has an unexpected hard link; keep it unchanged for inspection.",
            ));
        }
    }
    let committed = if source.exists() {
        squad_store::session_lifecycle::delete_committed(&dir).map_err(unavailable)?
    } else {
        ledger.is_file()
    };
    if !committed {
        return Ok(());
    }
    let _lease = if dir.is_dir() {
        Some(SessionLease::acquire(&dir.join("main.lock")).map_err(|_|unavailable("Deletion cleanup is waiting for the room lease. Close that session and retry (recommended), or cancel."))?)
    } else {
        None
    };
    match std::fs::remove_file(dir.join("log.md")) {
        Ok(()) => sync(&dir)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(unavailable(error)),
    }
    managed_directory(&root.join("deleted-sessions"), true)?;
    managed_directory(&archive, true)?;
    if !intent.exists() {
        squad_store::document::write_private(&intent, &value, false).map_err(unavailable)?;
    }
    if source.exists() {
        let db = squad_store::open(&source).map_err(unavailable)?;
        let busy: i64 = db
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .map_err(unavailable)?;
        if busy != 0 {
            return Err(unavailable(
                "Session was deleted; ledger cleanup is waiting for readers. Retry (recommended) after closing the session, or cancel; billing evidence is retained.",
            ));
        }
        drop(db);
        std::fs::File::open(&source)
            .and_then(|f| f.sync_all())
            .map_err(unavailable)?;
        if !ledger.exists() {
            std::fs::hard_link(&source, &ledger).map_err(unavailable)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let a = std::fs::metadata(&source).map_err(unavailable)?;
            let b = std::fs::metadata(&ledger).map_err(unavailable)?;
            if a.dev() != b.dev() || a.ino() != b.ino() {
                return Err(unavailable(
                    "Retained ledger differs from cleanup source; keep both (recommended) and cancel cleanup for inspection.",
                ));
            }
        }
        squad_store::document::sync_parent(&ledger).map_err(unavailable)?;
        checkpoint("ledger-published")?;
        std::fs::remove_file(&source).map_err(unavailable)?;
        squad_store::document::sync_parent(&source).map_err(unavailable)?;
        checkpoint("source-removed")?;
    }
    if !ledger.is_file() {
        return Err(unavailable(
            "Cleanup cannot find the durable billing ledger; keep remaining files and restore the ledger before retrying.",
        ));
    }
    for suffix in ["squad.db-wal", "squad.db-shm", "squad.db-journal"] {
        let path = dir.join(suffix);
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(unavailable(e)),
        }
    }
    if value == b"with-files\n" && dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(unavailable)?;
        squad_store::document::sync_parent(&dir).map_err(unavailable)?;
    }
    checkpoint("files-removed")?;
    if local.exists() {
        std::fs::remove_file(&local).map_err(unavailable)?;
        squad_store::document::sync_parent(&local).map_err(unavailable)?;
    }
    if !legacy_intent {
        squad_store::document::write_private(&archive.join("cleanup.complete"), &value, true)
            .map_err(unavailable)?;
    }
    std::fs::remove_file(&intent).map_err(unavailable)?;
    squad_store::document::sync_parent(&intent).map_err(unavailable)?;
    if legacy_intent {
        return Err(unavailable(format!(
            "Committed deletion {id} has a durable billing ledger but no surviving saved-file choice. Keep remaining files (recommended): squad sessions recover {id} --action finish. Remove them: squad sessions recover {id} --action finish --with-files. Decide later: squad sessions recover {id} --action later. Use --data-dir '{}' for these commands.",
            root.display()
        )));
    }
    Ok(())
}

/// Retain the ledger under a retired UUID; a disposable index rebuild cannot
/// resurrect a tombstoned database. The room lease also excludes other processes.
pub fn delete(root: &Path, prefix: &str, with_files: bool) -> Result<String, RoomError> {
    delete_presented(root, prefix, with_files).map_err(|failure| match failure {
        SessionFailure::Public { mut error, cause } => {
            error.public_cause = Some(cause);
            error
        }
        SessionFailure::Private(error) => error,
    })
}
#[derive(Debug)]
pub enum SessionFailure {
    Public {
        error: RoomError,
        cause: crate::failure::PublicCause,
    },
    Private(RoomError),
}
impl From<RoomError> for SessionFailure {
    fn from(error: RoomError) -> Self {
        if let Some(cause) = error.public_cause.clone() {
            Self::Public { error, cause }
        } else {
            Self::Private(error)
        }
    }
}
fn deletion_lock_failure(session: &Session, kind: std::io::ErrorKind) -> SessionFailure {
    let phrase = if kind == std::io::ErrorKind::WouldBlock {
        PublicPhrase::SessionBusy
    } else {
        PublicPhrase::SessionPermission
    };
    SessionFailure::Public {
        error: unavailable("Session lock unavailable"),
        cause: PublicCause::session(session, phrase),
    }
}
#[cfg(test)]
mod public_lock_tests {
    #[test]
    fn permission_failure_is_not_a_competing_room() {
        let session = super::Session {
            id: "01900000-0000-7000-8000-000000000001".into(),
            data_dir: "/private".into(),
            notices: vec![],
        };
        let super::SessionFailure::Public { cause, .. } =
            super::deletion_lock_failure(&session, std::io::ErrorKind::PermissionDenied)
        else {
            panic!("expected typed failure")
        };
        let text = cause.report();
        assert!(text.contains("permissions"));
        assert!(!text.contains("open in another room"));
    }
}
pub fn delete_presented(
    root: &Path,
    prefix: &str,
    with_files: bool,
) -> Result<String, SessionFailure> {
    delete_with_checkpoint(root, prefix, with_files, || {})
}

fn delete_with_checkpoint(
    root: &Path,
    prefix: &str,
    with_files: bool,
    after_commit: impl FnOnce(),
) -> Result<String, SessionFailure> {
    let session = select_named(root, prefix)?;
    let _index_lock = SessionLease::acquire(&root.join("sessions.lock")).map_err(unavailable)?;
    managed_directory(&root.join("sessions"), false)?;
    managed_session(&session.data_dir)?;
    let _room_lock = SessionLease::acquire(&session.data_dir.join("main.lock"))
        .map_err(|error| deletion_lock_failure(&session, error.kind()))?;
    validate_identity(&session)?;
    let archive = root.join("deleted-sessions").join(&session.id);
    managed_directory(&root.join("deleted-sessions"), false)?;
    managed_directory(&archive, false)?;
    let ledger = archive.join("ledger.db");
    managed_file(&ledger)?;
    if ledger.exists() {
        return Err(SessionFailure::Public {
            error: unavailable("Retained ledger already exists"),
            cause: PublicCause::session(&session, PublicPhrase::RetainedLedger),
        });
    }
    // Preserve all preexisting receipts before any schema upgrade. The final
    // exclusive claim below still handles concurrent collisions.
    DeleteReceipt::ensure_absent(&session.data_dir)?;
    prepare_writer(root)?;
    let mut db = squad_store::open(session.data_dir.join("squad.db")).map_err(unavailable)?;
    squad_store::schema::migrate_with_notice(&mut db).map_err(unavailable)?;
    let mut receipt = DeleteReceipt::claim(&session.data_dir)?;
    managed_directory(&root.join("deleted-sessions"), true)?;
    managed_directory(&archive, true)?;
    if !receipt.owns_path() {
        return Err(unavailable(
            "Session deletion receipt changed; session data was kept. Choose another session or restore this store from backup.",
        ).into());
    }
    let intent = archive.join("cleanup.intent");
    squad_store::document::write_private(
        &intent,
        if with_files {
            b"with-files\n"
        } else {
            b"keep-files\n"
        },
        true,
    )
    .map_err(unavailable)?;
    squad_store::session_lifecycle::delete(&mut db).map_err(unavailable)?;
    receipt.committed = true;
    after_commit();
    drop(db);
    drop(_room_lock);
    resume_cleanup_one(root, &session.id, &mut |_| Ok(()))?;
    let index = Connection::open(root.join("sessions.db")).map_err(unavailable)?;
    index
        .execute("DELETE FROM sessions WHERE id=?", [&session.id])
        .map_err(unavailable)?;
    Ok(format!(
        "Deleted session {}. {} Billing totals, attempt identities, provider receipts, model billing details and unresolved holds retained at {} for billing corrections; the active conversation was deleted.",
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
            "Saved session data could not be read safely".into()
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
    for session in sessions.iter().filter(|session| session.damaged) {
        text.push_str(&crate::failure::render_with_session(
            ErrorCode::SESSION_NOT_FOUND,
            "The selected session's store is damaged.",
            Some(&session.id),
        ));
        text.push('\n');
    }
    text.push_str("Resume the latest with: squad -r. Use squad sessions --json for selection identifiers. A bare squad starts a new session.\n");
    text
}

/// The single line printed when the TUI exits.
pub fn exit_hint(short_id: &str) -> String {
    format!("Resume this session: squad -r {short_id} · start a new session: squad.")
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

/// In-room navigation shares CLI selection and the recoverable session index.
pub struct Navigation {
    pub config: squad_protocol::SquadConfig,
    pub root: PathBuf,
}
impl squad_tui::session_picker::SessionNavigation for Navigation {
    fn list(&self) -> Result<Vec<squad_tui::session_picker::SessionEntry>, String> {
        list_impl(&self.root, false, false)
            .map(|rows| {
                rows.into_iter()
                    .map(|row| squad_tui::session_picker::SessionEntry {
                        id: row.id,
                        label: format!(
                            "{} · {} · {} · {}",
                            row.name,
                            row.last_opened,
                            row.mode,
                            micros(row.cost_micros, Rounding::Nearest)
                        ),
                        unavailable: row.damaged,
                    })
                    .collect()
            })
            .map_err(|e| e.message)
    }
    fn rename(&self, id: &str, name: &str) -> Result<(), String> {
        rename(&self.root, id, name).map_err(|e| e.message)
    }
    fn reserved_member(&self, id: &str) -> Option<String> {
        let directory = select_named(&self.root, id).ok()?.data_dir;
        let nicks = match saved_roster(&directory).ok()? {
            Some(roster) => roster
                .members
                .into_iter()
                .map(|member| member.nick)
                .collect::<Vec<_>>(),
            None => saved_resolution(&directory)
                .ok()??
                .members
                .into_iter()
                .map(|seat| seat.nick)
                .collect(),
        };
        nicks
            .into_iter()
            .find(|nick| matches!(nick.as_str(), "judge" | "peers"))
    }
    fn rename_member(&self, id: &str, old: &str, name: &str) -> Result<(), String> {
        rename_member(&self.root, id, old, name).map_err(|error| error.message)
    }
    fn delete(&self, id: &str, with_files: bool) -> Result<(), String> {
        delete(&self.root, id, with_files)
            .map(|_| ())
            .map_err(|e| e.message)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_compatible_session_beside_a_future_store_never_touches_the_future_store() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let current = select(root.path(), None, true).unwrap();
        let future = select(root.path(), None, true).unwrap();
        let path = future.data_dir.join("squad.db");
        let db = Connection::open(&path).unwrap();
        db.pragma_update(
            None,
            "user_version",
            squad_store::schema::CURRENT_VERSION + 1,
        )
        .unwrap();
        drop(db);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        let snapshot = || {
            let mut rows = std::fs::read_dir(&future.data_dir)
                .unwrap()
                .map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name(),
                        std::fs::read(e.path()).unwrap(),
                        e.metadata().unwrap().permissions().mode(),
                    )
                })
                .collect::<Vec<_>>();
            rows.sort_by(|a, b| a.0.cmp(&b.0));
            rows
        };
        let before = snapshot();
        select(root.path(), Some(&current.id), true).unwrap();
        assert!(snapshot() == before);
    }
    #[test]
    fn refusal_exposes_working_restore_finish_and_later_actions() {
        for action in ["restore", "finish", "later"] {
            let root = tempfile::tempdir().unwrap();
            let session = select(root.path(), None, true).unwrap();
            let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
            squad_store::schema::migrate(&mut db).unwrap();
            drop(db);
            std::fs::write(session.data_dir.join(".deleted"), b"squad-delete-pe").unwrap();
            let error = select(root.path(), Some(&session.id), true).unwrap_err();
            assert!(error.message.contains("--action restore"));
            assert!(error.message.contains("recommended"));
            recover(root.path(), &session.id, action).unwrap();
            if action == "restore" {
                assert!(squad_store::Store::open(session.data_dir.join("squad.db")).is_ok());
            }
            if action == "later" {
                assert!(squad_store::Store::open(session.data_dir.join("squad.db")).is_err());
            }
            if action == "finish" {
                assert!(
                    root.path()
                        .join("deleted-sessions")
                        .join(&session.id)
                        .join("ledger.db")
                        .is_file()
                );
            }
        }
    }
    #[test]
    fn each_committed_cleanup_boundary_resumes_without_losing_the_ledger() {
        for stop in ["ledger-published", "source-removed", "files-removed"] {
            let root = tempfile::tempdir().unwrap();
            let session = select(root.path(), None, true).unwrap();
            let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
            squad_store::schema::migrate(&mut db).unwrap();
            std::fs::write(session.data_dir.join(".delete-intent"), b"with-files\n").unwrap();
            std::fs::write(session.data_dir.join("saved.md"), b"private output").unwrap();
            std::fs::write(
                session.data_dir.join(".deleted"),
                format!(
                    "{}00000000-0000-4000-8000-000000000000\n",
                    squad_store::session_lifecycle::PENDING_DELETE_RECEIPT
                ),
            )
            .unwrap();
            squad_store::session_lifecycle::delete(&mut db).unwrap();
            drop(db);
            assert!(
                resume_cleanup_one(root.path(), &session.id, &mut |stage| if stage == stop {
                    Err(unavailable("injected cleanup stop"))
                } else {
                    Ok(())
                })
                .is_err()
            );
            list(root.path()).unwrap();
            list(root.path()).unwrap();
            assert!(!session.data_dir.exists());
            let db = Connection::open(
                root.path()
                    .join("deleted-sessions")
                    .join(&session.id)
                    .join("ledger.db"),
            )
            .unwrap();
            assert_eq!(
                db.query_row("SELECT deleted FROM session_lifecycle", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                1
            );
        }
    }
    #[test]
    fn future_legacy_root_refuses_before_probes_locks_or_conversion() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("squad.db");
        let db = Connection::open(&path).unwrap();
        db.pragma_update(
            None,
            "user_version",
            squad_store::schema::CURRENT_VERSION + 1,
        )
        .unwrap();
        drop(db);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        std::fs::write(root.path().join("main.lock"), b"original lock").unwrap();
        let snapshot = || {
            let mut rows = std::fs::read_dir(root.path())
                .unwrap()
                .map(|e| {
                    let e = e.unwrap();
                    (
                        e.file_name(),
                        std::fs::read(e.path()).unwrap(),
                        e.metadata().unwrap().permissions().mode(),
                    )
                })
                .collect::<Vec<_>>();
            rows.sort_by(|a, b| a.0.cmp(&b.0));
            rows
        };
        let before = snapshot();
        assert!(squad_core::room::check_data_dir(root.path()).is_err());
        assert!(snapshot() == before);
        assert!(select(root.path(), Some(""), true).is_err());
        assert!(snapshot() == before);
    }
    #[test]
    fn recovery_enumeration_failure_keeps_the_external_export_assurance() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("sessions")).unwrap();
        std::fs::write(root.path().join("sessions/example"), "not a directory").unwrap();
        let text = files_location(root.path(), "example");
        assert!(text.starts_with("Exports saved elsewhere are never removed."));
        assert!(text.contains("Recovery copies could not be counted"));
    }
    #[test]
    fn orphan_recovery_scratch_is_counted_and_named_for_removal() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("sessions/example");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".squad-recovery-killed"), b"private conversation").unwrap();
        let text = files_location(root.path(), "example");
        assert!(text.contains("1 recovery copies remain"));
        assert!(text.contains(".squad-recovery-killed"));
        assert!(text.contains("rm -i --"));
    }
    #[test]
    fn startup_finishes_committed_with_files_cleanup_idempotently() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        std::fs::write(session.data_dir.join(".delete-intent"), b"with-files\n").unwrap();
        std::fs::write(
            session.data_dir.join(".squad-recovery-killed"),
            b"private conversation",
        )
        .unwrap();
        squad_store::session_lifecycle::delete(&mut db).unwrap();
        drop(db);
        list(root.path()).unwrap();
        assert!(!session.data_dir.exists());
        assert!(
            root.path()
                .join("deleted-sessions")
                .join(&session.id)
                .join("ledger.db")
                .exists()
        );
        list(root.path()).unwrap();
    }
    #[test]
    fn retained_copy_notice_counts_and_names_only_this_sessions_copies() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("sessions").join("example");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("squad.db.recovery-v26-before-v28-one.db"),
            b"old conversation",
        )
        .unwrap();
        let text = files_location(root.path(), "example");
        assert!(text.contains("1 recovery copies remain"));
        assert!(text.contains("rm -i --"));
        assert!(text.contains("kept indefinitely"));
        assert!(text.contains("squad.db.recovery-v26-before-v28-one.db"));
    }
    #[test]
    fn newer_session_interactive_refusal_preserves_database_and_index_bytes() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let db = Connection::open(session.data_dir.join("squad.db")).unwrap();
        db.pragma_update(
            None,
            "user_version",
            squad_store::schema::CURRENT_VERSION + 1,
        )
        .unwrap();
        drop(db);
        let path = session.data_dir.join("squad.db");
        let before = std::fs::read(&path).unwrap();
        let index = std::fs::read(root.path().join("sessions.db")).unwrap();
        assert!(select(root.path(), Some(&session.id), true).is_err());
        assert_eq!(std::fs::read(path).unwrap(), before);
        assert_eq!(
            std::fs::read(root.path().join("sessions.db")).unwrap(),
            index
        );
    }
    #[test]
    fn saved_reserved_nicks_have_a_rename_choice() {
        let dir = tempfile::tempdir().unwrap();
        for old in ["judge", "peers"] {
            write_saved_roster(
                dir.path(),
                &SavedRoster {
                    members: vec![SavedMember {
                        nick: old.into(),
                        model: "fixture/member".into(),
                        effort: None,
                    }],
                    judge: "fixture/judge".into(),
                    judge_effort: squad_protocol::config::ReasoningEffort::High,
                    paid: false,
                    resume_tournament_peer_as: None,
                },
            )
            .unwrap();
            let error = saved_member_nick(dir.path(), old).unwrap_err();
            assert!(error.message.contains(&format!("{old} reviewer")));
            assert!(error.message.contains("Rename member"));
            assert!(rename_saved_member(dir.path(), old, "peers").is_err());
            rename_saved_member(dir.path(), old, "reviewer").unwrap();
            assert_eq!(
                saved_roster(dir.path()).unwrap().unwrap().members[0].nick,
                "reviewer"
            );
            let renamed = saved_roster(dir.path()).unwrap().unwrap();
            assert_eq!(
                renamed
                    .resume_tournament_peer_as
                    .as_ref()
                    .map(|nick| nick.as_str()),
                (old == "peers").then_some("reviewer")
            );
        }
    }

    #[test]
    fn saved_peer_alias_follows_the_public_rename_chain() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        drop(db);
        write_saved_roster(
            &session.data_dir,
            &SavedRoster {
                members: vec![SavedMember {
                    nick: "peers".into(),
                    model: "fixture/member".into(),
                    effort: None,
                }],
                judge: "fixture/judge".into(),
                judge_effort: squad_protocol::config::ReasoningEffort::High,
                paid: false,
                resume_tournament_peer_as: None,
            },
        )
        .unwrap();
        rename_member(root.path(), &session.id, "peers", "reviewer").unwrap();
        rename_member(root.path(), &session.id, "reviewer", "analyst").unwrap();
        let roster = saved_roster(&session.data_dir).unwrap().unwrap();
        assert_eq!(roster.members[0].nick, "analyst");
        assert_eq!(
            roster.resume_tournament_peer_as.unwrap().as_str(),
            "analyst"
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
        assert!(empty.label.ends_with(" · $0.00"), "{}", empty.label);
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

    #[cfg(unix)]
    #[test]
    fn deletion_restart_removes_log_after_process_dies_at_commit() {
        const CHILD: &str = "SQUAD_DELETE_LOG_TEST_ROOT";
        if let Some(root) = std::env::var_os(CHILD) {
            let root = Path::new(&root);
            let sessions = list(root).unwrap();
            delete_with_checkpoint(root, &sessions[0].id, false, || {
                std::fs::write(root.join("committed"), "").unwrap();
                loop {
                    std::thread::park();
                }
            })
            .unwrap();
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        db.execute_batch("INSERT INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES ('2026-12-04',42,0,0);").unwrap();
        drop(db);
        let log = session.data_dir.join("log.md");
        let saved = session.data_dir.join("saved-result.md");
        std::fs::write(&log, "private session fixture").unwrap();
        std::fs::write(&saved, "saved artifact fixture").unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "sessions::tests::deletion_restart_removes_log_after_process_dies_at_commit",
            ])
            .env(CHILD, root.path())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !root.path().join("committed").exists() && std::time::Instant::now() < deadline {
            assert!(child.try_wait().unwrap().is_none());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        child.kill().unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(child.wait().unwrap().signal(), Some(9));
        assert!(root.path().join("committed").exists());
        assert!(log.exists());
        assert!(list(root.path()).unwrap().is_empty());
        assert!(!log.exists());
        assert_eq!(
            std::fs::read_to_string(saved).unwrap(),
            "saved artifact fixture"
        );
        let ledger = Connection::open(
            root.path()
                .join("deleted-sessions")
                .join(&session.id)
                .join("ledger.db"),
        )
        .unwrap();
        let spend: i64 = ledger
            .query_row("SELECT spent_micros FROM spend_daily", [], |row| row.get(0))
            .unwrap();
        assert_eq!(spend, 42);
    }

    #[test]
    fn normal_session_deletion_removes_the_internal_log_and_keeps_saved_files() {
        let root = tempfile::tempdir().unwrap();
        let session = select(root.path(), None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        drop(db);
        let log = session.data_dir.join("log.md");
        let saved = session.data_dir.join("saved-result.md");
        std::fs::write(&log, "private session fixture").unwrap();
        std::fs::write(&saved, "saved artifact fixture").unwrap();
        delete(root.path(), &session.id, false).unwrap();
        assert!(!log.exists());
        assert!(saved.is_file());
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
