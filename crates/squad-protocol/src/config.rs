//! Environment-only configuration. File values are literal, never shell-expanded.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::constants::*;

#[derive(Clone, Debug, PartialEq)]
pub struct SquadConfig {
    pub room: String,
    pub env_file: Option<PathBuf>,
    pub openrouter_api_key: OpenRouterApiKey,
    pub openrouter_base_url: String,
    pub alias_cache_ttl_seconds: u64,
    pub ping: PingConfig,
    pub user: UserConfig,
    pub agents: Vec<AgentConfig>,
    /// New roster name for the former `peers` member in a saved Tournament.
    /// This only restores that Tournament's frozen executor identity.
    pub resume_tournament_peer_as: Option<Nick>,
    pub judge: JudgeConfig,
    pub defaults: RoomDefaults,
    pub budget: BudgetConfig,
    pub prompts: PromptConfig,
    pub data_dir: PathBuf,
    pub log_level: LogLevel,
    pub no_color: bool,
    pub banners: BannerMode,
    pub fx: EffectsMode,
    pub tips: bool,
    /// Process override; persisted menu preferences live in the data directory.
    pub guided_menus: Option<bool>,
    pub fx_explicit: bool,
    pub fx_debug: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PingConfig {
    pub enabled: bool,
    pub force: bool,
    pub cache_ttl_seconds: u64,
    pub timeout_seconds: u64,
}

/// Not serializable. Only the provider integration should request the secret.
#[derive(Clone, PartialEq, Eq)]
pub struct OpenRouterApiKey(String);
/// Remove supported credential formats from an assembled output body.
pub fn redact_credentials(text: &str) -> String {
    static SECRETS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?im)^(?:[ \t]*export[ \t]+)?[A-Z0-9_]*(?:API_KEY|ACCESS_TOKEN|PASSWORD|SECRET|PRIVATE_KEY)[A-Z0-9_]*[ \t]*=.*$|\bsk-(?:or-v1-|proj-)?[0-9a-z_-]{16,}|\bBearer[ \t]+[0-9a-z._~+/-]{12,}|\b(?:gh[pousr]_|github_pat_|xox[baprs]-|AIza)[0-9a-z_-]{12,}|\b(?:AKIA|ASIA)[A-Z0-9]{16}\b")
            .expect("constant credential expression")
    });
    static PRIVATE_KEY: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|\z)")
            .expect("constant private key expression")
    });
    SECRETS
        .replace_all(&PRIVATE_KEY.replace_all(text, "[REDACTED]"), "[REDACTED]")
        .into_owned()
}

pub fn redact_checkpoint_credentials(text: &str) -> String {
    static INCOMPLETE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"(?i)\b(?:sk-[0-9a-z_-]*|gh[pousr]_[0-9a-z_-]*|github_pat_[0-9a-z_-]*|xox[baprs]-[0-9a-z_-]*|AIza[0-9a-z_-]*|(?:AKIA|ASIA)[A-Z0-9]*|Bearer[ 	]+[0-9a-z._~+/-]*)$")
                .expect("constant checkpoint credential expression")
    });
    INCOMPLETE
        .replace(&redact_credentials(text), "[REDACTED]")
        .into_owned()
}

impl OpenRouterApiKey {
    pub fn has_standard_prefix(&self) -> bool {
        self.0.starts_with("sk-or-")
    }
    pub fn redact(&self, text: &str) -> String {
        if self.0.is_empty() {
            redact_credentials(text)
        } else {
            redact_credentials(&text.replace(&self.0, "[REDACTED]"))
        }
    }

    /// Redact a saved prefix before it can be persisted outside the event store.
    pub fn redact_checkpoint(&self, text: &str) -> String {
        let mut text = if self.0.is_empty() {
            text.to_owned()
        } else {
            text.replace(&self.0, "[REDACTED]")
        };
        let partial = self
            .0
            .char_indices()
            .rev()
            .map(|(i, _)| i)
            .find(|&i| i >= 3 && text.ends_with(&self.0[..i]));
        if let Some(bytes) = partial {
            let start = text.len() - bytes;
            text.replace_range(start.., "[REDACTED]");
        }
        redact_checkpoint_credentials(&text)
    }

