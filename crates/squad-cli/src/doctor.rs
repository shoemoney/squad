//! `squad doctor`: what Squad would use, and (online) whether each model can be priced.
use crate::{
    config::{self, Config, LoadOptions},
    money::{fmt_usd, usd_up},
    openrouter,
};
use std::collections::BTreeMap;

pub async fn run(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
) -> (String, u8) {
    run_with_seats(options, env, online, false).await
}

pub async fn run_with_seats(
    options: &LoadOptions,
    env: &BTreeMap<String, String>,
    online: bool,
    seats: bool,
) -> (String, u8) {
    let mut text = String::from("Squad doctor\n");
    let mut failed = false;
    let mut line = |label: &str, ok: Option<bool>, detail: String| {
        let tag = match ok {
            Some(true) => "OK  ",
            Some(false) => "FAIL",
            None => "info",
        };
        text.push_str(&format!("{tag} {label}: {detail}\n"));
        if ok == Some(false) {
            failed = true;
        }
    };
    let file = config::select_file(options, env);
    match &file {
        Ok(Some(path)) => line("Env file", Some(true), path.display().to_string()),
        Ok(None) => line(
            "Env file",
            None,
            "none found (using the process environment and defaults); `squad setup` creates one"
                .into(),
        ),
        Err(error) => line("Env file", Some(false), error.to_string()),
    }
    if seats && let Some(path) = config::seats_file(env) {
        line("Seat configuration file", None, path.display().to_string());
    }
    let mut next = "Fix the failure (recommended): squad setup".to_owned();
    let loaded = config::load(options, env);
    let cfg = match &loaded {
        Ok(cfg) => Some(cfg),
        Err(errors) => {
            for error in errors {
                let seat_error = matches!(
                    error,
                    config::ConfigError::UnknownCli(_)
                        | config::ConfigError::BadSeat(_)
                        | config::ConfigError::CliBin(_)
                        | config::ConfigError::CliModel(_)
                        | config::ConfigError::CliSetting(_)
                        | config::ConfigError::UnknownCliKey(_, _)
                ) || matches!(error,
                    config::ConfigError::EnvFileUnreadable(p)
                    | config::ConfigError::EnvFileNotFound(p)
                    | config::ConfigError::EnvFileSyntax { path: p, .. }
                    if Some(p) == config::seats_file(env).as_ref());
                if seats
                    && seat_error
                    && let Some(path) = config::seats_file(env)
                {
                    next = format!(
                        "Fix seat configuration (recommended): edit {} and correct the reported line or process setting",
                        path.display()
                    );
                }
                line("Configuration", Some(false), error.to_string());
            }
            None
        }
    };
    if let Some(cfg) = cfg {
        line(
            "OPENROUTER_API_KEY",
            Some(true),
            format!("set ({} characters)", cfg.api_key.expose().chars().count()),
        );
        for member in &cfg.members {
            line(
                &format!("Member {}", member.nick),
                None,
                member.model.clone(),
            );
        }
        line("Squad Leader", None, cfg.leader.clone());
        line("Format repair model", None, cfg.format_model.clone());
        line(
            "Fallback models",
            None,
            if cfg.fallback_models.is_empty() {
                "none (SQUAD_FALLBACK_MODELS)".to_owned()
            } else {
                cfg.fallback_models.join(", ")
            },
        );
        line(
            "Daily cap",
            None,
            format!(
                "{} (SQUAD_DAILY_MAX_USD)",
                fmt_usd(usd_up(cfg.daily_max_usd))
            ),
        );
        line("Data directory", None, cfg.data_dir.display().to_string());
    }
    if seats
        && let Some(cfg) = cfg
        && let Some(action) = seat_checks(cfg, &mut line).await
    {
        next = action;
    }
    let presentation = squad_ui::accessibility::Presentation::detect();
    line(
        "Terminal",
        None,
        if presentation.fullscreen {
            "interactive; the full-screen UI will open".into()
        } else {
            "not an interactive terminal; run squad in a terminal window".into()
        },
    );
    if online {
        match cfg {
            None => line(
                "Online checks",
                Some(false),
                "skipped: fix the configuration first".into(),
            ),
            Some(cfg) => online_checks(cfg, &mut line).await,
        }
    } else {
        line("Online checks", None, "not run (use --online)".into());
    }
    text.push_str(if failed {
        "Overall: FAIL\n"
    } else {
        "Overall: PASS\n"
    });
    if seats {
        let action = if failed {
            next.as_str()
        } else {
            "Keep OpenRouter (recommended): run squad"
        };
        text.push_str(&format!("Next: {action}. Inspect again: squad doctor --seats. Exit: this command has finished.\n"));
    }
    (text, u8::from(failed))
}

