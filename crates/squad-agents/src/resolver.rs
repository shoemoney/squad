//! Concrete identity resolution and bounded cache repair. Persistence belongs to the router.
use crate::openrouter::{OpenRouterClient, StreamEvent, TransportError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use squad_protocol::config::{ConfigError, SquadConfig};
use std::{collections::BTreeMap, sync::Mutex};

/// Durable entries are scoped to the provider endpoint and exact alias.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AliasCacheEntry {
    pub model: Model,
    pub resolved_at: u64,
}

pub const CACHE_MAX_AGE_SECONDS: u64 = 24 * 60 * 60;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub context_length: u32,
    pub output_limit: u32,
    pub supported_parameters: Vec<String>,
    pub reasoning_efforts: Vec<String>,
    pub pricing: Value,
}
impl Model {
    pub fn is_free(&self) -> bool {
        squad_protocol::pricing_is_free(&self.pricing)
    }
    pub fn supports_structured_output(&self) -> bool {
        ["response_format", "structured_outputs"]
            .iter()
            .all(|parameter| self.supported_parameters.iter().any(|p| p == parameter))
    }
    pub fn supports_reasoning(&self) -> bool {
        self.supported_parameters.iter().any(|p| p == "reasoning")
    }
    pub fn lowest_reasoning_effort(&self) -> Option<&str> {
        if !self.supports_reasoning() {
            return None;
        }
        ["none", "minimal", "low", "medium", "high", "xhigh"]
            .into_iter()
            .find(|effort| self.reasoning_efforts.iter().any(|e| e == effort))
            .or(Some("low"))
    }
}
pub type Catalog = BTreeMap<String, Model>;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogSnapshot {
    pub fetched_at: u64,
    pub models: Catalog,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PinnedModel {
    pub nick: String,
    pub configured: String,
    pub model: Option<Model>,
    pub error: Option<String>,
    pub probes: Vec<ProbeAttempt>,
    #[serde(default)]
    pub free: bool,
}
/// Safe provider metadata retained for router-owned probe accounting. No output
/// or reasoning text is retained in startup snapshots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeAttempt {
    pub max_tokens: u32,
    pub generation_id: Option<String>,
    pub response_model: Option<String>,
    pub usage: Option<crate::openrouter::Usage>,
    // Only the current transport result can establish that it did not send.
    #[serde(skip)]
    pub proved_unsent: bool,
    pub error: Option<String>,
}
impl ProbeAttempt {
    pub fn capture(max_tokens: u32, result: &Result<Value, TransportError>) -> Self {
        let failed_receipt = result
            .as_ref()
            .err()
            .and_then(TransportError::provider_raw)
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok());
        let value = result.as_ref().ok().or(failed_receipt.as_ref());
        Self {
            max_tokens,
            generation_id: value
                .and_then(|v| v.get("id"))
                .and_then(Value::as_str)
                .map(str::to_owned),
            response_model: value
                .and_then(|v| v.get("model"))
                .and_then(Value::as_str)
                .map(str::to_owned),
            usage: value
                .and_then(|v| v.get("usage"))
                .and_then(|v| serde_json::from_value(v.clone()).ok()),
            proved_unsent: matches!(result, Err(TransportError::RequestNotSent)),
            error: result.as_ref().err().map(ToString::to_string),
        }
    }
}
impl PinnedModel {
    pub fn response_mismatch(&self, response_model: &str) -> Option<String> {
        let pinned = &self.model.as_ref()?.id;
        // A "~" alias is served by a concrete model; the usage record names it.
        (pinned != response_model && !(pinned.starts_with('~') && !response_model.starts_with('~')))
            .then(|| {
                format!(
                    "MODEL_IDENTITY_MISMATCH {}: pinned {pinned}, response {response_model}",
                    self.nick
                )
            })
    }
    pub fn observe(&self, event: &StreamEvent) -> Option<String> {
        if let StreamEvent::Metadata {
            response_model: Some(model),
            ..
        } = event
        {
            self.response_mismatch(model)
        } else {
            None
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResolutionSnapshot {
    pub catalog: CatalogSnapshot,
    pub cached: bool,
    pub members: Vec<PinnedModel>,
    pub judge: PinnedModel,
    pub diagnostics: Vec<String>,
}
/// Adapter must atomically persist catalog and role-aware identities together.
/// Alias probes use the same router-owned admission and accounting hooks.
pub trait ResolutionStore {
    type Error;
    fn before_probe(
        &mut self,
        _nick: &str,
        _configured: &str,
        _attempt: u32,
        _max_tokens: u32,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    /// Admit using explicit prices and return the bound used for the hold.
    fn before_priced_probe(
        &mut self,
        nick: &str,
        configured: &str,
        attempt: u32,
        max_tokens: u32,
        pricing: &Value,
    ) -> Result<Option<Value>, Self::Error> {
        let Some(ceiling) = squad_protocol::provider_price_ceiling(pricing) else {
            return Ok(None);
        };
        self.before_probe(nick, configured, attempt, max_tokens)?;
        Ok(Some(ceiling))
    }
    fn after_probe(
        &mut self,
        _nick: &str,
        _configured: &str,
        _attempt: u32,
        _probe: &ProbeAttempt,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn cached_alias(
        &self,
        _provider: &str,
        _alias: &str,
    ) -> Result<Option<AliasCacheEntry>, Self::Error> {
        Ok(None)
    }
    fn save_alias(
        &mut self,
        _provider: &str,
        _alias: &str,
        _entry: &AliasCacheEntry,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
    fn remove_alias(&mut self, _provider: &str, _alias: &str) -> Result<(), Self::Error> {
        Ok(())
    }
    fn cached_catalog(&self) -> Result<Option<CatalogSnapshot>, Self::Error>;
    fn save_resolution(&mut self, snapshot: &ResolutionSnapshot) -> Result<(), Self::Error>;
}
// Only synchronous persistence hooks hold this lock; network futures never do.
// Each seat retains its own nick/attempt accounting while requests overlap.
struct SharedStore<'a, S>(&'a Mutex<&'a mut S>);
impl<S: ResolutionStore> ResolutionStore for SharedStore<'_, S> {
    type Error = S::Error;
    fn before_probe(
        &mut self,
        nick: &str,
        alias: &str,
        attempt: u32,
        tokens: u32,
    ) -> Result<(), Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .before_probe(nick, alias, attempt, tokens)
    }
    fn before_priced_probe(
        &mut self,
        nick: &str,
        alias: &str,
        attempt: u32,
        tokens: u32,
        pricing: &Value,
    ) -> Result<Option<Value>, Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .before_priced_probe(nick, alias, attempt, tokens, pricing)
    }
    fn after_probe(
        &mut self,
        nick: &str,
        alias: &str,
        attempt: u32,
        probe: &ProbeAttempt,
    ) -> Result<(), Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .after_probe(nick, alias, attempt, probe)
    }
    fn cached_alias(
        &self,
        provider: &str,
        alias: &str,
    ) -> Result<Option<AliasCacheEntry>, Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cached_alias(provider, alias)
    }
    fn save_alias(
        &mut self,
        provider: &str,
        alias: &str,
        entry: &AliasCacheEntry,
    ) -> Result<(), Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .save_alias(provider, alias, entry)
    }
    fn remove_alias(&mut self, provider: &str, alias: &str) -> Result<(), Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove_alias(provider, alias)
    }
    fn cached_catalog(&self) -> Result<Option<CatalogSnapshot>, Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cached_catalog()
    }
    fn save_resolution(&mut self, snapshot: &ResolutionSnapshot) -> Result<(), Self::Error> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .save_resolution(snapshot)
    }
}
#[derive(Debug)]
pub enum ResolutionError {
    Catalog(TransportError),
    InvalidCatalog,
    Persistence,
    Configuration(ConfigError),
}
impl std::fmt::Display for ResolutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Catalog(error) => write!(f, "MODEL_RESOLUTION_FAILED catalog: {error}"),
            Self::Persistence => f.write_str("Model resolution persistence unavailable"),
            Self::InvalidCatalog => f.write_str("MODEL_RESOLUTION_FAILED invalid catalog"),
            Self::Configuration(error) => error.fmt(f),
        }
    }
}
impl ResolutionError {
    pub fn public_cause(&self) -> squad_protocol::PublicCause {
        use squad_protocol::PublicCause;
        match self {
            Self::Catalog(error) => error.public_cause(),
            Self::InvalidCatalog => PublicCause::source(
                "OpenRouter returned a model catalog that could not be read safely.",
            ),
            Self::Persistence => {
                PublicCause::source("The model-resolution record could not be saved.")
            }
            Self::Configuration(error) => error.public_cause(),
        }
    }
}
impl std::error::Error for ResolutionError {}

