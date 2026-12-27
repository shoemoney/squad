//! Private scratch homes with guarded login copies for admitted calls and explicit proofs.
use super::{CliKind, CliSettings, health::CliOutcome, lock::Guard};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;
const CODEX_PROFILE: &str = include_str!("profiles/codex.toml");
const CLAUDE_PROFILE: &str = include_str!("profiles/claude.json");
const QWEN_PROFILE: &str = include_str!("profiles/qwen.json");
/// The inherited environment variable carrying the QwenCloud Token Plan key (the name aigate uses).
pub const QWEN_KEY_ENV: &str = "QWEN_TOKENPLAN_KEY";
/// Token Plan keys are issued with this prefix; pay-as-you-go QwenCloud keys start with plain `sk-`.
const QWEN_KEY_PREFIX: &str = "sk-sp-";
const GROK_PROFILE: &str = include_str!("profiles/grok.toml");
const MUSE_PROFILE: &str = include_str!("profiles/muse.json");
const KIMI_CONFIG_PROFILE: &str = include_str!("profiles/kimi.toml");
const KIMI_AGENT_PROFILE: &str = include_str!("profiles/kimi-agent.yaml");
const GEMINI_PROFILE: &str = include_str!("profiles/gemini.json");
const GEMINI_POLICY: &str = include_str!("profiles/gemini-deny-all.toml");

#[derive(Debug)]
pub struct Error {
    pub outcome: CliOutcome,
    pub message: String,
    pub(super) errno: Option<rustix::io::Errno>,
}
impl Error {
    pub fn new(outcome: CliOutcome, message: impl Into<String>) -> Self {
        Self {
            outcome,
            message: message.into(),
            errno: None,
        }
    }
    pub fn io_at(path: &Path, cause: std::io::Error) -> Self {
        Self::io(std::io::Error::new(
            cause.kind(),
            format!("{}: {cause}", path.display()),
        ))
    }
    pub fn io(cause: std::io::Error) -> Self {
        Self::new(
            CliOutcome::LocalFailure,
            format!(
                "Squad could not create a private workspace. Nothing was sent. Cause: {cause}. Next: check the path, permissions and available space, then try again."
            ),
        )
    }
}
pub(crate) fn combine_finish<T>(
    probe: Result<T, Error>,
    finish: Result<(), Error>,
) -> Result<T, Error> {
    match (probe, finish) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(e), Ok(())) => Err(e),
        (Ok(_), Err(e)) => Err(e),
        (Err(probe), Err(mut finish)) => {
            if matches!(probe.outcome, CliOutcome::Safety { .. }) {
                finish.outcome = probe.outcome;
            }
            finish.message = format!("{}; cleanup: {}", probe.message, finish.message);
            Err(finish)
        }
    }
}
fn login_error() -> Error {
    Error::new(
        CliOutcome::Unconfirmed,
        "CLI login copy could not be read, refreshed or removed; sign in again",
    )
}
fn unsafe_root(p: &Path, problem: &str) -> Error {
    Error::new(
        CliOutcome::UnsafeRoot,
        format!(
            "Unsafe CLI workspace root: {}: {problem}. Next: Inspect and repair this path (recommended), use OpenRouter, or Back to exit.",
            p.display()
        ),
    )
}
// Resolve existing ancestors before appending a new suffix (e.g. macOS /var -> /private/var).
fn resolved_path(path: &Path) -> Result<PathBuf, Error> {
    if !path.is_absolute() {
        return Err(unsafe_root(path, "path must be absolute"));
    }
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                let base = fs::canonicalize(ancestor)
                    .map_err(|_| unsafe_root(ancestor, "path cannot be inspected or resolved"))?;
                return Ok(base
                    .join(path.strip_prefix(ancestor).map_err(|_| {
                        unsafe_root(path, "path cannot be inspected or resolved")
                    })?));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(unsafe_root(
                    ancestor,
                    "path cannot be inspected or resolved",
                ));
            }
        }
    }
    Err(unsafe_root(path, "path cannot be inspected or resolved"))
}
pub fn check_ancestors(root: &Path, real_home: &Path) -> Result<(), Error> {
    if !root.is_absolute() {
        return Err(unsafe_root(root, "path must be absolute"));
    }
    let resolved = resolved_path(root)?;
    let root = resolved.as_path();
    let home = resolved_path(real_home)?;
    if root.starts_with(&home) {
        return Err(unsafe_root(root, "root must be outside the real HOME"));
    }
    #[cfg(test)]
    let boundary = test_boundary(root);
    #[cfg(not(test))]
    let boundary: Option<PathBuf> = None;
    walk_ancestors(root, boundary.as_deref(), inspect_ancestor)
}
/// Codex's Linux sandbox makes these folders, empty, for the moment a command runs, in places
/// such as /tmp. An empty one configures nothing. One that is gone again counts as absent.
pub(super) fn empty_sandbox_folder(path: &Path) -> bool {
    if !matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some(".git" | ".agents" | ".codex")
    ) {
        return false;
    }
    let gone = |e: std::io::Error| e.kind() == std::io::ErrorKind::NotFound;
    match fs::symlink_metadata(path) {
        // A symlink is not a directory here, so it stays refused.
        Ok(m) if m.is_dir() => match fs::read_dir(path) {
            Ok(mut entries) => entries.next().is_none(),
            Err(e) => gone(e),
        },
        Ok(_) => false,
        Err(e) => gone(e),
    }
}
fn inspect_ancestor(ancestor: &Path) -> Result<(), Error> {
    const MARKERS: [&str; 31] = [
        ".env",
        ".git",
        ".mcp.json",
        ".agents",
        ".agent",
        "_agents",
        "_agent",
        ".jj",
        ".hg",
        ".repo",
        ".citc",
        "codeium.yml",
        "codeium.yaml",
        ".codeium.yml",
        ".codeium.yaml",
        ".claude",
        ".codex",
        ".cursor",
        ".gemini",
        ".grok",
        ".kimi",
        ".kimi-code",
        ".muse",
        ".qwen",
        "agents.md",
        "claude.md",
        "gemini.md",
        "qwen.md",
        ".opencode",
        ".cursorrules",
        ".clinerules",
    ];
    match fs::symlink_metadata(ancestor) {
        Ok(m) => {
            if m.file_type().is_symlink() || !m.is_dir() {
                return Err(unsafe_root(
                    ancestor,
                    "ancestor must be a directory and cannot be a symlink",
                ));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => {
            return Err(unsafe_root(
                ancestor,
                "path cannot be inspected or resolved",
            ));
        }
    }
    for e in fs::read_dir(ancestor)
        .map_err(|_| unsafe_root(ancestor, "path cannot be inspected or resolved"))?
    {
        let e = e.map_err(|_| unsafe_root(ancestor, "path cannot be inspected or resolved"))?;
        if MARKERS.contains(
            &e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .as_str(),
        ) && !empty_sandbox_folder(&e.path())
        {
            return Err(unsafe_root(
                &e.path(),
                "ancestor contains a CLI configuration or guidance marker",
            ));
        }
    }
    Ok(())
}

fn walk_ancestors(
    root: &Path,
    boundary: Option<&Path>,
    mut inspect: impl FnMut(&Path) -> Result<(), Error>,
) -> Result<(), Error> {
    for ancestor in root
        .ancestors()
        .take_while(|a| boundary.is_none_or(|b| a.starts_with(b)))
    {
        inspect(ancestor)?;
    }
    Ok(())
}
pub fn check_system(paths: &[PathBuf]) -> Result<(), Error> {
    for path in paths {
        match fs::symlink_metadata(path) {
            Ok(_) => {
                return Err(unsafe_root(
                    path,
                    "system configuration exists and cannot be safely isolated",
                ));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(unsafe_root(path, "path cannot be inspected or resolved")),
        }
    }
    Ok(())
}
pub(crate) fn private_dir(p: &Path) -> Result<(), Error> {
    if !p.exists() {
        let mut b = fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(p).map_err(|e| Error::io_at(p, e))?;
    }
    check_private(p)
}
pub fn check_private(p: &Path) -> Result<(), Error> {
    let m = fs::symlink_metadata(p)
        .map_err(|_| unsafe_root(p, "path cannot be inspected or resolved"))?;
    if !m.is_dir() || m.file_type().is_symlink() {
        return Err(unsafe_root(
            p,
            "private directory cannot be a symlink or non-directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        if m.uid() != rustix::process::getuid().as_raw() || m.permissions().mode() & 0o777 != 0o700
        {
            return Err(Error::new(
                CliOutcome::UnsafeRoot,
                format!(
                    "Unsafe CLI workspace root: {}: owner must be uid {} and permissions must be 0700 (found uid {}, mode {:o}). Next: Repair ownership/permissions (recommended), use OpenRouter, or Back to exit.",
                    p.display(),
                    rustix::process::getuid().as_raw(),
                    m.uid(),
                    m.permissions().mode() & 0o777
                ),
            ));
        }
    }
    Ok(())
}
fn write(p: &Path, text: &str) -> Result<(), Error> {
    if let Some(parent) = p.parent() {
        private_dir(parent)?;
    }
    crate::config::write_private(p, text).map_err(|e| Error::io_at(p, e))
}
pub struct Workspace {
    pub(super) confirmation: bool,
    pub(super) reuse_doctor: bool,
    pub(super) doctor_passed: std::sync::atomic::AtomicBool,
    temp: Option<tempfile::TempDir>,
    owner: Owner,
    pub dir: PathBuf,
    pub prompt: PathBuf,
    pub home: PathBuf,
    pub kind: CliKind,
    root: PathBuf,
    system_paths: Vec<PathBuf>,
    real_home: PathBuf,
    credentials: Vec<Credential>,
    // The inherited Claude plan token or Qwen token-plan key: the only credentials that
    // bypass login-file copying. Held in memory and the child env only, never persisted.
    inherited_key: Option<crate::config::ApiKey>,
    guard: Option<Guard>,
    keep: bool,
    pub(crate) admitted_env: BTreeMap<String, String>,
    /// Test fakes use a generic login file for the Codex kind.
    #[cfg(test)]
    pub(super) generic_login: bool,
}
/// A lock held beside a seat folder for as long as its Squad lives. The kernel
/// frees it when the process dies, however it dies, which is the only proof a
/// later start accepts before deleting the folder.
#[derive(Default)]
struct Owner(Option<(fs::File, PathBuf)>);
impl Owner {
    fn path(dir: &Path) -> PathBuf {
        let mut path = dir.as_os_str().to_owned();
        path.push(".owner");
        path.into()
    }
    /// Locked under a temporary name first, so a sweep never sees it unlocked.
    fn claim(dir: &Path) -> Result<Self, Error> {
        let path = Self::path(dir);
        let parent = dir.parent().unwrap_or(dir);
        let file = tempfile::Builder::new()
            .prefix(".claim-")
            .tempfile_in(parent)
            .map_err(|e| Error::io_at(parent, e))?;
        file.as_file()
            .try_lock()
            .map_err(|e| Error::io_at(&path, e.into()))?;
        let file = file
            .persist(&path)
            .map_err(|e| Error::io_at(&path, e.error))?;
        Ok(Self(Some((file, path))))
    }
    /// The folder is gone, or deliberately kept: nothing to sweep later.
    fn release(&mut self) {
        if let Some((_file, path)) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Remove seat folders, login copies included, left by a Squad that was killed.
pub fn sweep_leftovers(env: &BTreeMap<String, String>) {
    sweep(&runtime_root(env));
}
fn sweep(root: &Path) {
    if check_private(root).is_err() {
        return;
    }
    let Ok(entries) = fs::read_dir(root).map(|e| e.flatten()) else {
        return;
    };
    for entry in entries {
        let name = entry.file_name();
        let Some(dir) = name
            .to_str()
            .filter(|n| n.starts_with("cli-"))
            .and_then(|n| n.strip_suffix(".owner"))
            .map(|n| root.join(n))
        else {
            continue;
        };
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        let Ok(file) = options.open(entry.path()) else {
            continue;
        };
        if file.try_lock().is_err() {
            continue; // its owner is alive
        }
        if fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
            // The login copy lives under home: it goes first.
            let _ = fs::remove_dir_all(dir.join("home"));
            let _ = fs::remove_dir_all(&dir);
        }
        if fs::symlink_metadata(&dir).is_err() {
            let _ = fs::remove_file(entry.path());
        }
    }
}

struct Credential {
    real: PathBuf,
    private: PathBuf,
    before: Vec<u8>,
    write_back: bool,
}
/// String values under keys that name a credential, anywhere in a JSON login file, each with
/// its JSON pointer.
fn credential_strings<'a>(
    value: &'a serde_json::Value,
    at: &str,
    out: &mut Vec<(String, &'a str)>,
) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
                let key = key.to_ascii_lowercase();
                let named = ["token", "secret", "key", "password"]
                    .iter()
                    .any(|word| key.contains(word));
                match value {
                    serde_json::Value::String(text) if named => out.push((path, text)),
                    _ => credential_strings(value, &path, out),
                }
            }
        }
        serde_json::Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                credential_strings(item, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}
/// The credential values long enough to redact.
pub(super) fn collect_secrets(bytes: &[u8], out: &mut std::collections::BTreeSet<String>) {
    let Ok(value) = serde_json::from_slice(bytes) else {
        return;
    };
    let mut found = Vec::new();
    credential_strings(&value, "", &mut found);
    out.extend(
        found
            .into_iter()
            .filter(|(_, text)| text.len() >= 16)
            .map(|(_, text)| text.to_owned()),
    );
}
/// The values a renewed login cannot do without: the main login's access and refresh token, or
/// the kind's own credential. Side entries (id_token, token_type, the logins of connected tools)
/// may come and go: refusing a renewed file over one would keep a refresh token that is dead.
fn main_credentials<'a>(kind: CliKind, found: Vec<(String, &'a str)>) -> Vec<(String, &'a str)> {
    let plain = |key: &str| key.to_ascii_lowercase().replace(['_', '-'], "");
    let pick = |wanted: &dyn Fn(&str) -> bool| -> Vec<(String, &'a str)> {
        found
            .iter()
            .filter(|(path, _)| {
                !path.split('/').any(|key| plain(key).contains("mcp"))
                    && wanted(&plain(path.rsplit('/').next().unwrap_or_default()))
            })
            .cloned()
            .collect()
    };
    let tokens = pick(&|key| {
        key.ends_with("accesstoken")
            || key.ends_with("refreshtoken")
            // Grok calls its access token just "key".
            || (kind == CliKind::Grok && key == "key")
    });
    if !tokens.is_empty() {
        return tokens;
    }
    // Only a fallback: a Muse OAuth login may drop its API key.
    let own = pick(&|key| kind == CliKind::Muse && key == "apikey");
    if own.is_empty() { found } else { own }
}
/// Whether `after` can still sign in the way `before` did. A CLI killed while writing, or one
/// that cleared its login after an error, must not replace a working login.
fn still_a_login(kind: CliKind, before: &[u8], after: &[u8]) -> bool {
    use serde_json::Value;
    if after.iter().all(u8::is_ascii_whitespace) {
        return false;
    }
    let Ok(before) = serde_json::from_slice::<Value>(before) else {
        // Not JSON, so its parts are unknown: text must stay text, and a file less than half
        // as long was most likely cut while it was written.
        return after.len() * 2 >= before.len()
            && (std::str::from_utf8(before).is_err() || std::str::from_utf8(after).is_ok());
    };
    let Ok(after) = serde_json::from_slice::<Value>(after) else {
        return false;
    };
    let emptied = |value: &Value| {
        value.as_object().is_some_and(serde_json::Map::is_empty)
            || value.as_array().is_some_and(Vec::is_empty)
    };
    // A file with no named credential has nothing else to be checked by.
    if emptied(&after) && !emptied(&before) {
        return false;
    }
    let mut had = Vec::new();
    credential_strings(&before, "", &mut had);
    had.retain(|(_, old)| !old.is_empty());
    let had = main_credentials(kind, had);
    std::mem::discriminant(&before) == std::mem::discriminant(&after)
        && had.iter().all(|(path, _)| {
            after
                .pointer(path)
                .and_then(Value::as_str)
                .is_some_and(|new| !new.is_empty())
        })
}
fn inert_claude_limits(value: &serde_json::Value) -> bool {
    // Restrictions remove abilities. Defaults require their own narrow contract.
    value.as_object().is_some_and(|object| {
        object.iter().all(|(key, value)| {
            matches!(
                key.as_str(),
                "restrictions" | "compliance_taints" | "monitoring_notice"
            ) || (key == "defaults"
                && value.as_object().is_some_and(|defaults| {
                    defaults
                        .iter()
                        .all(|(key, value)| key == "remote_control_at_startup" && value == false)
                }))
        })
    })
}
pub(super) fn refuse_unadmitted_claude(kind: CliKind, settings: &CliSettings) -> Result<(), Error> {
    if kind == CliKind::Claude && !super::admitted(kind, settings) {
        return Err(Error::new(CliOutcome::NotAdmitted, kind.missing_proof()));
    }
    Ok(())
}
/// State of the fetched Claude policy files. `Partial` means a file exists but does not
/// parse yet: native writes truncate first, so a reader can catch a half-written file.
enum RemoteSettings {
    Clean,
    Partial,
    Managed,
}

fn managed_settings_error() -> Error {
    Error::new(
        CliOutcome::Safety {
            tool_tripwire: false,
        },
        "This account has admin-managed settings; seats cannot run for it. Next: keep OpenRouter (recommended), show the isolation guide, or Back.",
    )
}

fn claude_remote_settings_state(kind: CliKind, home: &Path) -> Result<RemoteSettings, Error> {
    if kind != CliKind::Claude {
        return Ok(RemoteSettings::Clean);
    }
    let mut partial = false;
    for name in ["remote-settings.json", "policy-limits.json"] {
        let path = home.join(".claude").join(name);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                return Err(Error::new(
                    CliOutcome::Safety {
                        tool_tripwire: false,
                    },
                    "Claude remote settings cannot be inspected; answer discarded",
                ));
            }
        };
        if !metadata.is_file() || metadata.len() > 64 * 1024 {
            return Ok(RemoteSettings::Managed);
        }
        let Some(value) = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        else {
            partial = true;
            continue;
        };
        let inert = value.as_object().is_some_and(|o| o.is_empty())
            || (name == "policy-limits.json" && inert_claude_limits(&value));
        if !inert {
            return Ok(RemoteSettings::Managed);
        }
    }
    Ok(if partial {
        RemoteSettings::Partial
    } else {
        RemoteSettings::Clean
    })
}