    /// Construct a sensitive OpenRouter authorization header.
    ///
    /// Invalid header bytes return a value-free error rather than exposing the key.
    pub fn authorization_header(
        &self,
    ) -> Result<http::HeaderValue, http::header::InvalidHeaderValue> {
        let mut header = http::HeaderValue::from_str(&format!("Bearer {}", self.0))?;
        header.set_sensitive(true);
        Ok(header)
    }
}
impl fmt::Debug for OpenRouterApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenRouterApiKey([REDACTED])")
    }
}
impl fmt::Display for OpenRouterApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Validated canonical member identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[serde(transparent)]
pub struct Nick(String);
impl<'de> serde::Deserialize<'de> for Nick {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = <String as serde::Deserialize>::deserialize(d)?;
        Self::from_saved(&value).map_err(serde::de::Error::custom)
    }
}
impl Nick {
    /// Decode historical member identities. New names use `Nick::new`.
    pub fn from_saved(value: &str) -> Result<Self, NickError> {
        if value == "peers" {
            return Ok(Self(value.to_owned()));
        }
        Self::new(value)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn new(value: &str) -> Result<Self, NickError> {
        if !valid_nick(value) {
            return Err(NickError::Invalid);
        }
        if RESERVED_NICKS.contains(&value) {
            return Err(NickError::Reserved);
        }
        Ok(Self(value.to_owned()))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NickError {
    Invalid,
    Reserved,
}
impl fmt::Display for NickError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid => write!(f, "Invalid member nick: use {NICK_PATTERN}."),
            Self::Reserved => f.write_str(
                "This nickname is a Squad command selector. Choose another name, such as reviewer.",
            ),
        }
    }
}
impl std::error::Error for NickError {}
impl std::str::FromStr for Nick {
    type Err = NickError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl fmt::Display for Nick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserConfig {
    pub name: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentConfig {
    pub nick: Nick,
    pub model: String,
    pub persona: String,
    pub reasoning_effort: Option<ReasoningEffort>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JudgeConfig {
    pub model: String,
    pub conflict_fallbacks: Vec<Nick>,
    pub reasoning_effort: ReasoningEffort,
    pub reasoning_effort_explicit: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomDefaults {
    pub rounds: u8,
    pub reasoning_effort: ReasoningEffort,
    pub reasoning_effort_explicit: bool,
    pub grill_rounds: u8,
    pub census_passes: u8,
    pub negotiate_rounds: u8,
    pub readback_rounds: u8,
    pub debug_rounds: u8,
    pub tune_generations: u8,
    pub prd_human_review: u8,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BudgetConfig {
    pub daily_max_usd: f64,
    pub ordinary_confirm_micros: u64,
    pub debate_confirm_usd: f64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptConfig {
    pub directory: Option<PathBuf>,
    pub limits: PromptLimits,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptLimits {
    pub room_words: u32,
    pub turn_words: u32,
    pub final_turn_words: u32,
    pub plan_words: u32,
}
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    Low,
    Medium,
    High,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Off,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BannerMode {
    On,
    Compact,
    Off,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectsMode {
    Full,
    Lite,
    Off,
}

/// Local startup errors retain the exact diagnostic contract without storing values.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub enum ConfigError {
    EnvironmentFileNotFound(PathBuf),
    EnvironmentFileUnreadable(PathBuf),
    EnvironmentFileSyntax {
        path: PathBuf,
        line: usize,
    },
    MissingApiKey,
    InvalidApiKey,
    NonUtf8Environment(String),
    MissingHome,
    Rounds,
    MemberCount,
    InvalidNick {
        variable: String,
    },
    ReservedNick {
        variable: String,
        nick: String,
    },
    DuplicateNick(String),
    EmptyModel(String),
    /// Constructed by the model registry after its catalog check.
    UnknownModel {
        variable: String,
        slug: String,
    },
    UnconfiguredMember {
        variable: String,
        nick: String,
    },
    EmptyUserName,
    DailyMax,
    OrdinaryConfirm,
    DebateConfirm,
    WordLimit(String),
    ReasoningEffort(String),
    InvalidFallback(String),
    MissingFallback(String),
    DuplicateFallback(String),
    LogLevel,
    EmptyPath(String),
    /// Constructed by the room open / doctor writability check.
    DataDirectoryNotWritable(PathBuf),
    Banners,
    Effects,
    Tips,
    GrillRounds,
    CensusPasses,
    NegotiateRounds,
    ReadbackRounds,
    DebugRounds,
    TuneGenerations,
    PrdHumanReview,

    AliasCacheTtl,
    Ping,
}
impl ConfigError {
    /// Values here are the caller's configuration names/values, never key bytes,
    /// environment-file contents, provider bodies or validator output.
    pub fn public_cause(&self) -> crate::PublicCause {
        crate::PublicCause::Configuration {
            error: self.clone(),
        }
    }
}
impl std::error::Error for ConfigError {}
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentFileNotFound(p) => {
                write!(f, "Environment file not found: {}.", p.display())
            }
            Self::EnvironmentFileUnreadable(p) => {
                write!(f, "Cannot read environment file: {}.", p.display())
            }
            Self::EnvironmentFileSyntax { path, line } => write!(
                f,
                "Invalid environment file: {}, line {line}.",
                path.display()
            ),
            Self::NonUtf8Environment(name) => write!(f, "{name} must contain valid UTF-8."),
            Self::MissingHome => f.write_str(
                "Cannot resolve data directory without HOME; set SQUAD_DATA_DIR or --data-dir.",
            ),
            Self::MissingApiKey => f.write_str(
                "OPENROUTER_API_KEY is required. Add it to .env or the process environment.",
            ),
            Self::InvalidApiKey => f.write_str("OPENROUTER_API_KEY is a placeholder or contains whitespace/control characters; replace it with your key."),
            Self::Rounds => f.write_str("SQUAD_ROUNDS must be an integer from 1 to 20."),
            Self::MemberCount => f.write_str("Configure 1 to 12 members with SQUAD_MODEL_<NICK>."),
            Self::InvalidNick { variable } => {
                write!(f, "Invalid member nick in {variable}: use {NICK_PATTERN}.")
            }
            Self::ReservedNick { variable, nick } => {
                write!(f, "Reserved member nick in {variable}: @{nick} is a Squad command selector. Choose another name, such as reviewer.")
            }
            Self::DuplicateNick(n) => write!(f, "Duplicate member nick: {n}."),
            Self::EmptyModel(v) => write!(f, "{v} must contain an OpenRouter model slug."),
            Self::UnknownModel { variable, slug } => {
                write!(f, "Unknown OpenRouter model in {variable}: {slug}.")
            }
            Self::UnconfiguredMember { variable, nick } => {
                write!(f, "{variable} refers to an unconfigured member: {nick}.")
            }
            Self::EmptyUserName => f.write_str("SQUAD_USER_NAME must be nonempty."),
            Self::DailyMax => f.write_str("SQUAD_DAILY_MAX_USD must be a nonnegative finite number."),
            Self::OrdinaryConfirm => {
                f.write_str("SQUAD_CONFIRM_USD must be a nonnegative finite number.")
            }
            Self::DebateConfirm => {
                f.write_str("SQUAD_DEBATE_CONFIRM_USD must be a nonnegative finite number.")
            }
            Self::Ping => f.write_str("SQUAD_PING must be on, off, or force; SQUAD_PING_CACHE_TTL_SECONDS must be nonnegative and SQUAD_PING_TIMEOUT_SECONDS must be 1 to 60."),
            Self::AliasCacheTtl => {
                f.write_str("SQUAD_ALIAS_CACHE_TTL_SECONDS must be a nonnegative integer.")
            }
            Self::WordLimit(v) => write!(f, "{v} must be a positive integer."),
            Self::ReasoningEffort(v) => write!(f, "{v} must be low, medium, or high."),
            Self::InvalidFallback(n) => {
                write!(f, "Invalid member nick in SQUAD_JUDGE_FALLBACKS: {n}.")
            }
            Self::MissingFallback(n) => write!(
                f,
                "SQUAD_JUDGE_FALLBACKS refers to an unconfigured member: {n}."
            ),
            Self::DuplicateFallback(n) => {
                write!(f, "Duplicate member nick in SQUAD_JUDGE_FALLBACKS: {n}.")
            }
            Self::LogLevel => {
                f.write_str("SQUAD_LOG_LEVEL must be trace, debug, info, warn, error, or off.")
            }
            Self::EmptyPath(v) => write!(f, "{v} must contain a nonempty path."),
            Self::DataDirectoryNotWritable(p) => {
                write!(f, "Data directory is not writable: {}.", p.display())
            }
            Self::Banners => f.write_str("SQUAD_BANNERS must be on, compact, or off."),
            Self::Tips => f.write_str("SQUAD_TIPS must be on or off."),
            Self::Effects => f.write_str("SQUAD_FX must be full, lite, or off."),
            Self::NegotiateRounds => {
                f.write_str("SQUAD_NEGOTIATE_ROUNDS must be an integer from 1 to 6.")
            }
            Self::ReadbackRounds => {
                f.write_str("SQUAD_READBACK_ROUNDS must be an integer from 1 to 4.")
            }
            Self::DebugRounds => f.write_str("SQUAD_DEBUG_ROUNDS must be an integer from 1 to 6."),
            Self::PrdHumanReview => f.write_str("SQUAD_PRD_HUMAN_REVIEW must be 0 or 1."),
            Self::TuneGenerations => {
                f.write_str("SQUAD_TUNE_GENERATIONS must be an integer from 1 to 6.")
            }
            Self::CensusPasses => {
                f.write_str("SQUAD_CENSUS_PASSES must be an integer from 1 to 5.")
            }
            Self::GrillRounds => f.write_str("SQUAD_GRILL_ROUNDS must be an integer from 1 to 10."),
        }
    }
}

/// Operational paths supplied by the caller. Absolute working/default paths are recommended.
#[derive(Clone, Debug)]
pub struct LoadOptions {
    pub env_file: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
    pub working_dir: PathBuf,
    /// OS configuration directory, without the squad suffix.
    pub config_dir: Option<PathBuf>,
    /// OS data directory, including the squad suffix.
    pub default_data_dir: PathBuf,
}

impl LoadOptions {
    /// Selected file for diagnostic provenance, using the same precedence as the loader.
    pub fn selected_env_file(&self) -> Result<Option<PathBuf>, ConfigError> {
        select_file(self)
    }

    /// Determine OS paths from the injected environment, never a hidden process read.
    pub fn from_environment(working_dir: PathBuf, env: &BTreeMap<String, String>) -> Self {
        let home = env.get("HOME").map(PathBuf::from).unwrap_or_default();
        let (config_dir, data_dir) = if cfg!(target_os = "macos") {
            let support = home.join("Library/Application Support");
            (support.clone(), support)
        } else if cfg!(target_os = "windows") {
            let config = env
                .get("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join("AppData/Roaming"));
            let data = env
                .get("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| config.clone());
            (config, data)
        } else {
            let xdg = |key: &str, fallback: &str| {
                env.get(key)
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .unwrap_or_else(|| home.join(fallback))
            };
            (
                xdg("XDG_CONFIG_HOME", ".config"),
                xdg("XDG_DATA_HOME", ".local/share"),
            )
        };
        Self {
            env_file: None,
            data_dir: None,
            working_dir,
            config_dir: config_dir.is_absolute().then_some(config_dir),
            default_data_dir: if data_dir.is_absolute() {
                data_dir.join("squad")
            } else {
                PathBuf::new()
            },
        }
    }
}

pub const DEFAULT_MODELS: [(&str, &str); 7] = [
    ("CLAUDE", "anthropic/claude-opus-5.5"),
    ("FABLE", "anthropic/claude-fable-5.2"),
    ("OPENAI", "openai/gpt-6.2-sol"),
    ("GEMINI", "google/gemini-4-neon"),
    ("GROK", "x-ai/grok-4.7"),
    ("MUSE", "meta/muse-wonder"),
    ("PERPLEXITY", "perplexity/sonar-pro-search"),
];

impl SquadConfig {
    /// Production entry point; does not mutate the process environment.
    pub fn load(options: &LoadOptions) -> Result<Self, ConfigError> {
        let (env, errors) = snapshot_environment(std::env::vars_os());
        if let Some(error) = errors.into_iter().next() {
            return Err(error);
        }
        Self::load_with_env(options, &env)
    }

    /// Deterministic loader for callers and tests supplying a complete environment snapshot.
    /// Reads exactly one selected file; never evaluates any value as shell code.
    pub fn load_with_env(
        options: &LoadOptions,
        env: &BTreeMap<String, String>,
    ) -> Result<Self, ConfigError> {
        let effective = EffectiveEnvironment::load(options, env);
        effective
            .validate(options)
            // validate returns Err only after checking that its error list is nonempty.
            .map_err(|errors| errors.into_iter().next().expect("validation error"))
    }
}

/// Provenance is retained even when validation fails. Values are deliberately not Debug.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VariableSource {
    File(PathBuf),
    Process,
    Default,
}
pub struct EffectiveEnvironment {
    values: BTreeMap<String, String>,
    sources: BTreeMap<String, VariableSource>,
    model_variables: Vec<String>,
    base: PathBuf,
    pub errors: Vec<ConfigError>,
}
impl EffectiveEnvironment {
    pub fn load(options: &LoadOptions, env: &BTreeMap<String, String>) -> Self {
        let mut errors = Vec::new();
        let selected = select_file(options).unwrap_or_else(|e| {
            errors.push(e);
            None
        });
        let entries = if let Some(path) = &selected {
            match std::fs::read_to_string(path) {
                Ok(content) => parse_literal_env(&content, path).unwrap_or_else(|e| {
                    errors.push(e);
                    Vec::new()
                }),
                Err(_) => {
                    errors.push(ConfigError::EnvironmentFileUnreadable(path.clone()));
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        let base = selected
            .as_deref()
            .and_then(Path::parent)
            .unwrap_or(&options.working_dir);
        let mut values = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let mut model_variables = Vec::new();
        for (key, value) in entries {
            if key.starts_with("SQUAD_MODEL_") {
                model_variables.push(key.clone());
            }
            sources.insert(
                key.clone(),
                // entries is populated only in the Some(selected file) branch above.
                VariableSource::File(selected.clone().expect("file entries")),
            );
            values.insert(key, value);
        }
        for (key, value) in env {
            // Only an exact variable-name override replaces a file declaration.
            if key.starts_with("SQUAD_MODEL_") && !values.contains_key(key) {
                model_variables.push(key.clone());
            }
            sources.insert(key.clone(), VariableSource::Process);
            values.insert(key.clone(), value.clone());
        }
        if model_variables.is_empty() {
            for (suffix, model) in DEFAULT_MODELS {
                let key = format!("SQUAD_MODEL_{suffix}");
                model_variables.push(key.clone());
                sources.insert(key.clone(), VariableSource::Default);
                values.insert(key, model.to_owned());
            }
        }
        Self {
            values,
            sources,
            model_variables,
            base: base.to_owned(),
            errors,
        }
    }
    pub fn source(&self, name: &str) -> VariableSource {
        self.sources
            .get(name)
            .cloned()
            .unwrap_or(VariableSource::Default)
    }
    /// Catalog-only switch, resolved from the selected config file and process override.
    pub fn catalog_enabled(&self) -> bool {
        !self.values.get("SQUAD_CATALOG").is_some_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "off" | "0" | "false"
            )
        })
    }
    pub fn credential_present(&self) -> bool {
        self.values
            .get("OPENROUTER_API_KEY")
            .is_some_and(|v| !v.trim().is_empty())
    }
    pub fn data_dir(&self, options: &LoadOptions) -> Result<PathBuf, ConfigError> {
        if let Some(path) = &options.data_dir {
            return configured_path(&path.to_string_lossy(), "--data-dir", &options.working_dir);
        }
        if let Some(value) = self.values.get("SQUAD_DATA_DIR") {
            return configured_path(value, "SQUAD_DATA_DIR", &self.base);
        }
        if options.default_data_dir.as_os_str().is_empty() {
            return Err(ConfigError::MissingHome);
        }
        Ok(options.default_data_dir.clone())
    }
    pub fn validate(&self, options: &LoadOptions) -> Result<SquadConfig, Vec<ConfigError>> {
        let values = &self.values;
        let base = self.base.as_path();
        let mut errors = self.errors.clone();
        macro_rules! take {
            ($result:expr, $fallback:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(error) => {
                        errors.push(error);
                        $fallback
                    }
                }
            };
        }
        let get = |key: &str, default: &str| {
            values
                .get(key)
                .cloned()
                .unwrap_or_else(|| default.to_owned())
        };
        let api_key = get("OPENROUTER_API_KEY", "")
            .trim_matches([' ', '\t', '\r'])
            .to_owned();
        if api_key.trim().is_empty() {
            errors.push(ConfigError::MissingApiKey);
        } else if api_key == "your-key-here"
            || api_key.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            errors.push(ConfigError::InvalidApiKey);
        }
        if !(MIN_MEMBERS..=MAX_MEMBERS).contains(&self.model_variables.len()) {
            errors.push(ConfigError::MemberCount);
        }
        let mut agents = Vec::new();
        let mut seen = BTreeSet::new();
        for variable in &self.model_variables {
            let n = match nick(&variable["SQUAD_MODEL_".len()..].to_lowercase(), variable) {
                Ok(n) => n,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            if !seen.insert(n.clone()) {
                errors.push(ConfigError::DuplicateNick(n.0));
                continue;
            }
            agents.push(AgentConfig {
                nick: n,
                model: take!(model(&get(variable, ""), variable), String::new()),
                persona: String::new(),
                reasoning_effort: None,
            });
        }
        for (variable, value) in values {
            let (suffix, is_effort) = if let Some(s) = variable.strip_prefix("SQUAD_PERSONA_") {
                (s, false)
            } else if let Some(s) = variable.strip_prefix("SQUAD_REASONING_EFFORT_") {
                (s, true)
            } else {
                continue;
            };
            let n = match nick(&suffix.to_lowercase(), variable) {
                Ok(n) => n,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            let Some(agent) = agents.iter_mut().find(|a| a.nick == n) else {
                errors.push(ConfigError::UnconfiguredMember {
                    variable: variable.clone(),
                    nick: n.0,
                });
                continue;
            };
            if is_effort {
                agent.reasoning_effort = Some(take!(
                    effort(value, variable),
                    DEFAULT_MEMBER_REASONING_EFFORT
                ));
            } else {
                agent.persona = value.clone();
            }
        }
        // A judge can also occupy a member seat. By default every configured
        // member is an eligible substitute; selection excludes both debaters
        // by resolved model identity. Never introduce an unconfigured paid seat.
        let default_fallbacks = agents
            .iter()
            .map(|a| a.nick.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let fallback_value = get("SQUAD_JUDGE_FALLBACKS", &default_fallbacks);
        let explicit_fallbacks = values.contains_key("SQUAD_JUDGE_FALLBACKS");
        let mut fallbacks = Vec::new();
        let mut seen_fallbacks = BTreeSet::new();
        if !fallback_value.is_empty() {
            for value in fallback_value.split(',').map(str::trim) {
                let n = match nick(value, "SQUAD_JUDGE_FALLBACKS") {
                    Ok(n) => n,
                    Err(_) => {
                        errors.push(ConfigError::InvalidFallback(value.to_owned()));
                        continue;
                    }
                };
                if !seen_fallbacks.insert(n.clone()) {
                    errors.push(ConfigError::DuplicateFallback(n.0));
                    continue;
                }
                if agents.iter().any(|a| a.nick == n) {
                    fallbacks.push(n);
                } else if explicit_fallbacks {
                    errors.push(ConfigError::MissingFallback(n.0));
                }
            }
        }
        let name = get("SQUAD_USER_NAME", "the user");
        if name.trim().is_empty() {
            errors.push(ConfigError::EmptyUserName);
        }
        let spec = crate::parser::VariableName::Rounds.spec();
        let rounds = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::Rounds),
            spec.default
        );
        let spec = crate::parser::VariableName::GrillRounds.spec();
        let grill_rounds = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::GrillRounds),
            spec.default
        );
        let spec = crate::parser::VariableName::NegotiateRounds.spec();
        let negotiate_rounds = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::NegotiateRounds),
            spec.default
        );
        let spec = crate::parser::VariableName::ReadbackRounds.spec();
        let readback_rounds = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::ReadbackRounds),
            spec.default
        );
        let spec = crate::parser::VariableName::DebugRounds.spec();
        let debug_rounds = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::DebugRounds),
            spec.default
        );
        let spec = crate::parser::VariableName::PrdHumanReview.spec();
        let prd_human_review = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::PrdHumanReview),
            spec.default
        );
        let spec = crate::parser::VariableName::TuneGenerations.spec();
        let tune_generations = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::TuneGenerations),
            spec.default
        );
        let spec = crate::parser::VariableName::CensusPasses.spec();
        let census_passes = take!(
            bounded(
                &get(
                    &format!("SQUAD_{}", spec.name.as_str()),
                    &spec.default.to_string()
                ),
                spec.min,
                spec.max
            )
            .ok_or(ConfigError::CensusPasses),
            spec.default
        );
        let daily_max_usd = take!(
            money(
                &get("SQUAD_DAILY_MAX_USD", &DEFAULT_DAILY_MAX_USD.to_string()),
                true
            )
            .ok_or(ConfigError::DailyMax),
            DEFAULT_DAILY_MAX_USD
        );
        let ordinary_default_usd = DEFAULT_ORDINARY_CONFIRMATION_MICROS / 1_000_000;
        let ordinary_confirm_micros = take!(
            threshold_micros(&get("SQUAD_CONFIRM_USD", &ordinary_default_usd.to_string()))
                .ok_or(ConfigError::OrdinaryConfirm),
            DEFAULT_ORDINARY_CONFIRMATION_MICROS
        );
        let debate_confirm_usd = take!(
            money(
                &get(
                    "SQUAD_DEBATE_CONFIRM_USD",
                    &DEFAULT_DEBATE_CONFIRM_USD.to_string()
                ),
                true
            )
            .ok_or(ConfigError::DebateConfirm),
            DEFAULT_DEBATE_CONFIRM_USD
        );
        let words = |key: &str, default: u32| {
            let value = get(key, &default.to_string());
            value
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then_some(())
                .and_then(|()| value.parse::<u32>().ok())
                .filter(|v| *v > 0)
                .ok_or_else(|| ConfigError::WordLimit(key.to_owned()))
        };
        let path_value = |key: &str| {
            values
                .get(key)
                .map(|value| configured_path(value, key, base))
                .transpose()
        };
        // squad-core/src/prompts/load.rs validates the prompt directory, templates and placeholders.
        let prompt_dir = take!(path_value("SQUAD_PROMPTS_DIR"), None);
        let data_dir = take!(self.data_dir(options), PathBuf::new());
        // squad_core::room::check_data_dir checks creation and writability before room locking.
        let config = SquadConfig {
            room: ROOM.to_owned(),
            env_file: options.selected_env_file().ok().flatten(),
            openrouter_api_key: OpenRouterApiKey(api_key),
            openrouter_base_url: format!(
                "{}/",
                get("OPENROUTER_BASE_URL", "https://openrouter.ai/api/v1/").trim_end_matches('/')
            ),
            alias_cache_ttl_seconds: take!(
                get("SQUAD_ALIAS_CACHE_TTL_SECONDS", "86400")
                    .parse::<u64>()
                    .map_err(|_| ConfigError::AliasCacheTtl),
                86400
            ),
            ping: PingConfig {
                enabled: match get("SQUAD_PING", "on").as_str() {
                    "on" | "force" => true,
                    "off" => false,
                    _ => {
                        errors.push(ConfigError::Ping);
                        true
                    }
                },
                force: get("SQUAD_PING", "on") == "force",
                cache_ttl_seconds: take!(
                    get("SQUAD_PING_CACHE_TTL_SECONDS", "900")
                        .parse::<u64>()
                        .map_err(|_| ConfigError::Ping),
                    900
                ),
                timeout_seconds: take!(
                    get("SQUAD_PING_TIMEOUT_SECONDS", "15")
                        .parse::<u64>()
                        .ok()
                        .filter(|v| (1..=60).contains(v))
                        .ok_or(ConfigError::Ping),
                    15
                ),
            },
            user: UserConfig { name },
            agents,
            resume_tournament_peer_as: None,
            judge: JudgeConfig {
                model: take!(
                    model(
                        &get("SQUAD_JUDGE_MODEL", crate::roster::DEFAULT_FREE_JUDGE),
                        "SQUAD_JUDGE_MODEL"
                    ),
                    String::new()
                ),
                conflict_fallbacks: fallbacks,
                reasoning_effort: take!(
                    effort(
                        &get(
                            "SQUAD_JUDGE_REASONING_EFFORT",
                            effort_name(DEFAULT_FINAL_JUDGE_REASONING_EFFORT)
                        ),
                        "SQUAD_JUDGE_REASONING_EFFORT",
                    ),
                    DEFAULT_FINAL_JUDGE_REASONING_EFFORT
                ),
                reasoning_effort_explicit: values.contains_key("SQUAD_JUDGE_REASONING_EFFORT"),
            },
            defaults: RoomDefaults {
                rounds,
                grill_rounds,
                census_passes,
                negotiate_rounds,
                readback_rounds,
                debug_rounds,
                tune_generations,
                prd_human_review,

                reasoning_effort: take!(
                    effort(
                        &get(
                            "SQUAD_REASONING_EFFORT",
                            effort_name(DEFAULT_MEMBER_REASONING_EFFORT)
                        ),
                        "SQUAD_REASONING_EFFORT",
                    ),
                    DEFAULT_MEMBER_REASONING_EFFORT
                ),
                reasoning_effort_explicit: values.contains_key("SQUAD_REASONING_EFFORT"),
            },
            budget: BudgetConfig {
                daily_max_usd,
                ordinary_confirm_micros,
                debate_confirm_usd,
            },
            prompts: PromptConfig {
                directory: prompt_dir,
                limits: PromptLimits {
                    room_words: take!(words("SQUAD_ROOM_WORDS", ROOM_WORDS), ROOM_WORDS),
                    turn_words: take!(words("SQUAD_TURN_WORDS", TURN_WORDS), TURN_WORDS),
                    final_turn_words: take!(
                        words("SQUAD_FINAL_TURN_WORDS", FINAL_TURN_WORDS),
                        FINAL_TURN_WORDS
                    ),
                    plan_words: take!(words("SQUAD_PLAN_WORDS", PLAN_WORDS), PLAN_WORDS),
                },
            },
            data_dir,
            log_level: match get("SQUAD_LOG_LEVEL", "info").as_str() {
                "trace" => LogLevel::Trace,
                "debug" => LogLevel::Debug,
                "info" => LogLevel::Info,
                "warn" => LogLevel::Warn,
                "error" => LogLevel::Error,
                "off" => LogLevel::Off,
                _ => {
                    errors.push(ConfigError::LogLevel);
                    LogLevel::Info
                }
            },
            no_color: values.get("NO_COLOR").is_some_and(|v| !v.is_empty()),
            banners: match get("SQUAD_BANNERS", "on").as_str() {
                "on" => BannerMode::On,
                "compact" => BannerMode::Compact,
                "off" => BannerMode::Off,
                _ => {
                    errors.push(ConfigError::Banners);
                    BannerMode::On
                }
            },
            guided_menus: None,
            tips: match get("SQUAD_TIPS", "on").as_str() {
                "on" => true,
                "off" => false,
                _ => {
                    errors.push(ConfigError::Tips);
                    true
                }
            },
            fx: match get("SQUAD_FX", "full").as_str() {
                "full" => EffectsMode::Full,
                "lite" => EffectsMode::Lite,
                "off" => EffectsMode::Off,
                _ => {
                    errors.push(ConfigError::Effects);
                    EffectsMode::Full
                }
            },
            fx_explicit: values.contains_key("SQUAD_FX"),
            fx_debug: get("SQUAD_FX_DEBUG", "") == "1",
        };
        if errors.is_empty() {
            Ok(config)
        } else {
            Err(errors)
        }
    }
}

