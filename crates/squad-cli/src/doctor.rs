use squad_protocol::ErrorCode;
use std::{ffi::OsString, fmt::Write};

use squad_protocol::config::{ConfigError, EffectiveEnvironment, LoadOptions, SquadConfig};
use squad_protocol::human_money::{Rounding, usd};

#[derive(Debug, PartialEq)]
pub enum Colour {
    None,
    Ansi16,
    Ansi256,
    TrueColor,
}

pub fn colour(env: &impl Fn(&str) -> Option<OsString>) -> Colour {
    let get = |name| {
        env(name)
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    };
    if env("NO_COLOR").is_some_and(|v| !v.is_empty()) || get("FORCE_COLOR") == "0" {
        return Colour::None;
    }
    let force = get("FORCE_COLOR");
    if !force.is_empty() && force != "0" {
        return match force.as_str() {
            "3" => Colour::TrueColor,
            "2" => Colour::Ansi256,
            _ => Colour::Ansi16,
        };
    }
    let forced = !get("CLICOLOR_FORCE").is_empty() && get("CLICOLOR_FORCE") != "0";
    if get("CLICOLOR") == "0" && !forced {
        return Colour::None;
    }
    let term = get("TERM");
    if (term.is_empty() || term == "dumb") && !forced {
        return Colour::None;
    }
    if matches!(get("COLORTERM").as_str(), "truecolor" | "24bit") {
        Colour::TrueColor
    } else if term.contains("256color") {
        Colour::Ansi256
    } else {
        Colour::Ansi16
    }
}

pub struct Report {
    pub text: String,
    pub code: u8,
    pub missing_key_only: bool,
}

/// The closing line: the single most important next step, or "ready".
pub fn summary(text: &str, code: u8) -> String {
    if code == 0 {
        return if text.contains("Online checks not run") {
            "Offline checks passed; online checks were not run. Run `squad doctor --online` to test your key before starting `squad`.\n".into()
        } else {
            "Checks passed: run `squad`.\n".into()
        };
    }
    let mut lines = text.lines();
    let fix = lines
        .by_ref()
        .find(|line| line.contains(": FAIL"))
        .and_then(|_| lines.find(|line| line.starts_with("Fix:")))
        .map(|line| line.trim_start_matches("Fix:").trim());
    match fix {
        Some(fix) => format!(
            "Most important next step: {}. Then rerun `squad doctor`.\n",
            fix.trim_end_matches('.')
        ),
        None => "Most important next step: fix the first FAIL above, then rerun `squad doctor`.\n"
            .into(),
    }
}

