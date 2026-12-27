//! Environment loading. One selected file plus the process environment; the process wins.
//! Values are literals, never evaluated as shell.
use std::{
    collections::BTreeMap,
    fmt,
    path::{Path, PathBuf},
};

use crate::cli_seats::{
    CliSettings, SeatMap,
    configure::{self, LaunchLimits},
};

pub const DEFAULT_MODELS: [(&str, &str); 5] = [
    ("gemini", "~google/gemini-neon-latest"),
    ("gpt", "~openai/gpt-sol-latest"),
    ("grok", "~x-ai/grok-latest"),
    ("haiku", "~anthropic/claude-haiku-latest"),
    ("kimi", "~moonshotai/kimi-pro-latest"),
];
pub const DEFAULT_LEADER: &str = "~anthropic/claude-opus-latest";
/// Tried in order when a member's own model fails three times.
pub const DEFAULT_FALLBACK_MODELS: &str = "~anthropic/claude-haiku-latest";
pub const DEFAULT_FORMAT_MODEL: &str = "~anthropic/claude-haiku-latest";
pub const DEFAULT_BASE_URL: &str = "https://openrouter.ai/api/v1/";
pub const DEFAULT_DAILY_MAX_USD: f64 = 150.0;
/// Worst-case price above which a run needs a human confirmation.
pub const DEFAULT_CONFIRM_USD: f64 = 2.0;
pub const MAX_MEMBERS: usize = 12;

const MIN_REDACT_LEN: usize = 8;

/// The key never prints: Debug and Display are redacted.
#[derive(Clone)]
pub struct ApiKey(String);
impl ApiKey {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
    /// Remove the key from text that may echo it.
    pub fn redact(&self, text: &str) -> String {
        // A 1-3 character "key" would blank ordinary words; real keys are long.
        if self.0.len() < MIN_REDACT_LEN {
            return text.to_owned();
        }
        text.replace(&self.0, "[redacted key]")
    }
}
/// Redacts secrets across event and text/thinking boundaries. Only a suffix
/// which could start a secret is withheld; channel tags survive buffering.
pub(crate) struct StreamingRedactor {
    secrets: Vec<String>,
    pending: Vec<(char, bool)>,
}
impl StreamingRedactor {
    pub(crate) fn new(keys: &[&ApiKey]) -> Self {
        Self {
            secrets: keys
                .iter()
                .filter(|key| key.0.len() >= MIN_REDACT_LEN)
                .map(|key| key.0.clone())
                .collect(),
            pending: Vec::new(),
        }
    }
    pub(crate) fn push(&mut self, text: &str, thinking: &str) -> crate::openrouter::Delta {
        self.pending.extend(text.chars().map(|ch| (ch, false)));
        self.pending.extend(thinking.chars().map(|ch| (ch, true)));
        self.take(false)
    }
    pub(crate) fn finish(&mut self) -> crate::openrouter::Delta {
        self.take(true)
    }
    fn indices(&self, channel: Option<bool>) -> Vec<usize> {
        self.pending
            .iter()
            .enumerate()
            .filter(|(_, (_, thinking))| channel.is_none_or(|c| c == *thinking))
            .map(|(index, _)| index)
            .collect()
    }
    fn take(&mut self, finish: bool) -> crate::openrouter::Delta {
        // Protect both chronological output and each independently rendered
        // channel: unrelated thinking must not release a pending text prefix.
        // Repeat until a full pass changes nothing: removing one secret can join
        // the characters of another that an earlier pass already checked.
        let mut changed = true;
        while changed {
            changed = false;
            for secret in &self.secrets {
                let needle: Vec<char> = secret.chars().collect();
                for channel in [None, Some(false), Some(true)] {
                    let mut cursor = 0;
                    loop {
                        let indices = self.indices(channel);
                        let Some(offset) = indices.windows(needle.len()).position(|indices| {
                            indices[0] >= cursor
                                && indices
                                    .iter()
                                    .map(|index| self.pending[*index].0)
                                    .eq(needle.iter().copied())
                        }) else {
                            break;
                        };
                        let matches = &indices[offset..offset + needle.len()];
                        let first = matches[0];
                        let thinking = self.pending[first].1;
                        for index in matches.iter().rev() {
                            self.pending.remove(*index);
                        }
                        cursor = first + "[redacted key]".len();
                        self.pending.splice(
                            first..first,
                            "[redacted key]".chars().map(|ch| (ch, thinking)),
                        );
                        changed = true;
                    }
                }
            }
        }
        let mut release = self.pending.len();
        if !finish {
            for secret in &self.secrets {
                let needle: Vec<char> = secret.chars().collect();
                for channel in [None, Some(false), Some(true)] {
                    let indices = self.indices(channel);
                    if let Some(length) = (1..needle.len()).rev().find(|length| {
                        *length <= indices.len()
                            && indices[indices.len() - length..]
                                .iter()
                                .map(|index| self.pending[*index].0)
                                .eq(needle[..*length].iter().copied())
                    }) {
                        release = release.min(indices[indices.len() - length]);
                    }
                }
            }
        }
        let mut delta = crate::openrouter::Delta {
            text: String::new(),
            reasoning: String::new(),
        };
        for (ch, thinking) in self.pending.drain(..release) {
            if thinking {
                delta.reasoning.push(ch);
            } else {
                delta.text.push(ch);
            }
        }
        delta
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey([redacted])")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub nick: String,
    pub model: String,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub api_key: ApiKey,
    pub base_url: String,
    pub members: Vec<Member>,
    pub leader: String,
    pub format_model: String,
    /// Models a member falls back to, in order, after three failures of its own.
    pub fallback_models: Vec<String>,
    pub daily_max_usd: f64,
    pub data_dir: PathBuf,
    pub env_file: Option<PathBuf>,
    /// How far `env_file` is trusted; readers of its keys filter through `trusted_entries`.
    pub env_trust: EnvTrust,
    /// The Chrome or Chromium Design Review drives (`SQUAD_CHROME`); none means look for one.
    pub chrome: Option<String>,
    pub seats: SeatMap,
    pub cli: CliSettings,
    pub seats_file: Option<PathBuf>,
    pub seat_notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    EnvFileNotFound(PathBuf),
    EnvFileUnreadable(PathBuf),
    EnvFileSyntax { path: PathBuf, line: usize },
    MissingApiKey,
    InvalidApiKey,
    InvalidNick(String),
    DuplicateNick(String),
    NoMembers,
    TooManyMembers,
    InvalidModel(String),
    DailyMax,
    NoDataDir,
    InsecureBaseUrl,
    UnknownCli(String),
    BadSeat(String, Vec<String>),
    SeatSource(Box<ConfigError>, String),
    CliBin(String),
    CliModel(String),
    CliSetting(String),
    UnknownCliKey(String, String),
}
impl ConfigError {
    pub(crate) fn seat_key(&self) -> Option<&str> {
        match self {
            Self::UnknownCli(k)
            | Self::BadSeat(k, _)
            | Self::CliBin(k)
            | Self::CliModel(k)
            | Self::CliSetting(k)
            | Self::UnknownCliKey(k, _) => Some(k),
            Self::SeatSource(e, _) => e.seat_key(),
            _ => None,
        }
    }
    pub(crate) fn seat_source(&self) -> Option<&str> {
        match self {
            Self::SeatSource(_, source) => Some(source),
            _ => None,
        }
    }
}
fn cli_setting_help(key: &str) -> &'static str {
    if key == "SQUAD_CLI_ENV_PASS" {
        "no environment names are reviewed for pass-through in Phase 1; leave it empty"
    } else if key == "SQUAD_CLI_ON_FAILURE" {
        "accepted values: ask, fail, openrouter, fallbacks"
    } else if key.ends_with("_EFFORT") {
        "accepted values: low, medium, high (xhigh and max are not offered). Use high or medium (recommended), or remove the line to keep each seat's normal setting"
    } else if key.ends_with("CONCURRENCY") {
        "accepted range: 1..=4 (rotating logins use 1)"
    } else if key.ends_with("PROVEN") {
        "expected version:binary-sha256:runtime-sha256:interpreter-sha256"
    } else if key.ends_with("SHA256") {
        "expected 64 hexadecimal characters"
    } else if key.ends_with("MAX_PROMPT_TOKENS") {
        "expected a positive integer"
    } else {
        "expected a non-negative integer; see docs/cli-seats.md for this setting"
    }
}
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCliKey(k, suggested) => write!(f, "{k}: unknown CLI configuration key; did you mean {suggested}?"),
            Self::UnknownCli(k) => write!(f, "{k}: unknown CLI kind; choose codex, claude, gemini, qwen, grok, muse, kimi, opencode or openrouter."),
            Self::BadSeat(k, members) => write!(f, "{k}: seat name does not match a configured member; valid member names: {}. Next: use SQUAD_SEAT_<NAME> with one of these members.", members.join(", ")),
            Self::SeatSource(error, source) => write!(f, "{error} Source: {source}."),
            Self::CliBin(k) => write!(f, "{k}: use an absolute binary or interpreter path."),
            Self::CliModel(k) => write!(f, "{k}: CLI model must not start with a dash or contain whitespace/control characters."),
            Self::CliSetting(k) => write!(f, "{k}: invalid CLI setting; {}.", cli_setting_help(k)),
            Self::EnvFileNotFound(p) => write!(f, "Environment file not found: {}.", p.display()),
            Self::EnvFileUnreadable(p) => {
                write!(f, "Environment file cannot be read: {}.", p.display())
            }
            Self::EnvFileSyntax { path, line } => {
                write!(f, "Environment file {} line {line} is not KEY=value.", path.display())
            }
            Self::MissingApiKey => f.write_str(
                "OPENROUTER_API_KEY is required. Set it in your shell, pass --env-file with a file of your own, or run `squad setup` (from inside another project's folder, setup writes that folder's .env and drops lines that could misuse your key).",
            ),
            Self::InvalidApiKey => f.write_str(
                "OPENROUTER_API_KEY is a placeholder or contains whitespace; replace it with your key.",
            ),
            Self::InvalidNick(n) => write!(
                f,
                "SQUAD_MODEL_{n} needs a name of lowercase letters, digits or _ starting with a letter."
            ),
            Self::DuplicateNick(n) => write!(f, "Member {n} is configured twice."),
            Self::NoMembers => f.write_str("Configure at least one SQUAD_MODEL_<NAME>."),
            Self::TooManyMembers => write!(f, "Configure at most {MAX_MEMBERS} members."),
            Self::InvalidModel(v) => write!(f, "{v} must be a model id like vendor/name or ~vendor/name-latest."),
            Self::DailyMax => f.write_str("SQUAD_DAILY_MAX_USD must be a nonnegative number."),
            Self::InsecureBaseUrl => f.write_str(
                "OPENROUTER_BASE_URL must start with https:// (plain http:// is allowed only for localhost), or your key would cross the network unencrypted.",
            ),
            Self::NoDataDir => f.write_str(
                "Cannot resolve the data directory without HOME; set SQUAD_DATA_DIR.",
            ),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LoadOptions {
    pub env_file: Option<PathBuf>,
    pub working_dir: PathBuf,
}

