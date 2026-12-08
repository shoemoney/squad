//! Single room API for human clients. Subscribe before loading the initial page.
//! On broadcast lag, replay committed events with `events_after(last_seen, limit)`;
//! provisional token text is never reconstructed from SQLite.
//!
//! Submit census, crosscheck, survey and probe with the shared parser and
//! `Request::from_parsed_with_context`, then pass the resulting request to
//! `RoomHandle::submit`. Selected inputs stay in submission metadata; the router
//! freezes and delivers each script's permitted inputs. A pending preflight
//! reports script-derived call estimates and must be confirmed with its contest
//! and plan IDs. Confirmation never accepts crosscheck residual risks: those
//! require an explicit `Request::CrosscheckAccept` with the current grid and cells.
//! Census plan revisions use `Request::CensusContinue`; persisted `CENSUS_PASSES`
//! takes precedence over the environment seed, which applies only to a new value.
//!
//! Read committed steps, artifacts, reports and skipped-member disclosures through
//! the feed or durable paging. Export with `RoomHandle::export` and the matching
//! `ExportScope::{Census,Crosscheck,Survey,Probe}` plus contest ID, or use
//! `export_offline` for the same Markdown without opening a room. These human
//! projections never grant executors access to another member's context.
use crate::ping::admitted::{self, Outcome as PingOutcome, Sweep as PingSweep};
pub use crate::router::contest_quote::ContestRunQuote;
use crate::router::contest_quote::{ContestApproval, ContestQuotes};
use crate::{
    bus::InProcessBus,
    router::Router,
    state::{ContestActivity, RoomState},
};
use squad_agents::{
    openrouter::OpenRouterClient,
    resolver::{self, ResolutionSnapshot, ResolutionStore},
};
use squad_protocol::{config::SquadConfig, *};
use squad_store::{Store, StoreError, room_lock::RoomLock};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Mutex};

use std::{fs, io, path::Path};

/// Create missing components privately; preserve permissions of existing directories.
/// Existing parent directories (such as HOME or XDG_DATA_HOME) are not changed.
pub fn create_private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    let metadata = fs::metadata(path)?;
    if !metadata.is_dir() {
        return Err(io::Error::other("application path must be a directory"));
    }
    Ok(())
}

