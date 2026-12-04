//! Cache-only inspection; no runtime lock, network requests or billed probes.
use crate::export::open_readonly;
use squad_protocol::config::SquadConfig;
use std::{fmt::Write, path::Path};

pub fn run(data_dir: &Path, config: Option<&SquadConfig>) -> Result<String, String> {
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
        let _ = writeln!(
            text,
            "{nick} ({role}): {configured} -> {resolved} free={free} readiness={}",
            checks
                .get(&resolved)
                .map_or("not checked", |c| c.status.label())
        );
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
        let _ = writeln!(text, "Judge selection: {}", config.judge.model);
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