pub fn run(
    config: &Result<SquadConfig, Vec<ConfigError>>,
    options: &LoadOptions,
    effective: &EffectiveEnvironment,
    env: &impl Fn(&str) -> Option<OsString>,
    terminal: bool,
    size: Option<(u16, u16)>,
    show_env: bool,
) -> Report {
    let mut text = String::new();
    let missing_key_only =
        matches!(config, Err(errors) if matches!(errors.as_slice(), [ConfigError::MissingApiKey]));
    // Track all other failures independently of the deferred setup credential.
    let mut other_failed = false;
    match config {
        Ok(config) => {
            let source = options
                .env_file
                .clone()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "selected defaults and process environment".into());
            let _ = writeln!(
                text,
                "Configuration: PASS - {source}; process environment overrides file values; parsing and references validated"
            );
            for agent in &config.agents {
                let _ = writeln!(
                    text,
                    "  {}: {}",
                    agent.nick,
                    squad_cli::models::configured_model(config, Some(&agent.nick))
                );
            }
            let _ = writeln!(
                text,
                "  rounds: {}; grill rounds: {}; daily max USD: {}; judge model: {}",
                config.defaults.rounds,
                config.defaults.grill_rounds,
                usd(config.budget.daily_max_usd, Rounding::Up),
                squad_cli::models::configured_model(config, None)
            );
            text.push_str(&environment_lines(config, effective));
        }
        Err(errors) => {
            if options.env_file.is_none()
                && let Ok(Some(path)) = options.selected_env_file()
                && path == options.working_dir.join(".env")
            {
                text.push_str("Working-directory environment file: selected. --env-file overrides this selection.\n");
            }
            for error in errors {
                if matches!(
                    error,
                    ConfigError::MissingApiKey | ConfigError::InvalidApiKey
                ) {
                    let phrase = if *error == ConfigError::MissingApiKey {
                        "No OpenRouter key is configured.\nFix: run squad setup (recommended). Get a key: https://openrouter.ai/keys. Or cancel without starting work.".to_owned()
                    } else {
                        squad_cli::failure::PublicPhrase::InvalidKey
                            .text()
                            .to_owned()
                    };
                    let _ = writeln!(text, "Configuration: FAIL - {phrase}");
                } else {
                    let facts = squad_cli::configuration_failure::ConfigurationFailure::from_error(
                        error, effective,
                    );
                    let _ = writeln!(text, "Configuration: FAIL - {}", facts.report());
                }
            }
            // A user without a key must still get the copy-paste setup file, KEY= block and check command.
            if errors.iter().any(|error| {
                matches!(
                    error,
                    ConfigError::MissingApiKey
                        | ConfigError::EnvironmentFileNotFound(_)
                        | ConfigError::EnvironmentFileUnreadable(_)
                        | ConfigError::EnvironmentFileSyntax { .. }
                )
            }) {
                text.push_str(&squad_cli::onboarding::setup(options));
            }
            other_failed = !missing_key_only;
        }
    }
    if let Ok(config) = config {
        match squad_core::prompts::PromptPack::from_override_dir(
            config.prompts.directory.as_deref(),
        ) {
            Ok(_) => text.push_str("Prompt pack: PASS\n"),
            Err(_error) => {
                other_failed = true;
                let _ = writeln!(
                    text,
                    "Prompt pack: FAIL - invalid override; check for an unclosed placeholder, invalid placeholder name, or unreadable template.\nFix: use embedded prompts or repair the override.\nEmbedded prompts (recommended): remove SQUAD_PROMPTS_DIR from your selected environment file and run unset SQUAD_PROMPTS_DIR.\nRepair override: set SQUAD_PROMPTS_DIR to a readable, valid prompt-pack directory."
                );
            }
        }
    }
    let _ = writeln!(
        text,
        "Credential presence: {}",
        if effective.credential_present() {
            "PASS - present (value hidden)"
        } else {
            "FAIL - missing\nFix: follow the configuration guidance above, or run squad setup."
        }
    );
    if let Ok(config) = config
        && !config.openrouter_api_key.has_standard_prefix()
    {
        text.push_str("Credential format: WARN - key lacks the usual sk-or- prefix; squad doctor --online tests whether it is accepted.\n");
    }
    let resolved_data_dir = effective.data_dir(options);
    text.push_str("Online checks not run (use --online).\n");
    let writable = match resolved_data_dir
        .as_ref()
        .map_err(|_| "Data directory could not be resolved. Set --data-dir explicitly.".to_owned())
        .and_then(|path| {
            crate::paths::check_writable(path).map_err(|_error| {
                "Data directory is not writable; check ownership, permissions, and available space.".to_owned()
            })
        }) {
        Ok(()) => {
            let path = resolved_data_dir.as_ref().expect("resolved writable path");
            text.push_str("Data directory: PASS - writable\n");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(metadata) = std::fs::metadata(path) {
                    let mode = metadata.permissions().mode() & 0o777;
                    let _ = writeln!(text, "Data directory mode: {mode:04o}");
                    if mode & 0o077 != 0 {
                        text.push_str("Data directory permissions: WARN - group/world access enabled; restrict the selected directory to mode 0700 before storing private work.\n");
                    }
                }
            }
            true
        }
        Err(error) => {
            let _ = writeln!(
                text,
                "Data directory: FAIL - {error}\nFix: use squad --data-dir <writable-directory> (choose a directory owned by your user)."
            );
            false
        }
    };
    other_failed |= !writable;
    let colour = match if config.as_ref().is_ok_and(|config| config.no_color) {
        Colour::None
    } else {
        colour(env)
    } {
        Colour::None => "none",
        Colour::Ansi16 => "16 colours",
        Colour::Ansi256 => "256 colours",
        Colour::TrueColor => "true colour",
    };
    let dimensions = size
        .map(|(w, h)| format!("{w}x{h}"))
        .unwrap_or_else(|| "unavailable".into());
    let suitable = terminal
        && size.is_some_and(|(w, h)| w > 0 && h > 0)
        && env("TERM").is_some_and(|v| !v.is_empty() && v != "dumb");
    let status = if suitable {
        "available"
    } else {
        "unsuitable for TUI (noninteractive commands remain usable)"
    };
    let _ = writeln!(
        text,
        "Terminal capabilities: PASS - headless commands available; {status}; colour: {colour}; size: {dimensions}"
    );
    if let Ok(path) = &resolved_data_dir {
        let limit = config
            .as_ref()
            .map_or(150.0, |config| config.budget.daily_max_usd);
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        for check in [
            squad_cli::diagnostics::database_version(path),
            squad_cli::diagnostics::integrity(path),
            squad_cli::diagnostics::accounting(path, &day, limit),
            squad_cli::diagnostics::identities(path),
            squad_cli::diagnostics::storage(
                path,
                squad_protocol::constants::STORAGE_CAPACITY_BYTES,
            ),
            squad_cli::diagnostics::census_passes(
                path,
                config.as_ref().ok().map(|c| c.defaults.census_passes),
                match effective.source("SQUAD_CENSUS_PASSES") {
                    squad_protocol::config::VariableSource::Default => "built-in default",
                    squad_protocol::config::VariableSource::File(_) => "environment file",
                    squad_protocol::config::VariableSource::Process => "process environment",
                },
            ),
        ] {
            match check {
                Ok(report) => text.push_str(&report),
                Err(_error) => {
                    let _ = writeln!(
                        text,
                        "Diagnostics: FAIL - saved diagnostic facts could not be read\nFix: close other Squad processes; restore squad.db from a backup, or run squad to create a new session.\n1. Recommended — Follow the repair above, then rerun squad doctor.\n2. Inspect accepted settings: squad doctor --env.\n3. Exit; keep saved files."
                    );
                    other_failed = true;
                }
            }
        }
        // Before the first run there is nothing cached: say so in one line instead of rendering
        // a failure with recovery choices and cost text for a call that never happened.
        if !path.join("squad.db").exists() {
            text.push_str("Model checks: not run yet; run squad setup\n");
        } else {
            match squad_cli::models::diagnostic(path, config.as_ref().ok()) {
                Ok(report) => {
                    let _ = writeln!(text, "Cached model resolution:\n{report}");
                }
                Err(_error) => {
                    let _ = writeln!(
                        text,
                        "Model resolution: FAIL - cached models could not be read\nFix: run squad in an interactive terminal to refresh model resolution; check SQUAD_MODEL_<NICK> and SQUAD_JUDGE_MODEL.\n1. Recommended — Follow the repair above, then rerun squad doctor.\n2. Inspect accepted settings: squad doctor --env.\n3. Exit; keep saved files."
                    );
                    other_failed = true;
                }
            }
        }
    }
    if writable && let Ok(config) = config {
        if let Err(_error) = crate::logging::init(
            &config.data_dir,
            crate::logging::level(config.log_level),
            &config.openrouter_api_key,
        ) {
            let _ = writeln!(
                text,
                "Logging: FAIL - log destination is not writable\nFix: use squad --data-dir <writable-directory> (logs must be writable by your user).\n1. Recommended — Follow the repair above, then rerun squad doctor.\n2. Inspect accepted settings: squad doctor --env.\n3. Exit; keep saved files."
            );
            other_failed = true;
        } else {
            tracing::info!("Doctor initialized");
        }
    }
    if show_env {
        text.push_str("\nSupported environment variables and defaults:\n");
        text.push_str(include_str!("env-help.md"));
        text.push_str("\nProcess environment overrides file values, including empty values. Load exactly one environment file.\nPersisted /set settings override their environment seeds.\nLoaded roster and numeric values are reported above; credential values are never displayed.\n");
    }
    let _ = writeln!(
        text,
        "Overall: {}",
        if other_failed || missing_key_only {
            "FAIL"
        } else {
            "PASS"
        }
    );
    // Each source above has already projected safe facts; never certify a report
    // as a PublicCause or run it through diagnostic string classification.
    text.push_str("\n1. Recommended — Follow the specific repair above, then rerun squad doctor.\n2. Inspect command help: squad doctor --help\n3. Exit; keep saved files.\n");
    text.push_str(&format!(
        "{}\n",
        squad_cli::failure::charge_text(squad_cli::failure::Charge::NotStarted)
    ));
    Report {
        text,
        code: u8::from(other_failed || missing_key_only),
        missing_key_only: missing_key_only && !other_failed,
    }
}

