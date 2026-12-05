//! Copyable recovery instructions shared by launch and doctor.
use squad_protocol::config::{ConfigError, LoadOptions};
use squad_protocol::human_money::{Rounding, usd};
use std::path::Path;

pub const TERMINAL_HELP: &str = "Squad needs an interactive terminal to open the room.\nFix: open a terminal and run squad. For non-interactive use: squad send '@all <question>', squad export room, or squad doctor. Run squad run plan for a saved PRD.";
pub const NO_SESSIONS: &str =
    "No sessions yet.\nFix: run squad in an interactive terminal to create one.";

pub fn quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

pub fn setup(options: &LoadOptions) -> String {
    let default = options.config_dir.as_ref().map(|p| p.join("squad/.env"));
    let explicit = options.env_file.as_ref().map(|p| {
        if p.is_absolute() {
            p.clone()
        } else {
            options.working_dir.join(p)
        }
    });
    let selected = explicit
        .clone()
        .or_else(|| options.selected_env_file().ok().flatten())
        .or_else(|| default.clone())
        .unwrap_or_else(|| options.working_dir.join(".env"));
    let mut text = String::from(
        "Run `squad setup` in an interactive terminal for guided setup.\nGet a key: https://openrouter.ai/keys\n",
    );
    if let Some(default) = default {
        text.push_str(&format!("OS config file: {}\n", default.display()));
    }
    if let Some(explicit) = &explicit {
        text.push_str(&format!("--env-file: {}\n", explicit.display()));
    }
    text.push_str(&format!("Setup file: {}\nReplace your-key-here below with your key. Existing files are kept; edit OPENROUTER_API_KEY there if needed.\n", selected.display()));
    text.push_str(&format!("KEY='your-key-here'\nK={}\nmkdir -p {}\nif [ -e \"$K\" ]; then echo 'Kept existing file'; else ( umask 077; set -C; printf '%s\\n' \"OPENROUTER_API_KEY=$KEY\" > \"$K\" ); fi\n",
        quote(&selected), quote(selected.parent().unwrap_or(&selected))));
    text.push_str("Process environment overrides file values; unset an empty OPENROUTER_API_KEY before checking.\nCheck: squad doctor");
    if explicit.is_some() {
        text.push_str(&format!(" --env-file {}", quote(&selected)));
    }
    text.push('\n');
    text
}

pub fn config_errors(errors: &[ConfigError], options: &LoadOptions) -> String {
    let mut text = errors
        .iter()
        .map(|error| match error {
            ConfigError::MissingApiKey | ConfigError::InvalidApiKey => crate::failure::render(
                if *error == ConfigError::MissingApiKey {
                    squad_protocol::ErrorCode::CREDENTIALS_MISSING
                } else {
                    squad_protocol::ErrorCode::CONFIG_INVALID
                },
                &error.to_string(),
            ),
            _ => format!("{error}\nFix: {}", config_fix(error, options)),
        })
        .collect::<Vec<_>>()
        .join("\n");
    if options.env_file.is_none()
        && let Ok(Some(path)) = options.selected_env_file()
        && path == options.working_dir.join(".env")
    {
        text.push_str(&format!(
            "\nWorking-directory environment file: {}. --env-file overrides this selection.\n",
            path.display()
        ));
    }
    if errors.contains(&ConfigError::MissingApiKey) {
        text.push('\n');
        text.push_str(&setup(options));
    }
    text
}

pub fn room_error(code: squad_protocol::ErrorCode, message: String) -> String {
    if code == squad_protocol::ErrorCode::UNAVAILABLE
        && message.starts_with("Room main is already open in another squad process (pid ")
    {
        format!(
            "{message}\nFix: close the other Squad process, or run a bare squad to start a new session."
        )
    } else {
        message
    }
}