async fn online_checks(cfg: &Config, line: &mut impl FnMut(&str, Option<bool>, String)) {
    let http = match openrouter::http_client() {
        Ok(http) => http,
        Err(e) => return line("Online checks", Some(false), e),
    };
    let catalog = match openrouter::fetch_catalog(&http, cfg).await {
        Ok(catalog) => catalog,
        Err(e) => return line("Model list", Some(false), e),
    };
    line(
        "Model list",
        Some(true),
        format!("{} priced models", catalog.0.len()),
    );
    let wanted = cfg
        .members
        .iter()
        .map(|m| (m.nick.as_str(), m.model.as_str()))
        .chain([
            ("leader", cfg.leader.as_str()),
            ("format", cfg.format_model.as_str()),
        ])
        .chain(cfg.fallback_models.iter().map(|m| ("fallback", m.as_str())));
    for (label, model) in wanted {
        match catalog.priced(model) {
            Ok(info) => line(
                &format!("Price of {label}"),
                Some(true),
                format!(
                    "{model}: ${:.2}/M in, ${:.2}/M out",
                    info.prompt * 1e6,
                    info.output_rate() * 1e6
                ),
            ),
            Err(error) => line(&format!("Price of {label}"), Some(false), error),
        }
    }
}

async fn seat_checks(
    cfg: &Config,
    line: &mut impl FnMut(&str, Option<bool>, String),
) -> Option<String> {
    use crate::cli_seats::{calls::CallCounter, detect};
    for note in &cfg.seat_notes {
        line("Seat configuration", None, note.clone());
    }
    if cfg.seats.is_empty() {
        line(
            "CLI seats",
            Some(true),
            "none configured; all seats on OpenRouter".into(),
        );
        return None;
    }
    line(
        "CLI seats",
        None,
        "foundations, nothing enabled; OpenRouter stays the default".into(),
    );
    if cfg.cli.off {
        line("Seat gate", None, "off; no probe or write allowed".into());
    }
    for (seat, kind) in &cfg.seats {
        let (pin, version) = match cfg.cli.pins.get(kind) {
            Some(p) => (
                if detect::pin_matches_async(*kind, p).await {
                    "confirmed"
                } else {
                    "unconfirmed"
                },
                p.version.as_str(),
            ),
            None => ("unconfirmed", "not pinned"),
        };
        line(
            &format!(
                "CLI seat for {}",
                seat.strip_prefix("member:")
                    .map(|n| format!("Member {n}"))
                    .unwrap_or_else(|| match seat.as_str() {
                        "leader" => "Squad Leader".into(),
                        "debate_a" => "Debater A".into(),
                        "debate_b" => "Debater B".into(),
                        "debate_judge" => "Debate judge".into(),
                        _ => seat.clone(),
                    })
            ),
            None,
            format!(
                "{} (configured); effective backend OpenRouter\n    Pin: {pin}; version: {version}\n    Checks: flags not probed; auth unknown\n    Admission: not admitted: {}\n    Seat next step: keep this seat on OpenRouter until admission proof is available",
                kind.bin_name(),
                kind.missing_proof()
            ),
        );
    }
    match CallCounter::open(&cfg.data_dir)
        .today(&tokio_util::sync::CancellationToken::new())
        .await
    {
        Ok(n) => line(
            "CLI calls today",
            None,
            format!(
                "{n} of {} (SQUAD_CLI_DAILY_MAX_CALLS)",
                cfg.cli.daily_max_calls
            ),
        ),
        Err(_) => {
            let path = cfg.data_dir.join("cli-calls.json");
            let action = format!(
                "Reset today's CLI count (recommended): delete {}",
                path.display()
            );
            line(
                "CLI calls today",
                Some(false),
                format!(
                    "record unreadable; CLI work is refused. {action}; keep OpenRouter; or exit."
                ),
            );
            return Some(action);
        }
    }
    None
}