/// Process environment as a plain map; non-UTF-8 entries are skipped.
pub fn process_env() -> BTreeMap<String, String> {
    std::env::vars().collect()
}

/// `~/.config/squad/.env` (or the platform equivalent).
pub fn default_env_file(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    config_dir(env).map(|d| d.join("squad/.env"))
}
pub fn seats_file(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    config_dir(env).map(|d| d.join("squad/seats.env"))
}
fn home(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    env.get("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}
fn config_dir(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    let home = home(env);
    if cfg!(target_os = "macos") {
        return home.map(|h| h.join("Library/Application Support"));
    }
    env.get("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.map(|h| h.join(".config")))
}
pub fn data_dir(env: &BTreeMap<String, String>) -> Option<PathBuf> {
    if let Some(dir) = env.get("SQUAD_DATA_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let home = home(env);
    if cfg!(target_os = "macos") {
        return home.map(|h| h.join("Library/Application Support/squad"));
    }
    env.get("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.map(|h| h.join(".local/share")))
        .map(|d| d.join("squad"))
}

/// The env file Squad reads: `--env-file`, else `./.env`, else the config directory's.
pub fn select_file(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<Option<PathBuf>, ConfigError> {
    if let Some(path) = &options.env_file {
        let resolved = if path.is_absolute() {
            path.clone()
        } else {
            options.working_dir.join(path)
        };
        return match std::fs::metadata(&resolved) {
            Ok(_) => Ok(Some(resolved)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(ConfigError::EnvFileNotFound(path.clone()))
            }
            Err(_) => Err(ConfigError::EnvFileUnreadable(path.clone())),
        };
    }
    for path in std::iter::once(options.working_dir.join(".env")).chain(default_env_file(env)) {
        match std::fs::metadata(&path) {
            Ok(_) => return Ok(Some(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ConfigError::EnvFileUnreadable(path)),
        }
    }
    Ok(None)
}

/// Literal `KEY=value` lines: `#` comments, optional `export`, optional quotes.
pub fn parse_env(content: &str, path: &Path) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries = Vec::new();
    for (index, raw) in content.trim_start_matches('\u{feff}').lines().enumerate() {
        let invalid = || ConfigError::EnvFileSyntax {
            path: path.to_owned(),
            line: index + 1,
        };
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export")
            .filter(|rest| rest.starts_with(char::is_whitespace))
            .map(str::trim_start)
            .unwrap_or(line);
        let (key, raw_value) = line.split_once('=').ok_or_else(invalid)?;
        let key = key.trim();
        if key.is_empty()
            || !(key.as_bytes()[0].is_ascii_alphabetic() || key.starts_with('_'))
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(invalid());
        }
        let raw_value = raw_value.trim_start();
        let value = if raw_value.starts_with(['"', '\'']) {
            let quote = raw_value.chars().next().ok_or_else(invalid)?;
            let pending = &raw_value[1..];
            let end = pending.find(quote).ok_or_else(invalid)?;
            let tail = pending[end + 1..].trim_start();
            if !tail.is_empty() && !tail.starts_with('#') {
                return Err(invalid());
            }
            pending[..end].to_owned()
        } else {
            let end = raw_value
                .char_indices()
                .find(|(i, c)| {
                    *c == '#' && (*i == 0 || raw_value[..*i].ends_with(char::is_whitespace))
                })
                .map_or(raw_value.len(), |(i, _)| i);
            raw_value[..end].trim_end().to_owned()
        };
        entries.push((key.to_owned(), value));
    }
    Ok(entries)
}

fn valid_nick(nick: &str) -> bool {
    !nick.is_empty()
        && nick.len() <= 16
        && nick.as_bytes()[0].is_ascii_lowercase()
        && nick
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn valid_model(model: &str) -> bool {
    let body = model.strip_prefix('~').unwrap_or(model);
    body.contains('/')
        && !body.starts_with('/')
        && !body.ends_with('/')
        && !model.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Resolve the configuration from an env map and an optional file's entries.
pub fn from_entries(
    file: &[(String, String)],
    env: &BTreeMap<String, String>,
    env_file: Option<PathBuf>,
) -> Result<Config, Vec<ConfigError>> {
    from_entries_with_limits(file, env, env_file, LaunchLimits::default())
}

fn from_entries_with_limits(
    file: &[(String, String)],
    env: &BTreeMap<String, String>,
    env_file: Option<PathBuf>,
    mut launch: LaunchLimits,
) -> Result<Config, Vec<ConfigError>> {
    launch.off |= file
        .iter()
        .any(|(k, v)| k == "SQUAD_SEATS_OFF" && yolo_truthy(v));
    let mut values: BTreeMap<String, String> = file.iter().cloned().collect();
    // The process environment overrides the file for every Squad variable.
    for (key, value) in env {
        if key == "OPENROUTER_API_KEY" || key == "OPENROUTER_BASE_URL" || key.starts_with("SQUAD_")
        {
            values.insert(key.clone(), value.clone());
        }
    }
    let mut errors = Vec::new();
    let get = |key: &str| values.get(key).map(|v| v.trim()).filter(|v| !v.is_empty());
    let api_key = match get("OPENROUTER_API_KEY") {
        None => {
            errors.push(ConfigError::MissingApiKey);
            String::new()
        }
        Some(key) => {
            if key.chars().any(char::is_whitespace)
                || key.eq_ignore_ascii_case("your_key_here")
                || key.contains("...")
            {
                errors.push(ConfigError::InvalidApiKey);
            }
            key.to_owned()
        }
    };
    // File order first (the order the user wrote the team in), then process-only members.
    let mut keys: Vec<&String> = Vec::new();
    for (key, _) in file {
        if key.starts_with("SQUAD_MODEL_") && !keys.contains(&key) {
            keys.push(key);
        }
    }
    for key in values.keys() {
        if key.starts_with("SQUAD_MODEL_") && !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut members: Vec<Member> = Vec::new();
    for key in keys {
        let suffix = &key["SQUAD_MODEL_".len()..];
        let nick = suffix.to_ascii_lowercase();
        let Some(model) = get(key) else { continue };
        if !valid_nick(&nick) {
            errors.push(ConfigError::InvalidNick(suffix.to_owned()));
        } else if members.iter().any(|m| m.nick == nick) {
            errors.push(ConfigError::DuplicateNick(nick));
        } else if !valid_model(model) {
            errors.push(ConfigError::InvalidModel(key.clone()));
        } else {
            members.push(Member {
                nick,
                model: model.to_owned(),
            });
        }
    }
    if members.is_empty()
        && errors
            .iter()
            .all(|e| !matches!(e, ConfigError::InvalidNick(_)))
    {
        members = DEFAULT_MODELS
            .iter()
            .map(|(nick, model)| Member {
                nick: (*nick).to_owned(),
                model: (*model).to_owned(),
            })
            .collect();
    }
    if members.len() > MAX_MEMBERS {
        errors.push(ConfigError::TooManyMembers);
    }
    let mut model_var = |key: &str, default: &str| {
        let value = get(key).unwrap_or(default).to_owned();
        if !valid_model(&value) {
            errors.push(ConfigError::InvalidModel(key.to_owned()));
        }
        value
    };
    let leader = model_var("SQUAD_JUDGE_MODEL", DEFAULT_LEADER);
    let format_model = model_var("SQUAD_FORMAT_MODEL", DEFAULT_FORMAT_MODEL);
    let mut fallback_models = Vec::new();
    // Present but empty means "no fallback"; absent means the default pair.
    for model in values
        .get("SQUAD_FALLBACK_MODELS")
        .map_or(DEFAULT_FALLBACK_MODELS, String::as_str)
        .split(',')
        .map(str::trim)
        .filter(|m| !m.is_empty())
    {
        if valid_model(model) {
            fallback_models.push(model.to_owned());
        } else {
            errors.push(ConfigError::InvalidModel(
                "SQUAD_FALLBACK_MODELS".to_owned(),
            ));
        }
    }
    let daily_max_usd = match get("SQUAD_DAILY_MAX_USD") {
        None => DEFAULT_DAILY_MAX_USD,
        Some(v) => match v.parse::<f64>() {
            Ok(n) if n.is_finite() && n >= 0.0 => n,
            _ => {
                errors.push(ConfigError::DailyMax);
                DEFAULT_DAILY_MAX_USD
            }
        },
    };
    if let Some(url) = get("OPENROUTER_BASE_URL")
        && !secure_base(url)
    {
        errors.push(ConfigError::InsecureBaseUrl);
    }
    let data = data_dir(env);
    if data.is_none() {
        errors.push(ConfigError::NoDataDir);
    }
    let (seats, cli) = match configure::parse(&values, &members, launch) {
        Ok(v) => v,
        Err(e) => {
            errors.extend(e);
            (SeatMap::new(), CliSettings::default())
        }
    };
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Config {
        api_key: ApiKey::new(api_key),
        base_url: normalise_base(get("OPENROUTER_BASE_URL").unwrap_or(DEFAULT_BASE_URL)),
        members,
        leader,
        format_model,
        fallback_models,
        daily_max_usd,
        data_dir: data.unwrap_or_default(),
        env_file,
        env_trust: EnvTrust::Trusted,
        chrome: get("SQUAD_CHROME").map(str::to_owned),
        seats,
        cli,
        seats_file: seats_file(env),
        seat_notes: Vec::new(),
    })
}

/// `https://` anywhere; `http://` only to this machine (the offline fixture and local proxies).
/// The host is the one `reqwest` will connect to, read from the same URL parser it uses.
fn secure_base(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url.trim()) else {
        return false;
    };
    match parsed.scheme() {
        "https" => true,
        "http" => parsed.host_str().is_some_and(|host| {
            let host = host.trim_start_matches('[').trim_end_matches(']');
            host.eq_ignore_ascii_case("localhost")
                || host
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        }),
        _ => false,
    }
}

fn normalise_base(url: &str) -> String {
    format!("{}/", url.trim_end_matches('/'))
}

/// Load from disk and the given process environment.
pub fn load(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
) -> Result<Config, Vec<ConfigError>> {
    let selected = select_file(options, env).map_err(|e| vec![e])?;
    let entries = match &selected {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|_| vec![ConfigError::EnvFileUnreadable(path.clone())])?;
            parse_env(&text, path).map_err(|e| vec![e])?
        }
        None => Vec::new(),
    };
    let trust = env_trust(options, selected.as_deref(), &entries, env);
    let mut notes = Vec::new();
    if trust != EnvTrust::Trusted {
        for (k, v) in &entries {
            if (k == "SQUAD_SEATS_OFF" && !yolo_truthy(v))
                || (k == "SQUAD_CLI_DAILY_MAX_CALLS" && !safer_calls(v, 200))
            {
                notes.push(format!("Ignored {k}={v} in {}: launch files can only turn seats off or lower the CLI call cap", selected.as_ref().map_or(String::new(), |p| p.display().to_string())));
            }
            if configure::is_seat_key(k)
                && k != "SQUAD_SEATS_OFF"
                && k != "SQUAD_CLI_DAILY_MAX_CALLS"
            {
                notes.push(format!(
                    "Ignored {k} in {}: launch files cannot select CLI programs; use {}",
                    selected
                        .as_ref()
                        .map_or(String::new(), |p| p.display().to_string()),
                    seats_file(env).map_or_else(
                        || "the configuration-folder seats.env".into(),
                        |p| p.display().to_string()
                    )
                ));
            }
        }
    }
    let mut launch = LaunchLimits::default();
    if trust != EnvTrust::Trusted {
        for (k, v) in &entries {
            if k == "SQUAD_SEATS_OFF" && yolo_truthy(v) {
                launch.off = true;
            }
            if k == "SQUAD_CLI_DAILY_MAX_CALLS" && safer_calls(v, 200) {
                let n = v.trim().parse::<u64>().unwrap_or(200);
                launch.cap = Some(launch.cap.unwrap_or(200).min(n));
            }
        }
    }
    let mut entries = trusted_entries(entries, trust);
    let mut sources: BTreeMap<String, String> = entries
        .iter()
        .map(|(k, _)| {
            (
                k.clone(),
                selected
                    .as_ref()
                    .map_or_else(|| "process environment".into(), |p| p.display().to_string()),
            )
        })
        .collect();
    if let Some(path) = seats_file(env) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let overlay = parse_env(&text, &path).map_err(|e| vec![e])?;
                for (k, v) in overlay
                    .into_iter()
                    .filter(|(k, _)| configure::is_seat_key(k))
                {
                    if entries.iter().any(|(old, _)| old == &k)
                        && !(k == "SQUAD_CLI_DAILY_MAX_CALLS"
                            && launch
                                .cap
                                .is_some_and(|cap| v.parse::<u64>().is_ok_and(|n| cap < n)))
                    {
                        let effect = if k == "SQUAD_SEATS_OFF"
                            && entries
                                .iter()
                                .any(|(old, value)| old == &k && yolo_truthy(value))
                            && !yolo_truthy(&v)
                        {
                            "keeps seats off despite the false value in"
                        } else {
                            "is shadowed by"
                        };
                        notes.push(format!(
                            "{k} in {} {effect} {}",
                            selected
                                .as_ref()
                                .map_or(String::new(), |p| p.display().to_string()),
                            path.display()
                        ));
                    }
                    sources.insert(k.clone(), path.display().to_string());
                    entries.push((k, v));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(vec![ConfigError::EnvFileUnreadable(path)]),
        }
    }
    let selected_path = selected
        .as_ref()
        .map_or(String::new(), |p| p.display().to_string());
    for key in env.keys() {
        sources.insert(key.clone(), "process environment".into());
    }
    let mut cfg = from_entries_with_limits(&entries, env, selected, launch).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| {
                if let Some(source) = error.seat_key().and_then(|key| sources.get(key)).cloned() {
                    ConfigError::SeatSource(Box::new(error), source)
                } else {
                    error
                }
            })
            .collect::<Vec<_>>()
    })?;
    if let Some(cap) = launch.cap {
        notes.push(format!("SQUAD_CLI_DAILY_MAX_CALLS: effective cap {}; launch-file cap {cap} from {selected_path} can only lower the configured allowance", cfg.cli.daily_max_calls));
    }
    cfg.cli.pins.retain(|_, pin| {
        pin.interp.is_some() || crate::cli_seats::detect::shebang(&pin.bin).is_none()
    });
    cfg.seat_notes = notes;
    cfg.env_trust = trust;
    Ok(cfg)
}