/// Free, read-only checks. Do not initialize the runtime or probe model aliases.
pub async fn online(config: &SquadConfig, catalog_enabled: bool) -> Report {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return Report {
            text:                     "Online checks: FAIL - HTTP client unavailable\nFix: check system TLS certificates and rerun squad doctor --online.\n".to_owned(),
            code: 1,
            missing_key_only: false,
        };
    };
    let Ok(base) = reqwest::Url::parse(&config.openrouter_base_url) else {
        return Report {
            text:                     "Online checks: FAIL - invalid provider URL\nFix: unset OPENROUTER_BASE_URL and remove its file override to use https://openrouter.ai/api/v1/.\n".to_owned(),
            code: 1,
            missing_key_only: false,
        };
    };
    if !matches!(base.scheme(), "http" | "https")
        || !base.username().is_empty()
        || base.password().is_some()
        || base.query().is_some()
        || base.fragment().is_some()
    {
        return Report {
            text:                     "Online checks: FAIL - invalid provider URL\nFix: unset OPENROUTER_BASE_URL and remove its file override to use https://openrouter.ai/api/v1/.\n".to_owned(),
            code: 1,
            missing_key_only: false,
        };
    }
    let Ok(authorization) = config.openrouter_api_key.authorization_header() else {
        return Report {
            text:                     "Online checks: FAIL - invalid credential format\nFix: replace OPENROUTER_API_KEY with a key from https://openrouter.ai/keys without whitespace or control characters.\n".to_owned(),
            code: 1,
            missing_key_only: false,
        };
    };
    let mut text = String::new();
    let mut failed = false;
    for (path, label) in [
        ("models", "OpenRouter reachability"),
        ("key", "OpenRouter key validity"),
    ] {
        if path == "models" && !catalog_enabled {
            text.push_str("OpenRouter reachability: SKIPPED - catalog updates disabled\n");
            continue;
        }
        let request = client.get(base.join(path).expect("endpoint"));
        let request = if path == "key" {
            request.header(reqwest::header::AUTHORIZATION, authorization.clone())
        } else {
            request.header(reqwest::header::USER_AGENT, "squad-catalog")
        };
        let result = request.send().await;
        let mut fix = "check connectivity and OPENROUTER_BASE_URL; rerun squad doctor --online.";
        let check_failed = match result {
            Ok(response) if response.status().is_success() => {
                match response.json::<serde_json::Value>().await {
                    Ok(value) if value.get("data").is_some() => {
                        let _ = writeln!(text, "{label}: PASS");
                        false
                    }
                    _ => {
                        let _ = writeln!(text, "{label}: FAIL - invalid endpoint response");
                        true
                    }
                }
            }
            Ok(response) => {
                let status = response.status().as_u16();
                let (code, cause) = match status {
                    401 => (ErrorCode::CONFIG_INVALID, squad_cli::failure::KEY_REFUSED),
                    403 => (
                        ErrorCode::CONFIG_INVALID,
                        squad_cli::failure::ACCESS_REFUSED,
                    ),
                    _ => (
                        ErrorCode::UNAVAILABLE,
                        "OpenRouter could not complete this account check.",
                    ),
                };
                let _ = (code, cause);
                let rendered = squad_cli::failure::PublicCause::http(status).report();
                let _ = writeln!(text, "{label}: FAIL - {rendered}\ndetails: HTTP {status}");
                fix = "";
                true
            }
            Err(_) => {
                let _ = writeln!(text, "{label}: FAIL - network request failed");
                true
            }
        };
        if check_failed {
            if !fix.is_empty() {
                let _ = writeln!(text, "Fix: {fix}");
            }
            failed = true;
        }
    }
    text.push_str(
        "Model pings: SKIPPED - doctor never generates billed requests; use /ping in a room.\n",
    );
    // Each source above has already projected safe facts; never certify a report
    // as a PublicCause or run it through diagnostic string classification.
    text.push_str("\n1. Recommended — Follow the specific repair above, then rerun squad doctor.\n2. Inspect command help: squad doctor --help\n3. Exit; keep saved files.\n");
    text.push_str(&format!(
        "{}\n",
        squad_cli::failure::charge_text(squad_cli::failure::Charge::NotStarted)
    ));
    Report {
        text,
        code: u8::from(failed),
        missing_key_only: false,
    }
}