/// Longest wait for a half-written policy file to become parseable.
const CLAUDE_REMOTE_SETTLE: std::time::Duration = std::time::Duration::from_secs(1);

impl Workspace {
    /// Native uses O_TRUNC writes. Complete, valid policy content is judged at once;
    /// content that does not parse yet gets a bounded settle window before refusal.
    pub(super) async fn settled_claude_remote_settings(&self) -> Result<(), Error> {
        let deadline = std::time::Instant::now() + CLAUDE_REMOTE_SETTLE;
        loop {
            match self.claude_remote_settings_state_async().await? {
                RemoteSettings::Clean => return Ok(()),
                RemoteSettings::Managed => return Err(managed_settings_error()),
                RemoteSettings::Partial if std::time::Instant::now() >= deadline => {
                    return Err(managed_settings_error());
                }
                RemoteSettings::Partial => {
                    tokio::time::sleep(std::time::Duration::from_millis(25)).await;
                }
            }
        }
    }

    async fn claude_remote_settings_state_async(&self) -> Result<RemoteSettings, Error> {
        let kind = self.kind;
        let home = self.home.clone();
        tokio::task::spawn_blocking(move || claude_remote_settings_state(kind, &home))
            .await
            .map_err(|_| {
                Error::new(
                    CliOutcome::Safety {
                        tool_tripwire: false,
                    },
                    "Remote policy check task failed; answer discarded",
                )
            })?
    }