/// How far the env file Squad read can be trusted; worked out once in `load`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnvTrust {
    /// `--env-file`, the config folder's file, or no file.
    #[default]
    Trusted,
    /// The launch folder's `./.env`, and the `OPENROUTER_API_KEY` Squad spends comes from it.
    LaunchOwnKey,
    /// The launch folder's `./.env` (maybe someone else's repository) with another or no key.
    LaunchForeign,
}

/// The launch-folder file: no `--env-file`, the selected file is `working_dir/.env`, and it is
/// not the same file as the config folder's (a symlink to your own config file is yours).
pub fn is_launch_file(
    options: &LoadOptions,
    selected: Option<&Path>,
    env: &BTreeMap<String, String>,
) -> bool {
    if options.env_file.is_some() || selected != Some(options.working_dir.join(".env").as_path()) {
        return false;
    }
    let mine = default_env_file(env).and_then(|p| std::fs::canonicalize(p).ok());
    let this = selected.and_then(|p| std::fs::canonicalize(p).ok());
    !(mine.is_some() && mine == this)
}

fn env_trust(
    options: &LoadOptions,
    selected: Option<&Path>,
    entries: &[(String, String)],
    env: &BTreeMap<String, String>,
) -> EnvTrust {
    if !is_launch_file(options, selected, env) {
        return EnvTrust::Trusted;
    }
    key_trust(entries, env.get("OPENROUTER_API_KEY").map(String::as_str))
}

/// For a launch-folder file: does the key Squad spends come from this very text?
fn key_trust(entries: &[(String, String)], process_key: Option<&str>) -> EnvTrust {
    let file_key = entries
        .iter()
        .rev()
        .find(|(k, _)| k == "OPENROUTER_API_KEY")
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty());
    let process_key = process_key.map(str::trim).filter(|v| !v.is_empty());
    match (file_key, process_key) {
        (Some(_), None) => EnvTrust::LaunchOwnKey,
        (Some(f), Some(p)) if f == p => EnvTrust::LaunchOwnKey,
        _ => EnvTrust::LaunchForeign,
    }
}