#[cfg(test)]
mod seat_tests {
    use super::*;
    #[tokio::test]
    async fn no_seats_passes_and_fake_config_is_dark() {
        let t = tempfile::tempdir().unwrap();
        let mut env: BTreeMap<String, String> = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let opts = LoadOptions {
            working_dir: t.path().into(),
            env_file: None,
        };
        let (text, code) = run_with_seats(&opts, &env, false, true).await;
        assert_eq!(code, 0);
        assert!(text.contains("CLI seats: none configured; all seats on OpenRouter"));
        assert!(!t.path().join("data").exists());
        let path = config::seats_file(&env).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_SEAT_GPT".into(), "codex".into())]).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_LEADER_SEAT".into(), "kimi".into())]).unwrap();
        env.insert("SQUAD_SEATS_OFF".into(), "1".into());
        let (text, code) = run_with_seats(&opts, &env, false, true).await;
        assert_eq!(code, 0);
        assert!(text.contains("CLI seat for Member gpt: codex"));
        assert!(text.contains("not admitted:"));
        assert!(text.contains("auth unknown"));
        assert!(text.contains("flags not probed"));
        assert!(text.contains("0 of 200"));
        assert!(text.contains("CLI seat for Squad Leader: kimi"));
        assert_eq!(text.matches("Next:").count(), 1);
        assert_eq!(text.matches("Exit:").count(), 1);
        assert_eq!(
            text.lines().filter(|l| l.contains("Member gpt:")).count(),
            2
        );
        assert_eq!(text.matches("Seat next step:").count(), 2);
        assert!(!t.path().join("data").exists());
    }
    #[tokio::test]
    async fn seat_failures_recommend_the_file_or_counter_reset() {
        let t = tempfile::tempdir().unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            (
                "XDG_CONFIG_HOME".into(),
                t.path().join("config").display().to_string(),
            ),
            (
                "SQUAD_DATA_DIR".into(),
                t.path().join("data").display().to_string(),
            ),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let options = LoadOptions {
            env_file: None,
            working_dir: t.path().into(),
        };
        let path = config::seats_file(&env).unwrap();
        config::save_seat_lines(&path, &[("SQUAD_CLI_CODX_BIN".into(), "/opt/fake".into())])
            .unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains(&format!(
                "Next: Fix seat configuration (recommended): edit {}",
                path.display()
            )),
            "{text}"
        );
        assert!(!text.contains("Next: Fix the failure (recommended): squad setup"));
        std::fs::write(&path, "malformed line").unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(text.contains(&format!(
            "Next: Fix seat configuration (recommended): edit {}",
            path.display()
        )));
        std::fs::write(&path, "SQUAD_SEAT_GPT=codex\n").unwrap();
        std::fs::create_dir_all(t.path().join("data")).unwrap();
        let counter = t.path().join("data/cli-calls.json");
        std::fs::write(&counter, "corrupt").unwrap();
        let (text, code) = run_with_seats(&options, &env, false, true).await;
        assert_eq!(code, 1);
        assert!(
            text.contains(&format!(
                "Next: Reset today's CLI count (recommended): delete {}",
                counter.display()
            )),
            "{text}"
        );
        assert!(text.contains(
            "Seat next step: keep this seat on OpenRouter until admission proof is available"
        ));
        assert!(text.contains("\n    Pin:"));
        assert_eq!(std::fs::read_to_string(counter).unwrap(), "corrupt");
    }
    #[tokio::test]
    async fn ignored_launch_attempts_to_raise_limits_are_named() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(
            t.path().join(".env"),
            "SQUAD_CLI_DAILY_MAX_CALLS=9999\nSQUAD_SEATS_OFF=0\n",
        )
        .unwrap();
        let env = [
            ("HOME".into(), t.path().join("home").display().to_string()),
            ("OPENROUTER_API_KEY".into(), "fixture-abcdefgh".into()),
        ]
        .into();
        let (text, code) = run_with_seats(
            &LoadOptions {
                env_file: None,
                working_dir: t.path().into(),
            },
            &env,
            false,
            true,
        )
        .await;
        assert_eq!(code, 0);
        assert!(text.contains("Ignored SQUAD_CLI_DAILY_MAX_CALLS=9999"));
        assert!(text.contains("Ignored SQUAD_SEATS_OFF=0"));
    }
    #[tokio::test]
    async fn failure_recommends_setup_and_names_real_seat_path() {
        let t = tempfile::tempdir().unwrap();
        let env = [("HOME".into(), t.path().display().to_string())].into();
        let (text, code) = run_with_seats(
            &LoadOptions {
                working_dir: t.path().into(),
                env_file: None,
            },
            &env,
            false,
            true,
        )
        .await;
        assert_eq!(code, 1);
        assert!(text.contains("Next: Fix the failure (recommended): squad setup."));
        assert!(text.contains(config::seats_file(&env).unwrap().to_str().unwrap()));
        assert!(text.contains("Exit:"));
    }
}