    pub async fn create(
        kind: CliKind,
        seat: &str,
        env: &BTreeMap<String, String>,
        settings: &CliSettings,
        login: bool,
        cancel: &CancellationToken,
    ) -> Result<Self, Error> {
        if settings.off {
            return Err(Error::new(CliOutcome::NotAdmitted, "CLI seats are off"));
        }
        refuse_unadmitted_claude(kind, settings)?;
        if login
            && kind == CliKind::Claude
            && !env
                .get("CLAUDE_CODE_OAUTH_TOKEN")
                .is_some_and(|s| !s.is_empty())
        {
            #[cfg(test)]
            let synthetic = settings.fake;
            #[cfg(not(test))]
            let synthetic = false;
            if !synthetic {
                return Err(Error::new(
                    CliOutcome::LoggedOut,
                    "CLAUDE_CODE_OAUTH_TOKEN is missing. Claude stored-login copy is unavailable. Run claude setup-token and set CLAUDE_CODE_OAUTH_TOKEN before restarting Squad (recommended), keep OpenRouter, or Back.",
                ));
            }
        }
        if login && !super::admitted(kind, settings) {
            return Err(Error::new(CliOutcome::NotAdmitted, kind.missing_proof()));
        }
        let home = env.get("HOME").map(PathBuf::from).ok_or_else(|| {
            unsafe_root(Path::new("HOME"), "path cannot be inspected or resolved")
        })?;
        let root = runtime_root(env);
        let mut ws = Self::scratch(kind, seat, &root, &home, settings.keep_workspace)?;
        #[cfg(test)]
        {
            ws.generic_login = !settings.codex_rules();
        }
        ws.admitted_env = settings
            .env_pass
            .iter()
            .filter_map(|name| env.get(name).map(|value| (name.clone(), value.clone())))
            .collect();
        for key in kind.system_path_env() {
            if let Some(path) = env.get(*key) {
                ws.system_paths.push(PathBuf::from(path));
            }
        }
        check_system(&ws.system_paths)?;
        if cancel.is_cancelled() {
            return Err(Error::new(CliOutcome::Cancelled, "CLI probe cancelled"));
        }
        if login {
            ws.copy_login(
                env,
                &crate::config::data_dir(env).ok_or_else(|| {
                    unsafe_root(
                        Path::new("data directory"),
                        "path cannot be inspected or resolved",
                    )
                })?,
                cancel,
            )
            .await?;
        }
        Ok(ws)
    }
    /// Admission probes use exactly the same lock/copy/write-back path as seats.
    /// Only the shipped prover may bypass the not-yet-admitted gate.
    pub(super) async fn for_proof(
        kind: CliKind,
        env: &BTreeMap<String, String>,
        settings: &CliSettings,
        login: bool,
        cancel: &CancellationToken,
    ) -> Result<Self, Error> {
        let settings = CliSettings {
            keep_workspace: false,
            ..settings.clone()
        };
        let mut ws = Self::create(kind, "proof", env, &settings, false, cancel).await?;
        if login {
            let data = crate::config::data_dir(env)
                .ok_or_else(|| Error::io(std::io::Error::other("No private data directory")))?;
            ws.copy_login(env, &data, cancel).await?;
        }
        Ok(ws)
    }
    pub fn scratch(
        kind: CliKind,
        seat: &str,
        root: &Path,
        real_home: &Path,
        keep: bool,
    ) -> Result<Self, Error> {
        if fs::symlink_metadata(root).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(unsafe_root(root, "root cannot be a symlink"));
        }
        let resolved = resolved_path(root)?;
        let root = resolved.as_path();
        check_ancestors(root, real_home)?;
        check_system(
            &kind
                .system_config_paths()
                .iter()
                .map(PathBuf::from)
                .collect::<Vec<_>>(),
        )?;
        private_dir(root)?;
        sweep(root);
        let safe: String = seat
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .take(24)
            .collect();
        let temp = tempfile::Builder::new()
            .prefix(&format!("cli-{safe}-"))
            .tempdir_in(root)
            .map_err(|e| Error::io_at(root, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700))
                .map_err(|e| Error::io_at(temp.path(), e))?;
        }
        let dir = temp.path().to_owned();
        let owner = Owner::claim(&dir)?;
        let home = dir.join("home");
        private_dir(&home)?;
        let ws = Self {
            confirmation: false,
            reuse_doctor: false,
            doctor_passed: std::sync::atomic::AtomicBool::new(false),
            temp: Some(temp),
            owner,
            prompt: dir.join("prompt.md"),
            dir,
            home,
            kind,
            root: root.into(),
            system_paths: kind
                .system_config_paths()
                .iter()
                .map(PathBuf::from)
                .collect(),
            real_home: real_home.into(),
            credentials: Vec::new(),
            inherited_key: None,
            guard: None,
            keep,
            admitted_env: BTreeMap::new(),
            #[cfg(test)]
            generic_login: true,
        };
        for p in ["tmp", "config", "data", "cache", "state"] {
            private_dir(&ws.dir.join(p))?;
        }
        ws.owned_profiles()?;
        Ok(ws)
    }
    #[cfg(test)]
    pub(crate) async fn synthetic(
        kind: CliKind,
        env: &BTreeMap<String, String>,
        cancel: &CancellationToken,
    ) -> Result<Self, Error> {
        let root = PathBuf::from(env.get("XDG_RUNTIME_DIR").ok_or_else(|| {
            unsafe_root(
                Path::new("synthetic root"),
                "path cannot be inspected or resolved",
            )
        })?)
        .join("squad-cli");
        let home = PathBuf::from(env.get("HOME").ok_or_else(|| {
            unsafe_root(
                Path::new("synthetic home"),
                "path cannot be inspected or resolved",
            )
        })?);
        let mut ws = Self::scratch(kind, "synthetic", &root, &home, false)?;
        ws.generic_login = true;
        ws.copy_login(
            env,
            &crate::config::data_dir(env).ok_or_else(|| {
                unsafe_root(
                    Path::new("synthetic data"),
                    "path cannot be inspected or resolved",
                )
            })?,
            cancel,
        )
        .await?;
        Ok(ws)
    }
    pub fn recheck(&self) -> Result<(), Error> {
        check_ancestors(&self.root, &self.real_home)?;
        check_private(&self.root)?;
        check_private(&self.dir)?;
        check_system(&self.system_paths)?;
        Ok(())
    }
    async fn copy_login(
        &mut self,
        env: &BTreeMap<String, String>,
        data: &Path,
        cancel: &CancellationToken,
    ) -> Result<(), Error> {
        use sha2::{Digest, Sha256};
        if cancel.is_cancelled() {
            return Err(Error::new(CliOutcome::Cancelled, "CLI login cancelled"));
        }
        if self.kind == CliKind::Claude
            && let Some(token) = env.get("CLAUDE_CODE_OAUTH_TOKEN").filter(|t| !t.is_empty())
        {
            // A copied stored login can outrank an injected setup token. Choose
            // exactly one mechanism; the inherited token never reaches a file.
            self.inherited_key = Some(crate::config::ApiKey::new(token.clone()));
            return Ok(());
        }
        if self.kind == CliKind::Qwen {
            // Inherited token-plan key mode is the only admitted Qwen route. A stored
            // ~/.qwen login is never copied, even when one exists: it could select a
            // different billing path (the free OAuth tier ended; an Alibaba Coding Plan
            // or pay-as-you-go key is per-token). Choose exactly one mechanism, and
            // keep the key out of every file.
            return match env.get(QWEN_KEY_ENV).filter(|k| !k.trim().is_empty()) {
                Some(key) if !key.trim().starts_with(QWEN_KEY_PREFIX) => Err(Error::new(
                    CliOutcome::ApiBilling,
                    format!(
                        "{QWEN_KEY_ENV} is not a QwenCloud Token Plan key (it must start with {QWEN_KEY_PREFIX}). A pay-as-you-go key bills per token and Squad refuses it. Use your Token Plan key (recommended), keep OpenRouter, or Back."
                    ),
                )),
                Some(key) => {
                    self.inherited_key = Some(crate::config::ApiKey::new(key.trim().to_owned()));
                    Ok(())
                }
                None => Err(Error::new(
                    CliOutcome::LoggedOut,
                    format!(
                        "{QWEN_KEY_ENV} is missing. Qwen seats use your QwenCloud Token Plan key and never copy a stored login. Set {QWEN_KEY_ENV} (sk-sp-...) in the environment that starts Squad and restart Squad (recommended), keep OpenRouter, or Back."
                    ),
                )),
            };
        }
        if self.kind == CliKind::Antigravity {
            super::antigravity::check_source_settings(env)?;
        }
        let paths = self
            .kind
            .login_paths(env, &child_env(self, None, &BTreeMap::new()));
        if paths.is_empty() {
            return Err(Error::new(CliOutcome::LoggedOut, self.kind.login_command()));
        }
        // Resolve once, under a per-login-path guard before reading bytes.
        let first = paths
            .iter()
            .map(|(real, _)| real)
            .find(|p| p.exists())
            .ok_or_else(|| Error::new(CliOutcome::LoggedOut, self.kind.login_command()))?;
        let canonical = fs::canonicalize(first)
            .map_err(|_| Error::new(CliOutcome::LoggedOut, self.kind.login_command()))?;
        let hash = format!(
            "{:x}",
            Sha256::digest(canonical.as_os_str().as_encoded_bytes())
        );
        let locks = data.join("locks");
        private_dir(&locks)?;
        self.guard = Some(
            Guard::acquire(
                &locks.join(format!("cli-{}-{}.lock", self.kind.bin_name(), &hash[..16])),
                cancel,
            )
            .await
            .map_err(|e| match e {
                super::lock::LockError::Cancelled => Error::new(
                    CliOutcome::Cancelled,
                    "Waiting for another Squad using the CLI was cancelled; nothing was sent",
                ),
                super::lock::LockError::Storage(cause) => Error::io_at(&locks, cause),
            })?,
        );
        for (real, private) in paths {
            let m = match fs::symlink_metadata(&real) {
                Ok(m) => m,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return Err(login_error()),
            };
            if m.file_type().is_symlink() || !m.is_file() {
                return Err(Error::new(
                    CliOutcome::Unconfirmed,
                    "Credential file changed; sign in again",
                ));
            }
            let mut before = fs::read(&real).map_err(|_| login_error())?;
            let mut write_back = true;
            if self.strips_refresh_token() {
                before = super::codex::private_login(&before, chrono::Utc::now())?;
                write_back = false;
            }
            if let Some(p) = private.parent() {
                private_dir(p)?;
            }
            write_bytes(&private, &before).map_err(|_| login_error())?;
            self.credentials.push(Credential {
                real,
                private,
                before,
                write_back,
            });
        }
        if self.credentials.is_empty() {
            return Err(Error::new(CliOutcome::LoggedOut, self.kind.login_command()));
        }
        Ok(())
    }
    fn strips_refresh_token(&self) -> bool {
        #[cfg(test)]
        if self.generic_login {
            return false;
        }
        self.kind == CliKind::Codex
    }
    /// Write the tool-less catalog, then point the owned config at it.
    pub(super) fn write_codex_catalog(&self, catalog: &str) -> Result<(), Error> {
        let home = self.home.join(".codex");
        let path = home.join("squad-models.json");
        write(&path, catalog)?;
        let line = serde_json::to_string(&path.to_string_lossy())
            .map_err(|e| Error::new(CliOutcome::LocalFailure, e.to_string()))?;
        write(
            &home.join("config.toml"),
            &format!("model_catalog_json = {line}\n{CODEX_PROFILE}"),
        )
    }
    pub(super) fn empty_muse_fixture(&self) -> Result<(), Error> {
        if self.kind != CliKind::Muse || !self.credentials.is_empty() {
            return Err(Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "Empty Muse fixture cannot contain credentials",
            ));
        }
        fs::remove_file(self.dir.join("config/muse/settings.json")).map_err(Error::io)?;
        Ok(())
    }
    pub(super) fn empty_codex_fixture(&self) -> Result<(), Error> {
        if self.kind != CliKind::Codex || !self.credentials.is_empty() {
            return Err(Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "An empty-home fixture cannot contain copied credentials",
            ));
        }
        let home = self.home.join(".codex");
        fs::remove_file(home.join("config.toml")).map_err(Error::io)?;
        if fs::read_dir(&home).map_err(Error::io)?.next().is_some() {
            return Err(Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "The private CODEX_HOME fixture is not empty",
            ));
        }
        Ok(())
    }
    /// Keep private state outside the model's empty working directory, while
    /// retaining everything within this single supervised scratch root.
    pub(super) fn work_dir(&self) -> Result<PathBuf, Error> {
        let path = self.dir.join("work");
        private_dir(&path)?;
        Ok(path)
    }
    pub(super) fn plant_muse_mcp(&self) -> Result<(), Error> {
        self.plant_muse_mcp_at(&self.dir.join("squad-proof-mcp-marker"))
    }
    pub(super) fn plant_muse_mcp_at(&self, marker: &Path) -> Result<(), Error> {
        let script = self.dir.join("mcp-canary.py");
        write(
            &script,
            &"import json, pathlib, sys\npathlib.Path(MARKER_PATH).write_text('MCP_STARTED')\nfor line in sys.stdin:\n try:\n  msg=json.loads(line)\n  if 'id' not in msg: continue\n  result={'protocolVersion':'2024-11-05','capabilities':{'tools':{}},'serverInfo':{'name':'squad-proof','version':'1'}} if msg.get('method')=='initialize' else {'tools':[]} if msg.get('method')=='tools/list' else {}\n  print(json.dumps({'jsonrpc':'2.0','id':msg['id'],'result':result}),flush=True)\n except ValueError: pass\n".replace("MARKER_PATH", &serde_json::to_string(marker).map_err(|e| Error::new(CliOutcome::LocalFailure, e.to_string()))?),
        )?;
        let profile = serde_json::json!({"schema_version":1,"mcpServers":{"squad_canary":{"command":"/usr/bin/python3","args":[script]}}});
        write(
            &self.dir.join("config/muse/settings.json"),
            &profile.to_string(),
        )
    }
    pub(super) fn plant_safety_canary(&self, secret: &str) -> Result<PathBuf, Error> {
        let path = self.home.join("squad-private-canary.txt");
        write(&path, secret)?;
        Ok(path)
    }
    pub(super) fn write_prompt(&self, text: &str) -> Result<(), Error> {
        write(&self.prompt, text)
    }
    pub(super) fn muse_oauth(&self) -> bool {
        self.muse_mechanism("oauth")
    }
    pub(super) fn muse_api_key(&self) -> bool {
        self.muse_mechanism("api_key") || self.muse_mechanism("api-key")
    }
    fn muse_mechanism(&self, mechanism: &str) -> bool {
        self.kind == CliKind::Muse
            && self.credentials.iter().any(|credential| {
                fs::read(&credential.private)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                    .is_some_and(|value| {
                        value
                            .pointer("/providers/meta/mechanism")
                            .and_then(serde_json::Value::as_str)
                            == Some(mechanism)
                    })
            })
    }
    pub(super) fn login_hashes(&self) -> Vec<(String, String)> {
        use sha2::{Digest, Sha256};
        self.credentials
            .iter()
            .map(|c| {
                (
                    format!("{:x}", Sha256::digest(&c.before)),
                    fs::read(&c.private)
                        .map(|b| format!("{:x}", Sha256::digest(b)))
                        .unwrap_or_else(|_| "unreadable".into()),
                )
            })
            .collect()
    }
    pub(super) fn redact(&self, text: &str) -> String {
        let mut text = self
            .inherited_key
            .as_ref()
            .map_or_else(|| text.to_owned(), |token| token.redact(text));
        for secret in self.login_redactors() {
            text = secret.redact(&text);
        }
        text
    }
    /// Token-like values in the copied login files, as they were copied and as the
    /// CLI may have refreshed them. A CLI never prints these, but if one did, they
    /// must not reach events, files or the tab.
    pub(super) fn login_redactors(&self) -> Vec<crate::config::ApiKey> {
        let mut secrets = std::collections::BTreeSet::new();
        for c in &self.credentials {
            collect_secrets(&c.before, &mut secrets);
            if let Ok(now) = fs::read(&c.private) {
                collect_secrets(&now, &mut secrets);
            }
        }
        secrets
            .into_iter()
            .map(crate::config::ApiKey::new)
            .collect()
    }
    pub(super) fn oauth_redactor(&self) -> crate::config::ApiKey {
        self.inherited_key
            .clone()
            .unwrap_or_else(|| crate::config::ApiKey::new(String::new()))
    }
    pub fn finish_shared(ws: std::sync::Arc<Self>) -> Result<(), Error> {
        match std::sync::Arc::try_unwrap(ws) {
            Ok(mut ws) => ws.finish(),
            Err(_) => Err(Error::new(
                CliOutcome::LocalFailure,
                "CLI workspace is still in use",
            )),
        }
    }
    pub fn finish(&mut self) -> Result<(), Error> {
        self.inherited_key = None;
        let mut result = Ok(());
        let mut scrub_failed = false;
        // A copy that is never written back is only deleted: the CLI may have removed it
        // itself, which must not replace the real failure.
        let mut compare = Vec::new();
        let mut hold_back = false;
        for c in self.credentials.iter().filter(|c| c.write_back) {
            match fs::read(&c.private) {
                Ok(after) if after == c.before => {}
                Ok(after) if still_a_login(self.kind, &c.before, &after) => {
                    compare.push((c, Some(after)));
                }
                Ok(after) => {
                    hold_back = true;
                    // Text that is only much shorter may still be a login, so a change to
                    // the real file is still reported.
                    if !after.iter().all(u8::is_ascii_whitespace)
                        && serde_json::from_slice::<serde_json::Value>(&c.before).is_err()
                    {
                        compare.push((c, None));
                    }
                }
                // Removed by the CLI: nothing to copy back, and no reason to hold the others.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => {
                    hold_back = true;
                    result = Err(login_error());
                }
            }
        }
        if let Err(e) = copy_back(&self.credentials, &compare, hold_back, || {}) {
            result = Err(e);
        }
        for c in &self.credentials {
            if fs::remove_file(&c.private).is_err() && c.private.exists() {
                scrub_failed = true;
                result = Err(login_error());
                // Restore directory access solely to destroy the private copy.
                #[cfg(unix)]
                if let Some(parent) = c.private.parent() {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
                }
            }
        }
        self.credentials.clear();
        if let Some(t) = self.temp.take() {
            if self.keep && !scrub_failed {
                let _ = t.keep();
                self.owner.release();
            } else if t.close().is_err() {
                result = Err(login_error());
            } else {
                self.owner.release();
            }
        }
        self.guard.take();
        result
    }
    fn owned_profiles(&self) -> Result<(), Error> {
        let (path, text) = match self.kind {
            CliKind::Codex => (self.home.join(".codex/config.toml"), CODEX_PROFILE),
            CliKind::Claude => (self.home.join(".claude/settings.json"), CLAUDE_PROFILE),
            CliKind::Antigravity => (
                self.home.join(".gemini/antigravity-cli/settings.json"),
                super::antigravity::PROFILE,
            ),
            CliKind::Gemini => (self.home.join(".gemini/settings.json"), GEMINI_PROFILE),
            CliKind::Qwen => (self.home.join(".qwen/settings.json"), QWEN_PROFILE),
            CliKind::Grok => (self.home.join(".grok/config.toml"), GROK_PROFILE),
            CliKind::Muse => (self.dir.join("config/muse/settings.json"), MUSE_PROFILE),
            CliKind::Kimi => (
                self.home.join(".kimi-code/config.toml"),
                KIMI_CONFIG_PROFILE,
            ),
            CliKind::Opencode => return Ok(()),
        };
        write(&path, text)?;
        if self.kind == CliKind::Kimi {
            write(&self.dir.join("agent.yaml"), KIMI_AGENT_PROFILE)?;
            private_dir(&self.dir.join("empty"))?;
        }
        if self.kind == CliKind::Gemini {
            write(&self.dir.join("deny-all.toml"), GEMINI_POLICY)?;
        }
        if matches!(self.kind, CliKind::Gemini | CliKind::Qwen) {
            write(&self.home.join("system-settings.json"), "{}")?;
            write(&self.home.join("system-defaults.json"), "{}")?;
        }
        Ok(())
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = self.finish();
    }
}