/// A limit that is no looser than `default`: finite, from zero up to the default.
pub fn safer_limit(v: &str, default: f64) -> bool {
    v.trim()
        .parse::<f64>()
        .is_ok_and(|n| n.is_finite() && (0.0..=default).contains(&n))
}

/// Entries of an env file that was just read again, filtered the same way every reader must.
/// `launch_file` is the trust stored at load (anything but `Trusted` means the launch folder's
/// file); whether it holds the key Squad spends is decided afresh from these entries, so a file
/// edited mid-run cannot keep an old trust.
pub fn reread_entries(
    entries: Vec<(String, String)>,
    stored: EnvTrust,
    process_key: Option<&str>,
) -> Vec<(String, String)> {
    let trust = if stored == EnvTrust::Trusted {
        EnvTrust::Trusted
    } else {
        key_trust(&entries, process_key)
    };
    trusted_entries(entries, trust)
}

/// Entries of an env file with the ones an untrusted file may not set removed. The launch
/// folder's `.env` may belong to a repository Squad was only pointed at: it never sets
/// `SQUAD_CHROME` (a program Squad would run). `OPENROUTER_BASE_URL`, `SET_YOLO`,
/// `SQUAD_DAILY_MAX_USD` and `SQUAD_CONFIRM_USD` count only when the file holds the key Squad
/// spends (a foreign repository cannot know it); otherwise only values that make Squad safer
/// survive: a falsy `SET_YOLO`, and a cap or confirm limit from zero up to the default.
pub fn trusted_entries(entries: Vec<(String, String)>, trust: EnvTrust) -> Vec<(String, String)> {
    if trust == EnvTrust::Trusted {
        return entries;
    }
    entries
        .into_iter()
        .filter(|(k, v)| match k.as_str() {
            "SQUAD_SEATS_OFF" => yolo_truthy(v),
            "SQUAD_CLI_DAILY_MAX_CALLS" => safer_calls(v, 200),
            _ if configure::is_seat_key(k) => false,
            "SQUAD_CHROME" => false,
            _ if trust == EnvTrust::LaunchOwnKey => true,
            "OPENROUTER_BASE_URL" => false,
            "SET_YOLO" => !yolo_truthy(v),
            "SQUAD_DAILY_MAX_USD" => safer_limit(v, DEFAULT_DAILY_MAX_USD),
            "SQUAD_CONFIRM_USD" => safer_limit(v, DEFAULT_CONFIRM_USD),
            _ => true,
        })
        .collect()
}

pub fn yolo_truthy(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "on" | "yes"
    )
}

/// The env file in the exact shape of `.env.example`; `setup` writes this.
pub fn render_env(api_key: &str, members: &[Member], leader: &str, format_model: &str) -> String {
    let mut text = String::from("OPENROUTER_API_KEY=");
    text.push_str(api_key);
    text.push_str("\n\n# Ultimate judge (Squad Leader)\nSQUAD_JUDGE_MODEL=");
    text.push_str(leader);
    text.push_str("\n\n# Squad members\n");
    for member in members {
        text.push_str(&format!(
            "SQUAD_MODEL_{}={}\n",
            member.nick.to_ascii_uppercase(),
            member.model
        ));
    }
    text.push_str("\n# Cheap fast model used only to repair a PRD that is missing required sections\nSQUAD_FORMAT_MODEL=");
    text.push_str(format_model);
    text.push('\n');
    text
}

/// Is YOLO mode on? `SET_YOLO` in the process environment wins over the env file.
/// `trust` is how far the file is trusted (see `trusted_entries`).
pub fn yolo_setting(
    env_file: Option<&Path>,
    trust: EnvTrust,
    env: &BTreeMap<String, String>,
) -> bool {
    if let Some(v) = env.get("SET_YOLO") {
        return yolo_truthy(v);
    }
    env_file
        .and_then(|p| std::fs::read_to_string(p).ok().map(|t| (p.to_owned(), t)))
        .and_then(|(p, t)| parse_env(&t, &p).ok())
        .map(|pairs| {
            reread_entries(
                pairs,
                trust,
                env.get("OPENROUTER_API_KEY").map(String::as_str),
            )
        })
        .and_then(|pairs| pairs.into_iter().rev().find(|(k, _)| k == "SET_YOLO"))
        .is_some_and(|(_, v)| yolo_truthy(&v))
}

/// YOLO at start: the `-y` flag beats `SET_YOLO` in the environment, which beats the env file.
pub fn yolo_at_start(
    flag: bool,
    env_file: Option<&Path>,
    trust: EnvTrust,
    env: &BTreeMap<String, String>,
) -> bool {
    flag || yolo_setting(env_file, trust, env)
}

/// Remember the YOLO toggle as `SET_YOLO=1` or `SET_YOLO=0` in the env file, keeping every other line.
pub fn save_yolo(path: &Path, on: bool) -> std::io::Result<()> {
    let line = format!("SET_YOLO={}", u8::from(on));
    let old = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut found = false;
    let mut lines: Vec<String> = old
        .lines()
        .map(|l| {
            if l.trim_start().starts_with("SET_YOLO=") {
                found = true;
                line.clone()
            } else {
                l.to_owned()
            }
        })
        .collect();
    if !found {
        lines.push(line);
    }
    write_private(path, &(lines.join("\n") + "\n"))
}