/// Default, effective value and source for the display, budget and prompt variables.
fn environment_lines(config: &SquadConfig, effective: &EffectiveEnvironment) -> String {
    use squad_protocol::config::{BannerMode, EffectsMode, VariableSource};
    let ordinary_default =
        (squad_protocol::constants::DEFAULT_ORDINARY_CONFIRMATION_MICROS / 1_000_000).to_string();
    let source = |name: &str| match effective.source(name) {
        VariableSource::Default => "built-in default".to_owned(),
        VariableSource::File(_) => "environment file".into(),
        VariableSource::Process => "process environment".to_owned(),
    };
    let ping = if !config.ping.enabled {
        "off"
    } else if config.ping.force {
        "force"
    } else {
        "on"
    };
    let ping_lines = format!(
        "SQUAD_PING: effective {ping}; source {}; default on; accepted on, off, force\nSQUAD_PING_CACHE_TTL_SECONDS: effective {}; default 900\nSQUAD_PING_TIMEOUT_SECONDS: effective {}; default 15; accepted 1..=60\n",
        source("SQUAD_PING"),
        config.ping.cache_ttl_seconds,
        config.ping.timeout_seconds
    );
    let banners = match config.banners {
        BannerMode::On => "on",
        BannerMode::Compact => "compact",
        BannerMode::Off => "off",
    };
    let fx = match config.fx {
        EffectsMode::Full => "full",
        EffectsMode::Lite => "lite",
        EffectsMode::Off => "off",
    };
    let mut text = String::new();
    text.push_str(&ping_lines);
    for (name, effective_value, default, accepted) in [
        (
            "SQUAD_CATALOG",
            if effective.catalog_enabled() {
                "on"
            } else {
                "off"
            }
            .to_owned(),
            "on",
            "on, off (0/false also disable)",
        ),
        (
            "SQUAD_BANNERS",
            banners.to_owned(),
            "on",
            "on, compact, off",
        ),
        ("SQUAD_FX", fx.to_owned(), "full", "full, lite, off"),
        (
            "SQUAD_TIPS",
            if config.tips { "on" } else { "off" }.to_owned(),
            "on",
            "on, off",
        ),
        (
            "SQUAD_DAILY_MAX_USD",
            config.budget.daily_max_usd.to_string(),
            "150",
            "nonnegative finite number",
        ),
        (
            "SQUAD_CONFIRM_USD",
            (config.budget.ordinary_confirm_micros as f64 / 1_000_000.0).to_string(),
            ordinary_default.as_str(),
            "nonnegative finite decimal, rounded down to microdollars",
        ),
        (
            "SQUAD_PLAN_WORDS",
            config.prompts.limits.plan_words.to_string(),
            "1200",
            "positive integer",
        ),
        (
            "SQUAD_FX_DEBUG",
            if config.fx_debug { "1" } else { "unset" }.to_owned(),
            "unset",
            "1 shows the effects-grade tag",
        ),
    ] {
        let _ = writeln!(
            text,
            "{name}: effective {effective_value}; source {}; default {default}; accepted {accepted}",
            source(name)
        );
    }
    for spec in squad_protocol::parser::VARIABLE_INVENTORY {
        let name = spec.name.as_str();
        let value = match spec.name {
            squad_protocol::parser::VariableName::Rounds => config.defaults.rounds,
            squad_protocol::parser::VariableName::GrillRounds => config.defaults.grill_rounds,
            squad_protocol::parser::VariableName::NegotiateRounds => {
                config.defaults.negotiate_rounds
            }
            squad_protocol::parser::VariableName::ReadbackRounds => config.defaults.readback_rounds,
            squad_protocol::parser::VariableName::DebugRounds => config.defaults.debug_rounds,
            squad_protocol::parser::VariableName::PrdHumanReview => {
                config.defaults.prd_human_review
            }
            squad_protocol::parser::VariableName::TuneGenerations => {
                config.defaults.tune_generations
            }
            squad_protocol::parser::VariableName::CensusPasses => config.defaults.census_passes,
        };
        let _ = writeln!(
            text,
            "SQUAD_{name} seed: {value} (default {}, range {}..={}; stored {name} takes precedence) — {}",
            spec.default, spec.min, spec.max, spec.description
        );
        let _ = writeln!(
            text,
            "SQUAD_{name}: effective {value}; source {}; default {}; accepted {}..={}",
            source(&format!("SQUAD_{name}")),
            spec.default,
            spec.min,
            spec.max
        );
    }
    for agent in &config.agents {
        let variable = format!(
            "SQUAD_REASONING_EFFORT_{}",
            agent.nick.as_str().to_uppercase()
        );
        let value = agent.reasoning_effort.map_or_else(
            || "unset".to_owned(),
            |effort| format!("{effort:?}").to_lowercase(),
        );
        let _ = writeln!(
            text,
            "{variable}: effective {value}; source {}; default unset; accepted low, medium, high",
            source(&variable)
        );
    }
    text
}

