//! Startup reachability, with durable success caching and ordinary probe accounting.
use crate::{resolution::ResolutionPersistence, room::RoomError};
use serde::{Deserialize, Serialize};
use squad_agents::{
    openrouter::{OpenRouterClient, TransportError},
    resolver::{PinnedModel, ProbeAttempt, ResolutionSnapshot, ResolutionStore},
};
use squad_protocol::{ErrorCode, config::SquadConfig};
use squad_store::Store;
use std::time::{Duration, Instant};

pub const FREE_NOTICE: &str = "Using free models. Have fun, but they are limited and not reliable.";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResult {
    pub nick: String,
    pub model: String,
    pub free: bool,
    /// True only when endpoint metadata resolved the model and its price.
    #[serde(default)]
    pub price_known: bool,
    pub ok: bool,
    pub detail: String,
    pub response: Option<String>,
    pub latency_ms: u64,
    pub cached_age_seconds: Option<u64>,
}
/// Why a model did not answer, in the terms a person can act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    /// Rate limited: the model is fine, the provider is busy.
    Busy,
    /// The key is not allowed to use it.
    NoAccess,
    /// A paid model on a key with no credits.
    NeedsCredits,
    /// The provider has no model with this name.
    NotFound,
    TimedOut,
    /// A paid model that was not checked because paid checks were not approved.
    NotChecked,
    Other,
}
impl FailureKind {
    /// Read the kind back from a result's detail text, which always opens with it.
    pub fn from_detail(d: &str) -> Self {
        if d.starts_with("rate limited") {
            Self::Busy
        } else if d.starts_with("no access; needs credits") {
            Self::NeedsCredits
        } else if d.starts_with("no access") {
            Self::NoAccess
        } else if d.starts_with("not found") {
            Self::NotFound
        } else if d.starts_with("timed out") {
            Self::TimedOut
        } else if d.contains("paid scan not approved") {
            Self::NotChecked
        } else {
            Self::Other
        }
    }
    /// Two or three words for a table cell.
    pub fn short(self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::NoAccess => "no access",
            Self::NeedsCredits => "needs credits",
            Self::NotFound => "not found",
            Self::TimedOut => "timed out",
            Self::NotChecked => "not checked",
            Self::Other => "error",
        }
    }
    /// One true sentence about what happened, with no instruction in it.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Busy => "OpenRouter says this model is busy (rate limited) right now.",
            Self::NoAccess => "OpenRouter would not let your key use this model.",
            Self::NeedsCredits => "This model is paid and your OpenRouter account has no credits.",
            Self::NotFound => "OpenRouter has no model by this name any more.",
            Self::TimedOut => "The model did not answer in time.",
            Self::NotChecked => "Paid models were not checked, so nothing is known about this one.",
            Self::Other => "OpenRouter returned an error for this model.",
        }
    }
    /// Only a busy provider is worth retrying unchanged; the rest need a different choice.
    pub fn temporary(self) -> bool {
        matches!(self, Self::Busy | Self::TimedOut)
    }
}
impl PingResult {
    /// `None` when the model answered.
    pub fn failure(&self) -> Option<FailureKind> {
        (!self.ok).then(|| FailureKind::from_detail(&self.detail))
    }
    pub fn line(&self) -> String {
        format!(
            "{}{}: {}",
            self.nick,
            if self.free { " [free]" } else { "" },
            self.detail
        )
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PingReport {
    pub models: Vec<PingResult>,
    pub notice: Option<String>,
}
impl PingReport {
    pub fn can_continue(&self) -> bool {
        self.models.iter().any(|m| m.nick != "judge" && m.ok)
            && self.models.iter().any(|m| m.nick == "judge" && m.ok)
    }
    pub fn failed(&self) -> bool {
        self.models.iter().any(|m| !m.ok)
    }
    pub fn error(&self) -> RoomError {
        RoomError::new(
            ErrorCode::MODEL_UNAVAILABLE,
            serde_json::to_string(self).expect("ping report"),
        )
    }
}
fn reason(error: &TransportError) -> &'static str {
    match error.http_status() {
        Some(402) => "no access; needs credits on your OpenRouter account",
        Some(429) => "rate limited (not a broken model); wait and retry, or use another model",
        Some(401 | 403) => "no access; check your OpenRouter key and model access",
        Some(404) => "not found; OpenRouter has no model with this name",
        _ => match error {
            TransportError::ModelNotFound => "not found; OpenRouter has no model with this name",
            TransportError::Deadline
            | TransportError::FirstTokenTimeout
            | TransportError::IdleTimeout => "timed out; retry or choose another model",
            _ => "provider error; retry or choose another model",
        },
    }
}

pub async fn check(
    client: &OpenRouterClient,
    config: &SquadConfig,
    snapshot: &ResolutionSnapshot,
    store: &Store,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> Result<PingReport, RoomError> {
    if !config.ping.enabled {
        let models = snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
            .map(|seat| {
                let mut update = seat.clone();
                update.error = Some("check skipped".into());
                progress(&update);
                PingResult {
                    nick: seat.nick.clone(),
                    model: seat
                        .model
                        .as_ref()
                        .map_or_else(|| seat.configured.clone(), |m| m.id.clone()),
                    free: seat.free,
                    price_known: seat.model.is_some(),
                    ok: true,
                    detail: "check skipped".into(),
                    response: None,
                    latency_ms: 0,
                    cached_age_seconds: None,
                }
            })
            .collect::<Vec<_>>();
        let notice = models.iter().any(|m| m.free).then(|| FREE_NOTICE.into());
        return Ok(PingReport { models, notice });
    }
    let root = config
        .data_dir
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
        .and_then(std::path::Path::parent)
        .unwrap_or(&config.data_dir);
    let cache_store = squad_store::model_ping::PingCache::open(&root.join("model-ping.db"))?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::new(ErrorCode::CONFIG_INVALID, "Invalid daily limit"))?;
    if config.ping.enabled {
        for seat in snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
        {
            let mut waiting = seat.clone();
            waiting.error = Some("waiting for ping".into());
            progress(&waiting);
        }
    }
    let results = futures::future::join_all(snapshot.members.iter().chain(std::iter::once(&snapshot.judge)).map(|seat| { let cache_store = &cache_store; async move {
        let model = seat.model.as_ref();
        let mut result = PingResult {
            nick: seat.nick.clone(), model: model.map_or_else(|| seat.configured.clone(), |m| m.id.clone()),
            free: seat.free, price_known: model.is_some(), ok: false, detail: String::new(), response: None, latency_ms: 0, cached_age_seconds: None,
        };
        let now = chrono::Utc::now().timestamp();
        let endpoint = cache_scope(config);
        let id = result.model.clone();
        let cached = cache_store.cached(&endpoint,&id)?;
        if let Some((at, response)) = cached.filter(|(at,_)| !config.ping.force && now.checked_sub(*at).is_some_and(|age| age >= 0 && (age as u64) < config.ping.cache_ttl_seconds)) {
            let age = (now-at) as u64;
            result.ok = true; result.detail = format!("ok (checked {} min ago)",age/60);
            result.cached_age_seconds = Some(age); result.response = Some(config.openrouter_api_key.redact(&response));
        } else if let Some(model) = model {
            let tokens = (if model.supports_reasoning() { 2048 } else { 16 }).min(model.output_limit);
            let mut ledger = ResolutionPersistence::new(store.clone(), max)?;
            let nick = format!("ping:{}",seat.nick);
            match ledger.before_probe(&nick, &model.id, 1, tokens) {
                Err(error) => result.detail = format!("budget/accounting refused; {error}"),
                Ok(()) => {
                    let start = Instant::now();
                    let response = client.ping(&model.id, tokens, model.lowest_reasoning_effort(), Duration::from_secs(config.ping.timeout_seconds)).await;
                    result.latency_ms = start.elapsed().as_millis() as u64;
                    let mut attempt = ProbeAttempt::capture(tokens, &response);
                    for value in [&mut attempt.generation_id,&mut attempt.response_model,&mut attempt.error].into_iter().flatten() {
                        *value=config.openrouter_api_key.redact(value);
                    }
                    if model.is_free() || matches!(&response, Err(error) if matches!(error.http_status(),Some(401|403|404|429))) {
                        let usage = attempt.usage.get_or_insert_with(Default::default);
                        usage.cost.get_or_insert(0.0);
                        usage.prompt_tokens.get_or_insert(0); usage.completion_tokens.get_or_insert(0); usage.total_tokens.get_or_insert(0);
                    }
                    ledger.after_probe(&nick, &model.id, 1, &attempt)?;
                    match response {
                        Ok(value) => {
                            if let Some(content) = visible_content(&value) {
                                let content=config.openrouter_api_key.redact(content);
                                result.ok = true; result.response = Some(content.clone());
                                result.detail = format!("ok ({} ms)",result.latency_ms);
                                let endpoint = cache_scope(config); let id = model.id.clone();
                                cache_store.save(&endpoint,&id,now,&content)?;
                            } else { result.detail = "provider error (empty answer); retry or choose another model".into(); }
                        }
                        Err(error) => result.detail = reason(&error).into(),
                    }
                }
            }
        } else {
            result.detail = match seat.probes.iter().rev().find_map(|p|p.error.as_deref()) {
                Some(s) if s.contains("402") => "no access; needs credits on your OpenRouter account",
                Some(s) if s.contains("429") => "rate limited (not a broken model); wait and retry",
                Some(s) if s.contains("401") || s.contains("403") => "no access; check your OpenRouter key",
                Some(s) if s.contains("Deadline") || s.contains("Timeout") => "timed out; retry resolution",
                Some(s) if !s.contains("404") => "provider error; retry resolution",
                _ => "not found; OpenRouter has no model with this name",
            }.into();
        }
        // A forced failure invalidates any earlier pass; failures never become cache entries.
        if !result.ok {
            let endpoint = cache_scope(config); let id = result.model.clone();
            cache_store.remove(&endpoint,&id)?;
        }
        let mut update = seat.clone();
        update.error = Some(result.detail.clone()); // progress carries the human-readable ping status
        if !result.ok { update.model = None; }
        progress(&update);
        Ok::<_,RoomError>(result)
    }})).await.into_iter().collect::<Result<Vec<_>,_>>()?;
    let notice = results.iter().any(|m| m.free).then(|| FREE_NOTICE.into());
    Ok(PingReport {
        models: results,
        notice,
    })
}

/// Doctor uses the same store, lock, resolution and accounting as room startup.
pub async fn diagnose(config: &SquadConfig) -> Result<PingReport, RoomError> {
    diagnose_with_progress(config, &|_| {}).await
}
pub async fn diagnose_with_progress(
    config: &SquadConfig,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> Result<PingReport, RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let _lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
        .map_err(|e| RoomError::new(ErrorCode::UNAVAILABLE, e.to_string()))?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::new(ErrorCode::CONFIG_INVALID, "Invalid daily budget"))?;
    let mut persistence = ResolutionPersistence::new(store.clone(), max)?;
    let client = crate::room::configured_client(config)?;
    let snapshot = squad_agents::resolver::resolve_persisted_with_progress(
        &client,
        config,
        chrono::Utc::now().timestamp() as u64,
        &mut persistence,
        progress,
    )
    .await
    .map_err(|e| RoomError::new(ErrorCode::MODEL_UNAVAILABLE, e.to_string()))?;
    check(&client, config, &snapshot, &store, progress).await
}

fn cache_scope(config: &SquadConfig) -> String {
    use sha2::{Digest, Sha256};
    let credential = config
        .openrouter_api_key
        .authorization_header()
        .expect("validated header");
    format!(
        "{}:{:x}",
        config.openrouter_base_url,
        Sha256::digest(credential.as_bytes())
    )
}

fn visible_content(value: &serde_json::Value) -> Option<&str> {
    value
        .pointer("/choices/0/message/content")
        .and_then(serde_json::Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

#[cfg(test)]
mod tests {
    #[test]
    fn visible_content_accepts_punctuation_and_capitals_but_rejects_empty() {
        for content in ["ping", "Ping.", "PING!"] {
            let value = serde_json::json!({"choices":[{"message":{"content":content}}]});
            assert_eq!(super::visible_content(&value), Some(content));
        }
        for value in [
            serde_json::json!({"choices":[{"message":{"content":" "}}]}),
            serde_json::json!({"choices":[{"message":{"content":null}}]}),
        ] {
            assert_eq!(super::visible_content(&value), None);
        }
    }
}