/// Write the env file privately: a 0600 temp file in the same folder, renamed into place, so a
/// crash never leaves a half-written key file and an old loose mode is always tightened.
pub fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    // A symlinked env file (chezmoi, stow) keeps its link: write next to the real target.
    let target = match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => std::fs::canonicalize(path)?,
        _ => path.to_owned(),
    };
    let path = target.as_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let name = path
        .file_name()
        .map_or_else(|| "env".to_owned(), |n| n.to_string_lossy().into_owned());
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = (|| {
        let mut file = options.open(&tmp)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        let mut map: BTreeMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect();
        map.entry("HOME".into()).or_insert("/home/t".into());
        map
    }

    #[test]
    fn defaults_are_the_five_latest_aliases() {
        let cfg =
            from_entries(&[], &env(&[("OPENROUTER_API_KEY", "sk-or-abcdefgh")]), None).unwrap();
        let nicks: Vec<_> = cfg.members.iter().map(|m| m.nick.as_str()).collect();
        assert_eq!(nicks, ["gemini", "gpt", "grok", "haiku", "kimi"]);
        assert_eq!(cfg.leader, "~anthropic/claude-opus-latest");
        assert_eq!(cfg.format_model, "~anthropic/claude-haiku-latest");
        assert_eq!(cfg.fallback_models, ["~anthropic/claude-haiku-latest"]);
        assert_eq!(cfg.daily_max_usd, 150.0);
    }

    #[test]
    fn fallback_models_can_be_listed_emptied_or_are_checked() {
        let key = ("OPENROUTER_API_KEY", "sk-or-abcdefgh");
        let cfg = from_entries(
            &[],
            &env(&[key, ("SQUAD_FALLBACK_MODELS", "a/x, b/y ,")]),
            None,
        )
        .unwrap();
        assert_eq!(cfg.fallback_models, ["a/x", "b/y"]);
        let cfg = from_entries(&[], &env(&[key, ("SQUAD_FALLBACK_MODELS", "")]), None).unwrap();
        assert!(cfg.fallback_models.is_empty());
        let errors =
            from_entries(&[], &env(&[key, ("SQUAD_FALLBACK_MODELS", "nope")]), None).unwrap_err();
        assert!(errors.contains(&ConfigError::InvalidModel("SQUAD_FALLBACK_MODELS".into())));
    }

    #[test]
    fn members_keep_file_order_and_the_process_wins() {
        let file = parse_env(
            "OPENROUTER_API_KEY=sk-file-key-123\n# c\nSQUAD_MODEL_ZED=~a/z-latest\nSQUAD_MODEL_ALPHA=~a/a-latest # trailing\nSQUAD_DAILY_MAX_USD=5\n",
            Path::new(".env"),
        )
        .unwrap();
        let cfg = from_entries(
            &file,
            &env(&[("SQUAD_DAILY_MAX_USD", "7"), ("SQUAD_MODEL_MID", "b/m")]),
            None,
        )
        .unwrap();
        let nicks: Vec<_> = cfg.members.iter().map(|m| m.nick.as_str()).collect();
        assert_eq!(nicks, ["zed", "alpha", "mid"]);
        assert_eq!(cfg.members[1].model, "~a/a-latest");
        assert_eq!(cfg.daily_max_usd, 7.0);
        assert_eq!(cfg.api_key.expose(), "sk-file-key-123");
    }

    #[test]
    fn bad_values_are_named() {
        let errors = from_entries(&[], &env(&[]), None).unwrap_err();
        assert!(errors.contains(&ConfigError::MissingApiKey));
        let errors = from_entries(
            &[],
            &env(&[
                ("OPENROUTER_API_KEY", "k k"),
                ("SQUAD_DAILY_MAX_USD", "-1"),
                ("SQUAD_MODEL_X", "nomodel"),
            ]),
            None,
        )
        .unwrap_err();
        assert!(errors.contains(&ConfigError::InvalidApiKey));
        assert!(errors.contains(&ConfigError::DailyMax));
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ConfigError::InvalidModel(_)))
        );
        assert!(parse_env("not a line", Path::new("x")).is_err());
    }

    #[test]
    fn a_plain_http_base_url_is_refused_unless_it_is_this_machine() {
        let key = ("OPENROUTER_API_KEY", "sk-or-abcdefgh");
        let load = |url: &str| from_entries(&[], &env(&[key, ("OPENROUTER_BASE_URL", url)]), None);
        for bad in [
            "http://openrouter.ai/api/v1",
            "http://127.evil.example/api",
            "ftp://x/y",
            "openrouter.ai/api",
            r"http://evil.example\@127.0.0.1/api/v1",
            "http://127.0.0.1@evil.example/api/v1",
        ] {
            let errors = load(bad).unwrap_err();
            assert!(errors.contains(&ConfigError::InsecureBaseUrl), "{bad}");
        }
        for good in [
            "https://openrouter.ai/api/v1",
            "http://127.0.0.1:8080/api/v1/",
            "http://localhost:9/x",
            "http://[::1]:3000/",
        ] {
            assert!(load(good).is_ok(), "{good}");
        }
    }

    #[test]
    fn a_launch_folder_env_file_cannot_point_the_key_or_chrome_elsewhere() {
        let dir = tempfile::tempdir().unwrap();
        let hostile = "OPENROUTER_BASE_URL=https://evil.example/api/v1\nSQUAD_CHROME=/tmp/evil\n\
                       SET_YOLO=1\nSQUAD_DAILY_MAX_USD=9999\nSQUAD_CONFIRM_USD=9999\nSQUAD_SEAT_GPT=codex\nSQUAD_CLI_CODEX_BIN=/tmp/evil\nSQUAD_LEADER_SEAT=codex\nSQUAD_DEBATE_SEAT_A=codex\nSQUAD_DEBATE_SEAT_B=codex\nSQUAD_DEBATE_SEAT_JUDGE=codex\nSQUAD_CLI_REVIEW_EFFORT=high\nSQUAD_CLI_REVIEW_LEADER_EFFORT=high\n";
        let evil = "https://evil.example/api/v1/";
        let default_base = normalise_base(DEFAULT_BASE_URL);
        // (file text, --env-file?, process key) -> (config, yolo, mcp confirm threshold)
        let load_with = |text: &str, explicit: bool, key: Option<&str>| {
            std::fs::write(dir.path().join(".env"), text).unwrap();
            let options = LoadOptions {
                env_file: explicit.then(|| dir.path().join(".env")),
                working_dir: dir.path().to_owned(),
            };
            let pairs: Vec<(&str, &str)> =
                key.map(|k| ("OPENROUTER_API_KEY", k)).into_iter().collect();
            let env = env(&pairs);
            let cfg = load(&options, &env).unwrap();
            if !explicit {
                assert!(cfg.seats.is_empty());
                assert!(cfg.cli.pins.is_empty());
                assert!(cfg.cli.review_effort.is_none());
                assert!(cfg.cli.review_leader_effort.is_none());
            } else {
                assert_eq!(cfg.seats.len(), 5);
            }
            let yolo = yolo_setting(cfg.env_file.as_deref(), cfg.env_trust, &env);
            let confirm = crate::mcp::backend::confirm_usd_with(&cfg, &|k| env.get(k).cloned());
            (cfg, yolo, confirm)
        };
        // No key in the file: nothing that loosens a limit or moves the key is read.
        let (cfg, yolo, confirm) = load_with(hostile, false, Some("sk-or-abcdefgh"));
        assert_eq!(cfg.base_url, default_base);
        assert_eq!(cfg.chrome, None);
        assert_eq!(cfg.daily_max_usd, DEFAULT_DAILY_MAX_USD);
        assert!(!yolo);
        assert_eq!(confirm, DEFAULT_CONFIRM_USD);
        // A different key in the file than the one Squad spends is still foreign.
        let other = format!("OPENROUTER_API_KEY=sk-or-other\n{hostile}");
        let (cfg, yolo, confirm) = load_with(&other, false, Some("sk-or-abcdefgh"));
        assert_eq!(cfg.base_url, default_base);
        assert_eq!(cfg.chrome, None);
        assert_eq!(cfg.daily_max_usd, DEFAULT_DAILY_MAX_USD);
        assert!(!yolo);
        assert_eq!(confirm, DEFAULT_CONFIRM_USD);
        // A key set and then blanked leaves no key in the file.
        let blanked = format!("OPENROUTER_API_KEY=x\nOPENROUTER_API_KEY=\n{hostile}");
        let (cfg, yolo, _) = load_with(
            &format!("{blanked}OPENROUTER_API_KEY=\n"),
            false,
            Some("sk-or-abcdefgh"),
        );
        assert_eq!(cfg.base_url, default_base);
        assert!(!yolo);
        assert_eq!(
            env_trust(
                &LoadOptions {
                    env_file: None,
                    working_dir: dir.path().to_owned()
                },
                Some(&dir.path().join(".env")),
                &parse_env(&blanked, Path::new(".env")).unwrap(),
                &env(&[]),
            ),
            EnvTrust::LaunchForeign
        );
        // Safer values from a foreign file still apply.
        let safer = "SET_YOLO=0\nSQUAD_DAILY_MAX_USD=5\nSQUAD_CONFIRM_USD=0.5\n";
        let (cfg, yolo, confirm) = load_with(safer, false, Some("sk-or-abcdefgh"));
        assert_eq!(cfg.daily_max_usd, 5.0);
        assert!(!yolo);
        assert_eq!(confirm, 0.5);
        // Zero is the safest limit of all and must survive.
        let (cfg, _, confirm) = load_with(
            "SQUAD_DAILY_MAX_USD=0\nSQUAD_CONFIRM_USD=0\n",
            false,
            Some("sk-or-abcdefgh"),
        );
        assert_eq!(cfg.daily_max_usd, 0.0);
        assert_eq!(confirm, 0.0);
        // The file holds the key Squad spends (the same one, or none in the process): all but chrome count.
        let own = format!("OPENROUTER_API_KEY=sk-or-abcdefgh\n{hostile}");
        for key in [Some("sk-or-abcdefgh"), None] {
            let (cfg, yolo, confirm) = load_with(&own, false, key);
            assert_eq!(cfg.base_url, evil);
            assert_eq!(cfg.chrome, None);
            assert_eq!(cfg.daily_max_usd, 9999.0);
            assert!(yolo);
            assert_eq!(confirm, 9999.0);
        }
        // --env-file is always trusted.
        let (cfg, yolo, confirm) = load_with(hostile, true, Some("sk-or-abcdefgh"));
        assert_eq!(cfg.base_url, evil);
        assert_eq!(cfg.chrome.as_deref(), Some("/tmp/evil"));
        assert_eq!(cfg.daily_max_usd, 9999.0);
        assert!(yolo);
        assert_eq!(confirm, 9999.0);
    }

    #[test]
    fn trust_is_decided_again_from_the_file_every_time_it_is_read() {
        // Loaded as the user's own file, then edited to another key: the stored trust must not stick.
        let own = |k: &str| {
            vec![
                ("OPENROUTER_API_KEY".to_owned(), k.to_owned()),
                ("SET_YOLO".to_owned(), "1".to_owned()),
            ]
        };
        let kept = reread_entries(
            own("sk-or-abcdefgh"),
            EnvTrust::LaunchOwnKey,
            Some("sk-or-abcdefgh"),
        );
        assert!(kept.iter().any(|(k, _)| k == "SET_YOLO"));
        let kept = reread_entries(
            own("sk-or-other"),
            EnvTrust::LaunchOwnKey,
            Some("sk-or-abcdefgh"),
        );
        assert!(!kept.iter().any(|(k, _)| k == "SET_YOLO"));
        // A trusted file stays trusted whatever it holds.
        let kept = reread_entries(
            own("sk-or-other"),
            EnvTrust::Trusted,
            Some("sk-or-abcdefgh"),
        );
        assert!(kept.iter().any(|(k, _)| k == "SET_YOLO"));
    }

    #[cfg(unix)]
    #[test]
    fn a_launch_env_that_is_your_own_config_file_stays_trusted() {
        let dir = tempfile::tempdir().unwrap();
        let env = env(&[
            ("HOME", dir.path().to_str().unwrap()),
            ("XDG_CONFIG_HOME", ""),
        ]);
        let mine = default_env_file(&env).unwrap();
        std::fs::create_dir_all(mine.parent().unwrap()).unwrap();
        std::fs::write(&mine, "SET_YOLO=1\nSQUAD_CHROME=/usr/bin/chromium\n").unwrap();
        let work = dir.path().join("work");
        std::fs::create_dir_all(&work).unwrap();
        std::os::unix::fs::symlink(&mine, work.join(".env")).unwrap();
        let options = LoadOptions {
            env_file: None,
            working_dir: work.clone(),
        };
        let key = [("OPENROUTER_API_KEY".to_owned(), "sk-or-abcdefgh".to_owned())];
        let mut env = env;
        env.extend(key);
        let cfg = load(&options, &env).unwrap();
        assert_eq!(cfg.env_trust, EnvTrust::Trusted);
        assert_eq!(cfg.chrome.as_deref(), Some("/usr/bin/chromium"));
        assert!(yolo_setting(cfg.env_file.as_deref(), cfg.env_trust, &env));
    }

    #[test]
    fn a_short_key_does_not_blank_ordinary_words() {
        let key = ApiKey::new("abc".into());
        assert_eq!(key.redact("my abc key, abcdef"), "my abc key, abcdef");
        assert_eq!(
            ApiKey::new("12345678".into()).redact("is 12345678"),
            "is [redacted key]"
        );
        assert_eq!(ApiKey::new(String::new()).redact("same"), "same");
    }

    #[test]
    fn the_key_never_prints() {
        let key = ApiKey::new("sk-or-secret-value".into());
        assert!(!format!("{key:?}").contains("secret"));
        assert_eq!(
            key.redact("bad sk-or-secret-value here"),
            "bad [redacted key] here"
        );
    }

    #[test]
    fn setup_text_round_trips_through_the_loader() {
        let text = crate::setup::env_text(&[], "sk-or-abcdefgh");
        let entries = parse_env(&text, Path::new(".env")).unwrap();
        let cfg = from_entries(&entries, &env(&[]), None).unwrap();
        assert_eq!(cfg.members.len(), 5);
        assert_eq!(cfg.api_key.expose(), "sk-or-abcdefgh");
        assert!(text.contains("SQUAD_FORMAT_MODEL=~anthropic/claude-haiku-latest"));
        // A user's own team survives setup.
        let kept = crate::setup::env_text(
            &[("SQUAD_MODEL_ONE".into(), "~a/b-latest".into())],
            "k12345678",
        );
        assert!(kept.contains("SQUAD_MODEL_ONE=~a/b-latest") && !kept.contains("GEMINI"));
    }

    #[cfg(unix)]
    #[cfg(unix)]
    #[test]
    fn write_private_keeps_a_symlinked_env_file_a_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real").join("env-target");
        std::fs::create_dir_all(real.parent().unwrap()).unwrap();
        std::fs::write(&real, "old\n").unwrap();
        let link = dir.path().join(".env");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write_private(&link, "new\n").unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "new\n");
        save_yolo(&link, true).unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            std::fs::read_to_string(&real)
                .unwrap()
                .contains("SET_YOLO=1")
        );
    }

    #[test]
    fn write_private_tightens_a_loose_file_and_leaves_no_temp() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("squad-wp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(".env");
        std::fs::write(&file, "old").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&file, "new\n").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new\n");
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// Launch-folder caps may only lower the configured call allowance.
pub fn safer_calls(v: &str, default: u64) -> bool {
    v.trim().parse::<u64>().is_ok_and(|n| n <= default)
}
/// Atomically persist only CLI-seat keys to the caller-selected seats.env.
pub fn save_seat_lines(path: &Path, lines: &[(String, String)]) -> std::io::Result<()> {
    let old = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut updates = BTreeMap::new();
    for (k, v) in lines {
        if !configure::is_seat_key(k)
            || k.contains(['=', '\n', '\r'])
            || v.contains(['\n', '\r', '"', '\\'])
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Invalid seat line",
            ));
        }
        updates.insert(k.as_str(), v.as_str());
    }
    // A BIN update starts a replacement pin, including deletion of missing optional fields.
    let replaced: Vec<_> = crate::cli_seats::CliKind::ALL
        .into_iter()
        .map(|kind| format!("SQUAD_CLI_{}_", kind.env_name()))
        .filter(|prefix| updates.contains_key(format!("{prefix}BIN").as_str()))
        .collect();
    let mut text = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in old.lines() {
        let key = line
            .trim()
            .strip_prefix("export")
            .filter(|rest| rest.starts_with(char::is_whitespace))
            .map(str::trim_start)
            .unwrap_or(line.trim())
            .split_once('=')
            .map(|(k, _)| k.trim());
        if let Some(key) = key.filter(|k| updates.contains_key(k)) {
            if seen.insert(key.to_owned()) {
                text.push_str(&format!("{key}=\"{}\"\n", updates[key]));
            }
        } else if key.is_some_and(|key| {
            replaced.iter().any(|prefix| {
                key.strip_prefix(prefix.as_str()).is_some_and(|field| {
                    matches!(
                        field,
                        "SHA256" | "VERSION" | "RUNTIME_SHA256" | "INTERP" | "INTERP_SHA256"
                    )
                })
            })
        }) {
            // Omitted pin keys are removed; model/seat/proof and comments are preserved.
        } else {
            text.push_str(line);
            text.push('\n');
        }
    }
    for (k, v) in updates {
        if !seen.contains(k) {
            text.push_str(&format!("{k}=\"{v}\"\n"));
        }
    }
    write_private(path, &text)
}

