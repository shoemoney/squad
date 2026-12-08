//! Plain terminal output for credential-free discovery; no interactive screen.
use squad_agents::catalog::LoadedCatalog;
use squad_protocol::human_money::{Rounding, usd};
use std::fmt::Write;

pub fn render(catalog: &LoadedCatalog) -> String {
    let mut text = format!("{}\n", catalog.status);
    let _ = writeln!(
        text,
        "{} proven models listed",
        catalog
            .candidates
            .iter()
            .filter(|c| c.proven.as_ref().is_some_and(|p| p.complete()))
            .count()
    );
    for candidate in &catalog.candidates {
        let judge = if candidate.recommended_judge {
            " [judge]"
        } else {
            ""
        };
        let proven = if candidate.proven.as_ref().is_some_and(|p| p.complete()) {
            " [proven]"
        } else {
            ""
        };
        let _ = writeln!(text, "{}  FREE{judge}{proven}", candidate.model_id);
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
            let raw = words.first().map_or("model", String::as_str);
            let raw = raw.trim_start_matches(|c: char| !c.is_ascii_lowercase());
            // ASCII prefix plus the longest usize suffix fits the nickname limit.
            // Providers may supply a word that starts with digits or exceeds 32 bytes.
            let base = if raw.is_empty() { "model" } else { raw };
            let suffix_bytes = usize::MAX.to_string().len();
            let prefix: String = base
                .chars()
                .take(squad_protocol::constants::NICK_MAX_BYTES.saturating_sub(suffix_bytes))
                .collect();
            // BTreeSet length is allocation-bounded below isize::MAX; i + 2 fits
            // usize. len + 1 distinct valid candidates cannot all be in `taken`.
            (0..=taken.len())
                .map(|i| format!("{prefix}{}", i + 2))
                .find(|n| !taken.contains(n))
                .expect("more numbered nicknames than occupied names")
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
    for id in &catalog.proven {
        if result.iter().any(|candidate| &candidate.id == id) {
            continue;
        }
        let nick = derive_nick(id, &used, true);
        used.insert(nick.clone());
        result.push(squad_protocol::roster::PickerCandidate {
            id: id.clone(),
            nick,
            free: false,
            note: Some(
                "Complete contest proof; current price and health checked during scan".into(),
            ),
            order: result.len() as u32,
            hidden: false,
        });
    }
    for candidate in defaults.into_iter().filter(|candidate| !candidate.free) {
        if !result.iter().any(|existing| existing.id == candidate.id) {
            result.push(candidate);
        }
    }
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

/// Real transport is injected through the configured base URL; tests use loopback fixtures.
pub async fn prove(
    config: &squad_protocol::config::SquadConfig,
    free: bool,
    cheap: bool,
    ids: &[String],
    max_usd: Option<f64>,
) -> Result<String, String> {
    prove_with_progress(config, free, cheap, ids, max_usd, true).await
}

pub async fn prove_with_progress(
    config: &squad_protocol::config::SquadConfig,
    free: bool,
    cheap: bool,
    ids: &[String],
    max_usd: Option<f64>,
    progress: bool,
) -> Result<String, String> {
    prove_typed(config, free, cheap, ids, max_usd, progress)
        .await
        .map_err(|error| match error {
            ProofFailure::Retired(cause) => cause.report(),
            ProofFailure::Cancelled => "Model proof cancelled.".into(),
            ProofFailure::Other(diagnostic) => diagnostic,
        })
}

#[derive(Debug)]
pub enum ProofFailure {
    Cancelled,
    Retired(crate::failure::PublicCause),
    Other(String),
}

impl From<String> for ProofFailure {
    fn from(diagnostic: String) -> Self {
        Self::Other(diagnostic)
    }
}
impl From<&str> for ProofFailure {
    fn from(diagnostic: &str) -> Self {
        Self::Other(diagnostic.into())
    }
}

pub async fn prove_typed(
    config: &squad_protocol::config::SquadConfig,
    free: bool,
    cheap: bool,
    ids: &[String],
    max_usd: Option<f64>,
    progress: bool,
) -> Result<String, ProofFailure> {
    use squad_agents::readiness::{INPUT_TOKENS, Probe, TOKENS};
    if max_usd.is_some_and(|v| !v.is_finite() || v < 0.0) {
        return Err("--max-usd must be a finite nonnegative amount. Retry with a budget, use --free, or leave with Ctrl+C.".into());
    }
    if !free && !cheap && ids.is_empty() {
        return Err("Choose --free (recommended), --cheap --max-usd 0.25, or explicit model IDs with --max-usd. Ctrl+C leaves.".into());
    }
    let client = squad_agents::openrouter::OpenRouterClient::from_config(config)
        .map_err(|_| "Cannot configure proof provider.")?;
    let inventory = squad_agents::resolver::normalize_catalog(client.fetch_catalog().await.map_err(|_| "Cannot fetch provider inventory. Retry, use squad catalog for cached models, or leave.")?).map_err(|_| "Invalid provider inventory.")?;
    let mut models = Vec::new();
    for id in ids {
        use squad_agents::catalog::retirement::{ChoiceError, choose_typed};
        let chosen = choose_typed(id, &inventory, progress).map_err(|error| match error {
            ChoiceError::Cancelled => ProofFailure::Cancelled,
            ChoiceError::Unresolved(diagnostic) => {
                crate::failure::PublicCause::proof_retirement(id, inventory.contains_key(id))
                    .map_or(ProofFailure::Other(diagnostic), ProofFailure::Retired)
            }
        })?;
        let model = inventory.get(&chosen).ok_or_else(|| {
            format!("Unknown model {id}. Choose an ID from squad catalog, retry, or leave.")
        })?;
        models.push(model);
    }
    if free || cheap {
        models.extend(inventory.values().filter(|m| {
            // Bulk discovery never selects built-in retirements. Explicit IDs
            // pass through the labelled choice above, before any proof call.
            if squad_agents::catalog::retirement::reason(&m.id).is_some() {
                return false;
            }
            if free {
                return m.is_free();
            }
            prices(m).is_some_and(|p| p.cost(1_000_000, 1_000_000) <= 2.0)
        }));
    }
    models.sort_by_key(|m| &m.id);
    models.dedup_by_key(|m| &m.id);
    if models.iter().any(|m| !m.is_free()) && max_usd.is_none() {
        return Err("Paid proof requires --max-usd. Use --free (recommended), add --max-usd 0.25, or leave. No generations sent.".into());
    }
    let mut ledger = squad_core::ping::ProofLedger::open(config, &inventory).map_err(|e| format!("Proof accounting unavailable: {e}. Run squad doctor, choose a different data directory, or leave."))?;
    let mut remaining = max_usd.unwrap_or(0.0).min(config.budget.daily_max_usd);
    let mut output = format!(
        "Proof budget: at most {}; no automatic repair calls.\nMODEL  BALLOT  ATTACK  RULING  REVISE\n",
        usd(remaining, Rounding::Up)
    );
    let mut calls = 0usize;
    let mut known_cost = 0.0;
    let mut unknown_cost_calls = 0usize;
    let mut patch = serde_json::Map::new();
    for model in models {
        let price = prices(model).ok_or_else(|| {
            format!(
                "Unsupported pricing for {}; choose --free, another ID, or leave.",
                model.id
            )
        })?;
        let cap = price.cost(
            u64::from(INPUT_TOKENS),
            u64::from(TOKENS.min(model.output_limit)),
        );
        if !cap.is_finite() || cap * 4.0 > remaining + f64::EPSILON {
            let _ = writeln!(
                output,
                "{}  skipped (remaining budget insufficient)",
                model.id
            );
            continue;
        }
        if progress {
            eprintln!("Checking ballot, attack, ruling and revise: {}", model.id);
        }
        let mut passed = [false; 4];
        let mut stop_after_model = false;
        for (index, probe) in Probe::ALL.into_iter().enumerate() {
            remaining = (remaining - cap).max(0.0);
            let result = ledger.probe(&client, config, model, probe).await.map_err(|e| format!("Proof admission refused: {e}. Run squad doctor, choose fewer models, or leave."))?;
            calls += 1;
            // Provider receipts remain authoritative, including failed calls.
            // Only an absent cost on a catalog-free model is known zero.
            let reported_cost = squad_agents::resolver::ProbeAttempt::capture(
                squad_agents::readiness::TOKENS.min(model.output_limit),
                &result,
            )
            .usage
            .and_then(|usage| usage.cost);
            let normalized_cost = match reported_cost {
                Some(cost) if cost.is_finite() && cost >= 0.0 => Some(cost),
                None if model.is_free() => Some(0.0),
                _ => None,
            };
            match normalized_cost {
                Some(cost) => known_cost += cost,
                None => unknown_cost_calls += 1,
            }
            if model.is_free() && normalized_cost.is_none_or(|cost| cost > 0.0) {
                output.push_str(&crate::failure::proof_failure(
                    if normalized_cost.is_some() {
                        "A free-model proof reported a nonzero charge; checks stopped."
                    } else {
                        "The free-model proof returned an invalid cost receipt; checks stopped."
                    },
                    normalized_cost.map_or(
                        crate::failure::Charge::Unknown,
                        crate::failure::Charge::Known,
                    ),
                ));
                stop_after_model = true;
                break;
            }
            if let Ok(value) = result {
                passed[index] = value
                    .pointer("/choices/0/message/content")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|raw| probe.valid(raw));
                // Stop on unexpectedly high or unknown paid charges rather than authorizing another call.
                if !model.is_free() {
                    let billed = value
                        .pointer("/usage/cost")
                        .and_then(serde_json::Value::as_f64);
                    if billed.is_none_or(|v| !v.is_finite() || v < 0.0 || v > cap) {
                        output.push_str(&crate::failure::proof_failure("The paid-model proof returned a missing or invalid final cost receipt; checks stopped.", crate::failure::Charge::Unknown));
                        stop_after_model = true;
                        break;
                    }
                }
            } else if !model.is_free() {
                if let Err(error) = result.as_ref() {
                    output.push_str(&crate::failure::proof_transport_failure(
                        error,
                        normalized_cost,
                    ));
                }
                stop_after_model = true;
                break;
            }
        }
        let _ = writeln!(
            output,
            "{}  {}  {}  {}  {}",
            model.id, passed[0], passed[1], passed[2], passed[3]
        );
        let proof = squad_agents::catalog::Proof {
            squad_version: Some(env!("CARGO_PKG_VERSION").into()),
            ballot: passed[0],
            attack: passed[1],
            ruling: passed[2],
            revise: passed[3],
            checked: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        };
        patch.insert(model.id.clone(), serde_json::json!({"proven":proof}));
        if stop_after_model {
            break;
        }
    }
    let _ = writeln!(
        output,
        "\nUsage: {calls} calls; known cost {}; unknown-cost calls: {unknown_cost_calls}",
        usd(known_cost, Rounding::Nearest)
    );
    output.push_str("\nRFC 7396 JSON merge patch for catalog.json:\n");
    output.push_str(
        &serde_json::to_string_pretty(&serde_json::json!({"proof_version":1,"models":patch}))
            .map_err(|_| "Cannot render proof patch.")?,
    );
    output.push_str("\nNext: review and apply the patch (recommended), prove more IDs with a budget, or leave.\n");
    Ok(output)
}
fn prices(model: &squad_agents::resolver::Model) -> Option<squad_store::accounting::CatalogPrices> {
    squad_store::accounting::CatalogPrices::for_model(
        &model.id,
        &model.pricing,
        &model.supported_parameters,
    )
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picker_uses_discovered_inventory_without_resurrecting_retired_free_models() {
        let catalog = LoadedCatalog {
            proven: Default::default(),
            candidates: vec![squad_agents::catalog::Candidate {
                proven: None,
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

#[cfg(test)]
mod hostile_nick_tests {
    use super::*;
    #[test]
    fn hostile_model_names_always_produce_bounded_valid_unique_nicks() {
        for name in [
            "x".repeat(10000),
            "123llama".into(),
            "😀".into(),
            "1.2.3".into(),
        ] {
            let mut taken = std::collections::BTreeSet::new();
            for _ in 0..20 {
                let nick = derive_nick(&name, &taken, false);
                assert!(
                    nick.parse::<squad_protocol::config::Nick>().is_ok(),
                    "{nick}"
                );
                assert!(taken.insert(nick));
            }
        }
    }
}