fn absolute(path: &Path, base: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_owned()
    } else {
        base.join(path)
    }
}
fn configured_path(value: &str, variable: &str, base: &Path) -> Result<PathBuf, ConfigError> {
    if value.trim().is_empty() {
        Err(ConfigError::EmptyPath(variable.to_owned()))
    } else {
        Ok(absolute(Path::new(value), base))
    }
}
fn select_file(options: &LoadOptions) -> Result<Option<PathBuf>, ConfigError> {
    if let Some(path) = &options.env_file {
        let resolved = absolute(path, &options.working_dir);
        return match std::fs::metadata(&resolved) {
            Ok(_) => Ok(Some(resolved)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Err(ConfigError::EnvironmentFileNotFound(path.clone()))
            }
            Err(_) => Err(ConfigError::EnvironmentFileUnreadable(path.clone())),
        };
    }
    let candidates = std::iter::once(options.working_dir.join(".env"))
        .chain(options.config_dir.as_ref().map(|p| p.join("squad/.env")));
    for path in candidates {
        match std::fs::metadata(&path) {
            Ok(_) => return Ok(Some(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(ConfigError::EnvironmentFileUnreadable(path)),
        }
    }
    Ok(None)
}
fn valid_nick(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= NICK_MAX_BYTES
        && value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn nick(value: &str, variable: &str) -> Result<Nick, ConfigError> {
    Nick::new(value).map_err(|e| match e {
        NickError::Invalid => ConfigError::InvalidNick {
            variable: variable.to_owned(),
        },
        NickError::Reserved => ConfigError::ReservedNick {
            variable: variable.to_owned(),
            nick: value.to_owned(),
        },
    })
}
fn model(value: &str, variable: &str) -> Result<String, ConfigError> {
    // squad-agents/src/resolver.rs validates slugs and probes aliases; registry.rs checks capabilities.
    if value.trim().is_empty() {
        Err(ConfigError::EmptyModel(variable.to_owned()))
    } else {
        Ok(value.to_owned())
    }
}
fn bounded(value: &str, min: u8, max: u8) -> Option<u8> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<u8>().ok().filter(|n| (min..=max).contains(n))
}
fn money(value: &str, zero_allowed: bool) -> Option<f64> {
    let mut parts = value.split('.');
    let whole = parts.next()?;
    let fraction = parts.next();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || fraction.is_some_and(|s| !digits(s)) || parts.next().is_some() {
        return None;
    }
    value.parse::<f64>().ok().filter(|n| {
        !n.is_sign_negative()
            && n.is_finite()
            && *n < i64::MAX as f64 / 1_000_000.0
            && (*n > 0.0 || (zero_allowed && *n == 0.0))
    })
}
fn threshold_micros(value: &str) -> Option<u64> {
    money(value, true)?;
    // Truncate the decimal text before arithmetic so binary floating-point
    // rounding cannot move an exact microdollar across the threshold.
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    let fraction = fraction
        .bytes()
        .take(6)
        .chain(std::iter::repeat(b'0'))
        .take(6)
        .fold(0u64, |amount, digit| amount * 10 + u64::from(digit - b'0'));
    let micros = whole
        .parse::<u64>()
        .ok()?
        .checked_mul(1_000_000)?
        .checked_add(fraction)?;
    (micros <= i64::MAX as u64).then_some(micros)
}

fn effort(value: &str, variable: &str) -> Result<ReasoningEffort, ConfigError> {
    match value {
        "low" => Ok(ReasoningEffort::Low),
        "medium" => Ok(ReasoningEffort::Medium),
        "high" => Ok(ReasoningEffort::High),
        _ => Err(ConfigError::ReasoningEffort(variable.to_owned())),
    }
}

/// Parse assignments without consulting the environment or expanding dollar/tilde syntax.
/// Quotes delimit values, comments follow unquoted whitespace, and export is optional.
fn parse_literal_env(content: &str, path: &Path) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries = Vec::new();
    for (index, raw) in content.trim_start_matches('\u{feff}').lines().enumerate() {
        let invalid = || ConfigError::EnvironmentFileSyntax {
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
            || !(key.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                || key.starts_with('_'))
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(invalid());
        }
        let raw_value = raw_value.trim_start();
        let value = if raw_value.starts_with(['\"', '\'']) {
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
                .map(|(i, _)| i)
                .unwrap_or(raw_value.len());
            let value = raw_value[..end].trim_end();
            value.to_owned()
        };
        entries.push((key.to_owned(), value));
    }
    Ok(entries)
}

fn effort_name(value: ReasoningEffort) -> &'static str {
    match value {
        ReasoningEffort::Low => "low",
        ReasoningEffort::Medium => "medium",
        ReasoningEffort::High => "high",
    }
}