pub fn check_writable(path: &Path) -> io::Result<()> {
    use std::io::Write;
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => return Err(io::Error::other("data path is not a directory")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => create_private_dir(path)?,
        Err(error) => return Err(error),
    }
    // Exclusive, private probe; never touches room rows or an existing file.
    let probe = path.join(format!(".squad-write-check-{}", uuid::Uuid::new_v4()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&probe)?;
    let result = file
        .write_all(b"squad doctor\n")
        .and_then(|()| file.sync_all());
    drop(file);
    let cleanup = fs::remove_file(probe);
    result.and(cleanup)
}

/// Check creation and writability before logging, locking or opening room state.
pub fn check_data_dir(path: &Path) -> Result<(), RoomError> {
    squad_store::format_guard::check(&path.join("squad.db"))
        .map_err(|error| squad_store::StoreError::from(error).at_path(&path.join("squad.db")))
        .map_err(|error| RoomError::new(ErrorCode::NOT_READY, error.to_string()))?;
    check_writable(path).map_err(|error| {
        RoomError::new(
            ErrorCode::DATA_DIR_NOT_WRITABLE,
            format!(
                "Data directory is not writable: {}. Please grant write access to this directory for the intended user, or choose a writable directory with --data-dir. Cause: {error}\nRetry (recommended): free space and make the directory writable.\nCancel: leave the session unchanged and choose another directory or exit.",
                path.display()
            ),
        ).with_public_cause(squad_protocol::PublicCause::LocalIo {
            operation: squad_protocol::IoOperation::OpenDataFolder,
            kind: squad_protocol::IoFailure::from_io(&error),
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomError {
    pub code: ErrorCode,
    pub message: String,
    /// Source-owned cause; message remains a compatibility diagnostic.
    pub public_cause: Option<squad_protocol::PublicCause>,
}
impl RoomError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            public_cause: Some(squad_protocol::PublicCause::Code { code }),
        }
    }
    pub fn public(code: ErrorCode, cause: &'static str) -> Self {
        Self::new(code, cause).with_public_cause(squad_protocol::PublicCause::source(cause))
    }
    pub fn with_public_cause(mut self, cause: squad_protocol::PublicCause) -> Self {
        self.public_cause = Some(cause);
        self
    }
    pub fn into_payload(self) -> ErrorPayload {
        let error = crate::router::error(self.code, self.message);
        match self.public_cause {
            Some(cause) => error.with_public_cause(cause),
            None => error,
        }
    }
}
impl std::fmt::Display for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for RoomError {}
impl From<StoreError> for RoomError {
    fn from(value: StoreError) -> Self {
        let code = value.domain_code().unwrap_or(ErrorCode::INTERNAL_ERROR);
        let cause = store_public_cause(&value);
        Self::new(code, value.to_string()).with_public_cause(cause)
    }
}
fn store_public_cause(error: &StoreError) -> squad_protocol::PublicCause {
    use squad_protocol::{IoFailure, IoOperation, PublicCause as C};
    match error {
        StoreError::AtPath(_, error) => store_public_cause(error),
        StoreError::Refusal(error) => error
            .public_cause()
            .cloned()
            .unwrap_or(C::Code { code: error.code }),
        StoreError::Domain(_, text) => C::source(text),
        StoreError::DomainOwned(code, _) => C::Code { code: *code },
        StoreError::Json(_) => C::LocalIo {
            operation: IoOperation::ReadSavedData,
            kind: IoFailure::InvalidData,
        },
        StoreError::Unavailable => C::source("The saved-data service is unavailable."),
        StoreError::Sql(error) => {
            if matches!(error, rusqlite::Error::InvalidParameterName(name) if name == "squad-newer-schema")
            {
                return C::source(
                    "This saved database was created by a newer version of Squad; upgrade before opening this session and keep its files.",
                );
            }
            if matches!(error, rusqlite::Error::InvalidParameterName(name) if name == "squad-development-schema")
            {
                return C::source(
                    "This saved database came from an incompatible development build; keep its directory as a backup and use a separate data directory.",
                );
            }
            use rusqlite::ErrorCode as E;
            let kind = match error.sqlite_error_code() {
                Some(E::DiskFull) => IoFailure::NoSpace,
                Some(E::ReadOnly | E::PermissionDenied | E::AuthorizationForStatementDenied) => {
                    IoFailure::Permission
                }
                Some(E::DatabaseBusy | E::DatabaseLocked) => IoFailure::Busy,
                Some(E::DatabaseCorrupt | E::NotADatabase) => IoFailure::InvalidData,
                Some(E::CannotOpen) => IoFailure::Missing,
                _ => IoFailure::Other,
            };
            C::LocalIo {
                operation: IoOperation::ReadSavedData,
                kind,
            }
        }
    }
}
pub type RoomFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, RoomError>> + Send + 'a>>;
/// Integration seam for the owning runtime; doubles need no provider workers.
pub trait RoomRuntime: Send + Sync {
    fn ready(&mut self) -> RoomFuture<'_, ()>;
    fn wake(&self, work_ids: &[WorkId]);
    fn pause(&mut self) -> RoomFuture<'_, ()> {
        Box::pin(async { Ok(()) })
    }
    fn reset(&mut self) -> RoomFuture<'_, ()> {
        Box::pin(async { Ok(()) })
    }
    fn shutdown(self: Box<Self>) -> RoomFuture<'static, ()>;
}
pub trait RuntimeLauncher: Send + Sync {
    /// Run owning recovery before constructing the router or starting workers.
    fn recover_on_open_mode(
        &self,
        store: &Store,
        mode: OpenMode,
        now: DateTime,
    ) -> Result<(), RoomError>;
    #[allow(clippy::too_many_arguments)]
    fn start_with_mode(
        &self,
        config: &SquadConfig,
        store: Store,
        bus: InProcessBus,
        client: OpenRouterClient,
        resolution: ResolutionSnapshot,
        mode: OpenMode,
    ) -> Result<Box<dyn RoomRuntime>, RoomError>;
}
struct DefaultLauncher;
struct LiveRuntime {
    handle: Option<crate::runtime::RuntimeHandle>,
    config: SquadConfig,
    store: Store,
    bus: InProcessBus,
    client: OpenRouterClient,
    resolution: ResolutionSnapshot,
    mode: OpenMode,
}
fn runtime_error(error: ReaderError) -> RoomError {
    let cause = match error {
        ReaderError::SubmissionRejected { error } => {
            return RoomError::new(error.code, error.text.to_string());
        }
        ReaderError::Forbidden => {
            "Room worker unavailable: this process does not own the selected execution."
        }
        ReaderError::NotFound => {
            "Room worker unavailable: the selected execution could not be found."
        }
        ReaderError::NotRunnable => {
            "Room worker unavailable: the selected execution is not ready to run."
        }
        ReaderError::StaleWork => {
            "Room worker unavailable: the selected work changed before the operation completed."
        }
        ReaderError::StoreUnavailable { message } => {
            let lower = message.to_ascii_lowercase();
            if lower.contains("locked") || lower.contains("busy") {
                "Room worker unavailable: the saved database is busy or locked."
            } else if lower.contains("permission") {
                "Room worker unavailable: file permissions blocked access to saved data."
            } else if lower.contains("contract")
                || lower.contains("corrupt")
                || lower.contains("malformed")
            {
                "Room worker unavailable: saved data does not match its expected format."
            } else {
                "Room worker unavailable: saved data could not be read safely."
            }
        }
    };
    RoomError::new(ErrorCode::UNAVAILABLE, cause)
        .with_public_cause(squad_protocol::PublicCause::source(cause))
}

impl RoomRuntime for LiveRuntime {
    fn ready(&mut self) -> RoomFuture<'_, ()> {
        Box::pin(async {
            self.handle
                .as_mut()
                .ok_or_else(|| {
                    RoomError::public(
                        ErrorCode::UNAVAILABLE,
                        "The room runtime is paused; reopen the room",
                    )
                })?
                .ready()
                .await
                .map_err(runtime_error)
        })
    }
    fn wake(&self, ids: &[WorkId]) {
        if let Some(handle) = &self.handle {
            handle.wake(ids);
        }
    }
    fn pause(&mut self) -> RoomFuture<'_, ()> {
        Box::pin(async {
            if let Some(handle) = self.handle.take() {
                handle.shutdown().await.map_err(runtime_error)?;
            }
            Ok(())
        })
    }
    fn reset(&mut self) -> RoomFuture<'_, ()> {
        Box::pin(async {
            if let Some(handle) = self.handle.take() {
                handle.shutdown().await.map_err(runtime_error)?;
            }
            self.handle = Some(
                crate::runtime::start_with_mode(
                    &self.config,
                    self.store.clone(),
                    self.bus.clone(),
                    self.client.clone(),
                    self.resolution.clone(),
                    self.mode.clone(),
                )
                .map_err(runtime_error)?,
            );
            self.ready().await
        })
    }
    fn shutdown(mut self: Box<Self>) -> RoomFuture<'static, ()> {
        Box::pin(async move {
            if let Some(handle) = self.handle.take() {
                handle.shutdown().await.map_err(runtime_error)?;
            }
            Ok(())
        })
    }
}
impl RuntimeLauncher for DefaultLauncher {
    fn recover_on_open_mode(
        &self,
        store: &Store,
        mode: OpenMode,
        now: DateTime,
    ) -> Result<(), RoomError> {
        crate::router::recovery::recover_on_open_mode(store, mode, now)?;
        Ok(())
    }
    fn start_with_mode(
        &self,
        config: &SquadConfig,
        store: Store,
        bus: InProcessBus,
        client: OpenRouterClient,
        resolution: ResolutionSnapshot,
        mode: OpenMode,
    ) -> Result<Box<dyn RoomRuntime>, RoomError> {
        let handle = crate::runtime::start_with_mode(
            config,
            store.clone(),
            bus.clone(),
            client.clone(),
            resolution.clone(),
            mode.clone(),
        )
        .map_err(runtime_error)?;
        Ok(Box::new(LiveRuntime {
            handle: Some(handle),
            config: config.clone(),
            store,
            bus,
            client,
            resolution,
            mode,
        }))
    }
}
pub fn default_launcher() -> impl RuntimeLauncher {
    DefaultLauncher
}
pub(crate) fn configured_client(config: &SquadConfig) -> Result<OpenRouterClient, RoomError> {
    OpenRouterClient::from_config(config).map_err(|e| {
        RoomError::new(ErrorCode::CONFIG_INVALID, e.to_string()).with_public_cause(e.public_cause())
    })
}
// Explicit unlock also releases inherited descriptors during concurrent process startup.
struct RoomLease(RoomLock);
impl Drop for RoomLease {
    fn drop(&mut self) {
        let _ = self.0.file().unlock();
    }
}
struct Resources {
    store: Store,
    bus: InProcessBus,
    runtime: Box<dyn RoomRuntime>,
    _lock: RoomLease,
}
/// Optional limits for one exact ordinary job, or a transaction-checked Patch forecast.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct QuestionAdmissionOptions {
    /// Hard whole-run ceiling in microdollars, rounded down from user input.
    pub ceiling_micros: Option<u64>,
    /// Pending review replaced in the commit that writes its successor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replace_review: Option<EventId>,
    /// Request a review even when the ceiling is within the configured threshold.
    pub force_review: bool,
}

