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
    let loaded = config::load(options, env);
    let cfg = match &loaded {
        Ok(cfg) => Some(cfg),
        Err(errors) => {
            for error in errors {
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