/// Snapshot without panics or lossy conversion of secret values.
pub fn snapshot_environment(
    entries: impl IntoIterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> (BTreeMap<String, String>, Vec<ConfigError>) {
    let mut values = BTreeMap::new();
    let mut errors = Vec::new();
    for (key, value) in entries {
        let Ok(key) = key.into_string() else {
            continue;
        };
        match value.into_string() {
            Ok(value) => {
                values.insert(key, value);
            }
            Err(_)
                if key.starts_with("SQUAD_")
                    || matches!(
                        key.as_str(),
                        "OPENROUTER_API_KEY"
                            | "OPENROUTER_BASE_URL"
                            | "HOME"
                            | "XDG_CONFIG_HOME"
                            | "XDG_DATA_HOME"
                            | "APPDATA"
                            | "LOCALAPPDATA"
                            | "NO_COLOR"
                    ) =>
            {
                // An invalid process override must never revive a file value.
                values.insert(key.clone(), String::new());
                errors.push(ConfigError::NonUtf8Environment(key));
            }
            Err(_) => {}
        }
    }
    (values, errors)
}

#[cfg(test)]
mod review_regressions {
    use super::*;

    #[test]
    fn parser_accepts_literal_apostrophes_bom_and_export_tab() {
        let entries = parse_literal_env(
            "\u{feff}export\tSQUAD_USER_NAME=Conan O'Brien\nSQUAD_PERSONA_CLAUDE=Say \"hello\"\n",
            Path::new("fixture"),
        )
        .unwrap();
        assert_eq!(
            entries[0],
            ("SQUAD_USER_NAME".into(), "Conan O'Brien".into())
        );
        assert_eq!(entries[1].1, "Say \"hello\"");
        assert!(matches!(
            parse_literal_env(
                "SQUAD_PERSONA_CLAUDE=\"Be terse\nSQUAD_PERSONA_FABLE=Be kind\"\n",
                Path::new("fixture")
            ),
            Err(ConfigError::EnvironmentFileSyntax { line: 1, .. })
        ));
    }

    #[test]
    fn integer_signs_and_negative_zero_are_rejected() {
        assert_eq!(bounded("+5", 1, 20), None);
        assert_eq!(bounded("5", 1, 20), Some(5));
        assert_eq!(money("-0", true), None);
        let options = LoadOptions {
            env_file: None,
            data_dir: None,
            working_dir: PathBuf::from("/unused"),
            config_dir: None,
            default_data_dir: PathBuf::from("/unused/data"),
        };
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture".into()),
            ("SQUAD_PLAN_WORDS".into(), "+1".into()),
        ]);
        assert_eq!(
            SquadConfig::load_with_env(&options, &env),
            Err(ConfigError::WordLimit("SQUAD_PLAN_WORDS".into()))
        );
    }

    #[test]
    fn tournament_selectors_are_reserved_for_new_members() {
        for name in ["judge", "peers"] {
            let error = Nick::new(name).unwrap_err();
            assert!(error.to_string().contains("such as reviewer"));
            assert!(
                nick(name, "member")
                    .unwrap_err()
                    .to_string()
                    .contains("command selector")
            );
        }
        let old: Nick = serde_json::from_str(r#""peers""#).unwrap();
        assert_eq!(old.as_str(), "peers");
    }

    #[test]
    fn shared_nick_errors_are_independent_of_configuration() {
        assert_eq!("alice".parse::<Nick>().unwrap().as_str(), "alice");
        assert_eq!(Nick::new("me"), Err(NickError::Reserved));
        assert_eq!(Nick::new("Alice"), Err(NickError::Invalid));
        assert!(
            !Nick::new("!")
                .unwrap_err()
                .to_string()
                .contains("SQUAD_MODEL")
        );
    }

    #[test]
    fn provenance_survives_invalid_configuration_and_numeric_boundary_is_observed() {
        let options = LoadOptions {
            env_file: None,
            data_dir: None,
            working_dir: PathBuf::from("/unused"),
            config_dir: None,
            default_data_dir: PathBuf::from("/unused/data"),
        };
        let env = BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture".into()),
            ("SQUAD_DAILY_MAX_USD".into(), "0.01".into()),
        ]);
        let effective = EffectiveEnvironment::load(&options, &env);
        assert_eq!(
            effective.source("SQUAD_DAILY_MAX_USD"),
            VariableSource::Process
        );
        assert_eq!(effective.source("SQUAD_ROUNDS"), VariableSource::Default);
        assert_eq!(
            effective.validate(&options).unwrap().budget.daily_max_usd,
            0.01
        );
    }
}