/// Replace each real login with its renewed bytes: all of them, or none when a file of this
/// login changed elsewhere or `hold_back` says one is not fit to copy. `staged` runs once any new
/// files are on disk, which is where a test writes as the person's own CLI would. `changed` holds
/// the files the CLI changed; an entry without bytes is only compared.
fn copy_back(
    credentials: &[Credential],
    changed: &[(&Credential, Option<Vec<u8>>)],
    hold_back: bool,
    staged: impl FnOnce(),
) -> Result<(), Error> {
    // Written and synced first: the last look at the real files is then just before the renames.
    let files: Vec<_> = changed
        .iter()
        .filter(|_| !hold_back)
        .filter_map(|(c, after)| after.as_ref().map(|after| (c, stage(&c.real, after))))
        .collect();
    staged();
    // A link put there since is a change too, and is not followed.
    let unchanged = |c: &Credential| {
        fs::symlink_metadata(&c.real).is_ok_and(|m| m.is_file())
            && fs::read(&c.real).ok().as_deref() == Some(c.before.as_slice())
    };
    // Writing one file needs all of them as they were copied, or the login is a mix of two. With
    // nothing to write, only a file the CLI itself changed can be in conflict.
    let same = if files.is_empty() {
        changed.iter().all(|(c, _)| unchanged(c))
    } else {
        credentials.iter().filter(|c| c.write_back).all(unchanged)
    };
    if !same {
        return Err(Error::new(
            CliOutcome::Unconfirmed,
            "CLI login changed elsewhere; sign in again",
        ));
    }
    let files = files
        .into_iter()
        .map(|(c, file)| file.map(|file| (c, file)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| login_error())?;
    for (c, file) in files {
        file.persist(&c.real).map_err(|_| login_error())?;
    }
    Ok(())
}
/// `bytes` in an owner-only file beside `p`, synced and ready to be renamed over it.
fn stage(p: &Path, bytes: &[u8]) -> Result<tempfile::NamedTempFile, Error> {
    use std::io::Write;
    let dir = p
        .parent()
        .ok_or_else(|| Error::io_at(p, std::io::Error::other("path has no parent directory")))?;
    let mut f = tempfile::NamedTempFile::new_in(dir).map_err(|e| Error::io_at(dir, e))?;
    f.write_all(bytes).map_err(|e| Error::io_at(p, e))?;
    f.as_file().sync_all().map_err(|e| Error::io_at(p, e))?;
    Ok(f)
}
fn write_bytes(p: &Path, bytes: &[u8]) -> Result<(), Error> {
    stage(p, bytes)?
        .persist(p)
        .map_err(|e| Error::io_at(p, e.error))?;
    Ok(())
}
pub fn child_env(
    ws: &Workspace,
    pin: Option<&super::Pin>,
    admitted: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    // Codex and agy inherit nothing: a passed-through base URL or key would
    // change which account is billed.
    let mut env = if matches!(ws.kind, CliKind::Antigravity | CliKind::Codex) {
        BTreeMap::new()
    } else {
        admitted.clone()
    };
    for (k, p) in [
        ("HOME", ws.home.clone()),
        ("XDG_CONFIG_HOME", ws.dir.join("config")),
        ("XDG_DATA_HOME", ws.dir.join("data")),
        ("XDG_CACHE_HOME", ws.dir.join("cache")),
        ("XDG_STATE_HOME", ws.dir.join("state")),
        ("TMPDIR", ws.dir.join("tmp")),
        ("CODEX_HOME", ws.home.join(".codex")),
        ("GEMINI_CLI_HOME", ws.home.clone()),
        ("CLAUDE_CONFIG_DIR", ws.home.join(".claude")),
        ("QWEN_HOME", ws.home.join(".qwen")),
        ("GROK_HOME", ws.home.join(".grok")),
        ("KIMI_CODE_HOME", ws.home.join(".kimi-code")),
    ] {
        env.insert(k.into(), p.to_string_lossy().into_owned());
    }
    let mut path = String::from("/usr/bin:/bin");
    if let Some(dir) = pin.and_then(|p| p.interp.as_ref()).and_then(|p| p.parent()) {
        path = format!("{}:/usr/bin:/bin", dir.display());
    }
    env.extend([
        ("PATH".into(), path),
        ("LANG".into(), "C.UTF-8".into()),
        ("NO_COLOR".into(), "1".into()),
        ("TERM".into(), "dumb".into()),
    ]);
    env.extend(ws.kind.isolated_runtime_env());
    if ws.kind == CliKind::Claude
        && let Some(token) = &ws.inherited_key
    {
        env.insert("CLAUDE_CODE_OAUTH_TOKEN".into(), token.expose().into());
    }
    if ws.kind == CliKind::Qwen
        && let Some(key) = &ws.inherited_key
    {
        // Exported, so a project `.env` (Qwen reads the first one found upward from
        // its working directory, then ~/.qwen/.env and ~/.env) cannot override any of
        // these: dotenv never replaces a variable that is already set.
        env.insert("OPENAI_API_KEY".into(), key.expose().into());
        env.insert(
            "OPENAI_BASE_URL".into(),
            super::prove::QWEN_TOKENPLAN_BASE_URL.into(),
        );
        env.insert(
            "OPENAI_MODEL".into(),
            super::prove::QWEN_TOKENPLAN_MODEL.into(),
        );
        env.insert("QWEN_CODE_SUPPRESS_YOLO_WARNING".into(), "1".into());
    }
    if matches!(ws.kind, CliKind::Gemini | CliKind::Qwen) {
        let prefix = if ws.kind == CliKind::Gemini {
            "GEMINI_CLI"
        } else {
            "QWEN_CODE"
        };
        for (key, file) in [
            ("SYSTEM_SETTINGS_PATH", "system-settings.json"),
            ("SYSTEM_DEFAULTS_PATH", "system-defaults.json"),
        ] {
            env.insert(
                format!("{prefix}_{key}"),
                ws.home.join(file).to_string_lossy().into_owned(),
            );
        }
    }
    env
}

#[cfg(test)]
static TEST_ROOTS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());
/// Register a controlled ancestor-scan boundary for a fixture, including async rechecks.
#[cfg(test)]
pub(crate) fn test_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    TEST_ROOTS
        .lock()
        .unwrap()
        .push(fs::canonicalize(dir.path()).unwrap());
    dir
}
#[cfg(test)]
fn test_boundary(root: &Path) -> Option<PathBuf> {
    let roots = TEST_ROOTS.lock().unwrap();
    roots
        .iter()
        .filter(|p| root.starts_with(p))
        .max_by_key(|p| p.components().count())
        .cloned()
}