pub fn normalize_catalog(value: Value) -> Result<Catalog, ResolutionError> {
    let entries = value
        .get("data")
        .and_then(Value::as_array)
        .ok_or(ResolutionError::InvalidCatalog)?;
    let mut models = Catalog::new();
    for entry in entries {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| s.contains('/') && !s.is_empty())
            .ok_or(ResolutionError::InvalidCatalog)?;
        let number = |value: Option<&Value>| {
            value
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
        };
        let context_length =
            number(entry.get("context_length")).ok_or(ResolutionError::InvalidCatalog)?;
        let context_length = number(entry.pointer("/top_provider/context_length"))
            .map_or(context_length, |provider| context_length.min(provider));
        let output_limit = number(entry.pointer("/top_provider/max_completion_tokens"))
            .unwrap_or(context_length)
            .min(context_length);
        let strings = |key: &str| {
            entry
                .get(key)
                .and_then(Value::as_array)
                .map(|v| {
                    v.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let model = Model {
            id: id.to_owned(),
            context_length,
            output_limit,
            supported_parameters: strings("supported_parameters"),
            reasoning_efforts: strings("supported_reasoning_efforts"),
            pricing: entry.get("pricing").cloned().unwrap_or(Value::Null),
        };
        if models.insert(id.to_owned(), model).is_some() {
            return Err(ResolutionError::InvalidCatalog);
        }
    }
    Ok(models)
}
fn transient(error: &TransportError) -> bool {
    matches!(error, TransportError::Network | TransportError::Deadline)
        || matches!(error.http_status(), Some(429 | 500..=599))
}
pub async fn acquire_catalog(
    client: &OpenRouterClient,
    cache: Option<&CatalogSnapshot>,
    now: u64,
) -> Result<(CatalogSnapshot, bool), ResolutionError> {
    for attempt in 1..=3 {
        match client.fetch_catalog().await {
            Ok(value) => {
                return Ok((
                    CatalogSnapshot {
                        fetched_at: now,
                        models: normalize_catalog(value)?,
                    },
                    false,
                ));
            }
            Err(error) if transient(&error) && attempt < 3 => continue,
            Err(error) => {
                if transient(&error)
                    && let Some(cache) = cache.filter(|c| {
                        now.checked_sub(c.fetched_at)
                            .is_some_and(|age| age <= CACHE_MAX_AGE_SECONDS)
                    })
                {
                    return Ok((cache.clone(), true));
                }
                return Err(ResolutionError::Catalog(error));
            }
        }
    }
    unreachable!()
}

async fn pin<S: ResolutionStore>(
    client: &OpenRouterClient,
    catalog: &Catalog,
    nick: &str,
    configured: &str,
    variable: &str,
    direct_alias: bool,
    store: &mut S,
) -> Result<PinnedModel, ResolutionError> {
    if !configured.starts_with('~') {
        let Some(model) = catalog.get(configured).filter(|m| !m.id.starts_with('~')) else {
            return Ok(PinnedModel {
                nick: nick.into(),
                configured: configured.into(),
                model: None,
                error: Some("not found; OpenRouter has no model with this name".into()),
                probes: vec![],
                free: false,
            });
        };
        return Ok(PinnedModel {
            nick: nick.to_owned(),
            configured: configured.to_owned(),
            model: Some(model.clone()),
            error: None,
            probes: Vec::new(),
            free: model.is_free(),
        });
    }
    // Where no identity probe may be sent (startup checks off: `squad send`, `run plan`),
    // a listed "~" alias is priced from its own listing entry (exact id), like any
    // concrete id, and is sent as-is, so the quote needs no request. The served concrete
    // model is recorded from the usage response at settlement.
    if direct_alias && let Some(model) = catalog.get(configured).filter(|m| m.id == configured) {
        return Ok(PinnedModel {
            nick: nick.to_owned(),
            configured: configured.to_owned(),
            model: Some(model.clone()),
            error: None,
            probes: Vec::new(),
            free: model.is_free(),
        });
    }
    let effort = catalog
        .get(configured)
        .and_then(Model::lowest_reasoning_effort);
    let ceiling = if let Some(model) = catalog.get(configured) {
        store
            .before_priced_probe(nick, configured, 1, 16, &model.pricing)
            .ok()
            .flatten()
    } else {
        None
    };
    let Some(ceiling) = ceiling else {
        return Ok(PinnedModel {
            nick: nick.into(),
            configured: configured.into(),
            model: None,
            error: Some(
                "MODEL_RESOLUTION_FAILED: no enforceable probe price or admission refused. Refresh the catalog, choose a priced concrete model, or cancel".into(),
            ),
            probes: vec![],
            free: false,
        });
    };
    let priced_client = client
        .clone()
        .with_price_limits(std::collections::BTreeMap::from([(
            configured.into(),
            ceiling,
        )]));
    let mut response = priced_client
        .probe_alias_with_reasoning(configured, 16, effort)
        .await;
    let mut probes = vec![ProbeAttempt::capture(16, &response)];
    store
        .after_probe(nick, configured, 1, &probes[0])
        .map_err(|_| ResolutionError::Persistence)?;
    if matches!(&response, Err(e) if e.http_status() == Some(400))
        && let Some(model) = catalog.get(configured)
        && let Some(ceiling) = store
            .before_priced_probe(nick, configured, 2, 2048, &model.pricing)
            .ok()
            .flatten()
    {
        response = client
            .clone()
            .with_price_limits(std::collections::BTreeMap::from([(
                configured.into(),
                ceiling,
            )]))
            .probe_alias_with_reasoning(configured, 2048, effort)
            .await;
        probes.push(ProbeAttempt::capture(2048, &response));
        store
            .after_probe(nick, configured, 2, &probes[1])
            .map_err(|_| ResolutionError::Persistence)?;
    }
    let model = response
        .as_ref()
        .ok()
        .and_then(|v| v.get("model"))
        .and_then(Value::as_str)
        .filter(|id| !id.starts_with('~'))
        .and_then(|id| catalog.get(id))
        .cloned();
    let error = model.is_none().then(|| format!("MODEL_RESOLUTION_FAILED {variable}: alias {configured} has no validated concrete target"));
    Ok(PinnedModel {
        nick: nick.to_owned(),
        configured: configured.to_owned(),
        model: model.clone(),
        error,
        free: model.as_ref().is_some_and(Model::is_free),
        probes,
    })
}
/// TTL zero is an explicit refresh for the next model-using startup.
async fn pin_cached<S: ResolutionStore>(
    client: &OpenRouterClient,
    catalog: &Catalog,
    selection: (&str, &str, &str),
    policy: (&str, u64, u64),
    direct_alias: bool,
    store: &mut S,
) -> Result<PinnedModel, ResolutionError> {
    let (nick, configured, variable) = selection;
    let (provider, now, ttl) = policy;
    let listed = direct_alias && catalog.get(configured).is_some_and(|m| m.id == configured);
    if configured.starts_with('~') && !listed {
        let cached = store
            .cached_alias(provider, configured)
            .map_err(|_| ResolutionError::Persistence)?;
        // A cached alias target must still be listed: a delisted slug would fail
        // every call with COST_UNKNOWN until the TTL expires, so re-resolve once.
        if let Some(model) = cached
            .filter(|entry| {
                !entry.model.id.starts_with('~')
                    && now
                        .checked_sub(entry.resolved_at)
                        .is_some_and(|age| age < ttl)
            })
            .and_then(|entry| catalog.get(&entry.model.id).cloned())
        {
            return Ok(PinnedModel {
                nick: nick.into(),
                configured: configured.into(),
                model: Some(model.clone()),
                error: None,
                probes: vec![],
                free: model.is_free(),
            });
        }
    }
    let pinned = pin(
        client,
        catalog,
        nick,
        configured,
        variable,
        direct_alias,
        store,
    )
    .await?;
    if configured.starts_with('~') && !listed {
        if let Some(model) = &pinned.model {
            store
                .save_alias(
                    provider,
                    configured,
                    &AliasCacheEntry {
                        model: model.clone(),
                        resolved_at: now,
                    },
                )
                .map_err(|_| ResolutionError::Persistence)?;
        } else {
            store
                .remove_alias(provider, configured)
                .map_err(|_| ResolutionError::Persistence)?;
        }
    }
    Ok(pinned)
}

/// Refresh only the failed alias. Frozen work bindings remain immutable; the
/// repaired cache is consumed by the next room startup, without replaying work.
pub async fn refresh_failed_alias<S: ResolutionStore>(
    client: &OpenRouterClient,
    config: &SquadConfig,
    failed_model: &str,
    now: u64,
    store: &mut S,
) -> Result<(), ResolutionError> {
    let mut aliases = std::collections::BTreeSet::new();
    let mut affected = Vec::new();
    for (nick, alias) in config
        .agents
        .iter()
        .map(|a| (a.nick.as_str(), a.model.as_str()))
        .chain(std::iter::once(("judge", config.judge.model.as_str())))
    {
        if !alias.starts_with('~') || !aliases.insert(alias) {
            continue;
        }
        let entry = store
            .cached_alias(&config.openrouter_base_url, alias)
            .map_err(|_| ResolutionError::Persistence)?;
        if !entry.is_some_and(|entry| entry.model.id == failed_model) {
            continue;
        }
        store
            .remove_alias(&config.openrouter_base_url, alias)
            .map_err(|_| ResolutionError::Persistence)?;
        affected.push((nick, alias));
    }
    if affected.is_empty() {
        return Ok(());
    }
    let (catalog, _) = acquire_catalog(client, None, now).await?;
    for (nick, alias) in affected {
        pin_cached(
            client,
            &catalog.models,
            (nick, alias, "alias"),
            (&config.openrouter_base_url, now, 0),
            false,
            store,
        )
        .await?;
    }
    Ok(())
}

struct VolatileStore;
impl ResolutionStore for VolatileStore {
    type Error = ();
    fn cached_catalog(&self) -> Result<Option<CatalogSnapshot>, ()> {
        Ok(None)
    }
    fn save_resolution(&mut self, _: &ResolutionSnapshot) -> Result<(), ()> {
        Ok(())
    }
}
pub async fn resolve(
    client: &OpenRouterClient,
    config: &SquadConfig,
    cache: Option<&CatalogSnapshot>,
    now: u64,
) -> Result<ResolutionSnapshot, ResolutionError> {
    resolve_inner(
        client,
        config,
        cache,
        now,
        &mut VolatileStore,
        &|_| {},
        (true, false),
    )
    .await
}
pub async fn resolve_persisted<S: ResolutionStore>(
    client: &OpenRouterClient,
    config: &SquadConfig,
    now: u64,
    store: &mut S,
) -> Result<ResolutionSnapshot, ResolutionError> {
    resolve_persisted_with_progress(client, config, now, store, &|_| {}).await
}
/// Reports each completed seat immediately; snapshot order remains roster order.
pub async fn resolve_persisted_with_progress<S: ResolutionStore>(
    client: &OpenRouterClient,
    config: &SquadConfig,
    now: u64,
    store: &mut S,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> Result<ResolutionSnapshot, ResolutionError> {
    resolve_persisted_directly(client, config, now, store, progress, false).await
}
/// As `resolve_persisted_with_progress`; with `direct_alias`, a listed "~" alias is priced
/// from its own listing entry and used as-is, so no identity probe request is sent.
pub async fn resolve_persisted_directly<S: ResolutionStore>(
    client: &OpenRouterClient,
    config: &SquadConfig,
    now: u64,
    store: &mut S,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
    direct_alias: bool,
) -> Result<ResolutionSnapshot, ResolutionError> {
    let cache = store
        .cached_catalog()
        .map_err(|_| ResolutionError::Persistence)?;
    let snapshot = resolve_inner(
        client,
        config,
        cache.as_ref(),
        now,
        store,
        progress,
        (!config.ping.enabled, direct_alias),
    )
    .await?;
    store
        .save_resolution(&snapshot)
        .map_err(|_| ResolutionError::Persistence)?;
    Ok(snapshot)
}
async fn resolve_inner<S: ResolutionStore>(
    client: &OpenRouterClient,
    config: &SquadConfig,
    cache: Option<&CatalogSnapshot>,
    now: u64,
    store: &mut S,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
    (strict, direct_alias): (bool, bool),
) -> Result<ResolutionSnapshot, ResolutionError> {
    let (catalog, cached) = acquire_catalog(client, cache, now).await?;
    if strict {
        for (variable, selection) in config
            .agents
            .iter()
            .map(|a| {
                (
                    format!("SQUAD_MODEL_{}", a.nick.as_str().to_uppercase()),
                    a.model.as_str(),
                )
            })
            .chain(std::iter::once((
                "SQUAD_JUDGE_MODEL".into(),
                config.judge.model.as_str(),
            )))
        {
            if !selection.starts_with('~') && !catalog.models.contains_key(selection) {
                return Err(ResolutionError::Configuration(ConfigError::UnknownModel {
                    variable,
                    slug: selection.into(),
                }));
            }
        }
    }
    let selections: Vec<_> = config
        .agents
        .iter()
        .map(|member| {
            (
                member.nick.as_str(),
                member.model.as_str(),
                format!("SQUAD_MODEL_{}", member.nick.as_str().to_uppercase()),
            )
        })
        .chain(std::iter::once((
            "judge",
            config.judge.model.as_str(),
            "SQUAD_JUDGE_MODEL".into(),
        )))
        .collect();
    let shared = Mutex::new(store);
    // Duplicate aliases (often a member and the judge) share the newly saved
    // cache entry, as they did in the serial path. TTL zero explicitly probes.
    let alias_locks: BTreeMap<_, _> = selections
        .iter()
        .filter(|(_, model, _)| model.starts_with('~'))
        .map(|(_, model, _)| (*model, tokio::sync::Mutex::new(())))
        .collect();
    // join_all drains all dispatched probes even if a persistence hook fails,
    // so every admitted response can still be accounted for.
    let results = futures::future::join_all(selections.iter().map(|(nick, model, variable)| {
        let shared = &shared;
        let catalog = &catalog.models;
        let alias_lock = (config.alias_cache_ttl_seconds > 0)
            .then(|| alias_locks.get(model))
            .flatten();
        async move {
            let _alias_guard = match alias_lock {
                Some(lock) => Some(lock.lock().await),
                None => None,
            };
            let result = pin_cached(
                client,
                catalog,
                (nick, model, variable),
                (
                    &config.openrouter_base_url,
                    now,
                    config.alias_cache_ttl_seconds,
                ),
                direct_alias,
                &mut SharedStore(shared),
            )
            .await;
            if let Ok(pinned) = &result {
                progress(pinned);
            }
            result
        }
    }))
    .await;
    let mut members = results.into_iter().collect::<Result<Vec<_>, _>>()?;
    // selections always appends the judge; join_all preserves its length, and
    // collect propagated every failed result before reaching this pop.
    let judge = members.pop().expect("judge selection");
    let mut diagnostics = Vec::new();
    if cached {
        diagnostics.push(
            "WARNING: using cached OpenRouter catalog after three transient failures".to_owned(),
        );
    }
    for pinned in members.iter().chain(std::iter::once(&judge)) {
        diagnostics.push(format!(
            "{} selection={} concrete={} catalog_at={} cached={}{}",
            pinned.nick,
            if pinned.configured.starts_with('~') {
                "alias"
            } else {
                "concrete"
            },
            pinned
                .model
                .as_ref()
                .map(|m| m.id.as_str())
                .unwrap_or("offline"),
            catalog.fetched_at,
            cached,
            pinned
                .error
                .as_ref()
                .map(|e| format!(" {e}"))
                .unwrap_or_default()
        ));
    }
    Ok(ResolutionSnapshot {
        catalog,
        cached,
        members,
        judge,
        diagnostics,
    })
}
