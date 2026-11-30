//! Plain terminal output for credential-free discovery; no interactive screen.
use squad_agents::catalog::LoadedCatalog;
use std::fmt::Write;

pub fn render(catalog: &LoadedCatalog) -> String {
    let mut text = format!("{}\n", catalog.status);
    for candidate in &catalog.candidates {
        let judge = if candidate.recommended_judge {
            " [judge]"
        } else {
            ""
        };
        let _ = writeln!(text, "{}  FREE{judge}", candidate.model_id);
        if let Some(note) = &candidate.note {
            let _ = writeln!(text, "  {note}");
        }
    }
    text
}

/// Preserve familiar nicknames; new public IDs receive unique valid local names.
pub fn picker_candidates(catalog: &LoadedCatalog) -> Vec<squad_protocol::roster::PickerCandidate> {
    let defaults = squad_protocol::roster::picker_candidates();
    let mut used = defaults
        .iter()
        .filter(|c| !c.free)
        .map(|c| c.nick.clone())
        .collect::<std::collections::BTreeSet<_>>();
    let mut result = Vec::new();
    for (i, model) in catalog.candidates.iter().enumerate() {
        let known = defaults.iter().find(|c| c.id == model.model_id);
        let mut nick = known
            .map(|c| c.nick.clone())
            .unwrap_or_else(|| format!("free{}", i + 1));
        while used.contains(&nick) {
            nick.push('x');
        }
        used.insert(nick.clone());
        result.push(squad_protocol::roster::PickerCandidate {
            id: model.model_id.clone(),
            nick,
            free: model.free,
            note: model.note.clone(),
            order: i as u32,
            hidden: false,
        });
    }
    result.extend(defaults.into_iter().filter(|c| !c.free));
    result
}

/// Custom providers use local catalog copies, keeping offline rooms offline.
pub async fn for_setup(
    options: &squad_protocol::config::LoadOptions,
    environment: &std::collections::BTreeMap<String, String>,
    base: &str,
) -> LoadedCatalog {
    let effective = squad_protocol::config::EffectiveEnvironment::load(options, environment);
    let root = effective
        .data_dir(options)
        .unwrap_or_else(|_| options.working_dir.clone());
    // Startup may already have selected a session. Discovery belongs to the
    // installation root, just like the shared ping cache, not to each room.
    let root = root
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
        .and_then(std::path::Path::parent)
        .unwrap_or(&root)
        .to_path_buf();
    let mut load = squad_agents::catalog::LoadOptions::new(root);
    let test_urls = test_urls(environment);
    load.enabled = effective.catalog_enabled()
        && (base.trim_end_matches('/') == "https://openrouter.ai/api/v1" || test_urls.is_some());
    load_catalog(&load, environment).await
}

/// Share explicit test transport across setup, startup and keyless catalog commands.
pub async fn load_catalog(
    options: &squad_agents::catalog::LoadOptions,
    environment: &std::collections::BTreeMap<String, String>,
) -> LoadedCatalog {
    if let Some((models, hints)) = test_urls(environment) {
        squad_agents::catalog::load_from_urls(options, models, hints).await
    } else if environment.contains_key("SQUAD_TEST_CATALOG_MODELS_URL")
        || environment.contains_key("SQUAD_TEST_CATALOG_HINTS_URL")
    {
        // Invalid test overrides must never fall through to public networking.
        let mut local = options.clone();
        local.enabled = false;
        squad_agents::catalog::load(&local).await
    } else {
        squad_agents::catalog::load(options).await
    }
}

/// Test-only endpoints require both URLs and loopback hosts. No credentials are sent.
fn test_urls(env: &std::collections::BTreeMap<String, String>) -> Option<(&str, &str)> {
    let models = env.get("SQUAD_TEST_CATALOG_MODELS_URL")?;
    let hints = env.get("SQUAD_TEST_CATALOG_HINTS_URL")?;
    for value in [models, hints] {
        let url = reqwest::Url::parse(value).ok()?;
        let local = url.host_str().is_some_and(|h| {
            h == "localhost"
                || h.trim_matches(['[', ']'])
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        });
        if !local
            || !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return None;
        }
    }
    Some((models, hints))
}
pub fn status_line(catalog: &LoadedCatalog, base: &str) -> String {
    if let squad_agents::catalog::Status::Disabled { count } = catalog.status {
        format!(
            "Using local catalog: {count} free models; updates disabled{}",
            if base.trim_end_matches('/') != "https://openrouter.ai/api/v1" {
                " for custom provider"
            } else {
                ""
            }
        )
    } else {
        format!("Model catalog: {}", catalog.status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picker_uses_discovered_inventory_without_resurrecting_retired_free_models() {
        let catalog = LoadedCatalog {
            candidates: vec![squad_agents::catalog::Candidate {
                model_id: "new/model:free".into(),
                free: true,
                note: None,
                order: None,
                hidden: false,
                recommended_judge: true,
            }],
            status: squad_agents::catalog::Status::Disabled { count: 1 },
        };
        let picker = picker_candidates(&catalog);
        assert_eq!(picker.iter().filter(|c| c.free).count(), 1);
        assert_eq!(picker[0].id, "new/model:free");
        assert!(picker[0].note.is_none());
        assert!(
            picker[0]
                .nick
                .parse::<squad_protocol::config::Nick>()
                .is_ok()
        );
        assert!(
            !picker
                .iter()
                .any(|c| c.id == squad_protocol::roster::FREE_MODELS[0].model)
        );
        assert!(picker.iter().any(|c| !c.free));
    }
}
