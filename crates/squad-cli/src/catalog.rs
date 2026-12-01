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

/// Words that say how a model is packaged, not what it is.
const GENERIC: &[&str] = &[
    "it",
    "instruct",
    "chat",
    "preview",
    "free",
    "reasoning",
    "latest",
    "vl",
    "omni",
    "thinking",
    "base",
    "exp",
    "beta",
    "online",
    "turbo",
    "pro",
    "plus",
    "max",
];

fn is_size(token: &str) -> bool {
    // 30b, a3b, 3.5, v1.0: numbers a model name carries, never its identity.
    let token = token.trim_start_matches(['a', 'v']);
    let body = token.strip_suffix(['b', 'm']).unwrap_or(token);
    body.chars().any(|c| c.is_ascii_digit()) && body.chars().all(|c| c.is_ascii_digit() || c == '.')
}

/// The name part of an id as lowercase words: `nvidia/nemotron-3-nano:free` -> `nemotron`, `nano`.
fn name_words(id: &str) -> (Vec<String>, Vec<String>) {
    let name = id
        .rsplit('/')
        .next()
        .unwrap_or(id)
        .split(':')
        .next()
        .unwrap_or(id)
        .trim_start_matches('~')
        .to_ascii_lowercase();
    let tokens: Vec<String> = name
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect();
    let words = tokens
        .iter()
        .filter(|t| {
            !is_size(t)
                && !GENERIC.contains(&t.as_str())
                && t.chars().any(|c| c.is_ascii_alphabetic())
        })
        .map(|t| t.replace('.', ""))
        .collect();
    let sizes = tokens
        .iter()
        .filter(|t| is_size(t) && t.ends_with(['b', 'm']))
        .cloned()
        .collect();
    (words, sizes)
}

/// A readable local name for a model with no curated nickname, such as `nano` for
/// `nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free`. A family shared by several models
/// (every `nemotron`) is told apart by its next word; clashes take the model size or a number.
pub fn derive_nick(
    id: &str,
    taken: &std::collections::BTreeSet<String>,
    shared_family: bool,
) -> String {
    let (words, sizes) = name_words(id);
    let mut options: Vec<String> = Vec::new();
    if let Some(first) = words.first() {
        if shared_family && words.len() > 1 {
            options.push(words[1].clone());
            options.push(format!("{}_{}", words[0], words[1]));
        } else {
            options.push(first.clone());
        }
        if let Some(size) = sizes.first() {
            options.push(format!("{first}_{size}"));
        }
        if let Some(second) = words.get(1) {
            options.push(format!("{first}_{second}"));
        }
    }
    let valid = |n: &str| n.parse::<squad_protocol::config::Nick>().is_ok();
    options
        .into_iter()
        .find(|n| valid(n) && !taken.contains(n))
        .unwrap_or_else(|| {
            let base = words.first().map_or("model", String::as_str);
            (2..)
                .map(|i| format!("{base}{i}"))
                .find(|n| valid(n) && !taken.contains(n))
                .expect("numbered nick")
        })
}

/// Preserve familiar nicknames; new public IDs receive unique valid, readable local names.
pub fn picker_candidates(catalog: &LoadedCatalog) -> Vec<squad_protocol::roster::PickerCandidate> {
    let defaults = squad_protocol::roster::picker_candidates();
    let mut used = defaults
        .iter()
        .map(|c| c.nick.clone())
        .collect::<std::collections::BTreeSet<_>>();
    let mut families = std::collections::BTreeMap::<String, usize>::new();
    for model in &catalog.candidates {
        if let Some(first) = name_words(&model.model_id).0.first() {
            *families.entry(first.clone()).or_default() += 1;
        }
    }
    let mut result = Vec::new();
    for (i, model) in catalog.candidates.iter().enumerate() {
        let known = defaults.iter().find(|c| c.id == model.model_id);
        let nick = known.map(|c| c.nick.clone()).unwrap_or_else(|| {
            let shared = name_words(&model.model_id)
                .0
                .first()
                .is_some_and(|f| families.get(f).copied().unwrap_or(0) > 1);
            derive_nick(&model.model_id, &used, shared)
        });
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
    if matches!(
        catalog.status,
        squad_agents::catalog::Status::Disabled { .. }
    ) && base.trim_end_matches('/') != "https://openrouter.ai/api/v1"
    {
        // A custom provider keeps its own list; nothing is fetched from OpenRouter.
        let count = catalog.candidates.len();
        return format!(
            "Using the model list on this computer ({count} free models); it is not fetched for a custom provider."
        );
    }
    catalog.status.to_string()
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