#[cfg(test)]
mod hostile_literal_tests {
    use super::*;
    proptest::proptest! {
        #[test]
        fn hostile_config_never_unwinds(raw in ".{0,4096}") {
            if let Err(error) = parse_literal_env(&raw, Path::new("fixture-config")) {
                proptest::prop_assert!(!error.to_string().is_empty());
            }
        }
    }
    #[test]
    fn enormous_money_and_wrong_types_are_rejected() {
        for raw in [
            "NaN",
            "inf",
            "-1",
            "1e9999",
            "[]",
            "{}",
            "999999999999999999999999999999999999999999999999999999999999",
        ] {
            assert!(money(raw, false).is_none(), "{raw}");
        }
    }
}

#[cfg(test)]
mod property_config {
    use super::*;
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_config_scalars(raw in ".{0,512}", number in 1u8..=20) {
            if let Some(value) = money(&raw, true) { prop_assert!(value.is_finite() && value >= 0.0); }
            if let Some(value) = bounded(&raw, 1, 20) { prop_assert!((1..=20).contains(&value)); }
            prop_assert_eq!(bounded(&number.to_string(), 1, 20), Some(number));
            if let Ok(value) = Nick::new(&raw) { prop_assert_eq!(Nick::new(value.as_str()).unwrap(), value); }
            let _ = effort(&raw, "FIXTURE");
            let _ = model(&raw, "FIXTURE");
            let _ = configured_path(&raw, "FIXTURE", Path::new("/unused"));
        }
        #[test]
        fn property_literal_environment_round_trip(value in "[a-zA-Z0-9 /_:-]{0,96}") {
            let raw = format!("export SQUAD_USER_NAME=\"{value}\"\n");
            let parsed = parse_literal_env(&raw, Path::new("synthetic-fixture")).unwrap();
            prop_assert_eq!(parsed, vec![("SQUAD_USER_NAME".into(), value)]);
        }
    }
}