#[cfg(test)]
mod tests {
    #[test]
    fn summary_names_one_next_step_or_ready() {
        assert_eq!(
            summary("Overall: PASS\n", 0),
            "Checks passed: run `squad`.\n"
        );
        assert_eq!(
            summary(
                "A: PASS\nB: FAIL - x\nFix: do b.\nC: FAIL - y\nFix: do c.\nOverall: FAIL\n",
                1
            ),
            "Most important next step: do b. Then rerun `squad doctor`.\n"
        );
        assert!(summary("Overall: FAIL\n", 1).contains("first FAIL above"));
    }

    use super::*;
    #[test]
    fn database_cache_and_logging_failures_have_fixes() {
        let root = tempfile::tempdir().unwrap();
        let env = std::collections::BTreeMap::from([
            ("HOME".into(), root.path().to_str().unwrap().into()),
            ("OPENROUTER_API_KEY".into(), "offline-fixture-key".into()),
        ]);
        let mut options = LoadOptions::from_environment(root.path().into(), &env);
        options.data_dir = Some(root.path().into());
        let effective = EffectiveEnvironment::load(&options, &env);
        let config = effective.validate(&options);
        assert!(config.is_ok());
        std::fs::write(root.path().join("squad.db"), "not a database").unwrap();
        std::fs::write(root.path().join("logs"), "not a directory").unwrap();
        let report = run(&config, &options, &effective, &|_| None, false, None, false);
        assert_eq!(report.code, 1);
        let lines: Vec<_> = report.text.lines().collect();
        for label in [
            "Diagnostics: FAIL",
            "Model resolution: FAIL",
            "Logging: FAIL",
        ] {
            let i = lines
                .iter()
                .position(|line| line.starts_with(label))
                .expect(&report.text);
            let block = lines[i + 1..]
                .iter()
                .take_while(|line| !line.contains(": FAIL - "))
                .copied()
                .collect::<Vec<_>>();
            assert!(
                block.iter().any(|line| line.starts_with("1. Recommended")),
                "{}",
                report.text
            );
            assert!(
                block.iter().any(|line| line.starts_with("Fix:")),
                "{}",
                report.text
            );
        }
        assert!(!report.text.contains("offline-fixture-key"));
    }