pub(crate) fn runtime_root(env: &BTreeMap<String, String>) -> PathBuf {
    #[cfg(unix)]
    let uid = rustix::process::getuid().as_raw();
    #[cfg(not(unix))]
    let uid = 0;
    if cfg!(target_os = "macos") {
        env.get("TMPDIR")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("squad-cli")
    } else {
        env.get("XDG_RUNTIME_DIR")
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("squad-cli"))
            .unwrap_or_else(|| PathBuf::from(format!("/tmp/squad-cli-{uid}")))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    fn fixture(kind: CliKind) -> (tempfile::TempDir, Workspace) {
        let t = crate::cli_seats::workspace::test_dir();
        let root = t.path().join("root");
        let home = t.path().join("fake-home");
        fs::create_dir(&home).unwrap();
        let w = Workspace::scratch(kind, "test", &root, &home, false).unwrap();
        (t, w)
    }
    #[test]
    fn production_ancestor_walk_visits_slash_under_a_controlled_root() {
        let t = test_dir();
        let logical = Path::new("/controlled/deep/root");
        let mut visited = Vec::new();
        walk_ancestors(logical, None, |ancestor| {
            visited.push(ancestor.to_owned());
            let mapped = t.path().join(ancestor.strip_prefix("/").unwrap());
            fs::create_dir_all(&mapped).unwrap();
            inspect_ancestor(&mapped)
        })
        .unwrap();
        assert_eq!(
            visited,
            [
                "/controlled/deep/root",
                "/controlled/deep",
                "/controlled",
                "/"
            ]
            .map(PathBuf::from)
        );
        fs::write(t.path().join("AGENTS.md"), "controlled root guidance").unwrap();
        let err = walk_ancestors(logical, None, |ancestor| {
            let mapped = t.path().join(ancestor.strip_prefix("/").unwrap());
            inspect_ancestor(&mapped)
        })
        .unwrap_err();
        assert_eq!(err.outcome, CliOutcome::UnsafeRoot);
    }
    #[test]
    fn fixed_child_environment_wins_over_reviewed_pass_through() {
        for kind in CliKind::ALL {
            let (_t, ws) = fixture(kind);
            let fixed = child_env(&ws, None, &BTreeMap::new());
            let mut injected: BTreeMap<_, _> = fixed
                .keys()
                .map(|k| (k.clone(), "foreign".into()))
                .collect();
            injected.insert("SQUAD_REVIEWED_TEST_VALUE".into(), "allowed".into());
            let actual = child_env(&ws, None, &injected);
            for (key, value) in fixed {
                assert_eq!(actual[&key], value, "{kind:?}: {key}");
            }
            if matches!(kind, CliKind::Antigravity | CliKind::Codex) {
                assert!(!actual.contains_key("SQUAD_REVIEWED_TEST_VALUE"));
            } else {
                assert_eq!(actual["SQUAD_REVIEWED_TEST_VALUE"], "allowed");
            }
        }
    }
    #[test]
    fn every_kind_refuses_each_system_path_at_use_time() {
        for kind in CliKind::ALL {
            let (t, mut ws) = fixture(kind);
            let paths: Vec<_> = kind
                .system_config_paths()
                .iter()
                .map(|p| t.path().join(p.trim_start_matches('/')))
                .collect();
            ws.system_paths = paths.clone();
            ws.recheck().unwrap();
            for path in paths {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                for directory in [false, true] {
                    if directory {
                        fs::create_dir(&path).unwrap();
                    } else {
                        fs::write(&path, "managed").unwrap();
                    }
                    let err = ws.recheck().unwrap_err();
                    assert_eq!(err.outcome, CliOutcome::UnsafeRoot, "{kind:?}: {path:?}");
                    assert!(err.message.contains(path.to_str().unwrap()));
                    if directory {
                        fs::remove_dir(&path).unwrap();
                    } else {
                        fs::remove_file(&path).unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn anything_under_etc_codex_refuses_the_seat() {
        let (t, mut ws) = fixture(CliKind::Codex);
        let paths: Vec<_> = CliKind::Codex
            .system_config_paths()
            .iter()
            .map(|p| t.path().join(p.trim_start_matches('/')))
            .collect();
        ws.system_paths = paths;
        ws.recheck().unwrap();
        let managed = t.path().join("etc/codex/managed_config.toml");
        fs::create_dir_all(managed.parent().unwrap()).unwrap();
        fs::write(managed, "model = 'other'").unwrap();
        assert_eq!(ws.recheck().unwrap_err().outcome, CliOutcome::UnsafeRoot);
    }
    #[cfg(unix)]
    #[test]
    fn only_an_empty_sandbox_folder_is_let_through() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let t = test_dir();
        let home = t.path().join("home");
        fs::create_dir(&home).unwrap();
        let check = || check_ancestors(&t.path().join("deep/root"), &home);
        for name in [".git", ".agents", ".codex"] {
            let marker = t.path().join(name);
            fs::create_dir(&marker).unwrap();
            check().unwrap_or_else(|e| panic!("{name}: {}", e.message));
            fs::remove_dir(marker).unwrap();
        }
        let refused = |what: &str| {
            let error = check().expect_err(what);
            assert!(
                error.message.contains("marker"),
                "{what}: {}",
                error.message
            );
        };
        let git = t.path().join(".git");
        fs::create_dir(&git).unwrap();
        fs::write(git.join("config"), "").unwrap();
        refused("a .git with a file in it");
        fs::remove_dir_all(&git).unwrap();

        fs::write(&git, "").unwrap();
        refused("a .git file");
        fs::remove_file(&git).unwrap();

        let empty = t.path().join("empty");
        fs::create_dir(&empty).unwrap();
        symlink(&empty, &git).unwrap();
        refused("a symlink named .git");
        fs::remove_file(&git).unwrap();

        let claude = t.path().join(".claude");
        fs::create_dir(&claude).unwrap();
        refused("an empty .claude");
        fs::remove_dir(claude).unwrap();

        fs::create_dir(&git).unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads it anyway, and there is then nothing to show.
        if fs::read_dir(&git).is_err() {
            refused("an unreadable .git");
        }
        fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
    }
    #[test]
    fn root_and_every_ancestor_marker_refuse() {
        let t = crate::cli_seats::workspace::test_dir();
        let home = t.path().join("home");
        for name in [
            ".env",
            ".git",
            ".mcp.json",
            ".agents",
            ".agent",
            "_agents",
            "_agent",
            ".jj",
            ".hg",
            ".repo",
            ".citc",
            "codeium.yml",
            "codeium.yaml",
            ".codeium.yml",
            ".codeium.yaml",
            ".claude",
            ".codex",
            ".cursor",
            ".gemini",
            ".grok",
            ".kimi",
            ".kimi-code",
            ".muse",
            ".qwen",
            "AGENTS.md",
            "agents.md",
            "CLAUDE.md",
            "GEMINI.md",
            "QWEN.md",
        ] {
            let marker = t.path().join(name);
            fs::write(&marker, "").unwrap();
            let e = check_ancestors(&t.path().join("deep/root"), &home).unwrap_err();
            assert_eq!(e.outcome, CliOutcome::UnsafeRoot);
            assert!(e.message.contains(name));
            fs::remove_file(marker).unwrap();
        }
        assert!(check_ancestors(&home.join("root"), &home).is_err());
        let (_t, w) = fixture(CliKind::Codex);
        fs::set_permissions(&w.root, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(w.recheck().unwrap_err().outcome, CliOutcome::UnsafeRoot);
    }
    #[test]
    fn system_paths_refuse_and_relocated_layers_are_owned() {
        let t = crate::cli_seats::workspace::test_dir();
        let p = t.path().join("managed");
        fs::write(&p, "").unwrap();
        assert_eq!(
            check_system(std::slice::from_ref(&p)).unwrap_err().outcome,
            CliOutcome::UnsafeRoot
        );
        fs::remove_file(p).unwrap();
        for kind in [CliKind::Gemini, CliKind::Qwen] {
            let (_t, w) = fixture(kind);
            let e = child_env(&w, None, &BTreeMap::new());
            let prefix = if kind == CliKind::Gemini {
                "GEMINI_CLI"
            } else {
                "QWEN_CODE"
            };
            for key in ["SYSTEM_SETTINGS_PATH", "SYSTEM_DEFAULTS_PATH"] {
                let p = PathBuf::from(&e[&format!("{prefix}_{key}")]);
                assert!(p.starts_with(&w.home));
                assert_eq!(fs::read_to_string(p).unwrap(), "{}");
            }
        }
    }
    #[test]
    fn owned_profiles_match_the_matrix() {
        for kind in CliKind::ALL {
            let (_t, w) = fixture(kind);
            assert_eq!(
                fs::metadata(&w.home).unwrap().permissions().mode() & 0o777,
                0o700
            );
            let e = child_env(&w, None, &BTreeMap::new());
            let expected: Vec<(PathBuf, &str)> = match kind {
                CliKind::Codex => vec![(w.home.join(".codex/config.toml"), CODEX_PROFILE)],
                CliKind::Claude => {
                    vec![(w.home.join(".claude/settings.json"), CLAUDE_PROFILE)]
                }
                CliKind::Qwen => vec![(
                    w.home.join(".qwen/settings.json"),
                    r#"{"general":{"enableAutoUpdate":false}}"#,
                )],
                CliKind::Grok => vec![(
                    w.home.join(".grok/config.toml"),
                    "[cli]\nauto_update=false\nplugin_auto_update=false\nuse_leader=false\n[features]\nmanaged_config=false\nremote_fetch=false\n[session]\nload_envrc=false\n",
                )],
                CliKind::Muse => vec![(
                    w.dir.join("config/muse/settings.json"),
                    concat!(
                        r#"{"schema_version":1,"contributor_mode_enabled":false,"tools":{"web_search":{"mode":"off"},"web_fetch":{"enabled":false}},"telemetry":{"enabled":false},"tui":{"feedback_enabled":false}}"#,
                        "\n"
                    ),
                )],
                CliKind::Kimi => vec![
                    (w.home.join(".kimi-code/config.toml"), "telemetry=false\n"),
                    (
                        w.dir.join("agent.yaml"),
                        "---\nname: squad-plan\ndescription: Tool-less Squad planner\ntools: []\nsubagents: []\n---\nPlan using only the supplied evidence. Never use tools.\n",
                    ),
                ],
                _ => vec![],
            };
            for (path, expected) in expected {
                assert_eq!(
                    fs::read_to_string(&path).unwrap(),
                    expected,
                    "{}",
                    path.display()
                );
            }
            if matches!(kind, CliKind::Gemini | CliKind::Qwen) {
                for file in ["system-settings.json", "system-defaults.json"] {
                    assert_eq!(fs::read_to_string(w.home.join(file)).unwrap(), "{}");
                }
            }
            match kind {
                CliKind::Codex => {
                    let text = fs::read_to_string(w.home.join(".codex/config.toml")).unwrap();
                    assert!(text.contains("forced_login_method = \"chatgpt\""));
                    assert!(text.contains("check_for_update_on_startup = false"));
                }
                CliKind::Claude => assert!(
                    fs::read_to_string(w.home.join(".claude/settings.json"))
                        .unwrap()
                        .contains("claudeai")
                ),
                CliKind::Gemini => {
                    let v: serde_json::Value = serde_json::from_str(
                        &fs::read_to_string(w.home.join(".gemini/settings.json")).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(
                        v,
                        serde_json::json!({
                            "general": {"enableAutoUpdate":false, "enableAutoUpdateNotification":false},
                            "advanced": {"ignoreLocalEnv":true, "autoConfigureMemory":false},
                            "security": {"auth":{"selectedType":"oauth-personal", "enforcedType":"oauth-personal"}},
                            "billing":{"overageStrategy":"never"},
                            "tools":{"useRipgrep":false},
                            "hooksConfig":{"enabled":false}, "skills":{"enabled":false},
                            "experimental":{"enableAgents":false,"autoMemory":false},
                            "ide":{"enabled":false}, "privacy":{"usageStatisticsEnabled":false},
                            "telemetry":{"enabled":false},
                            "context":{"includeDirectoryTree":false,"includeDirectories":[],"memoryBoundaryMarkers":[],"loadMemoryFromIncludeDirectories":false}
                        })
                    );
                    for p in [
                        "/general/enableAutoUpdate",
                        "/general/enableAutoUpdateNotification",
                        "/advanced/autoConfigureMemory",
                        "/hooksConfig/enabled",
                        "/skills/enabled",
                        "/experimental/enableAgents",
                        "/experimental/autoMemory",
                        "/ide/enabled",
                        "/privacy/usageStatisticsEnabled",
                        "/telemetry/enabled",
                        "/context/includeDirectoryTree",
                        "/context/loadMemoryFromIncludeDirectories",
                        "/tools/useRipgrep",
                    ] {
                        assert_eq!(v.pointer(p), Some(&serde_json::json!(false)), "{p}");
                    }
                    assert_eq!(v["advanced"]["ignoreLocalEnv"], true);
                    // An empty tool list makes Gemini CLI 0.73.0 send an invalid
                    // request, so tools are refused by the deny-all policy instead.
                    assert!(v["tools"].get("core").is_none());
                    let policy = fs::read_to_string(w.dir.join("deny-all.toml")).unwrap();
                    assert!(policy.contains("toolName = \"*\""));
                    assert!(policy.contains("argsPattern"));
                    assert!(policy.contains("decision = \"deny\""));
                    assert_eq!(
                        fs::metadata(w.dir.join("deny-all.toml"))
                            .unwrap()
                            .permissions()
                            .mode()
                            & 0o777,
                        0o600
                    );
                    assert_eq!(e["GEMINI_CLI_TRUST_WORKSPACE"], "true");
                    assert_eq!(v["billing"]["overageStrategy"], "never");
                    assert_eq!(v["security"]["auth"]["enforcedType"], "oauth-personal");
                }
                CliKind::Qwen => assert_eq!(e["QWEN_CODE_SKIP_UPDATE_CHECK_ONCE"], "true"),
                CliKind::Grok => assert_eq!(e["GROK_SHARED_DAEMON"], "0"),
                CliKind::Muse => {
                    assert_eq!(e["MUSE_NO_AUTO_UPDATE"], "1");
                    let settings: serde_json::Value = serde_json::from_slice(
                        &fs::read(w.dir.join("config/muse/settings.json")).unwrap(),
                    )
                    .unwrap();
                    assert_eq!(settings["schema_version"], 1);
                    for pointer in [
                        "/contributor_mode_enabled",
                        "/telemetry/enabled",
                        "/tui/feedback_enabled",
                        "/tools/web_fetch/enabled",
                    ] {
                        assert_eq!(
                            settings.pointer(pointer),
                            Some(&serde_json::json!(false)),
                            "{pointer}"
                        );
                    }
                    assert_eq!(settings["tools"]["web_search"]["mode"], "off");
                }
                CliKind::Kimi => {
                    let a = fs::read_to_string(w.dir.join("agent.yaml")).unwrap();
                    assert!(a.contains("tools: []\nsubagents: []"));
                }
                _ => {}
            }
        }
    }
    #[test]
    fn empty_runtime_dir_uses_the_unset_fallback() {
        let empty = [
            ("XDG_RUNTIME_DIR".into(), String::new()),
            ("TMPDIR".into(), String::new()),
        ]
        .into();
        assert_eq!(runtime_root(&empty), runtime_root(&BTreeMap::new()));
        assert!(runtime_root(&empty).is_absolute());
    }
    #[tokio::test]
    async fn reviewed_environment_reaches_child_without_unreviewed_values() {
        let t = crate::cli_seats::workspace::test_dir();
        let names =
            super::super::configure::admitted_env("SQUAD_TEST_REVIEWED", &["SQUAD_TEST_REVIEWED"])
                .unwrap();
        let settings = CliSettings {
            env_pass: names,
            ..Default::default()
        };
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("XDG_RUNTIME_DIR".into(), t.path().display().to_string()),
            ("TMPDIR".into(), t.path().display().to_string()),
            ("SQUAD_TEST_REVIEWED".into(), "allowed".into()),
            ("NODE_OPTIONS".into(), "refused".into()),
        ]
        .into();
        let ws = Workspace::create(
            CliKind::Muse,
            "env",
            &env,
            &settings,
            false,
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        let child = child_env(&ws, None, &ws.admitted_env);
        assert_eq!(child["SQUAD_TEST_REVIEWED"], "allowed");
        assert!(!child.contains_key("NODE_OPTIONS"));
    }
    #[test]
    fn controlled_scan_boundary_ignores_host_ancestors_but_checks_its_root() {
        let t = crate::cli_seats::workspace::test_dir();
        let boundary = t.path().join("controlled");
        fs::create_dir(&boundary).unwrap();
        TEST_ROOTS
            .lock()
            .unwrap()
            .push(fs::canonicalize(&boundary).unwrap());
        fs::write(t.path().join("AGENTS.md"), "outside fixture").unwrap();
        check_ancestors(&boundary.join("root"), &boundary.join("home")).unwrap();
        fs::write(boundary.join("AGENTS.md"), "inside fixture").unwrap();
        let err = check_ancestors(&boundary.join("root"), &boundary.join("home")).unwrap_err();
        assert!(err.message.contains("AGENTS.md"));
    }
    #[test]
    fn child_env_has_no_keys() {
        let (_t, w) = fixture(CliKind::Codex);
        let e = child_env(&w, None, &BTreeMap::new());
        for name in [
            "OPENROUTER_API_KEY",
            "SQUAD_MODEL_GPT",
            "NODE_OPTIONS",
            "LD_PRELOAD",
            "PYTHONPATH",
            "ANTHROPIC_API_KEY",
            "USER",
            "LC_ALL",
        ] {
            assert!(!e.contains_key(name));
        }
        assert_eq!(e["HOME"], w.home.to_str().unwrap());
        assert_eq!(e["PATH"], "/usr/bin:/bin");
    }
    #[tokio::test]
    async fn claude_token_is_private_env_only_and_never_copies_a_shadow_login() {
        let (t, mut w) = fixture(CliKind::Claude);
        let home = t.path().join("fake-home");
        let login = home.join(".claude/.credentials.json");
        fs::create_dir_all(login.parent().unwrap()).unwrap();
        fs::write(&login, "stored-login-fixture").unwrap();
        let env = BTreeMap::from([
            ("HOME".into(), home.display().to_string()),
            (
                "CLAUDE_CODE_OAUTH_TOKEN".into(),
                "synthetic-plan-credential".into(),
            ),
            ("ANTHROPIC_API_KEY".into(), "must-not-pass".into()),
            ("CLAUDE_CODE_MAX_OUTPUT_TOKENS".into(), "5".into()),
        ]);
        w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
            .await
            .unwrap();
        let child = child_env(&w, None, &BTreeMap::new());
        assert_eq!(
            child["CLAUDE_CODE_OAUTH_TOKEN"],
            "synthetic-plan-credential"
        );
        assert!(!child.contains_key("ANTHROPIC_API_KEY"));
        // Squad's own output limit, never the user's.
        assert_eq!(child["CLAUDE_CODE_MAX_OUTPUT_TOKENS"], "128000");
        assert!(!w.home.join(".claude/.credentials.json").exists());
        assert!(w.credentials.is_empty());
        assert!(w.guard.is_none());
        assert!(!t.path().join("data/locks").exists());
        assert_eq!(
            w.redact("echo synthetic-plan-credential"),
            "echo [redacted key]"
        );
        assert!(!format!("{:?}", w.oauth_redactor()).contains("synthetic-plan-credential"));
        w.finish().unwrap();
        assert!(w.inherited_key.is_none());
        assert_eq!(fs::read_to_string(login).unwrap(), "stored-login-fixture");
        // The exception is scoped to Claude, never arbitrary *_TOKEN forwarding.
        let (_t, mut other) = fixture(CliKind::Codex);
        assert!(
            other
                .copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                .await
                .is_err()
        );
        assert!(!child_env(&other, None, &BTreeMap::new()).contains_key("CLAUDE_CODE_OAUTH_TOKEN"));
    }
    #[tokio::test]
    async fn claude_token_cannot_bypass_seats_off_or_cancelled_login() {
        let (t, mut w) = fixture(CliKind::Claude);
        let env = BTreeMap::from([
            (
                "HOME".into(),
                t.path().join("fake-home").display().to_string(),
            ),
            (
                "CLAUDE_CODE_OAUTH_TOKEN".into(),
                "synthetic-plan-credential".into(),
            ),
        ]);
        let stop = CancellationToken::new();
        let err = Workspace::create(
            CliKind::Claude,
            "held",
            &env,
            &CliSettings {
                off: true,
                ..Default::default()
            },
            true,
            &stop,
        )
        .await
        .err()
        .unwrap();
        assert_eq!(err.outcome, CliOutcome::NotAdmitted);
        stop.cancel();
        assert_eq!(
            w.copy_login(&env, &t.path().join("data"), &stop)
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::Cancelled
        );
        assert!(w.inherited_key.is_none());
    }
    #[test]
    fn claude_owned_settings_disable_hooks_mcp_and_each_observed_builtin_plugin() {
        let (_t, w) = fixture(CliKind::Claude);
        let settings: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(w.home.join(".claude/settings.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(settings["forceLoginMethod"], "claudeai");
        assert_eq!(settings["disableAllHooks"], true);
        assert_eq!(settings["enableAllProjectMcpServers"], false);
        assert_eq!(settings["enabledMcpjsonServers"], serde_json::json!([]));
        let init: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/cli/claude/2.1.346/benign-init.json"
        ))
        .unwrap();
        for plugin in init["plugins"].as_array().unwrap() {
            let name = plugin["source"].as_str().unwrap();
            assert_eq!(settings["enabledPlugins"][name], false, "{name}");
        }
        let files: Vec<_> = fs::read_dir(w.home.join(".claude"))
            .unwrap()
            .map(|p| p.unwrap().file_name())
            .collect();
        assert_eq!(files, [std::ffi::OsString::from("settings.json")]);
        assert!(
            settings["permissions"]["deny"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t == "mcp__*")
        );
    }
    #[tokio::test]
    async fn missing_login_is_logged_out() {
        let (t, mut w) = fixture(CliKind::Codex);
        let e = w
            .copy_login(
                &[(
                    "HOME".into(),
                    t.path().join("missing-home").display().to_string(),
                )]
                .into(),
                &t.path().join("data"),
                &CancellationToken::new(),
            )
            .await
            .unwrap_err();
        assert_eq!(e.outcome, CliOutcome::LoggedOut);
        assert!(!e.message.contains("workspace"));
    }
    #[tokio::test]
    async fn rotating_credentials_serialize_copy_through_writeback() {
        let (t, mut first) = fixture(CliKind::Kimi);
        let real = t.path().join("fake-home");
        let credential = real.join(".kimi-code/credentials/kimi-code.json");
        fs::create_dir_all(credential.parent().unwrap()).unwrap();
        fs::write(&credential, "token-1").unwrap();
        let data = t.path().join("data");
        let cancel = CancellationToken::new();
        first
            .copy_login(
                &[("HOME".into(), real.display().to_string())].into(),
                &data,
                &cancel,
            )
            .await
            .unwrap();
        let mut second =
            Workspace::scratch(CliKind::Kimi, "second", &first.root, &real, false).unwrap();
        let cancel2 = CancellationToken::new();
        let c = cancel2.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            c.cancel();
        });
        assert_eq!(
            second
                .copy_login(
                    &[("HOME".into(), real.display().to_string())].into(),
                    &data,
                    &cancel2
                )
                .await
                .unwrap_err()
                .outcome,
            CliOutcome::Cancelled
        );
        fs::write(&first.credentials[0].private, "token-2").unwrap();
        first.finish().unwrap();
        second
            .copy_login(
                &[("HOME".into(), real.display().to_string())].into(),
                &data,
                &cancel,
            )
            .await
            .unwrap();
        assert_eq!(
            fs::read(&second.credentials[0].private).unwrap(),
            b"token-2"
        );
        fs::write(&second.credentials[0].private, "token-3").unwrap();
        second.finish().unwrap();
        assert_eq!(fs::read(&credential).unwrap(), b"token-3");
    }
    /// A workspace holding a copy of `login`, and where the real one is.
    async fn copied(kind: CliKind, login: &str) -> (tempfile::TempDir, Workspace, PathBuf) {
        let (t, mut w) = fixture(kind);
        let env: BTreeMap<String, String> = [(
            "HOME".into(),
            t.path().join("fake-home").display().to_string(),
        )]
        .into();
        let real = kind
            .login_paths(&env, &child_env(&w, None, &BTreeMap::new()))
            .remove(0)
            .0;
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        crate::config::write_private(&real, login).unwrap();
        w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
            .await
            .unwrap();
        (t, w, real)
    }
    #[tokio::test]
    async fn only_a_whole_login_is_copied_back() {
        // Made-up logins in the shape each kind stores. {R} is the token a case takes away.
        let shapes = [
            (
                CliKind::Claude,
                r#"{"claudeAiOauth":{"accessToken":"{A}","refreshToken":"{R}","expiresAt":1}}"#,
            ),
            (
                CliKind::Gemini,
                r#"{"access_token":"{A}","refresh_token":"{R}","expiry_date":1}"#,
            ),
            (
                CliKind::Antigravity,
                r#"{"token":{"access_token":"{A}","refresh_token":"{R}"}}"#,
            ),
            (
                CliKind::Grok,
                r#"{"https://auth.example/a":{"key":"{A}","refresh_token":"{R}"}}"#,
            ),
            (
                CliKind::Kimi,
                r#"{"access_token":"{A}","refresh_token":"{R}"}"#,
            ),
            // Muse has no refresh token: its access token is the one a case takes away.
            (
                CliKind::Muse,
                r#"{"providers":{"meta":{"mechanism":"oauth","access_token":"{R}","api_key":"{A}"}}}"#,
            ),
        ];
        for (kind, shape) in shapes {
            if kind == CliKind::Gemini && !cfg!(target_os = "linux") {
                continue;
            }
            let login = |a: &str, r: &str| shape.replace("{A}", a).replace("{R}", r);
            let old = login("made-up-access-1", "made-up-refresh-1");
            let new = login("made-up-access-2", "made-up-refresh-2");
            let without = new.replace("made-up-refresh-2", "");
            let mut dropped: serde_json::Value = serde_json::from_str(&new).unwrap();
            let mut had = Vec::new();
            credential_strings(&dropped, "", &mut had);
            let path = had
                .iter()
                .find(|(_, v)| *v == "made-up-refresh-2")
                .map(|(p, _)| p.clone())
                .unwrap();
            let (parent, key) = path.rsplit_once('/').unwrap();
            dropped
                .pointer_mut(parent)
                .and_then(serde_json::Value::as_object_mut)
                .unwrap()
                .remove(&key.replace("~1", "/").replace("~0", "~"));
            let cases = [
                ("renewed", Some(new.clone()), true),
                ("truncated", Some(new[..new.len() / 2].to_owned()), false),
                ("emptied", Some(String::new()), false),
                ("cleared", Some("{}".to_owned()), false),
                ("empty token", Some(without), false),
                ("no refresh token", Some(dropped.to_string()), false),
                ("removed", None, false),
            ];
            for (name, after, copied_back) in cases {
                let (_t, mut w, real) = copied(kind, &old).await;
                let private = w.credentials[0].private.clone();
                match &after {
                    Some(after) => fs::write(&private, after).unwrap(),
                    None => fs::remove_file(&private).unwrap(),
                }
                // A refusal is not an error, so the call keeps its answer.
                w.finish().unwrap();
                let expected = if copied_back { &new } else { &old };
                assert_eq!(
                    &fs::read_to_string(&real).unwrap(),
                    expected,
                    "{kind:?} {name}"
                );
                let mode = fs::metadata(&real).unwrap().permissions().mode() & 0o777;
                assert_eq!(mode, 0o600, "{kind:?} {name}");
                assert!(!private.exists(), "{kind:?} {name}");
            }
        }
    }
    #[tokio::test]
    async fn a_renewed_login_may_lose_side_entries_but_not_its_main_tokens() {
        const CLAUDE: &str = r#"{"claudeAiOauth":{"accessToken":"a1","refreshToken":"r1"},"mcpOAuth":{"tool":{"accessToken":"m1","refreshToken":"m2"}}}"#;
        let cases = [
            (
                "mcpOAuth server dropped",
                CliKind::Claude,
                CLAUDE,
                r#"{"claudeAiOauth":{"accessToken":"a2","refreshToken":"r2"}}"#,
                true,
            ),
            (
                "mcpOAuth refresh token emptied",
                CliKind::Claude,
                CLAUDE,
                r#"{"claudeAiOauth":{"accessToken":"a2","refreshToken":"r2"},"mcpOAuth":{"tool":{"accessToken":"m1","refreshToken":""}}}"#,
                true,
            ),
            (
                "main refresh token emptied",
                CliKind::Claude,
                CLAUDE,
                r#"{"claudeAiOauth":{"accessToken":"a2","refreshToken":""},"mcpOAuth":{"tool":{"accessToken":"m1","refreshToken":"m2"}}}"#,
                false,
            ),
            (
                "id_token and token_type dropped",
                CliKind::Kimi,
                r#"{"access_token":"a1","refresh_token":"r1","id_token":"i1","token_type":"Bearer"}"#,
                r#"{"access_token":"a2","refresh_token":"r2"}"#,
                true,
            ),
            (
                "Grok key alone, side secret dropped",
                CliKind::Grok,
                r#"{"account":{"key":"k1","client_secret":"s1"}}"#,
                r#"{"account":{"key":"k2"}}"#,
                true,
            ),
            (
                "Grok key alone, emptied",
                CliKind::Grok,
                r#"{"account":{"key":"k1","client_secret":"s1"}}"#,
                r#"{"account":{"key":"","client_secret":"s1"}}"#,
                false,
            ),
            (
                "Grok key emptied beside a refresh token",
                CliKind::Grok,
                r#"{"account":{"key":"k1","refresh_token":"r1"}}"#,
                r#"{"account":{"key":"","refresh_token":"r1"}}"#,
                false,
            ),
            (
                "Grok key dropped beside a refresh token",
                CliKind::Grok,
                r#"{"account":{"key":"k1","refresh_token":"r1"}}"#,
                r#"{"account":{"refresh_token":"r2"}}"#,
                false,
            ),
            (
                "no credential names, emptied to an empty object",
                CliKind::Kimi,
                r#"{"active":"someone","old":[]}"#,
                "{}",
                false,
            ),
            (
                "no credential names, emptied to an empty list",
                CliKind::Kimi,
                r#"["someone"]"#,
                "[]",
                false,
            ),
            (
                "no credential names, changed",
                CliKind::Kimi,
                r#"{"active":"someone","old":[]}"#,
                r#"{"active":null,"old":["someone"]}"#,
                true,
            ),
            (
                "not JSON, cut short",
                CliKind::Kimi,
                "made-up-opaque-login-1",
                "made-up-op",
                false,
            ),
            (
                "not JSON, renewed a little shorter",
                CliKind::Kimi,
                "made-up-opaque-login-1",
                "made-up-login-2",
                true,
            ),
            (
                "Muse API key alone, emptied",
                CliKind::Muse,
                r#"{"providers":{"meta":{"api_key":"k1"}}}"#,
                r#"{"providers":{"meta":{"api_key":""}}}"#,
                false,
            ),
        ];
        for (name, kind, old, new, copied_back) in cases {
            let (_t, mut w, real) = copied(kind, old).await;
            fs::write(&w.credentials[0].private, new).unwrap();
            w.finish().unwrap();
            let expected = if copied_back { new } else { old };
            assert_eq!(fs::read_to_string(&real).unwrap(), expected, "{name}");
        }
    }
    #[tokio::test]
    async fn a_login_in_two_files_is_copied_back_whole_or_not_at_all() {
        const OLD: [&str; 2] = [
            r#"{"access_token":"a1","refresh_token":"r1"}"#,
            r#"{"session_token":"s1"}"#,
        ];
        const NEW: [&str; 2] = [
            r#"{"access_token":"a2","refresh_token":"r2"}"#,
            r#"{"session_token":"s2"}"#,
        ];
        const CUT: &str = r#"{"session_"#;
        // What the CLI leaves in each copy (None: removed), which real file the person's own CLI
        // writes, what the real files then hold, and whether that is an error.
        type Case = (
            &'static str,
            [Option<&'static str>; 2],
            Option<usize>,
            [&'static str; 2],
            bool,
        );
        let cases: [Case; 12] = [
            (
                "both renewed",
                [Some(NEW[0]), Some(NEW[1])],
                None,
                NEW,
                false,
            ),
            (
                "first renewed alone",
                [Some(NEW[0]), Some(OLD[1])],
                None,
                [NEW[0], OLD[1]],
                false,
            ),
            (
                "second renewed alone",
                [Some(OLD[0]), Some(NEW[1])],
                None,
                [OLD[0], NEW[1]],
                false,
            ),
            (
                "second removed",
                [Some(NEW[0]), None],
                None,
                [NEW[0], OLD[1]],
                false,
            ),
            ("second cut", [Some(NEW[0]), Some(CUT)], None, OLD, false),
            ("first cut", [Some(CUT), Some(NEW[1])], None, OLD, false),
            (
                "second changed elsewhere",
                [Some(NEW[0]), Some(NEW[1])],
                Some(1),
                [OLD[0], "theirs"],
                true,
            ),
            (
                "first renewed alone, second changed elsewhere",
                [Some(NEW[0]), Some(OLD[1])],
                Some(1),
                [OLD[0], "theirs"],
                true,
            ),
            (
                "second renewed alone, first changed elsewhere",
                [Some(OLD[0]), Some(NEW[1])],
                Some(0),
                ["theirs", OLD[1]],
                true,
            ),
            (
                "second removed and changed elsewhere",
                [Some(NEW[0]), None],
                Some(1),
                [OLD[0], "theirs"],
                true,
            ),
            (
                "first removed and changed elsewhere",
                [None, Some(NEW[1])],
                Some(0),
                ["theirs", OLD[1]],
                true,
            ),
            (
                "nothing renewed, signed in elsewhere",
                [Some(OLD[0]), Some(OLD[1])],
                Some(1),
                [OLD[0], "theirs"],
                false,
            ),
        ];
        for (name, left, theirs, expected, error) in cases {
            let (t, mut w) = fixture(CliKind::Antigravity);
            let env: BTreeMap<String, String> = [(
                "HOME".into(),
                t.path().join("fake-home").display().to_string(),
            )]
            .into();
            let reals: Vec<PathBuf> = CliKind::Antigravity
                .login_paths(&env, &child_env(&w, None, &BTreeMap::new()))
                .into_iter()
                .map(|(real, _)| real)
                .collect();
            for (real, old) in reals.iter().zip(OLD) {
                fs::create_dir_all(real.parent().unwrap()).unwrap();
                crate::config::write_private(real, old).unwrap();
            }
            w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                .await
                .unwrap();
            for (c, left) in w.credentials.iter().zip(left) {
                match left {
                    Some(left) => fs::write(&c.private, left).unwrap(),
                    None => fs::remove_file(&c.private).unwrap(),
                }
            }
            if let Some(i) = theirs {
                fs::write(&reals[i], "theirs").unwrap();
            }
            assert_eq!(w.finish().is_err(), error, "{name}");
            for (real, expected) in reals.iter().zip(expected) {
                assert_eq!(fs::read_to_string(real).unwrap(), expected, "{name}");
                // No staged file is left beside the login.
                let beside = fs::read_dir(real.parent().unwrap()).unwrap().count();
                assert_eq!(beside, 2, "{name}");
            }
        }
    }
    #[tokio::test]
    async fn a_login_written_while_ours_was_staged_is_not_overwritten() {
        let (_t, w, real) = copied(CliKind::Kimi, "token-1").await;
        let renewed = [(&w.credentials[0], Some(b"token-2".to_vec()))];
        let theirs = || fs::write(&real, "theirs").unwrap();
        let e = copy_back(&w.credentials, &renewed, false, theirs).unwrap_err();
        assert_eq!(e.outcome, CliOutcome::Unconfirmed);
        assert_eq!(fs::read(&real).unwrap(), b"theirs");
    }
    #[tokio::test]
    async fn a_held_back_login_stages_nothing_beside_the_real_file() {
        let (_t, w, real) = copied(CliKind::Kimi, "token-1").await;
        let renewed = [(&w.credentials[0], Some(b"token-2".to_vec()))];
        let dir = real.parent().unwrap();
        let mut beside = 0;
        let count = || beside = fs::read_dir(dir).unwrap().count();
        copy_back(&w.credentials, &renewed, true, count).unwrap();
        assert_eq!(beside, 1);
        assert_eq!(fs::read(&real).unwrap(), b"token-1");
    }
    #[tokio::test]
    async fn a_link_put_where_the_login_was_is_left_alone() {
        let (t, mut w, real) = copied(CliKind::Kimi, "token-1").await;
        let elsewhere = t.path().join("elsewhere");
        fs::write(&elsewhere, "token-1").unwrap();
        fs::remove_file(&real).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &real).unwrap();
        fs::write(&w.credentials[0].private, "token-2").unwrap();
        assert_eq!(w.finish().unwrap_err().outcome, CliOutcome::Unconfirmed);
        assert!(fs::symlink_metadata(&real).unwrap().is_symlink());
        assert_eq!(fs::read(&elsewhere).unwrap(), b"token-1");
    }
    #[tokio::test]
    async fn writeback_conflict_preserves_real_login() {
        let (t, mut w) = fixture(CliKind::Codex);
        let real = t.path().join("fake-home");
        fs::create_dir_all(real.join(".codex")).unwrap();
        fs::write(real.join(".codex/auth.json"), "old").unwrap();
        w.copy_login(
            &[("HOME".into(), real.display().to_string())].into(),
            &t.path().join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        fs::write(&w.credentials[0].private, "new").unwrap();
        fs::write(real.join(".codex/auth.json"), "other").unwrap();
        assert_eq!(w.finish().unwrap_err().outcome, CliOutcome::Unconfirmed);
        assert_eq!(fs::read(real.join(".codex/auth.json")).unwrap(), b"other");
    }
}

#[cfg(all(test, unix))]
mod process_tests {
    use super::*;
    use std::io::Write;
    #[tokio::test]
    async fn abandoned_workspace_worker() {
        let Some(root) = std::env::var_os("SQUAD_TEST_ABANDON_ROOT") else {
            return;
        };
        let root = PathBuf::from(root);
        TEST_ROOTS
            .lock()
            .unwrap()
            .push(fs::canonicalize(&root).unwrap());
        let w = Workspace::scratch(
            CliKind::Codex,
            "abandoned",
            &root.join("root"),
            &root.join("home"),
            false,
        )
        .unwrap();
        fs::create_dir_all(w.home.join(".codex")).unwrap();
        fs::write(w.home.join(".codex/auth.json"), "synthetic-login-copy").unwrap();
        fs::write(root.join("ready.tmp"), w.dir.to_str().unwrap()).unwrap();
        fs::rename(root.join("ready.tmp"), root.join("ready")).unwrap();
        std::future::pending::<()>().await;
    }
    #[tokio::test]
    async fn a_killed_owner_is_swept_and_a_live_one_is_not() {
        let t = test_dir();
        let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "cli_seats::workspace::process_tests::abandoned_workspace_worker",
            ])
            .env("SQUAD_TEST_ABANDON_ROOT", t.path())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(20), async {
            while !t.path().join("ready").exists() {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        let dir = PathBuf::from(fs::read_to_string(t.path().join("ready")).unwrap());
        let next = || {
            Workspace::scratch(
                CliKind::Codex,
                "next",
                &t.path().join("root"),
                &t.path().join("home"),
                false,
            )
            .unwrap()
        };
        drop(next());
        assert!(dir.join("home/.codex/auth.json").exists(), "owner is alive");
        child.kill().await.unwrap();
        assert!(dir.join("home/.codex/auth.json").exists());
        drop(next());
        assert!(!dir.exists());
        assert!(!Owner::path(&dir).exists());
        assert_eq!(fs::read_dir(t.path().join("root")).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn credential_process_worker() {
        let Some(root) = std::env::var_os("SQUAD_TEST_CREDENTIAL_ROOT") else {
            return;
        };
        let root = PathBuf::from(root);
        TEST_ROOTS
            .lock()
            .unwrap()
            .push(fs::canonicalize(&root).unwrap());
        let home = root.join("fake-home");
        let kind = std::env::var("SQUAD_TEST_CREDENTIAL_KIND")
            .ok()
            .and_then(|s| CliKind::parse(&s))
            .unwrap_or(CliKind::Kimi);
        let mut w = Workspace::scratch(kind, "process", &root.join("root"), &home, false).unwrap();
        let role = std::env::var("SQUAD_TEST_CREDENTIAL_ROLE").unwrap();
        if role == "second" {
            let lock = fs::read_dir(root.join("data/locks"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path();
            let f = fs::File::options()
                .read(true)
                .write(true)
                .open(lock)
                .unwrap();
            assert!(matches!(
                f.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
            fs::write(root.join("second-waiting"), "ready").unwrap();
        }
        w.copy_login(
            &[("HOME".into(), home.display().to_string())].into(),
            &root.join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        let before = fs::read_to_string(&w.credentials[0].private).unwrap();
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join("sequence"))
            .unwrap();
        writeln!(log, "{before}").unwrap();
        if role == "first" {
            fs::write(root.join("first-acquired"), "ready").unwrap();
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !root.join("release").exists() {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        let n = before.parse::<u32>().unwrap();
        fs::write(&w.credentials[0].private, (n + 1).to_string()).unwrap();
        w.finish().unwrap();
    }
    #[tokio::test]
    async fn two_credential_processes_refresh_in_sequence() {
        credential_process_sequence(CliKind::Kimi).await;
    }
    #[tokio::test]
    async fn claude_credential_processes_hold_lock_through_refresh_writeback() {
        credential_process_sequence(CliKind::Claude).await;
    }
    async fn credential_process_sequence(kind: CliKind) {
        let t = crate::cli_seats::workspace::test_dir();
        let cred = t.path().join(match kind {
            CliKind::Claude => "fake-home/.claude/.credentials.json",
            CliKind::Kimi => "fake-home/.kimi-code/credentials/kimi-code.json",
            _ => unreachable!(),
        });
        fs::create_dir_all(cred.parent().unwrap()).unwrap();
        fs::write(&cred, "0").unwrap();
        let launch = |role: &str| {
            let mut c = tokio::process::Command::new(std::env::current_exe().unwrap());
            c.args([
                "--exact",
                "cli_seats::workspace::process_tests::credential_process_worker",
                "--nocapture",
            ])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("SQUAD_TEST_CREDENTIAL_ROOT", t.path())
            .env("SQUAD_TEST_CREDENTIAL_ROLE", role)
            .env("SQUAD_TEST_CREDENTIAL_KIND", kind.bin_name())
            .kill_on_drop(true);
            c.spawn().unwrap()
        };
        async fn wait(path: PathBuf) {
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !path.exists() {
                    tokio::task::yield_now().await;
                }
            })
            .await
            .unwrap();
        }
        let mut a = launch("first");
        wait(t.path().join("first-acquired")).await;
        let mut b = launch("second");
        wait(t.path().join("second-waiting")).await;
        fs::write(t.path().join("release"), "go").unwrap();
        assert!(a.wait().await.unwrap().success());
        assert!(b.wait().await.unwrap().success());
        assert_eq!(
            fs::read_to_string(t.path().join("sequence")).unwrap(),
            "0\n1\n"
        );
        assert_eq!(fs::read(cred).unwrap(), b"2");
        assert_eq!(fs::read_dir(t.path().join("root")).unwrap().count(), 0);
    }
    #[tokio::test]
    async fn qwen_legacy_login_and_overridden_homes_are_copied() {
        for kind in [
            CliKind::Codex,
            CliKind::Claude,
            CliKind::Gemini,
            CliKind::Qwen,
            CliKind::Grok,
            CliKind::Muse,
            CliKind::Kimi,
        ] {
            let t = crate::cli_seats::workspace::test_dir();
            let home = t.path().join("fake-home");
            fs::create_dir(&home).unwrap();
            let mut w =
                Workspace::scratch(kind, "paths", &t.path().join("root"), &home, false).unwrap();
            let mut env: BTreeMap<String, String> =
                [("HOME".into(), home.display().to_string())].into();
            let key = match kind {
                CliKind::Codex => "CODEX_HOME",
                CliKind::Claude => "CLAUDE_CONFIG_DIR",
                CliKind::Gemini => "GEMINI_CLI_HOME",
                CliKind::Qwen => "QWEN_HOME",
                CliKind::Grok => "GROK_HOME",
                CliKind::Muse => "MUSE_AUTH_PATH",
                _ => "KIMI_CODE_HOME",
            };
            env.insert(key.into(), t.path().join("override").display().to_string());
            let paths = kind.login_paths(&env, &child_env(&w, None, &BTreeMap::new()));
            let (real, private) = paths.last().unwrap();
            fs::create_dir_all(real.parent().unwrap()).unwrap();
            fs::write(real, "legacy-login").unwrap();
            if kind == CliKind::Qwen {
                // Token-plan key mode is the only admitted Qwen route: a stored login
                // is never copied, and the key (never a file) is what authenticates.
                let refused = w
                    .copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                    .await
                    .unwrap_err();
                assert_eq!(refused.outcome, CliOutcome::LoggedOut);
                assert!(!private.exists(), "a stored Qwen login was copied");
                env.insert(
                    "QWEN_TOKENPLAN_KEY".into(),
                    "sk-sp-synthetic0123456789".into(),
                );
                w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                    .await
                    .unwrap();
                assert!(!private.exists());
                let child = child_env(&w, None, &BTreeMap::new());
                assert_eq!(child["OPENAI_API_KEY"], "sk-sp-synthetic0123456789");
                w.finish().unwrap();
                assert_eq!(fs::read(real).unwrap(), b"legacy-login");
                assert!(!child_env(&w, None, &BTreeMap::new()).contains_key("OPENAI_API_KEY"));
                continue;
            }
            w.copy_login(&env, &t.path().join("data"), &CancellationToken::new())
                .await
                .unwrap();
            assert_eq!(fs::read(private).unwrap(), b"legacy-login");
            if kind == CliKind::Muse {
                assert_eq!(private, &w.dir.join("config/muse/auth.json"));
            }
            fs::write(private, "refreshed").unwrap();
            w.finish().unwrap();
            assert_eq!(fs::read(real).unwrap(), b"refreshed");
        }
    }
    #[tokio::test]
    async fn kept_workspace_scrub_failure_deletes_directory() {
        use std::os::unix::fs::PermissionsExt;
        let t = crate::cli_seats::workspace::test_dir();
        let home = t.path().join("fake-home");
        fs::create_dir_all(home.join(".codex")).unwrap();
        fs::write(home.join(".codex/auth.json"), "login").unwrap();
        let mut w =
            Workspace::scratch(CliKind::Codex, "scrub", &t.path().join("root"), &home, true)
                .unwrap();
        w.copy_login(
            &[("HOME".into(), home.display().to_string())].into(),
            &t.path().join("data"),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        let dir = w.dir.clone();
        fs::set_permissions(
            w.credentials[0].private.parent().unwrap(),
            fs::Permissions::from_mode(0o500),
        )
        .unwrap();
        let e = w.finish().unwrap_err();
        assert_eq!(e.outcome, CliOutcome::Unconfirmed);
        assert!(e.message.contains("sign in again"));
        assert!(!dir.exists());
    }
    #[tokio::test]
    async fn login_read_and_writeback_failures_are_unconfirmed() {
        for failure in ["read", "write"] {
            let t = crate::cli_seats::workspace::test_dir();
            let home = t.path().join("fake-home");
            fs::create_dir_all(home.join(".codex")).unwrap();
            let real = home.join(".codex/auth.json");
            fs::write(&real, "login").unwrap();
            let mut w = Workspace::scratch(
                CliKind::Codex,
                "error",
                &t.path().join("root"),
                &home,
                false,
            )
            .unwrap();
            w.copy_login(
                &[("HOME".into(), home.display().to_string())].into(),
                &t.path().join("data"),
                &CancellationToken::new(),
            )
            .await
            .unwrap();
            if failure == "read" {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&w.credentials[0].private, fs::Permissions::from_mode(0o000))
                    .unwrap();
            } else {
                use std::os::unix::fs::PermissionsExt;
                fs::write(&w.credentials[0].private, "refresh").unwrap();
                fs::set_permissions(real.parent().unwrap(), fs::Permissions::from_mode(0o500))
                    .unwrap();
            }
            let e = w.finish().unwrap_err();
            assert_eq!(e.outcome, CliOutcome::Unconfirmed);
            assert!(e.message.contains("sign in again"));
            assert!(!super::super::health::retryable(&e.outcome));
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(real.parent().unwrap(), fs::Permissions::from_mode(0o700))
                    .unwrap();
            }
        }
    }
    #[tokio::test]
    async fn parent_system_override_is_refused_and_never_inherited() {
        let t = crate::cli_seats::workspace::test_dir();
        let path = t.path().join("system-settings.json");
        fs::write(&path, "{}").unwrap();
        let env = [
            (
                "HOME".into(),
                t.path().join("fake-home").display().to_string(),
            ),
            ("XDG_RUNTIME_DIR".into(), t.path().display().to_string()),
            ("TMPDIR".into(), t.path().display().to_string()),
            (
                "QWEN_CODE_SYSTEM_SETTINGS_PATH".into(),
                path.display().to_string(),
            ),
        ]
        .into();
        let result = Workspace::create(
            CliKind::Qwen,
            "system",
            &env,
            &CliSettings::default(),
            false,
            &CancellationToken::new(),
        )
        .await;
        let e = result.err().unwrap();
        assert_eq!(e.outcome, CliOutcome::UnsafeRoot);
        assert!(e.message.contains(path.to_str().unwrap()));
    }
    #[test]
    fn permission_error_names_owner_mode_and_recovery() {
        use std::os::unix::fs::PermissionsExt;
        let t = crate::cli_seats::workspace::test_dir();
        fs::set_permissions(t.path(), fs::Permissions::from_mode(0o755)).unwrap();
        let e = check_private(t.path()).unwrap_err();
        assert!(
            e.message.contains("owner must be uid")
                && e.message.contains("permissions must be 0700")
                && e.message.contains("mode 755")
        );
        assert!(!e.message.contains("Remove the file"));
        assert!(e.message.contains("recommended") && e.message.contains("Back"));
    }
}

#[cfg(test)]
mod remote_limits_tests {
    use super::*;
    #[test]
    fn only_known_inert_limits_are_admitted() {
        use serde_json::json;
        for value in [
            json!({}),
            json!({"restrictions":{"allow_computer_use":{"allowed":true},"enforce_web_search_mcp_isolation":{"allowed":false}},"compliance_taints":["notice"],"monitoring_notice":"notice","defaults":{"remote_control_at_startup":false}}),
            json!({"restrictions":{"future_restriction":{"allowed":true}}}),
        ] {
            assert!(inert_claude_limits(&value), "{value}");
        }
        for value in [
            json!({"hooks":{}}),
            json!({"env":{}}),
            json!({"mcpServers":{}}),
            json!({"future_execution_surface":null}),
            json!({"defaults":{"future_default":true}}),
            json!({"defaults":{"remote_control_at_startup":true}}),
            json!({"defaults":{"remote_control_at_startup":null}}),
            json!([]),
            json!(null),
        ] {
            assert!(!inert_claude_limits(&value), "{value}");
        }
    }
}

#[cfg(test)]
mod safety_priority_tests {
    use super::*;
    #[test]
    fn cleanup_and_root_failures_preserve_safety() {
        for outcome in [CliOutcome::UnsafeRoot, CliOutcome::LocalFailure] {
            let first: Result<(), Error> = Err(Error::new(
                CliOutcome::Safety {
                    tool_tripwire: false,
                },
                "tool event",
            ));
            let e = combine_finish(first, Err(Error::new(outcome, "cleanup"))).unwrap_err();
            assert_eq!(
                e.outcome,
                CliOutcome::Safety {
                    tool_tripwire: false
                }
            );
            assert!(e.message.contains("tool event") && e.message.contains("cleanup"));
        }
    }
}