pub struct RoomHandle {
    ping_config: SquadConfig,
    ping_client: OpenRouterClient,
    ping_snapshot: ResolutionSnapshot,
    startup_checks: crate::ping::PingReport,
    resources: Mutex<Option<Resources>>,
    gate: tokio::sync::RwLock<()>,
    submissions: tokio::sync::Mutex<()>,
    contest_quotes: Mutex<ContestQuotes>,
    ping_reviews: Mutex<BTreeMap<EventId, (QuestionPreflight, PingSweep)>>,
    mode: OpenMode,
    roster: Vec<MemberNick>,
    daily_max: i64,
    cached: Mutex<RoomState>,
    observations: Mutex<(FeedReceiver, BTreeMap<MemberNick, Presence>)>,
    offline: BTreeMap<MemberNick, Presence>,
}
impl RoomHandle {
    pub async fn open(config: SquadConfig, room: &str, mode: OpenMode) -> Result<Self, RoomError> {
        if room != "main" || config.room != "main" {
            return Err(RoomError::public(
                ErrorCode::ROOM_NOT_FOUND,
                "Only room main is supported",
            ));
        }
        let client = configured_client(&config)?;
        Self::open_with_client(config, room, mode, client).await
    }
    pub async fn open_with_client(
        config: SquadConfig,
        room: &str,
        mode: OpenMode,
        client: OpenRouterClient,
    ) -> Result<Self, RoomError> {
        Self::open_with_launcher(config, room, mode, client, &default_launcher()).await
    }
    /// Provider and runtime injection for deterministic local fixtures.
    pub async fn open_with_launcher(
        config: SquadConfig,
        room: &str,
        mode: OpenMode,
        client: OpenRouterClient,
        launcher: &dyn RuntimeLauncher,
    ) -> Result<Self, RoomError> {
        Self::open_with_launcher_progress(config, room, mode, client, launcher, &|_| {}, false)
            .await
    }
    /// Open with transient seat progress, before the durable snapshot is ready.
    pub async fn open_with_progress(
        config: SquadConfig,
        room: &str,
        mode: OpenMode,
        progress: &(dyn Fn(&resolver::PinnedModel) + Send + Sync),
    ) -> Result<Self, RoomError> {
        let client = configured_client(&config)?;
        Self::open_with_launcher_progress(
            config,
            room,
            mode,
            client,
            &default_launcher(),
            progress,
            false,
        )
        .await
    }
    /// Headless interactive workers admit only the models available at startup.
    pub async fn open_headless(config: SquadConfig) -> Result<Self, RoomError> {
        let client = configured_client(&config)?;
        Self::open_with_launcher_progress(
            config,
            "main",
            OpenMode::Interactive,
            client,
            &default_launcher(),
            &|_| {},
            true,
        )
        .await
    }
    pub fn startup_checks(&self) -> &crate::ping::PingReport {
        &self.startup_checks
    }
    async fn open_with_launcher_progress(
        mut config: SquadConfig,
        room: &str,
        mode: OpenMode,
        client: OpenRouterClient,
        launcher: &dyn RuntimeLauncher,
        progress: &(dyn Fn(&resolver::PinnedModel) + Send + Sync),
        headless: bool,
    ) -> Result<Self, RoomError> {
        let headless = headless || mode == OpenMode::OneShot;
        if room != "main" || config.room != "main" {
            return Err(RoomError::public(
                ErrorCode::ROOM_NOT_FOUND,
                "Only room main is supported",
            ));
        }
        squad_agents::registry::Registry::new(&config).map_err(|e| {
            RoomError::new(ErrorCode::CONFIG_INVALID, e.to_string())
                .with_public_cause(e.public_cause())
        })?;
        let daily_max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
            .map_err(|_| RoomError::new(ErrorCode::CONFIG_INVALID, "Invalid daily max"))?;
        squad_store::session_lifecycle::ensure_resumable(&config.data_dir).map_err(|e| {
            RoomError::new(
                e.domain_code().unwrap_or(ErrorCode::NOT_READY),
                e.to_string(),
            )
        })?;
        check_data_dir(&config.data_dir)?;
        let lock = RoomLock::acquire(&config.data_dir.join("main.lock")).map_err(|e| {
            RoomError::new(ErrorCode::UNAVAILABLE, e.to_string()).with_public_cause(
                squad_protocol::PublicCause::LocalIo {
                    operation: squad_protocol::IoOperation::OpenDataFolder,
                    kind: squad_protocol::IoFailure::from_io(&e),
                },
            )
        })?;
        let lock = RoomLease(lock);
        if squad_store::session_lifecycle::is_deleted(&config.data_dir) {
            return Err(RoomError::public(
                ErrorCode::SESSION_NOT_FOUND,
                "No such session: this session was deleted. Run squad to start a new session.",
            ));
        }
        let path = config.data_dir.join("squad.db");
        let store = open_configured_store(&config, &path)?;
        crate::session_log::install(&store, &config)?;
        let mut persistence = crate::startup_consent::ConsentStore::new(store.clone(), daily_max)?;
        let client =
            client.with_model_recovery(std::sync::Arc::new(crate::resolution::AliasRecovery {
                store: store.clone(),
                config: config.clone(),
                max: daily_max,
                refreshed: tokio::sync::Mutex::new(std::collections::BTreeSet::new()),
            }));
        // This gate precedes resolution (including alias probes), cached health
        // and --no-ping. Restored sessions pass through the same gate. Never
        // read terminal input here: startup owns it while this future runs.
        let retired = config
            .agents
            .iter()
            .map(|member| member.model.as_str())
            .chain(std::iter::once(config.judge.model.as_str()))
            .find_map(|id| {
                squad_agents::catalog::retirement::reason(id).map(|reason| (id, reason))
            });
        if let Some((id, reason)) = retired {
            let inventory = client
                .fetch_catalog()
                .await
                .ok()
                .and_then(|value| resolver::normalize_catalog(value).ok());
            let listed = inventory
                .as_ref()
                .is_some_and(|models| models.contains_key(id));
            return Err(RoomError::new(
                ErrorCode::MODEL_UNAVAILABLE,
                squad_agents::catalog::retirement::message(id, &reason, listed),
            ));
        }
        let mut resolution = resolver::resolve_persisted_directly(
            &client,
            &config,
            u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
            &mut persistence,
            progress,
            headless && !config.ping.enabled,
        )
        .await
        .map_err(|e| {
            let code = match &e {
                resolver::ResolutionError::Configuration(_) => ErrorCode::CONFIG_INVALID,
                _ => ErrorCode::MODEL_CATALOG_UNAVAILABLE,
            };
            RoomError::new(code, e.to_string()).with_public_cause(e.public_cause())
        })?;
        // Alias cache entries and fresh probe responses can resolve to a
        // retired concrete ID even when the configured alias itself is valid.
        // Keep that identity visible and stop before any health/runtime call.
        if let Some((model, reason)) = resolution
            .members
            .iter()
            .chain(std::iter::once(&resolution.judge))
            .filter_map(|seat| seat.model.as_ref())
            .find_map(|model| {
                squad_agents::catalog::retirement::reason(&model.id).map(|reason| (model, reason))
            })
        {
            return Err(RoomError::new(
                ErrorCode::MODEL_UNAVAILABLE,
                squad_agents::catalog::retirement::message(
                    &model.id,
                    &reason,
                    resolution.catalog.models.contains_key(&model.id),
                ),
            ));
        }
        for seat in resolution
            .members
            .iter_mut()
            .chain(std::iter::once(&mut resolution.judge))
        {
            if persistence.denied.contains(&seat.nick) {
                seat.error = Some(crate::startup_consent::REFUSAL.into());
            }
        }
        if let Some(seat) = resolution
            .members
            .iter()
            .chain(std::iter::once(&resolution.judge))
            .find(|s| s.model.is_none() && !s.configured.starts_with('~'))
        {
            let variable = if seat.nick == "judge" {
                "SQUAD_JUDGE_MODEL".into()
            } else {
                format!("SQUAD_MODEL_{}", seat.nick.to_uppercase())
            };
            let error = squad_protocol::config::ConfigError::UnknownModel {
                variable,
                slug: seat.configured.clone(),
            };
            return Err(RoomError::new(ErrorCode::CONFIG_INVALID, error.to_string())
                .with_public_cause(error.public_cause()));
        }
        // A "~" alias is priced from its own listing entry. One the listing does not
        // carry cannot be bounded, and no identity probe may be sent to find out in
        // headless modes.
        if headless
            && !config.ping.enabled
            && let Some(seat) = resolution
                .members
                .iter()
                .chain(std::iter::once(&resolution.judge))
                .find(|s| s.model.is_none() && s.configured.starts_with('~'))
        {
            return Err(RoomError::new(
                ErrorCode::COST_UNKNOWN,
                format!(
                    "The complete worst case cannot be bounded: OpenRouter lists no price for {}. No provider request was sent. Use a listed, priced model ID (recommended): squad catalog, then squad setup. Cancel without dispatch: keep saved results.",
                    seat.configured
                ),
            ));
        }
        let report = crate::ping::check(&client, &config, &resolution, &store, progress).await?;
        if report.failed() && !headless {
            return Err(report.error());
        }
        if headless {
            for seat in resolution
                .members
                .iter_mut()
                .chain(std::iter::once(&mut resolution.judge))
            {
                if let Some(failure) = report
                    .models
                    .iter()
                    .find(|m| m.nick == seat.nick && !m.ok && !m.detail.starts_with("rate limited"))
                {
                    seat.model = None;
                    seat.error = Some(failure.detail.clone());
                }
            }
            persistence.save_resolution(&resolution)?;
        }
        if headless && !resolution.members.iter().any(|seat| seat.model.is_some()) {
            return Err(report.error());
        }
        launcher.recover_on_open_mode(&store, mode.clone(), chrono::Utc::now())?;
        if config.resume_tournament_peer_as.is_some()
            && !store.call(|db| Ok(db.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM contests c
                    JOIN contest_private_maps m ON m.contest_id=c.contest_id AND m.scope_key='tournament.setup'
                    JOIN json_each(m.map_json,'$.entrants') entrant
                    WHERE c.kind='tournament' AND c.active=1 AND entrant.value='peers'
                )",
                [],
                |row| row.get::<_, bool>(0),
            )?))?
        {
            config.resume_tournament_peer_as = None;
        }
        let mut bindings = BTreeMap::new();
        for (index, pinned) in resolution
            .members
            .iter()
            .chain(std::iter::once(&resolution.judge))
            .enumerate()
        {
            let Some(model) = &pinned.model else {
                continue;
            };
            let judge = index == config.agents.len();
            let effort = if judge {
                config.judge.reasoning_effort
            } else {
                let agent = config.agents.get(index).ok_or_else(|| {
                    RoomError::public(
                        ErrorCode::INVALID_REFERENCE,
                        "Saved roster does not match configured members",
                    )
                })?;
                agent
                    .reasoning_effort
                    .unwrap_or(config.defaults.reasoning_effort)
            };
            // The binding keeps the requested effort. Quote, reservation and the
            // request body all lower it with the same `fundable_effort` rule.
            bindings.insert(
                pinned.nick.clone(),
                ExecutorBinding {
                    model: Text::new(model.id.clone()).map_err(|_| {
                        RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid resolved model")
                    })?,
                    effort,
                },
            );
        }
        let roster: Vec<_> = config
            .agents
            .iter()
            .filter(|a| {
                !headless
                    || resolution
                        .members
                        .iter()
                        .any(|p| p.nick == a.nick.as_str() && p.model.is_some())
            })
            .map(|a| a.nick.clone())
            .collect();
        let mut router = Router::new(store.clone(), roster.clone(), bindings, daily_max)?
            .with_confirmation_threshold(config.budget.debate_confirm_usd)?;
        router.variable_defaults = (&config.defaults).into();
        router.engine_config = Some(config.clone());
        if mode == OpenMode::OneShot {
            router.engine_scope = Some(Default::default());
        } else {
            router.drive_contests()?;
        }
        let bus = InProcessBus::start(router)?;
        let receiver = bus.subscribe();
        let offline: BTreeMap<_, _> = resolution
            .members
            .iter()
            .filter(|p| p.model.is_none())
            .filter_map(|p| {
                let nick: MemberNick = p.nick.parse().ok()?;
                Some((
                    nick.clone(),
                    Presence {
                        nick,
                        status: PresenceStatus::Offline,
                        work_id: None,
                        queue_depth: 0,
                        error_code: Some(ErrorCode::MODEL_UNAVAILABLE),
                        observed_at: chrono::Utc::now(),
                    },
                ))
            })
            .collect();
        let state_presence = offline.clone();
        let state_roster = roster.clone();
        let cached = store.call(move |db| {
            let tx = db.transaction()?;
            crate::state::snapshot(&tx, &state_roster, &state_presence, &local_day(), daily_max)
        })?;
        let mut runtime = launcher.start_with_mode(
            &config,
            store.clone(),
            bus.clone(),
            client.clone(),
            resolution.clone(),
            mode.clone(),
        )?;
        if let Err(error) = runtime.ready().await {
            let _ = runtime.shutdown().await;
            return Err(error);
        }
        Ok(Self {
            startup_checks: report,
            ping_config: config.clone(),
            ping_client: client.clone(),
            ping_snapshot: resolution.clone(),
            mode,
            submissions: tokio::sync::Mutex::new(()),
            contest_quotes: Mutex::new(ContestQuotes::default()),
            ping_reviews: Mutex::new(BTreeMap::new()),
            resources: Mutex::new(Some(Resources {
                store,
                bus,
                runtime,
                _lock: lock,
            })),
            gate: tokio::sync::RwLock::new(()),
            roster,
            daily_max,
            cached: Mutex::new(cached),
            offline: offline.clone(),
            observations: Mutex::new((receiver, offline)),
        })
    }
    pub fn full_log_path(&self) -> std::path::PathBuf {
        self.ping_config.data_dir.join("log.md")
    }
    pub fn storage_errors(&self) -> Option<std::sync::Arc<std::sync::Mutex<Option<String>>>> {
        self.resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|resources| resources.store.errors())
    }
    pub async fn ping(&self, force: bool) -> Result<crate::ping::PingReport, RoomError> {
        let _guard = self.gate.read().await;
        let _serial = self.submissions.lock().await;
        match self.start_ping(force).await? {
            PingOutcome::Complete(report) => Ok(report),
            PingOutcome::Review(view, sweep) => {
                let error = RoomError::new(
                    crate::admission::Refusal::ApprovalRequired.public_code(),
                    format!(
                        "This model check requires approval for up to USD {}.{:06}. Review {} (recommended), or cancel.",
                        view.quote.upper_bound_micros / 1_000_000,
                        view.quote.upper_bound_micros % 1_000_000,
                        view.run_id,
                    ),
                );
                self.save_ping_review(view, sweep);
                Err(error)
            }
        }
    }

    async fn start_ping(&self, force: bool) -> Result<PingOutcome, RoomError> {
        admitted::start(
            &self.ping_client,
            &self.ping_config,
            &self.ping_snapshot,
            &self.store()?,
            force,
        )
        .await
    }

    fn save_ping_review(&self, view: QuestionPreflight, sweep: PingSweep) {
        let mut pending = self
            .ping_reviews
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pending.retain(|_, (view, _)| view.expires_at > chrono::Utc::now());
        pending.insert(view.run_id, (view, sweep));
    }

    fn ping_result(
        result: Result<crate::ping::PingReport, RoomError>,
        request_id: EventId,
    ) -> RequestResult {
        match result {
            Ok(report) => RequestResult::Internal(InternalResult::Text {
                text: std::iter::once("Model ping check".into())
                    .chain(report.models.iter().map(crate::ping::PingResult::line))
                    .chain(report.notice)
                    .collect::<Vec<_>>()
                    .join("\n"),
            }),
            Err(error) => RequestResult::Rejected {
                request_id,
                error: crate::router::error(error.code, error.message),
            },
        }
    }

    async fn submit_ping(&self) -> RequestResult {
        self.publish_ping_outcome(self.start_ping(false).await, EventId::new())
    }

    fn publish_ping_outcome(
        &self,
        outcome: Result<PingOutcome, RoomError>,
        request_id: EventId,
    ) -> RequestResult {
        match outcome {
            Ok(PingOutcome::Complete(report)) => Self::ping_result(Ok(report), request_id),
            Err(error) => Self::ping_result(Err(error), request_id),
            Ok(PingOutcome::Review(view, sweep)) => {
                let id = view.run_id;
                let displayed = view.clone();
                let outcome = self.store().and_then(|store| {
                    Ok(store.commit(
                        id,
                        "room-ping".into(),
                        displayed.quote.fingerprint.clone(),
                        move |tx, group| {
                            let cursor = group.push(
                                tx,
                                crate::router::envelope(
                                    id,
                                    Actor::System,
                                    vec![Recipient::Me],
                                    EnvelopePayload::SystemNotice(SystemNotice {
                                        code: Text::diagnostic("PING_REVIEW_REQUIRED"),
                                        text: Text::diagnostic(
                                            "Review the model check quote. Approve or cancel.",
                                        ),
                                        work_id: None,
                                        debate_id: None,
                                        case_id: None,
                                        contest_id: None,
                                    }),
                                ),
                            )?;
                            Ok(RequestResult::PendingConfirmation {
                                request_id: id,
                                preflight: PendingPreflight::Question(displayed),
                                cursor,
                            })
                        },
                    )?)
                });
                match outcome {
                    Ok(outcome) => {
                        self.save_ping_review(view, sweep);
                        outcome.result
                    }
                    Err(error) => Self::ping_result(Err(error), id),
                }
            }
        }
    }
    pub async fn submit(&self, request: Request) -> RequestResult {
        self.submit_scheduled(request, true, None).await
    }
    /// Durable acceptance without dispatching a provider call (`send --no-wait`).
    /// Requires OneShot mode; Interactive workers may independently resume queued work.
    pub async fn submit_commit_only(&self, request: Request) -> RequestResult {
        self.submit_scheduled(request, false, None).await
    }
    /// Prepare and fund one exact ordinary question, Retry, or Regen, or
    /// revalidate a bounded Patch forecast before queueing it. Any
    /// returned Question review uses the normal QuestionConfirm or Cancel.
    pub async fn submit_bounded_question(
        &self,
        request: Request,
        options: QuestionAdmissionOptions,
    ) -> RequestResult {
        self.submit_scheduled(request, true, Some(options)).await
    }

    /// Preview a whole tournament or direct review without writing to the room
    /// or sending a provider request. The receipt expires or is lost on reopen.
    pub async fn quote_contest(
        &self,
        request: Request,
        ceiling_micros: Option<u64>,
    ) -> Result<ContestRunQuote, RoomError> {
        let _guard = self.gate.read().await;
        let store = self.store()?;
        let path = store.call(|db| {
            db.path()
                .filter(|path| !path.is_empty())
                .map(str::to_owned)
                .ok_or(StoreError::Unavailable)
        })?;
        let config = self.ping_config.clone();
        let approval =
            tokio::task::spawn_blocking(move || -> squad_store::Result<ContestApproval> {
                let source = rusqlite::Connection::open_with_flags(
                    path,
                    rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                )?;
                ContestApproval::prepare(&source, &config, request, ceiling_micros)
            })
            .await
            .map_err(|_| RoomError::from(StoreError::Unavailable))??;
        let quote = approval.view.clone();
        self.contest_quotes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(approval);
        Ok(quote)
    }

    /// Consume the exact preview once. Changed, expired and replayed receipts
    /// refuse before any work can be queued.
    pub async fn confirm_contest_quote(&self, receipt_id: EventId) -> RequestResult {
        self.confirm_contest_run_quote(receipt_id, None).await
    }

    pub async fn confirm_contest_run_quote(
        &self,
        receipt_id: EventId,
        run_id: Option<EventId>,
    ) -> RequestResult {
        let _guard = self.gate.read().await;
        let _serial = self.submissions.lock().await;
        let resources = self
            .resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|r| (r.bus.clone(), r.store.clone()));
        let Some((bus, store)) = resources else {
            return crate::router::rejected(receipt_id, StoreError::Unavailable);
        };
        let approval = self
            .contest_quotes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take(receipt_id, run_id);
        let Some(approval) = approval else {
            return crate::router::rejected(
                receipt_id,
                StoreError::Domain(
                    ErrorCode::INVALID_STATE_TRANSITION,
                    "The contest quote expired or was already used. [r] Request a new quote (recommended); [Esc] Cancel.",
                ),
            );
        };
        let result = bus.confirm_contest(approval).await;
        self.wake_accepted(&store, &result);
        result
    }

    /// Decline a tool quote without creating a run or changing its budget.
    pub fn decline_contest_quote(&self, receipt: EventId, run: EventId) -> bool {
        self.contest_quotes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take(receipt, Some(run))
            .is_some()
    }

    async fn submit_scheduled(
        &self,
        request: Request,
        dispatch: bool,
        options: Option<QuestionAdmissionOptions>,
    ) -> RequestResult {
        if options.is_some()
            && !matches!(
                &request,
                Request::QuestionStart {
                    parsed: ParsedInput::Message { .. },
                    ..
                } | Request::UserMessage {
                    parsed: ParsedInput::Message { .. },
                    ..
                } | Request::FreshMessage {
                    parsed: ParsedInput::Message { .. },
                    ..
                } | Request::Retry { .. }
                    | Request::Regen { .. }
                    | Request::FollowupStart {
                        source: SavedFollowup {
                            mode: FollowupMode::Patch,
                            ..
                        },
                        ..
                    }
            )
        {
            return crate::router::rejected(
                crate::router::request_id(&request),
                squad_store::StoreError::Domain(
                    ErrorCode::INVALID_COMMAND,
                    "This action has no exact ordinary question quote. [r] Review an ordinary question (recommended); [Esc] cancel.",
                ),
            );
        }
        if matches!(request, Request::Models) || (!dispatch && matches!(request, Request::Ping)) {
            return RequestResult::Rejected {
                request_id: EventId::new(),
                error: crate::router::error(
                    ErrorCode::INVALID_COMMAND,
                    if matches!(request, Request::Models) {
                        "The model picker needs a terminal. Run squad setup, or use /models in the room."
                    } else {
                        "Model checks require waiting. Use squad doctor, or send /ping without --no-wait."
                    },
                ),
            };
        }
        let _guard = self.gate.read().await;
        let _serial = self.submissions.lock().await;
        if matches!(request, Request::Ping) {
            return self.submit_ping().await;
        }
        let id = crate::router::request_id(&request);
        if let Request::QuestionConfirm { run_id, .. } | Request::QuestionCancel { run_id, .. } =
            &request
        {
            if !dispatch
                && matches!(request, Request::QuestionConfirm { confirm: true, .. })
                && self
                    .ping_reviews
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .contains_key(run_id)
            {
                return Self::ping_result(
                    Err(RoomError::new(
                        ErrorCode::INVALID_COMMAND,
                        "Model checks require waiting. Approve the quote with waiting enabled, or cancel.",
                    )),
                    id,
                );
            }
            let pending = self
                .ping_reviews
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(run_id);
            if let Some((view, sweep)) = pending {
                if matches!(request, Request::QuestionConfirm { confirm: true, .. }) {
                    let result = match self.store() {
                        Ok(store) => {
                            sweep
                                .approve(view, &self.ping_client, &self.ping_config, &store)
                                .await
                        }
                        Err(error) => Err(error),
                    };
                    return self.publish_ping_outcome(result, id);
                }
                return RequestResult::Internal(InternalResult::Text {
                    text: "Model check cancelled. Run /ping again to review a new quote.".into(),
                });
            }
        }
        if !dispatch && self.mode != OpenMode::OneShot {
            return RequestResult::Rejected {
                request_id: id,
                error: crate::router::error(
                    ErrorCode::INVALID_COMMAND,
                    "Commit-only submission requires OneShot mode",
                ),
            };
        }
        let Some((bus, store)) = self
            .resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|r| (r.bus.clone(), r.store.clone()))
        else {
            return RequestResult::Rejected {
                request_id: id,
                error: crate::router::error(ErrorCode::NOT_READY, "Room is shut down"),
            };
        };
        let duplicate = store
            .call(move |db| {
                Ok(db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM receipts WHERE request_id=?)",
                    [id.to_string()],
                    |r| r.get::<_, bool>(0),
                )?)
            })
            .unwrap_or(true);
        let clear = matches!(request, Request::Clear { .. });
        if clear && !duplicate {
            let resources = self
                .resources
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
            if let Some(mut resources) = resources {
                let stopped = resources.runtime.pause().await;
                *self
                    .resources
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(resources);
                if let Err(error) = stopped {
                    return RequestResult::Rejected {
                        request_id: id,
                        error: error.into_payload(),
                    };
                }
            }
        }
        let result = if let Some(options) = options {
            bus.submit_question(request, options).await
        } else {
            bus.send(request).await
        };
        if clear && !duplicate {
            let resources = self
                .resources
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
            if let Some(mut resources) = resources {
                let restarted = resources.runtime.reset().await;
                *self
                    .resources
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(resources);
                if let Err(error) = restarted {
                    return RequestResult::Rejected {
                        request_id: id,
                        error: error.into_payload(),
                    };
                }
            }
        }
        if dispatch && !duplicate {
            self.wake_accepted(&store, &result);
        }
        result
    }

    fn wake_accepted(&self, store: &Store, result: &RequestResult) {
        if let RequestResult::Accepted { event_ids, .. } = result {
            let events = event_ids.clone();
            let work = store.call(move |db| {
                let mut ids = Vec::new();
                let mut q =
                    db.prepare("SELECT work_id FROM work WHERE trigger_event_id=? ORDER BY rowid")?;
                for event in events {
                    // Retry and regeneration retain their original trigger event.
                    // Their committed markers identify the newly admitted work.
                    // Admit those exact IDs; the runtime follows their replacement
                    // ancestry without waking unrelated work sharing the trigger.
                    if let Some(committed) = squad_store::events::by_id(db, event)? {
                        let allocated = match committed.content {
                            EnvelopePayload::WorkState(state)
                                if state.status == WorkStatus::Queued =>
                            {
                                Some(state.work_id)
                            }
                            EnvelopePayload::MessageSuperseded(marker) => {
                                Some(marker.replacement_work_id)
                            }
                            _ => None,
                        };
                        if let Some(id) = allocated
                            && !ids.contains(&id)
                        {
                            ids.push(id);
                        }
                    }
                    for row in q.query_map([event.to_string()], |r| r.get::<_, String>(0))? {
                        let id = row?.parse().map_err(|_| StoreError::Unavailable)?;
                        if !ids.contains(&id) {
                            ids.push(id);
                        }
                    }
                }
                Ok(ids)
            });
            if let Ok(ids) = work
                && let Some(resources) = self
                    .resources
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .as_ref()
            {
                resources.runtime.wake(&ids);
            }
        }
    }
    pub fn subscribe(&self) -> FeedReceiver {
        if let Some(resources) = self
            .resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
        {
            return resources.bus.subscribe();
        }
        let (sender, receiver) = tokio::sync::broadcast::channel(1);
        drop(sender);
        receiver
    }
    fn store(&self) -> Result<Store, RoomError> {
        self.resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|r| r.store.clone())
            .ok_or_else(|| RoomError::public(ErrorCode::NOT_READY, "Room is shut down"))
    }
    /// Upgrade disclosure to present once on the first screen after room open.
    pub fn upgrade_notice(&self) -> Result<Option<squad_store::schema::UpgradeNotice>, RoomError> {
        let store = self.store()?;
        Ok(store
            .recovery_copy()
            .zip(store.upgrade_notice())
            .map(|(path, text)| squad_store::schema::UpgradeNotice {
                recovery_copy: path.to_owned(),
                text: text.to_owned(),
            }))
    }
    /// Read durable upgrade facts and recheck the recovery file on every call.
    /// Reading, rendering and reopening never acknowledge the notice.
    pub fn pending_upgrade_notice(
        &self,
    ) -> Result<Option<squad_store::upgrade_notice::PendingUpgradeNotice>, RoomError> {
        Ok(self.store()?.pending_upgrade_notice()?)
    }
    /// Acknowledge only after an explicit successful Continue or Copy action.
    /// Store errors propagate so the caller keeps its notice open for retry.
    pub fn acknowledge_upgrade_notice(&self) -> Result<(), RoomError> {
        Ok(self.store()?.acknowledge_upgrade_notice()?)
    }
    pub async fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> Result<Vec<CommittedEnvelope>, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self
            .store()?
            .call(move |db| page_before(db, before, limit))?)
    }
    /// Durable broadcast-lag repair. This uses the store's whole-commit-group replay contract.
    pub async fn events_after(
        &self,
        after: Option<Cursor>,
        limit: usize,
    ) -> Result<Vec<CommittedEnvelope>, RoomError> {
        let _guard = self.gate.read().await;
        check_limit(limit)?;
        Ok(self
            .store()?
            .call(move |db| squad_store::events::page(db, after, limit))?)
    }
    /// Restore the OneShot driver scope of a previously admitted Tournament.
    /// This leaves dispatch ownership and the existing reservation in place.
    pub async fn resume_tournament_engine(
        &self,
        contest: ContestId,
        plan: PlanId,
        maximum_micros: u64,
    ) -> Result<(), RoomError> {
        let maximum_micros = i64::try_from(maximum_micros).map_err(|_| {
            RoomError::new(
                ErrorCode::COST_UNKNOWN,
                "The saved Tournament ceiling is invalid.",
            )
        })?;
        let _guard = self.gate.read().await;
        let bus = self
            .resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .map(|resources| resources.bus.clone())
            .ok_or(StoreError::Unavailable)?;
        bus.resume_tournament(contest, plan, maximum_micros).await?;
        Ok(())
    }

    pub async fn try_state(&self) -> Result<RoomState, RoomError> {
        let _guard = self.gate.read().await;
        let presence = {
            let mut observations = self
                .observations
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            loop {
                match observations.0.try_recv() {
                    Ok(FeedItem::Presence(event)) => {
                        if let EnvelopePayload::Presence(p) = event.content {
                            observations.1.insert(p.nick.clone(), p);
                        }
                    }
                    Ok(FeedItem::Committed(event))
                        if matches!(event.content, EnvelopePayload::RoomCleared(_)) =>
                    {
                        observations.1 = self.offline.clone()
                    }
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::TryRecvError::Lagged(_)) => {
                        observations.1 = self.offline.clone();
                    }
                    Err(_) => break,
                }
            }
            observations.1.clone()
        };
        let roster = self.roster.clone();
        let max = self.daily_max;
        let mut state = self.store()?.call(move |db| {
            let tx = db.transaction()?;
            crate::state::snapshot(&tx, &roster, &presence, &local_day(), max)
        })?;
        let now = chrono::Utc::now();
        state.pending_preflights.extend(
            self.ping_reviews
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .values()
                .filter(|(review, _)| review.expires_at > now)
                .map(|(review, _)| PendingPreflight::Question(review.clone())),
        );
        *self
            .cached
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = state.clone();
        Ok(state)
    }
    /// Recover the latest never-started cancelled editor submission locally.
    /// This is not part of public RoomState, events, exports or MCP telemetry.
    pub async fn cancelled_admission_inputs(
        &self,
    ) -> Result<BTreeMap<ContestId, UserMessageInput>, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self.store()?.call(|db| {
            let mut query = db.prepare("SELECT c.contest_id,c.state_json,COALESCE(c.pending_request_json,json_object('input',json(a.body))) FROM contests c LEFT JOIN bass_ackwards_prd_records a ON a.contest_id=c.contest_id AND a.record_key='cancelled_admission_input' AND c.kind='bass_ackwards_prd' AND json_extract(c.state_json,'$.state')='STOPPED' AND json_extract(c.state_json,'$.terminalReason')='cancelled' WHERE c.epoch=(SELECT epoch FROM room_meta) AND c.active=0 AND (c.kind!='bass_ackwards_prd' OR (json_extract(c.state_json,'$.state')='STOPPED' AND json_extract(c.state_json,'$.terminalReason')='cancelled')) AND (c.pending_request_json IS NOT NULL OR a.body IS NOT NULL) AND (c.state_json LIKE '%\"cancelled\"%' OR c.state_json LIKE '%\"CANCELLED\"%') AND NOT EXISTS(SELECT 1 FROM work w WHERE w.contest_id=c.contest_id OR w.debate_id=c.contest_id) ORDER BY c.rowid DESC LIMIT 1")?;
            let mut drafts = BTreeMap::new();
            for row in query.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)))? {
                let (id, state, pending) = row?;
                let state: serde_json::Value = serde_json::from_str(&state)?;
                let reason = state.get("terminalReason").or_else(|| state.pointer("/state/terminalReason"));
                let cancelled = reason.and_then(serde_json::Value::as_str) == Some("cancelled")
                    || state.get("state").and_then(serde_json::Value::as_str) == Some("CANCELLED")
                    || state.pointer("/state/state").and_then(serde_json::Value::as_str) == Some("CANCELLED");
                if !cancelled { continue; }
                let pending: serde_json::Value = serde_json::from_str(&pending)?;
                let input = if let Some(input) = pending.get("input") {
                    Some(serde_json::from_value(input.clone())?)
                } else if let Ok(Request::UserMessage { input, .. }) = serde_json::from_value(pending) {
                    Some(input)
                } else {
                    None
                };
                if let Some(input) = input {
                    let id = id.parse().map_err(|_| StoreError::Domain(ErrorCode::INVALID_STATE_TRANSITION, "Invalid retained admission identifier"))?;
                    drafts.insert(id, input);
                }
            }
            Ok(drafts)
        })?)
    }

    pub async fn state(&self) -> RoomState {
        match self.try_state().await {
            Ok(state) => state,
            Err(error) => {
                tracing::error!(code=?error.code,"Room state unavailable; retaining last valid snapshot");
                self.cached
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clone()
            }
        }
    }
    /// Snapshot durable work statuses and provider attempts attributed to this contest.
    /// Ordinary question previews and durable work/usage projections for MCP.
    pub async fn question(&self, id: EventId) -> Result<Option<serde_json::Value>, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self.store()?.call(move |db| {
            let tx = db.transaction()?;
            crate::router::questions::get(&tx, id)
        })?)
    }
    /// Replace a pending question review with a fresh, explicitly reviewed quote.
    pub async fn refresh_question(&self, run_id: EventId) -> RequestResult {
        let request_id = EventId::new();
        let input = async {
            let _guard = self.gate.read().await;
            Ok::<_, RoomError>(self.store()?.call(move |db| {
                crate::router::questions::prepared::refresh_input(db, run_id, request_id)
            })?)
        }
        .await;
        let Ok(Some((request, ceiling_micros))) = input else {
            return crate::router::rejected(
                request_id,
                squad_store::StoreError::Domain(
                    ErrorCode::INVALID_STATE_TRANSITION,
                    "No pending question to refresh. Cancel or reopen the room.",
                ),
            );
        };
        self.submit_bounded_question(
            request,
            QuestionAdmissionOptions {
                ceiling_micros,
                force_review: true,
                replace_review: Some(run_id),
            },
        )
        .await
    }
    pub async fn questions(&self) -> Result<Vec<serde_json::Value>, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self.store()?.call(|db| {
            let tx = db.transaction()?;
            crate::router::questions::list(&tx)
        })?)
    }
    pub async fn contest_activity(
        &self,
        contest_id: ContestId,
    ) -> Result<ContestActivity, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self.store()?.call(move |db| {
            let tx = db.transaction()?;
            crate::state::contest_activity(&tx, contest_id)
        })?)
    }
    pub async fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> Result<String, RoomError> {
        let _guard = self.gate.read().await;
        let secret = &self.ping_config.openrouter_api_key;
        crate::export::export_with_checkpoint_scrubber(&self.store()?, scope, id, &|text| {
            secret.redact_checkpoint(&crate::session_log::strip_controls(text))
        })
        .map(|markdown| secret.redact(&markdown))
        .map_err(export_error)
    }
    /// Generate the shareable room document for file publication.
    pub async fn saved_room_document(&self) -> Result<String, RoomError> {
        let _guard = self.gate.read().await;
        crate::export::saved_document(&self.store()?, ExportScope::Room, None).map_err(export_error)
    }
    /// Identity used by the local document writer.
    pub async fn document_session_id(&self) -> Result<Option<String>, RoomError> {
        let _guard = self.gate.read().await;
        Ok(self
            .store()?
            .call(|db| Ok(crate::export::managed_session_id(db)))?)
    }
    /// Private document provenance; excluded from RoomState and wire events.
    pub async fn document_prices(
        &self,
    ) -> Result<Vec<crate::export::advice::WorkPrice>, RoomError> {
        let _guard = self.gate.read().await;
        self.store()?
            .call(|db| crate::export::advice::retained_prices(db))
            .map_err(RoomError::from)
    }
    fn store_has_active_work(store: &Store) -> squad_store::Result<bool> {
        store.call(|db| {
            let running: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM work WHERE status='running' AND epoch=(SELECT epoch FROM room_meta))",
                [],
                |row| row.get(0),
            )?;
            Ok(running || !squad_store::leases::eligible(db)?.is_empty())
        })
    }

    /// Read the committed queue under the room gate, even if the client feed
    /// has not yet delivered the accepted work.
    pub async fn has_active_work(&self) -> Result<bool, RoomError> {
        let _guard = self.gate.read().await;
        Ok(Self::store_has_active_work(&self.store()?)?)
    }

    pub async fn shutdown(&self) -> Result<(), RoomError> {
        self.shutdown_room(false).await
    }

    /// The terminal disappeared. Stop admitted work durably before closing the
    /// runtime, which records the final usage evidence for interrupted sends.
    pub async fn shutdown_interrupted(&self) -> Result<(), RoomError> {
        self.shutdown_room(true).await
    }

    async fn shutdown_room(&self, interrupted: bool) -> Result<(), RoomError> {
        let _guard = self.gate.write().await;
        let resources = self
            .resources
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(resources) = resources {
            let Resources {
                runtime,
                bus,
                store,
                _lock,
            } = resources;
            let cancellation = if interrupted {
                match Self::store_has_active_work(&store) {
                    Ok(true) => match bus
                        .send(Request::Stop {
                            request_id: EventId::new(),
                            target: None,
                        })
                        .await
                    {
                        RequestResult::Rejected { error, .. } => {
                            Err(RoomError::new(error.code, error.text.to_string()))
                        }
                        _ => Ok(()),
                    },
                    Ok(false) => Ok(()),
                    Err(error) => Err(error.into()),
                }
            } else {
                Ok(())
            };
            let result = runtime.shutdown().await;
            drop(bus);
            let persisted = store.call(|db| {
                db.execute_batch("PRAGMA wal_checkpoint(PASSIVE)")?;
                Ok(())
            });
            store.close();
            drop(store);
            drop(_lock);
            cancellation?;
            result?;
            persisted?;
        }
        Ok(())
    }
}
pub(crate) fn open_configured_store(
    config: &SquadConfig,
    path: &std::path::Path,
) -> Result<Store, RoomError> {
    let existing_vars = existing_variables(path)?;
    let store = Store::open(path)?;
    let rounds = config.defaults.rounds;
    let grill = config.defaults.grill_rounds;
    let census = config.defaults.census_passes;
    let negotiate_rounds = config.defaults.negotiate_rounds;
    let readback_rounds = config.defaults.readback_rounds;
    let debug_rounds = config.defaults.debug_rounds;
    let tune_generations = config.defaults.tune_generations;
    let prd_human_review = config.defaults.prd_human_review;

    store.call(move |db| {
        let tx = db.transaction()?;
        for (name, value) in [
            ("ROUNDS", rounds),
            ("GRILL_ROUNDS", grill),
            ("CENSUS_PASSES", census),
            ("NEGOTIATE_ROUNDS", negotiate_rounds),
            ("READBACK_ROUNDS", readback_rounds),
            ("DEBUG_ROUNDS", debug_rounds),
            ("TUNE_GENERATIONS", tune_generations),
            ("PRD_HUMAN_REVIEW", prd_human_review),
        ] {
            if !existing_vars.iter().any(|stored| stored == name) {
                tx.execute(
                    "UPDATE vars SET value=? WHERE name=?",
                    rusqlite::params![value, name],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    })?;
    Ok(store)
}

fn existing_variables(path: &std::path::Path) -> Result<Vec<String>, RoomError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(StoreError::from)?;
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='vars')",
            [],
            |r| r.get(0),
        )
        .map_err(StoreError::from)?;
    if !exists {
        return Ok(Vec::new());
    }
    let mut q = db
        .prepare("SELECT name FROM vars")
        .map_err(StoreError::from)?;
    Ok(q.query_map([], |r| r.get::<_, String>(0))
        .map_err(StoreError::from)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(StoreError::from)?)
}
fn local_day() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
fn check_limit(limit: usize) -> Result<(), RoomError> {
    if !(1..=500).contains(&limit) {
        return Err(RoomError::public(
            ErrorCode::INVALID_COMMAND,
            "Page limit must be between 1 and 500",
        ));
    }
    Ok(())
}
fn page_before(
    db: &mut rusqlite::Connection,
    before: Option<Cursor>,
    limit: usize,
) -> squad_store::Result<Vec<CommittedEnvelope>> {
    check_limit(limit).map_err(|_| {
        StoreError::Domain(
            ErrorCode::INVALID_COMMAND,
            "Page limit must be between 1 and 500",
        )
    })?;
    let tx = db.transaction()?;
    if let Some(cursor) = before {
        // Use the owning validation for future and cleared cursors, even for an empty page.
        squad_store::events::page(&tx, Some(cursor), 0)?;
    }
    // The limit is a target: expand the oldest selected group. If `before`
    // falls inside a group, exclude that group to keep the boundary exclusive.
    let mut q=tx.prepare("WITH selected AS (SELECT commit_start_seq FROM events WHERE (?1 IS NULL OR commit_start_seq+commit_size<=?1) ORDER BY seq DESC LIMIT ?2) SELECT seq FROM events WHERE seq >= (SELECT MIN(commit_start_seq) FROM selected) AND (?1 IS NULL OR commit_start_seq+commit_size<=?1) ORDER BY seq")?;
    let sequences = q
        .query_map(
            rusqlite::params![before.map(Cursor::get), limit as i64],
            |r| r.get::<_, i64>(0),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    sequences
        .into_iter()
        .map(|seq| squad_store::events::at(&tx, seq))
        .collect()
}
fn export_error(error: crate::export::ExportError) -> RoomError {
    let code = match error {
        crate::export::ExportError::ContestNotFound => ErrorCode::CONTEST_NOT_FOUND,
        crate::export::ExportError::ReadFailed => ErrorCode::UNAVAILABLE,
        _ => ErrorCode::INVALID_COMMAND,
    };
    RoomError::new(code, error.to_string()).with_public_cause(error.public_cause())
}
/// Read a standalone file from the committed store without starting a room.
pub fn saved_document_offline(
    data_dir: &std::path::Path,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, RoomError> {
    crate::export::saved_document(
        &crate::export::StoreExportSource::new(data_dir.join("squad.db")),
        scope,
        id,
    )
    .map_err(export_error)
}

/// Read-only export never acquires `main.lock` or starts provider workers.
pub fn export_offline(
    data_dir: &std::path::Path,
    room: &str,
    scope: ExportScope,
    id: Option<ContestId>,
) -> Result<String, RoomError> {
    if room != "main" {
        return Err(RoomError::public(
            ErrorCode::ROOM_NOT_FOUND,
            "Only room main is supported",
        ));
    }
    crate::export::export(
        &crate::export::StoreExportSource::new(data_dir.join("squad.db")),
        scope,
        id,
    )
    .map_err(export_error)
}

#[cfg(test)]
mod public_runtime_error_tests {
    #[test]
    fn runtime_failure_keeps_public_cause_without_debug_payloads() {
        for (message, expected) in [
            ("database is locked", "busy or locked"),
            (
                "Invalid stored contract sk-or-v1-private Bearer other-token",
                "expected format",
            ),
        ] {
            let error = super::runtime_error(squad_protocol::ReaderError::StoreUnavailable {
                message: message.into(),
            });
            assert!(error.message.contains(expected));
            assert!(!error.message.contains("sk-or-v1-private"));
            assert!(!error.message.contains("other-token"));
            assert!(!error.message.contains("StoreUnavailable"));
        }
    }
}

#[cfg(test)]
mod submission_rejection_runtime_tests {
    use super::*;
    #[test]
    fn runtime_error_retains_submission_cause() {
        let payload: ErrorPayload = serde_json::from_value(serde_json::json!({
            "code":"INTERNAL_ERROR", "text":"domain invariant", "retryable":false
        }))
        .unwrap();
        let reader = squad_agents::accounting::acknowledged(RequestResult::Rejected {
            request_id: EventId::new(),
            error: payload,
        })
        .unwrap_err();
        let actual = runtime_error(reader);
        assert_eq!(actual.code, ErrorCode::INTERNAL_ERROR);
        assert_eq!(actual.message, "domain invariant");
    }
}