/// Remove invalid overrides from both sources so built-in defaults can apply.
pub fn config_fix(error: &ConfigError, options: &LoadOptions) -> String {
    match error {
        ConfigError::InvalidApiKey => "run squad setup in a terminal, or replace OPENROUTER_API_KEY with a key from https://openrouter.ai/keys, then run squad doctor --online.".into(),
        ConfigError::MissingApiKey => "set OPENROUTER_API_KEY using the setup instructions.".into(),
        ConfigError::EnvironmentFileNotFound(_)
        | ConfigError::EnvironmentFileUnreadable(_)
        | ConfigError::EnvironmentFileSyntax { .. } => {
            "select a readable KEY=value file with squad doctor --env-file <path>; see setup below."
                .into()
        }
        ConfigError::NonUtf8Environment(_) => {
            "replace the invalid process variable with valid UTF-8 text, then rerun squad doctor."
                .into()
        }
        ConfigError::MissingHome
        | ConfigError::EmptyPath(_)
        | ConfigError::DataDirectoryNotWritable(_) => {
            "set HOME to your home directory, or use squad --data-dir <writable-directory>."
                .into()
        }
        _ => {
            let message = error.to_string();
            let variable = match error {
                ConfigError::NonUtf8Environment(v)
                | ConfigError::InvalidNick { variable: v }
                | ConfigError::ReservedNick { variable: v, .. }
                | ConfigError::EmptyModel(v)
                | ConfigError::UnknownModel { variable: v, .. }
                | ConfigError::UnconfiguredMember { variable: v, .. }
                | ConfigError::WordLimit(v)
                | ConfigError::ReasoningEffort(v) => v.as_str(),
                ConfigError::InvalidFallback(_)
                | ConfigError::MissingFallback(_)
                | ConfigError::DuplicateFallback(_) => "SQUAD_JUDGE_FALLBACKS",
                ConfigError::MemberCount | ConfigError::DuplicateNick(_) => "SQUAD_MODEL_<NICK>",
                _ => message
                    .split_whitespace()
                    .next()
                    .unwrap_or("SQUAD_MODEL_<NICK>"),
            };
            let file = options
                .selected_env_file()
                .ok()
                .flatten()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "the environment file".into());
            format!(
                "remove {variable} from {file} and the process environment (unset {variable}) to restore its default; squad doctor --env lists accepted settings."
            )
        }
    }
}

/// One root-scoped notice, using the session notice channel on every frontend.
pub fn perplexity_upgrade_notice(
    root: &Path,
    default_roster: bool,
) -> std::io::Result<Option<String>> {
    if !default_roster {
        return Ok(None);
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(root.join(format!(
        "notice-v{}-default-roster",
        env!("CARGO_PKG_VERSION")
    ))) {
        Ok(file) => file.sync_all()?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(None),
        Err(error) => return Err(error),
    }
    let mut notice = format!(
        "Squad {} default roster includes @perplexity in every @all reply.\nSonar Pro Search: up to {} per request (internal searches included), plus {}/M input and {}/M output tokens. Retries cost another request.\nTo remove it, explicitly list your members in your environment file, leaving out SQUAD_MODEL_PERPLEXITY. For the same roster without Perplexity:\n",
        env!("CARGO_PKG_VERSION"),
        usd(0.018, Rounding::Up),
        usd(3., Rounding::Up),
        usd(15., Rounding::Up),
    );
    for (nick, model) in squad_protocol::config::DEFAULT_MODELS {
        if nick != "PERPLEXITY" {
            notice.push_str(&format!("SQUAD_MODEL_{nick}={model}\n"));
        }
    }
    Ok(Some(notice))
}

/// Each command stays on one copyable line at the minimum supported width.
pub const PLAIN_HELP: &str = "Plain mode has no interactive menus yet.
Use these headless commands in this terminal:

Ask a question:
  squad send '@all What should I build?'
Run the chain to a saved PRD:
  squad run plan 'Build a task service' -o service-prd.md
List modes:
  squad modes
Help:
  squad --help";