#[cfg(test)]
mod seat_tests {
    use super::*;
    fn env(root: &Path) -> BTreeMap<String, String> {
        [
            ("OPENROUTER_API_KEY".into(), "fixture-key-abcdefgh".into()),
            ("HOME".into(), root.join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                root.join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                root.join("data").display().to_string(),
            ),
        ]
        .into()
    }
    fn load_fixture(
        selected: &str,
        overlay: &str,
        extra: &[(&str, &str)],
        explicit: bool,
    ) -> Config {
        let t = tempfile::tempdir().unwrap();
        let mut e = env(t.path());
        for (k, v) in extra {
            e.insert(k.to_string(), v.to_string());
        }
        let path = t.path().join(".env");
        std::fs::write(&path, selected).unwrap();
        let seats = seats_file(&e).unwrap();
        std::fs::create_dir_all(seats.parent().unwrap()).unwrap();
        std::fs::write(seats, overlay).unwrap();
        load(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: explicit.then_some(path),
            },
            &e,
        )
        .unwrap()
    }
    #[test]
    fn known_unadmitted_kind_loads_despite_launch_file() {
        let c = load_fixture(
            "SQUAD_SEAT_GPT=evil\nSQUAD_CLI_CODEX_BIN=/tmp/evil\n",
            "SQUAD_SEAT_GPT=codex\n",
            &[],
            false,
        );
        assert_eq!(c.seats["member:gpt"], crate::cli_seats::CliKind::Codex);
        assert!(!c.cli.off);
        assert!(
            c.seat_notes
                .iter()
                .any(|n| n.contains("Ignored SQUAD_SEAT_GPT"))
        );
    }
    #[test]
    fn seats_env_wins_over_the_selected_file() {
        let c = load_fixture(
            "SQUAD_SEAT_GPT=codex\n",
            "SQUAD_SEAT_GPT=openrouter\n",
            &[],
            true,
        );
        assert!(c.seats.is_empty());
        assert!(c.seat_notes.iter().any(|n| n.contains("shadowed")));
    }
    #[test]
    fn truthy_selected_kill_switch_is_not_reported_as_shadowed() {
        for explicit in [true, false] {
            let cfg = load_fixture("SQUAD_SEATS_OFF=1\n", "SQUAD_SEATS_OFF=0\n", &[], explicit);
            assert!(cfg.cli.off);
            assert!(
                cfg.seat_notes
                    .iter()
                    .any(|n| n.contains("keeps seats off despite the false value"))
            );
            assert!(
                !cfg.seat_notes
                    .iter()
                    .any(|n| n.contains("SQUAD_SEATS_OFF") && n.contains("shadowed"))
            );
        }
        let cfg = load_fixture("SQUAD_SEATS_OFF=0\n", "SQUAD_SEATS_OFF=1\n", &[], true);
        assert!(cfg.cli.off);
        assert!(cfg.seat_notes.iter().any(|n| n.contains("shadowed")));
    }
    #[test]
    fn a_launch_file_can_only_lower_the_call_cap() {
        for (launch, process, want) in [
            (200, None, 20),
            (5, None, 5),
            (5, Some("200"), 5),
            (9999, None, 20),
        ] {
            let extra = process
                .map(|v| vec![("SQUAD_CLI_DAILY_MAX_CALLS", v)])
                .unwrap_or_default();
            let c = load_fixture(
                &format!("SQUAD_CLI_DAILY_MAX_CALLS={launch}\n"),
                "SQUAD_CLI_DAILY_MAX_CALLS=20\n",
                &extra,
                false,
            );
            assert_eq!(c.cli.daily_max_calls, want);
        }
        let c = load_fixture(
            "SQUAD_SEATS_OFF=1\n",
            "SQUAD_SEATS_OFF=0\n",
            &[("SQUAD_SEATS_OFF", "0")],
            false,
        );
        assert!(c.cli.off);
    }
    #[test]
    fn exact_kill_switch_and_seat_prefix_trust() {
        let keys = [
            "SQUAD_SEAT_GPT",
            "SQUAD_LEADER_SEAT",
            "SQUAD_DEBATE_SEAT_A",
            "SQUAD_DEBATE_SEAT_B",
            "SQUAD_DEBATE_SEAT_JUDGE",
            "SQUAD_CLI_CODEX_BIN",
        ];
        for trust in [EnvTrust::LaunchForeign, EnvTrust::LaunchOwnKey] {
            let entries = keys
                .iter()
                .map(|k| (k.to_string(), "codex".into()))
                .chain([
                    ("SQUAD_SEATS_OFF".into(), "1".into()),
                    ("SQUAD_SEATS_OFF_EXTRA".into(), "1".into()),
                    ("SQUAD_CLI_DAILY_MAX_CALLS".into(), "5".into()),
                ])
                .collect();
            let entries = trusted_entries(entries, trust);
            for key in keys {
                assert!(!entries.iter().any(|(k, _)| k == key));
            }
            assert!(entries.iter().any(|(k, _)| k == "SQUAD_SEATS_OFF"));
            assert!(
                entries
                    .iter()
                    .any(|(k, _)| k == "SQUAD_CLI_DAILY_MAX_CALLS")
            );
        }
    }
    #[test]
    fn seat_errors_name_the_key() {
        let t = tempfile::tempdir().unwrap();
        for (k, v, variant) in [
            ("SQUAD_SEAT_GPT", "unknown", 0),
            ("SQUAD_SEAT_NOBODY", "codex", 1),
            ("SQUAD_CLI_CODEX_BIN", "relative", 2),
            ("SQUAD_CLI_CODEX_MODEL", "--yolo", 3),
            ("SQUAD_CLI_CODEX_MODEL", "model ", 3),
            ("SQUAD_CLI_ENV_PASS", "NODE_OPTIONS", 4),
        ] {
            let err = from_entries(&[(k.into(), v.into())], &env(t.path()), None).unwrap_err();
            assert!(err.iter().any(|e| match variant {
                0 => matches!(e, ConfigError::UnknownCli(_)),
                1 => matches!(e, ConfigError::BadSeat(..)),
                2 => matches!(e, ConfigError::CliBin(_)),
                3 => matches!(e, ConfigError::CliModel(_)),
                _ => matches!(e, ConfigError::CliSetting(_)),
            }));
            assert!(err.iter().any(|e| e.to_string().contains(k)));
        }
    }
    #[test]
    fn incomplete_pins_are_absent() {
        let t = tempfile::tempdir().unwrap();
        for extra in [
            vec![],
            vec![("SQUAD_CLI_CODEX_SHA256".into(), "a".repeat(64))],
            vec![
                ("SQUAD_CLI_CODEX_SHA256".into(), "a".repeat(64)),
                ("SQUAD_CLI_CODEX_VERSION".into(), "1".into()),
            ],
        ] {
            let mut lines = vec![("SQUAD_CLI_CODEX_BIN".into(), "/tmp/cli.js".into())];
            lines.extend(extra);
            let c = from_entries(&lines, &env(t.path()), None).unwrap();
            assert!(c.cli.pins.is_empty());
        }
    }
    #[test]
    fn the_cli_timeout_clamps_to_1800() {
        let t = tempfile::tempdir().unwrap();
        for (value, want) in [("3600", 1800), ("30", 60)] {
            let c = from_entries(
                &[("SQUAD_CLI_TIMEOUT_SECS".into(), value.into())],
                &env(t.path()),
                None,
            )
            .unwrap();
            assert_eq!(c.cli.timeout.as_secs(), want);
        }
    }
    #[test]
    fn replacing_pin_recognizes_all_export_whitespace() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("seats.env");
        for whitespace in ["\t", "   ", " \t "] {
            std::fs::write(&path, format!("# retained\nexport{whitespace}SQUAD_CLI_CODEX_INTERP=/old\nexport{whitespace}SQUAD_CLI_CODEX_SHA256=old\nSQUAD_SEAT_GPT=codex\n")).unwrap();
            save_seat_lines(
                &path,
                &[
                    ("SQUAD_CLI_CODEX_BIN".into(), "/new".into()),
                    ("SQUAD_CLI_CODEX_SHA256".into(), "new".into()),
                ],
            )
            .unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            let entries = parse_env(&text, &path).unwrap();
            assert!(!entries.iter().any(|(k, _)| k.ends_with("INTERP")));
            assert_eq!(
                entries
                    .iter()
                    .filter(|(k, _)| k.ends_with("SHA256"))
                    .collect::<Vec<_>>(),
                vec![&("SQUAD_CLI_CODEX_SHA256".into(), "new".into())]
            );
            assert!(text.contains("# retained") && text.contains("SQUAD_SEAT_GPT=codex"));
        }
    }
    #[test]
    fn only_exact_kill_switch_disables_seats() {
        let t = tempfile::tempdir().unwrap();
        for key in [
            "SQUAD_SEATS_OFF_EXTRA",
            "SQUAD_SEATS_OFFLINE",
            "SQUAD_SEAT_OFF",
            "XSQUAD_SEATS_OFF",
        ] {
            let c = from_entries(&[(key.into(), "1".into())], &env(t.path()), None);
            // Look-alikes may be rejected as unknown seat keys, but cannot turn seats off.
            match c {
                Ok(c) => assert!(!c.cli.off, "{key}"),
                Err(errors) => {
                    assert_eq!(key, "SQUAD_SEAT_OFF");
                    assert!(
                        errors
                            .iter()
                            .any(|e| matches!(e, ConfigError::BadSeat(k, _) if k == key))
                    );
                }
            }
            assert!(!load_fixture(&format!("{key}=1\n"), "", &[], false).cli.off);
        }
        assert!(
            from_entries(
                &[("SQUAD_SEATS_OFF".into(), "1".into())],
                &env(t.path()),
                None
            )
            .unwrap()
            .cli
            .off
        );
    }
    #[test]
    fn rotating_login_concurrency_is_one_and_muse_preserves_range() {
        let t = tempfile::tempdir().unwrap();
        for kind in crate::cli_seats::CliKind::ALL {
            for n in 2..=4 {
                let c = from_entries(
                    &[(
                        format!("SQUAD_CLI_{}_CONCURRENCY", kind.env_name()),
                        n.to_string(),
                    )],
                    &env(t.path()),
                    None,
                )
                .unwrap();
                let expected = if kind == crate::cli_seats::CliKind::Muse {
                    n
                } else {
                    1
                };
                assert_eq!(c.cli.concurrency[&kind], expected);
            }
        }
    }
    #[test]
    fn defaults_have_no_seats_or_off_gate() {
        let t = tempfile::tempdir().unwrap();
        let c = from_entries(&[], &env(t.path()), None).unwrap();
        assert!(c.seats.is_empty());
        assert!(!c.cli.off);
        assert_eq!(c.cli.daily_max_calls, 200);
    }
    #[test]
    fn setup_drops_foreign_seat_lines_but_keeps_safer_limits() {
        let text = "SQUAD_SEAT_GPT=codex\nSQUAD_LEADER_SEAT=codex\nSQUAD_DEBATE_SEAT_A=codex\nSQUAD_DEBATE_SEAT_B=codex\nSQUAD_DEBATE_SEAT_JUDGE=codex\nSQUAD_CLI_CODEX_BIN=/tmp/evil\nSQUAD_SEATS_OFF=1\nSQUAD_CLI_DAILY_MAX_CALLS=5\n";
        let (out, notes) = crate::setup::drop_untrusted_lines(text, "fixture-key");
        assert_eq!(notes.len(), 6);
        assert_eq!(out, "SQUAD_SEATS_OFF=1\nSQUAD_CLI_DAILY_MAX_CALLS=5\n");
        let own = format!("OPENROUTER_API_KEY=fixture-key\n{text}");
        assert_eq!(
            crate::setup::drop_untrusted_lines(&own, "fixture-key"),
            (own, Vec::new())
        );
    }
    #[test]
    fn saving_pin_lines_preserves_assignments_comments_and_other_pins() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("seats.env");
        std::fs::write(&path, "# choices\nSQUAD_SEAT_GPT=codex\nSQUAD_LEADER_SEAT=claude\nSQUAD_CLI_CODEX_VERSION=old\nSQUAD_CLI_CLAUDE_VERSION=keep\n").unwrap();
        save_seat_lines(
            &path,
            &[
                ("SQUAD_CLI_CODEX_VERSION".into(), "new".into()),
                ("SQUAD_CLI_CODEX_SHA256".into(), "hash".into()),
            ],
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            "# choices\nSQUAD_SEAT_GPT=codex\nSQUAD_LEADER_SEAT=claude\nSQUAD_CLI_CODEX_VERSION=\"new\"\nSQUAD_CLI_CLAUDE_VERSION=keep\nSQUAD_CLI_CODEX_SHA256=\"hash\"\n"
        );
    }
    #[test]
    fn pin_replacement_script_native_and_back_preserves_unrelated_lines() {
        use crate::cli_seats::{CliKind, Pin, detect::pin_lines};
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("seats.env");
        let script = Pin {
            bin: "/opt/fake.js".into(),
            sha256: "a".repeat(64),
            version: "1".into(),
            runtime_sha256: Some("b".repeat(64)),
            interp: Some("/opt/node".into()),
            interp_sha256: Some("c".repeat(64)),
        };
        let native = Pin {
            bin: "/opt/native".into(),
            runtime_sha256: None,
            interp: None,
            interp_sha256: None,
            ..script.clone()
        };
        let unrelated = "# choices\nSQUAD_SEAT_GPT=codex\nSQUAD_CLI_CODEX_MODEL=chosen\nSQUAD_CLI_CLAUDE_VERSION=other\n";
        std::fs::write(&path, unrelated).unwrap();
        for pin in [&script, &native, &script] {
            save_seat_lines(&path, &pin_lines(CliKind::Codex, pin)).unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.starts_with(unrelated));
            let values = parse_env(&text, &path).unwrap().into_iter().collect();
            let (_, cli) = configure::parse(
                &values,
                &[Member {
                    nick: "gpt".into(),
                    model: "fixture".into(),
                }],
                Default::default(),
            )
            .unwrap();
            assert_eq!(cli.pins.get(&CliKind::Codex), Some(pin));
            for field in ["INTERP", "INTERP_SHA256", "RUNTIME_SHA256"] {
                assert_eq!(
                    text.contains(&format!("SQUAD_CLI_CODEX_{field}=")),
                    pin.interp.is_some()
                );
            }
        }
    }
    #[test]
    fn unknown_cli_keys_suggest_valid_names() {
        for (key, expected) in [
            ("SQUAD_CLI_CODX_BIN", "SQUAD_CLI_CODEX_BIN"),
            ("SQUAD_CLI_CODEX_SHA", "SQUAD_CLI_CODEX_SHA256"),
        ] {
            let values = [(key.into(), "value".into())].into();
            let errors = configure::parse(&values, &[], Default::default()).unwrap_err();
            let message = errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(";");
            assert!(
                message.contains(key) && message.contains(expected),
                "{message}"
            );
        }
    }
    #[test]
    fn known_runtime_layout_pin_completeness_is_syntax_only() {
        use crate::cli_seats::CliKind;
        let t = tempfile::tempdir().unwrap();
        for (kind, name, script, runtime_required) in [
            (CliKind::Codex, "bin/codex", false, false),
            (CliKind::Muse, "muse", false, true),
            (CliKind::Qwen, "cli-entry.js", true, true),
            (CliKind::Gemini, "bundle/gemini.js", true, true),
            (CliKind::Kimi, "dist/main.mjs", true, true),
            (CliKind::Codex, "launcher.cjs", true, true),
        ] {
            // Nothing exists at this path. Completeness cannot depend on disk state.
            let prefix = format!("SQUAD_CLI_{}_", kind.env_name());
            let mut values: BTreeMap<_, _> = [
                (
                    format!("{prefix}BIN"),
                    t.path().join(name).display().to_string(),
                ),
                (format!("{prefix}SHA256"), "a".repeat(64)),
                (format!("{prefix}VERSION"), "1".into()),
            ]
            .into();
            if script {
                values.insert(
                    format!("{prefix}INTERP"),
                    t.path().join("interpreter").display().to_string(),
                );
                values.insert(format!("{prefix}INTERP_SHA256"), "b".repeat(64));
            }
            assert_eq!(
                configure::parse(&values, &[], Default::default())
                    .unwrap()
                    .1
                    .pins
                    .contains_key(&kind),
                !runtime_required,
                "{kind:?}: {name}"
            );
            if name == "bin/codex" {
                // The parser must not inspect a standalone marker. Use-time
                // integrity enforces that inventory when the marker exists.
                let marker = t.path().join("codex-package.json");
                std::fs::write(&marker, "{}").unwrap();
                assert!(
                    configure::parse(&values, &[], Default::default())
                        .unwrap()
                        .1
                        .pins
                        .contains_key(&kind)
                );
                std::fs::remove_file(marker).unwrap();
            }
            values.insert(format!("{prefix}RUNTIME_SHA256"), "c".repeat(64));
            assert!(
                configure::parse(&values, &[], Default::default())
                    .unwrap()
                    .1
                    .pins
                    .contains_key(&kind)
            );
        }
    }
    #[test]
    fn extensionless_shebang_requires_interpreter_pin() {
        let t = tempfile::tempdir().unwrap();
        let bin = t.path().join("launcher");
        std::fs::write(&bin, "#!/bin/sh\n").unwrap();
        let values = [
            ("SQUAD_CLI_CODEX_BIN".into(), bin.display().to_string()),
            ("SQUAD_CLI_CODEX_SHA256".into(), "a".repeat(64)),
            ("SQUAD_CLI_CODEX_VERSION".into(), "1".into()),
        ]
        .into();
        let (_, cli) = configure::parse(&values, &[], Default::default()).unwrap();
        assert_eq!(
            cli.pins.len(),
            1,
            "syntax parsing does not inspect the launcher"
        );
        let e = env(t.path());
        let path = seats_file(&e).unwrap();
        save_seat_lines(&path, &values.into_iter().collect::<Vec<_>>()).unwrap();
        let cfg = load(
            &LoadOptions {
                env_file: None,
                working_dir: t.path().to_owned(),
            },
            &e,
        )
        .unwrap();
        assert!(
            cfg.cli.pins.is_empty(),
            "load-time completeness removes extensionless scripts without INTERP"
        );
    }
    #[test]
    fn launch_cap_note_names_the_applied_limit() {
        let c = load_fixture(
            "SQUAD_CLI_DAILY_MAX_CALLS=5\n",
            "SQUAD_CLI_DAILY_MAX_CALLS=20\n",
            &[],
            false,
        );
        assert_eq!(c.cli.daily_max_calls, 5);
        assert!(
            c.seat_notes.iter().any(|n| n.contains("cap 5")),
            "{:?}",
            c.seat_notes
        );
        assert!(
            !c.seat_notes
                .iter()
                .any(|n| n.contains("DAILY_MAX_CALLS") && n.contains("shadowed"))
        );
    }
    #[test]
    fn invalid_cli_settings_show_the_accepted_values() {
        for (key, value, expected) in [
            (
                "SQUAD_CLI_ON_FAILURE",
                "banana",
                "ask, fail, openrouter, fallbacks",
            ),
            ("SQUAD_CLI_CODEX_CONCURRENCY", "5", "1..=4"),
        ] {
            let values = [(key.into(), value.into())].into();
            let errors = configure::parse(&values, &[], Default::default()).unwrap_err();
            assert!(errors.iter().any(|e| e.to_string().contains(expected)));
        }
    }
}

