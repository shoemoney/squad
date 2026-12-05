//! Cache-only inspection; no runtime lock, network requests or billed probes.
use crate::export::open_readonly;
use squad_protocol::config::SquadConfig;
use std::{fmt::Write, path::Path};

/// Only parsed model identifiers are eligible for a configuration diagnostic;
/// opaque values and credential/header syntax remain private.
fn model_label(value: &str) -> &str {
    let mut parts = value.split('/');
    let valid = matches!((parts.next(),parts.next(),parts.next()),(Some(a),Some(b),None) if !a.is_empty()&&!b.is_empty()
        && [a,b].iter().all(|part|!part.to_ascii_lowercase().starts_with("sk-")&&part.bytes().all(|c|c.is_ascii_alphanumeric()||b"-_.:".contains(&c))));
    if valid {
        value
    } else {
        "[opaque model argument withheld]"
    }
}
pub fn configured_model<'a>(
    config: &'a SquadConfig,
    nick: Option<&squad_protocol::config::Nick>,
) -> &'a str {
    model_label(
        nick.and_then(|nick| {
            config
                .agents
                .iter()
                .find(|agent| agent.nick == *nick)
                .map(|agent| agent.model.as_str())
        })
        .unwrap_or(&config.judge.model),
    )
}

pub fn run(data_dir: &Path, config: Option<&SquadConfig>) -> Result<String, String> {
    project(data_dir, config, false)
}
/// Doctor is a diagnostic projection; it does not expose provider-owned saved strings.
pub fn diagnostic(data_dir: &Path, config: Option<&SquadConfig>) -> Result<String, String> {
    project(data_dir, config, true)
}
fn project(
    data_dir: &Path,
    config: Option<&SquadConfig>,
    diagnostic: bool,
) -> Result<String, String> {
    if !data_dir.join("squad.db").exists() {
        return Ok(crate::failure::render(
            squad_protocol::ErrorCode::MODEL_UNAVAILABLE,
            "No cached model snapshot exists.",
        ));
    }
    let db = open_readonly(data_dir).map_err(|_| "Could not read model cache.".to_owned())?;
    let mut query = db.prepare("SELECT nick,requested_slug,resolved_slug,role,pricing_json FROM models ORDER BY CASE role WHEN 'member' THEN 0 ELSE 1 END,roster_order").map_err(|_| "Could not read model cache.".to_owned())?;
    let rows = query
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|_| "Could not read model cache.".to_owned())?;
    let checks = config
        .map(squad_core::ping::cached_readiness)
        .unwrap_or_default();
    let mut text = String::from("MODEL READINESS (7-day contest check)\n");
    let mut any_free = false;
    for row in rows {
        let (nick, configured, resolved, role, pricing) =
            row.map_err(|_| "Could not read model cache.".to_owned())?;
        let free =
            squad_protocol::pricing_is_free(&serde_json::from_str(&pricing).unwrap_or_default());
        any_free |= free;
        if !diagnostic {
            let _ = writeln!(
                text,
                "{nick} ({role}): {configured} -> {resolved} free={free} readiness={}",
                checks
                    .get(&resolved)
                    .map_or("not checked", |c| c.status.label())
            );
            continue;
        }
        // Cache text is not a public argument. Reconstruct only entries proved
        // equal to the parsed configuration; do not reflect provider identities.
        let own = config.and_then(|config| {
            if role == "judge" && configured == config.judge.model {
                Some(("judge".to_owned(), config.judge.model.as_str(), "judge"))
            } else {
                config
                    .agents
                    .iter()
                    .find(|agent| {
                        agent.nick.as_str() == nick && agent.model == configured && role == "member"
                    })
                    .map(|agent| (agent.nick.to_string(), agent.model.as_str(), "member"))
            }
        });
        if let Some((nick, configured, role)) = own {
            let configured = model_label(configured);
            let target = if resolved == configured {
                configured
            } else {
                "[provider resolution withheld]"
            };
            let _ = writeln!(
                text,
                "{nick} ({role}): {configured} -> {target} free={free} readiness={}",
                checks
                    .get(configured)
                    .map_or("not checked", |c| c.status.label())
            );
        } else {
            text.push_str("Cached model entry differs from current configuration; private saved values withheld.\n");
        }
    }
    if any_free {
        let _ = writeln!(text, "{}", squad_core::ping::FREE_NOTICE);
    }
    if text == "MODEL READINESS (7-day contest check)\n" {
        text.push_str(&crate::failure::render(
            squad_protocol::ErrorCode::MODEL_UNAVAILABLE,
            "No cached model snapshot exists.",
        ));
    }
    if let Some(config) = config {
        let _ = writeln!(text, "Judge selection: {}", configured_model(config, None));
        let _ = writeln!(
            text,
            "Judge fallbacks: {}",
            config
                .judge
                .conflict_fallbacks
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
        for agent in &config.agents {
            if !text.lines().any(|line| {
                line.starts_with(&format!("{} (member): {} ->", agent.nick, agent.model))
            }) {
                let _ = writeln!(
                    text,
                    "{}: {}",
                    agent.nick,
                    crate::failure::render(
                        squad_protocol::ErrorCode::MODEL_UNAVAILABLE,
                        "Cached model resolution no longer matches the configured roster."
                    )
                );
            }
        }
    }
    Ok(text)
}