    #[test]
    fn colour_tiers_and_no_color_precedence() {
        for (term, colorterm, no_color, expected) in [
            ("xterm", "", "", Colour::Ansi16),
            ("xterm-256color", "", "", Colour::Ansi256),
            ("xterm", "truecolor", "", Colour::TrueColor),
            ("xterm", "24bit", "", Colour::TrueColor),
            ("xterm", "truecolor", "1", Colour::None),
            ("dumb", "", "", Colour::None),
        ] {
            let env = |name: &str| {
                Some(OsString::from(match name {
                    "TERM" => term,
                    "COLORTERM" => colorterm,
                    "NO_COLOR" => no_color,
                    _ => "",
                }))
            };
            assert_eq!(colour(&env), expected);
        }
    }
    #[test]
    fn force_color_depth_and_no_color_precedence() {
        for (value, expected) in [
            ("1", Colour::Ansi16),
            ("2", Colour::Ansi256),
            ("3", Colour::TrueColor),
        ] {
            let environment = |name: &str| (name == "FORCE_COLOR").then(|| OsString::from(value));
            assert_eq!(colour(&environment), expected);
            let environment = |name: &str| match name {
                "FORCE_COLOR" => Some(OsString::from(value)),
                "NO_COLOR" => Some(OsString::from("yes")),
                _ => None,
            };
            assert_eq!(colour(&environment), Colour::None);
        }
    }
    #[test]
    fn failure_continues_independent_checks() {
        let temp = tempfile::tempdir().unwrap();
        let blocker = temp.path().join("file");
        std::fs::write(&blocker, "fixture").unwrap();
        let mut options =
            LoadOptions::from_environment(temp.path().to_owned(), &Default::default());
        options.data_dir = Some(blocker);
        let effective = EffectiveEnvironment::load(&options, &Default::default());
        let report = run(
            &Err(vec![ConfigError::MissingApiKey]),
            &options,
            &effective,
            &|_| None,
            false,
            Some((80, 24)),
            true,
        );
        assert_eq!(report.code, 1);
        assert!(report.text.contains("No OpenRouter key is configured."));
        assert!(report.text.contains("Credential presence: FAIL - missing"));
        assert!(report.text.contains("Data directory: FAIL"));
        assert!(report.text.contains("Terminal capabilities:"));
        assert!(report.text.contains("SQUAD_REASONING_EFFORT_<NICK>"));
    }
}