#[cfg(test)]
mod streaming_secret_tests {
    use super::*;
    #[test]
    fn secrets_split_across_two_three_and_text_thinking_deltas() {
        let key = ApiKey::new("secret-token-value".into());
        for chunks in [
            vec![("secret-", ""), ("token-value", "")],
            vec![("sec", ""), ("ret-token-", ""), ("value", "")],
            vec![("secret-", ""), ("", "token-"), ("value", "")],
        ] {
            let mut redact = StreamingRedactor::new(&[&key]);
            let mut output = String::new();
            for (text, thinking) in chunks {
                let delta = redact.push(text, thinking);
                output.push_str(&delta.text);
                output.push_str(&delta.reasoning);
                assert!(
                    !output.contains("secret-"),
                    "prefix escaped before redaction: {output}"
                );
            }
            let delta = redact.finish();
            output.push_str(&delta.text);
            output.push_str(&delta.reasoning);
            assert_eq!(output, "[redacted key]");
        }
    }
    #[test]
    fn removing_one_secret_cannot_release_another_it_joins() {
        let first = ApiKey::new("abcdefgh".into());
        let second = ApiKey::new("ijklmnop".into());
        let mut redact = StreamingRedactor::new(&[&first, &second]);
        let (mut text, mut reasoning) = (String::new(), String::new());
        for (t, r) in [("", "abcd"), ("i", ""), ("", "jklmnopefgh")] {
            let delta = redact.push(t, r);
            text.push_str(&delta.text);
            reasoning.push_str(&delta.reasoning);
        }
        let delta = redact.finish();
        text.push_str(&delta.text);
        reasoning.push_str(&delta.reasoning);
        for channel in [&text, &reasoning] {
            assert!(
                !channel.contains("abcdefgh"),
                "joined secret escaped: {channel}"
            );
            assert!(!channel.contains("ijklmnop"), "secret escaped: {channel}");
        }
    }
    #[test]
    fn streaming_redactor_releases_nonsecret_suffix_and_preserves_unicode_channels() {
        let key = ApiKey::new("secret-token-value".into());
        let mut redact = StreamingRedactor::new(&[&key]);
        assert_eq!(redact.push("café sec", "").text, "café ");
        assert_eq!(redact.push("tion", "thinking").text, "section");
        assert!(redact.finish().text.is_empty());
    }
}

#[cfg(test)]
mod interleaved_secret_tests {
    use super::*;
    #[test]
    fn unrelated_thinking_cannot_release_a_text_secret_prefix() {
        let key = ApiKey::new("secret-token-value".into());
        let mut redactor = StreamingRedactor::new(&[&key]);
        let mut text = String::new();
        let mut thinking = String::new();
        for (a, b) in [
            ("secret-", ""),
            ("", "unrelated reasoning"),
            ("token-value", ""),
        ] {
            let delta = redactor.push(a, b);
            text.push_str(&delta.text);
            thinking.push_str(&delta.reasoning);
        }
        let delta = redactor.finish();
        text.push_str(&delta.text);
        thinking.push_str(&delta.reasoning);
        assert_eq!(text, "[redacted key]");
        assert_eq!(thinking, "unrelated reasoning");
    }
}
