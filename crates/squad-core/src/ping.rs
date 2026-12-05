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

pub use squad_agents::readiness;
pub(crate) mod admitted;

pub const FREE_NOTICE: &str = "Using free models. Have fun, but they are limited and not reliable.";
const SELECTED_PRICE_CHOICES: &str = "[r] Retry scan (same cap, selected); [Esc] Back to choose a cheaper model, refresh prices, or cancel.";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResult {
    #[serde(default)]
    pub readiness: Option<squad_agents::readiness::Check>,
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
    /// Current metadata cannot establish a billable request's price.
    PriceUnavailable,
    NoProviderWithinPrice,
    TimedOut,
    /// A paid model that was not checked because paid checks were not approved.
    NotChecked,
    CheckBlocked,
    Connection,
    Overloaded,
    Unavailable,
    Rejected,
    BadResponse,
    Other,
}
impl FailureKind {
    /// Read the kind back from a result's detail text, which always opens with it.
    pub fn from_detail(d: &str) -> Self {
        if d.starts_with("budget/accounting refused") {
            Self::CheckBlocked
        } else if d.starts_with("connection failed") {
            Self::Connection
        } else if d.starts_with("overloaded") {
            Self::Overloaded
        } else if d.starts_with("temporarily unavailable") {
            Self::Unavailable
        } else if d.starts_with("request rejected") {
            Self::Rejected
        } else if d.starts_with("bad response") {
            Self::BadResponse
        } else if d.starts_with("rate limited") {
            Self::Busy
        } else if d.starts_with("no access; needs credits") {
            Self::NeedsCredits
        } else if d.starts_with("no access") {
            Self::NoAccess
        } else if d.starts_with("price unavailable") {
            Self::PriceUnavailable
        } else if d.starts_with("no provider within selected price") {
            Self::NoProviderWithinPrice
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
            Self::Busy => "request limit",
            Self::NoAccess => "no access",
            Self::NeedsCredits => "needs credits",
            Self::NotFound => "not found",
            Self::PriceUnavailable => "price unavailable",
            Self::NoProviderWithinPrice => "no provider at price",
            Self::TimedOut => "timed out",
            Self::NotChecked => "not checked",
            Self::CheckBlocked => "check blocked",
            Self::Connection => "cannot connect",
            Self::Overloaded => "model overloaded",
            Self::Unavailable => "unavailable now",
            Self::Rejected => "request rejected",
            Self::BadResponse => "unreadable reply",
            Self::Other => "no reason given",
        }
    }
    /// One true sentence about what happened, with no instruction in it.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Busy => "OpenRouter says this model is busy (rate limited) right now.",
            Self::NoAccess => "OpenRouter would not let your key use this model.",
            Self::NeedsCredits => "OpenRouter says this request needs account credits.",
            Self::NotFound => "OpenRouter has no model by this name any more.",
            Self::PriceUnavailable => {
                "No current price is known, so Squad did not send a model check."
            }
            Self::NoProviderWithinPrice => "No provider is available within the selected price.",
            Self::TimedOut => "The model did not answer in time.",
            Self::NotChecked => "Paid models were not checked, so nothing is known about this one.",
            Self::CheckBlocked => {
                "Squad blocked this check. Run squad doctor to check your budget and saved data."
            }
            Self::Connection => "Could not reach OpenRouter. Check your connection, then retry.",
            Self::Overloaded => {
                "Overloaded right now. Follow the provider retry time before retrying."
            }
            Self::Unavailable => {
                "Temporarily unavailable. Follow the provider retry time before retrying."
            }
            Self::Rejected => "Request rejected. Choose another model or check your key.",
            Self::BadResponse => "The answer could not be read. Retry or choose another model.",
            Self::Other => "OpenRouter gave no reason. Retry or choose another model.",
        }
    }
    /// Only a busy provider is worth retrying unchanged; the rest need a different choice.
    pub fn temporary(self) -> bool {
        matches!(
            self,
            Self::Busy | Self::TimedOut | Self::Overloaded | Self::Unavailable
        )
    }
}
impl PingResult {
    /// `None` when the model answered.
    pub fn contest_readiness(&self) -> squad_agents::readiness::Readiness {
        self.readiness
            .as_ref()
            .map_or(squad_agents::readiness::Readiness::Unknown, |c| c.status)
    }
    pub fn failure(&self) -> Option<FailureKind> {
        (!self.ok).then(|| FailureKind::from_detail(&self.detail))
    }
    pub fn short_reason(&self) -> String {
        if self.failure() == Some(FailureKind::Other)
            && let Some((_, tail)) = self.detail.split_once("(code ")
            && let Some((code, _)) = tail.split_once(')')
            && code.chars().all(|c| c.is_ascii_digit())
        {
            return format!("no reason ({code})");
        }
        self.failure()
            .map_or_else(|| "answered".into(), |k| k.short().into())
    }
    pub fn explanation(&self) -> String {
        if self.failure() == Some(FailureKind::NoProviderWithinPrice) {
            return format!(
                "{} {SELECTED_PRICE_CHOICES}",
                FailureKind::NoProviderWithinPrice.sentence()
            );
        }
        if self.detail.contains("ignored an implausible daily reset") {
            return "Daily free quota reached. Squad ignored an implausible reset time; retry later or choose another model.".into();
        }
        if self.detail.starts_with("no access; key rejected") {
            return "OpenRouter rejected this key. Replace or correct it before another model check.".into();
        }
        if self.detail == "no access; needs credits" && !self.price_known && !self.free {
            return "This paid model needs account credits. Add them at openrouter.ai/credits."
                .into();
        }
        if self.detail.contains("negative account balance") {
            return "OpenRouter blocks all models, free ones included, while your account balance is negative. Add credits.".into();
        }
        if self.free && self.failure() == Some(FailureKind::NeedsCredits) {
            return "OpenRouter is asking for account credits even for free models.".into();
        }
        if self.failure() == Some(FailureKind::Other)
            && self.detail.starts_with("OpenRouter gave no reason")
        {
            return format!(
                "{}. Retry or choose another model.",
                self.detail
                    .split(';')
                    .next()
                    .unwrap_or("OpenRouter gave no reason")
            );
        }
        self.failure()
            .map_or_else(|| "Answered".into(), |kind| kind.sentence().into())
    }
    pub fn line(&self) -> String {
        let nick = squad_protocol::public_failure::redact_text(&self.nick);
        if self.ok {
            let cache = self.cached_age_seconds.map_or_else(String::new, |age| {
                format!(" (checked {} min ago)", age / 60)
            });
            return format!("{nick}: the model check answered.{cache}");
        }
        let cause = if self.detail.starts_with("no access; key rejected") {
            "Key rejected; OpenRouter refused this key."
        } else {
            self.failure()
                .map_or("The model check did not complete.", FailureKind::sentence)
        };
        let recommended = match self.failure() {
            Some(FailureKind::NoAccess) => {
                "Inspect and correct the key/account permissions before another model check: https://openrouter.ai/settings"
            }
            Some(FailureKind::NeedsCredits) => {
                "Inspect credits and key limits without starting a call: https://openrouter.ai/settings/credits"
            }
            Some(FailureKind::TimedOut | FailureKind::Connection) => {
                "Inspect provider usage before considering another call: https://openrouter.ai/activity"
            }
            _ => "Inspect the local model list and settings without running checks: squad catalog",
        };
        let cost = if self
            .detail
            .starts_with("connection failed before a request was sent")
            || self.failure() == Some(FailureKind::NotChecked)
        {
            squad_protocol::public_failure::NO_MODEL_CHARGE
        } else {
            squad_protocol::public_failure::UNKNOWN_CHARGE
        };
        format!(
            "{nick}: {cause}\n1. Recommended: {recommended}\n2. Edit model settings locally; a later paid check needs separate approval.\n3. Exit; keep settings.\n{cost}"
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
    pub fn charge_message(&self) -> &'static str {
        if self
            .models
            .iter()
            .all(|model| model.failure() == Some(FailureKind::NotChecked))
        {
            squad_protocol::public_failure::NO_MODEL_CHARGE
        } else {
            squad_protocol::public_failure::UNKNOWN_CHARGE
        }
    }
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
        .with_public_cause(squad_protocol::PublicCause::ModelChecks {
            failures: self
                .models
                .iter()
                .filter_map(|model| {
                    let kind = model.failure()?;
                    use squad_protocol::ModelCheckFailure as K;
                    Some(squad_protocol::ModelCheckCause {
                        nick: model.nick.clone(),
                        kind: match kind {
                            FailureKind::Busy => K::Busy,
                            FailureKind::NoAccess => K::NoAccess,
                            FailureKind::NeedsCredits => K::NeedsCredits,
                            FailureKind::NotFound => K::NotFound,
                            FailureKind::PriceUnavailable => K::PriceUnavailable,
                            FailureKind::NoProviderWithinPrice => K::NoProviderWithinPrice,
                            FailureKind::TimedOut => K::TimedOut,
                            FailureKind::NotChecked => K::NotChecked,
                            FailureKind::CheckBlocked => K::CheckBlocked,
                            FailureKind::Connection => K::Connection,
                            FailureKind::Overloaded => K::Overloaded,
                            FailureKind::Unavailable => K::Unavailable,
                            FailureKind::Rejected => K::Rejected,
                            FailureKind::BadResponse => K::BadResponse,
                            FailureKind::Other => K::Other,
                        },
                    })
                })
                .collect(),
        })
    }
}
/// Classify sanitized transport or resolver text without displaying provider payloads or IDs.
pub fn failure_detail(status: Option<u16>, text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let reason = match status {
        Some(402) if lower.contains("negative") => {
            "no access; needs credits: negative account balance blocks all models, free ones included"
        }
        Some(402) => "no access; needs credits on your OpenRouter account",
        Some(401 | 403) => "no access; check your OpenRouter key and model access",
        Some(404) => "not found; OpenRouter has no model with this name",
        Some(429) => "rate limited; wait a minute, then retry",
        _ if lower.contains("overload") || lower.contains("capacity") => {
            "overloaded; wait a minute, then retry"
        }
        _ if lower.contains("timed out")
            || lower.contains("timeout")
            || lower.contains("deadline")
            || lower.contains("produced no output for")
            || lower.contains("sent no provider activity for")
            || status == Some(408)
            || status == Some(504) =>
        {
            "timed out; retry or choose another model"
        }
        Some(503) => "temporarily unavailable; wait a minute, then retry",
        _ if lower.contains("temporarily unavailable") => {
            "temporarily unavailable; wait a minute, then retry"
        }
        Some(400 | 422) => "request rejected; choose another model or check your key",
        _ if lower.contains("reject") => "request rejected; choose another model or check your key",
        _ if lower.contains("malformed")
            || lower.contains("empty")
            || lower.contains("bad response") =>
        {
            "bad response; retry or choose another model"
        }
        _ => {
            return status.map_or_else(
                || "OpenRouter gave no reason; retry or choose another model".into(),
                |code| {
                    format!(
                        "OpenRouter gave no reason (code {code}); retry or choose another model"
                    )
                },
            );
        }
    };
    reason.into()
}
fn reason(error: &TransportError) -> String {
    match error {
        TransportError::Failure { kind, .. } => {
            use squad_agents::openrouter::ProviderFailureKind as Kind;
            let prefix = match kind {
                Kind::BadKey => "no access; key rejected",
                Kind::NoCredits => "no access; needs credits",
                Kind::BudgetExceeded => "no access; account budget reached",
                Kind::PermissionDenied => "no access; permission denied",
                Kind::ModelUnavailable => "not found",
                Kind::NoProviderWithinPrice => {
                    return format!("no provider within selected price; {SELECTED_PRICE_CHOICES}");
                }
                Kind::RateLimited | Kind::FreeQuotaExhausted | Kind::InFlightBudget => {
                    "rate limited"
                }
                Kind::Timeout => "timed out",
                Kind::Overloaded => "overloaded",
                Kind::Upstream | Kind::Server | Kind::Unmapped => "temporarily unavailable",
                Kind::Unknown => "bad response",
                _ => "request rejected",
            };
            // Publish only recognized public quota facts, never provider prose
            // which may echo a key, prompt or diagnostic payload.
            if matches!(kind, Kind::RateLimited | Kind::FreeQuotaExhausted)
                && let Some(provider_reason) = error.provider_reason()
                && (matches!(kind, Kind::FreeQuotaExhausted)
                    || squad_protocol::free_quota::is_daily_identifier(provider_reason))
            {
                let mut detail =
                    "rate limited; free-models-per-day account quota reached".to_owned();
                let reset = provider_reason
                    .rsplit_once("[free-quota-reset-ms=")
                    .and_then(|(_, tail)| tail.split_once(']'))
                    .and_then(|(value, _)| value.parse::<i64>().ok())
                    .filter(|value| *value > 0)
                    .filter(|value| {
                        chrono::DateTime::<chrono::Utc>::from_timestamp_millis(*value).is_some()
                    });
                if let Some(reset) = reset {
                    detail.push_str(&format!(" [free-quota-reset-ms={reset}]"));
                }
                if provider_reason.contains("ignored an implausible daily reset") {
                    detail.push_str("; Squad ignored an implausible daily reset");
                }
                return detail;
            }
            format!("{prefix}; {}", kind.message())
        }
        TransportError::ModelNotFound => failure_detail(Some(404), ""),
        TransportError::Provider(code) => failure_detail(*code, ""),
        TransportError::RequestNotSent => "connection failed; could not reach OpenRouter".into(),
        TransportError::Network | TransportError::Disconnected => {
            "connection failed; check your connection, then retry".into()
        }
        _ => failure_detail(error.http_status(), &format!("{error:?}")),
    }
}

pub async fn check(
    client: &OpenRouterClient,
    config: &SquadConfig,
    snapshot: &ResolutionSnapshot,
    store: &Store,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> Result<PingReport, RoomError> {
    check_impl(client, config, snapshot, store, progress, false).await
}

fn open_ping_cache(config: &SquadConfig) -> Result<squad_store::model_ping::PingCache, RoomError> {
    let root = config
        .data_dir
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
        .and_then(std::path::Path::parent)
        .unwrap_or(&config.data_dir);
    Ok(squad_store::model_ping::PingCache::open(
        &root.join("model-ping.db"),
    )?)
}

async fn check_impl(
    client: &OpenRouterClient,
    config: &SquadConfig,
    snapshot: &ResolutionSnapshot,
    store: &Store,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
    approved_paid: bool,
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
                    readiness: None,
                }
            })
            .collect::<Vec<_>>();
        let notice = models.iter().any(|m| m.free).then(|| FREE_NOTICE.into());
        return Ok(PingReport { models, notice });
    }
    let cache_store = open_ping_cache(config)?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid daily limit"))?;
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
    use futures::FutureExt;
    // Reachability and readiness belong to a resolved model, not to a seat.
    // A member and judge can share a model: concurrent cache misses must not
    // duplicate provider calls or charges, including an explicitly forced scan.
    // Share only within this sweep; a later forced sweep still checks afresh.
    let mut checks = std::collections::BTreeMap::new();
    let results = futures::future::join_all(
        snapshot
            .members
            .iter()
            .chain(std::iter::once(&snapshot.judge))
            .map(|seat| {
                let key = match &seat.model {
                    Some(model) => (true, model.id.clone()),
                    None => (false, seat.nick.clone()),
                };
                let check = checks
                    .entry(key)
                    .or_insert_with(|| {
                        check_model(
                            client,
                            config,
                            seat,
                            store,
                            &cache_store,
                            max,
                            approved_paid,
                        )
                        .shared()
                    })
                    .clone();
                async move {
                    let mut result = check.await?;
                    result.nick = seat.nick.clone();
                    let mut update = seat.clone();
                    update.error = Some(result.detail.clone());
                    if !result.ok {
                        update.model = None;
                    }
                    progress(&update);
                    Ok::<_, RoomError>(result)
                }
            }),
    )
    .await
    .into_iter()
    .collect::<Result<Vec<_>, _>>()?;
    let notice = results.iter().any(|m| m.free).then(|| FREE_NOTICE.into());
    Ok(PingReport {
        models: results,
        notice,
    })
}

async fn check_model(
    client: &OpenRouterClient,
    config: &SquadConfig,
    seat: &PinnedModel,
    store: &Store,
    cache_store: &squad_store::model_ping::PingCache,
    max: i64,
    approved_paid: bool,
) -> Result<PingResult, RoomError> {
    let model = seat.model.as_ref();
    let mut result = PingResult {
        nick: seat.nick.clone(),
        model: model.map_or_else(|| seat.configured.clone(), |m| m.id.clone()),
        free: seat.free,
        price_known: model.is_some(),
        ok: false,
        detail: String::new(),
        response: None,
        latency_ms: 0,
        cached_age_seconds: None,
        readiness: None,
    };
    if model.is_some_and(|m| !m.is_free())
        && !approved_paid
        && !crate::startup_consent::paid_allowed(store, seat)?
    {
        result.detail = crate::startup_consent::REFUSAL.into();
        return Ok(result);
    }
    let now = chrono::Utc::now().timestamp();
    let endpoint = cache_scope(config);
    let id = result.model.clone();
    // A cache entry cannot supply availability or a price missing from the
    // current frozen scan snapshot. Only a currently resolved model may reuse it.
    let cached = if model.is_some() {
        cache_store.cached(&endpoint, &id)?
    } else {
        None
    };
    if let Some((at, response)) = cached.filter(|(at, _)| {
        !config.ping.force
            && now
                .checked_sub(*at)
                .is_some_and(|age| age >= 0 && (age as u64) < config.ping.cache_ttl_seconds)
    }) {
        let age = (now - at) as u64;
        result.ok = true;
        result.detail = format!("ok (checked {} min ago)", age / 60);
        result.cached_age_seconds = Some(age);
        result.response = Some(config.openrouter_api_key.redact(&response));
    } else if let Some(model) = model {
        let tokens = (if model.supports_reasoning() { 2048 } else { 16 }).min(model.output_limit);
        let mut ledger = ResolutionPersistence::new(store.clone(), max)?;
        let nick = format!("ping:{}", seat.nick);
        match ledger.before_priced_probe(&nick, &model.id, 1, tokens, &model.pricing) {
            Err(error) => result.detail = format!("budget/accounting refused; {error}"),
            Ok(None) => {
                result.detail =
                    "price unavailable; no enforceable price, so no check was sent".into()
            }
            Ok(Some(ceiling)) => {
                let priced_client =
                    client
                        .clone()
                        .with_price_limits(std::collections::BTreeMap::from([(
                            model.id.clone(),
                            ceiling,
                        )]));
                let start = Instant::now();
                let response = priced_client
                    .ping(
                        &model.id,
                        tokens,
                        model.lowest_reasoning_effort(),
                        Duration::from_secs(config.ping.timeout_seconds),
                    )
                    .await;
                result.latency_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                let mut attempt = ProbeAttempt::capture(tokens, &response);
                for value in [
                    &mut attempt.generation_id,
                    &mut attempt.response_model,
                    &mut attempt.error,
                ]
                .into_iter()
                .flatten()
                {
                    *value = config.openrouter_api_key.redact(value);
                }
                if model.is_free()
                    || matches!(&response, Err(error) if matches!(error.http_status(),Some(401|403|404|429)))
                {
                    let usage = attempt.usage.get_or_insert_with(Default::default);
                    usage.cost.get_or_insert(0.0);
                    usage.prompt_tokens.get_or_insert(0);
                    usage.completion_tokens.get_or_insert(0);
                    usage.total_tokens.get_or_insert(0);
                }
                ledger.after_probe(&nick, &model.id, 1, &attempt)?;
                match response {
                    Ok(value) => {
                        if let Some(content) = visible_content(&value) {
                            let content = config.openrouter_api_key.redact(content);
                            result.ok = true;
                            result.response = Some(content.clone());
                            result.detail = format!("ok ({} ms)", result.latency_ms);
                            let endpoint = cache_scope(config);
                            let id = model.id.clone();
                            cache_store.save(&endpoint, &id, now, &content)?;
                        } else {
                            result.detail =
                                "bad response (empty answer); retry or choose another model".into();
                        }
                    }
                    Err(error) => result.detail = reason(&error),
                }
            }
        }
    } else {
        let text = seat
            .error
            .as_deref()
            .or_else(|| {
                seat.probes
                    .iter()
                    .rev()
                    .find_map(|probe| probe.error.as_deref())
            })
            .unwrap_or("not found");
        let status = [400, 401, 402, 403, 404, 408, 422, 429, 500, 502, 503, 504]
            .into_iter()
            .find(|code| text.contains(&code.to_string()));
        result.detail = if text.contains("price unavailable")
            || text.contains("no enforceable probe price")
        {
            "price unavailable; local catalog pricing cannot bound this check, so Squad sent no model request. Refresh the catalog (r: Retry scan), or go Back (Esc) to choose a priced concrete model or cancel setup".into()
        } else if text.contains("paid scan not approved") {
            crate::startup_consent::REFUSAL.into()
        } else if text.contains("alias needs a concrete model choice") {
            "not checked; this alias needs a concrete model choice".into()
        } else if status.is_none() && text.contains("not found") {
            "not found; OpenRouter has no model with this name".into()
        } else {
            failure_detail(status, text)
        };
    }
    if result.ok
        && let Some(model) = model
    {
        result.readiness = if seat.free || approved_paid {
            Some(contest_check(client, config, model, store, cache_store, max).await?)
        } else {
            // Startup must not introduce a paid check outside the explicitly approved scan.
            cached_readiness(config).get(&model.id).cloned()
        };
    }
    // A forced failure invalidates any earlier pass; failures never become cache entries.
    if !result.ok {
        let endpoint = cache_scope(config);
        let id = result.model.clone();
        cache_store.remove(&endpoint, &id)?;
    }
    Ok(result)
}

/// Readiness shares the private ping database, scoped by endpoint, credential and probe version.
pub async fn contest_check(
    client: &OpenRouterClient,
    config: &SquadConfig,
    model: &squad_agents::resolver::Model,
    store: &Store,
    cache: &squad_store::model_ping::PingCache,
    max: i64,
) -> Result<squad_agents::readiness::Check, RoomError> {
    use squad_agents::readiness::{
        Check, INPUT_TOKENS, Probe, Readiness, TOKENS, TTL_SECONDS, VERSION,
    };
    let scope = format!("{}:{VERSION}", cache_scope(config));
    let now = chrono::Utc::now().timestamp();
    if !config.ping.force
        && let Some((at, raw)) = cache.cached(&scope, &model.id)?
        && (0..TTL_SECONDS).contains(&(now - at))
        && let Ok(check) = serde_json::from_str::<Check>(&raw)
        && check.catalog_version == VERSION
    {
        return Ok(check);
    }
    let mut ledger = ResolutionPersistence::new(store.clone(), max)?;
    let nick = "contest-ready";
    let tokens = TOKENS.min(model.output_limit);
    let mut status = Readiness::NotReady;
    let mut detail = "Ballot output failed schema or label validation".to_owned();
    for attempt in 1..=2 {
        let ceiling = ledger.before_priced_probe(nick, &model.id, attempt, tokens, &model.pricing)?
            .ok_or_else(|| RoomError::new(ErrorCode::CONFIG_INVALID,"No enforceable probe price. Refresh the catalog, choose a priced model, or cancel."))?;
        let priced_client = client
            .clone()
            .with_price_limits(std::collections::BTreeMap::from([(
                model.id.clone(),
                ceiling,
            )]));
        let prompt = if attempt == 1 {
            Probe::Ballot.prompt().to_owned()
        } else {
            format!(
                "Repair reminder: return only the exact JSON contract, no markdown. {}",
                Probe::Ballot.prompt()
            )
        };
        debug_assert!(prompt.len() < (INPUT_TOKENS as usize) * 4);
        let response = priced_client
            .contest_probe(
                model,
                &prompt,
                tokens,
                model.lowest_reasoning_effort(),
                Duration::from_secs(config.ping.timeout_seconds),
            )
            .await;
        let mut record = ProbeAttempt::capture(tokens, &response);
        for value in [
            &mut record.generation_id,
            &mut record.response_model,
            &mut record.error,
        ]
        .into_iter()
        .flatten()
        {
            *value = config.openrouter_api_key.redact(value);
        }
        if model.is_free() {
            record
                .usage
                .get_or_insert_with(Default::default)
                .cost
                .get_or_insert(0.0);
        }
        ledger.after_probe(nick, &model.id, attempt, &record)?;
        match response {
            Ok(value) => {
                status = Probe::Ballot.classify(visible_content(&value).unwrap_or(""));
                if status != Readiness::NotReady {
                    if attempt == 2 {
                        status = Readiness::Shaky;
                    }
                    detail = if status == Readiness::Ready {
                        "Strict ballot JSON and labels passed"
                    } else {
                        "may fumble contests; fine for chat"
                    }
                    .into();
                    break;
                }
            }
            Err(error) => {
                detail = reason(&error);
                break;
            }
        }
    }
    let check = Check {
        status,
        reason: detail,
        catalog_version: VERSION.into(),
        checked_at: now,
    };
    cache.save(
        &scope,
        &model.id,
        now,
        &serde_json::to_string(&check).expect("readiness"),
    )?;
    Ok(check)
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
        .map_err(|e| {
            RoomError::new(ErrorCode::UNAVAILABLE, e.to_string()).with_public_cause(
                squad_protocol::PublicCause::LocalIo {
                    operation: squad_protocol::IoOperation::OpenDataFolder,
                    kind: squad_protocol::IoFailure::from_io(&e),
                },
            )
        })?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid daily budget"))?;
    let mut persistence = ResolutionPersistence::new(store.clone(), max)?;
    let client = crate::room::configured_client(config)?;
    let snapshot = squad_agents::resolver::resolve_persisted_with_progress(
        &client,
        config,
        u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
        &mut persistence,
        progress,
    )
    .await
    .map_err(|e| {
        RoomError::new(ErrorCode::MODEL_UNAVAILABLE, e.to_string())
            .with_public_cause(e.public_cause())
    })?;
    crate::startup_consent::approve(&store, &snapshot)?;
    check_impl(&client, config, &snapshot, &store, progress, true).await
}

/// Read metadata for a setup quote without identity, ping or readiness calls.
pub async fn scan_catalog(
    config: &SquadConfig,
) -> Result<squad_agents::resolver::CatalogSnapshot, RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid daily budget"))?;
    let persistence = ResolutionPersistence::new(store, max)?;
    let cached = persistence.cached_catalog().map_err(|error| {
        RoomError::new(ErrorCode::UNAVAILABLE, error.to_string()).with_public_cause(
            squad_protocol::PublicCause::source(
                "The saved model-check record could not be read or updated.",
            ),
        )
    })?;
    let client = crate::room::configured_client(config)?;
    squad_agents::resolver::acquire_catalog(
        &client,
        cached.as_ref(),
        u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0),
    )
    .await
    .map(|(catalog, _)| catalog)
    .map_err(|error| {
        RoomError::new(ErrorCode::MODEL_CATALOG_UNAVAILABLE, error.to_string())
            .with_public_cause(error.public_cause())
    })
}

/// Execute the exact setup snapshot whose role list and bound were disclosed.
/// Metadata and alias resolution cannot add targets after paid consent.
pub async fn diagnose_snapshot_with_progress(
    config: &SquadConfig,
    snapshot: &ResolutionSnapshot,
    progress: &(dyn Fn(&PinnedModel) + Send + Sync),
) -> Result<PingReport, RoomError> {
    crate::room::check_data_dir(&config.data_dir)?;
    let _lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
        .map_err(|error| {
            RoomError::new(ErrorCode::UNAVAILABLE, error.to_string()).with_public_cause(
                squad_protocol::PublicCause::source(
                    "The saved model-check record could not be read or updated.",
                ),
            )
        })?;
    let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
    let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid daily budget"))?;
    let mut persistence = ResolutionPersistence::new(store.clone(), max)?;
    persistence.save_resolution(snapshot).map_err(|error| {
        RoomError::new(ErrorCode::UNAVAILABLE, error.to_string()).with_public_cause(
            squad_protocol::PublicCause::source(
                "The saved model-check record could not be read or updated.",
            ),
        )
    })?;
    crate::startup_consent::approve(&store, snapshot)?;
    let client = crate::room::configured_client(config)?;
    check_impl(&client, config, snapshot, &store, progress, true).await
}

pub fn cache_scope(config: &SquadConfig) -> String {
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

/// Cache-only view for models, doctor and admission; never sends requests.
pub fn cached_readiness(
    config: &SquadConfig,
) -> std::collections::BTreeMap<String, squad_agents::readiness::Check> {
    use squad_agents::readiness::{Check, TTL_SECONDS, VERSION};
    let root = config
        .data_dir
        .parent()
        .filter(|p| p.file_name().is_some_and(|n| n == "sessions"))
        .and_then(std::path::Path::parent)
        .unwrap_or(&config.data_dir);
    let path = root.join("model-ping.db");
    if !path.exists() {
        return Default::default();
    }
    let Ok(cache) = squad_store::model_ping::PingCache::open(&path) else {
        return Default::default();
    };
    let now = chrono::Utc::now().timestamp();
    cache
        .entries(&format!("{}:{VERSION}", cache_scope(config)))
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, at, _)| (0..TTL_SECONDS).contains(&(now - *at)))
        .filter_map(|(id, _, raw)| {
            serde_json::from_str::<Check>(&raw)
                .ok()
                .filter(|c| c.catalog_version == VERSION)
                .map(|c| (id, c))
        })
        .collect()
}

fn visible_content(value: &serde_json::Value) -> Option<&str> {
    value
        .pointer("/choices/0/message/content")
        .and_then(serde_json::Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

/// Explicit proof shares startup's durable reservations, receipts and daily limit.
pub struct ProofLedger {
    ledger: ResolutionPersistence,
    _lock: squad_store::room_lock::RoomLock,
}
impl ProofLedger {
    pub fn open(
        config: &SquadConfig,
        catalog: &squad_agents::resolver::Catalog,
    ) -> Result<Self, RoomError> {
        crate::room::check_data_dir(&config.data_dir)?;
        let lock = squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock"))
            .map_err(|_| RoomError::public(ErrorCode::UNAVAILABLE, "Close the room before proving models, choose another data directory, or leave."))?;
        let store = crate::room::open_configured_store(config, &config.data_dir.join("squad.db"))?;
        let models = catalog.clone();
        store.call(move |db| {
            let tx = db.transaction()?;
            for model in models.values() {
                tx.execute("INSERT INTO catalog VALUES (?,?,?,?,?,?) ON CONFLICT(slug) DO UPDATE SET context_length=excluded.context_length,max_output=excluded.max_output,pricing_json=excluded.pricing_json,supported_params_json=excluded.supported_params_json,fetched_at=excluded.fetched_at",rusqlite::params![model.id,model.context_length,model.output_limit,model.pricing.to_string(),serde_json::to_string(&model.supported_parameters)?,chrono::Utc::now().to_rfc3339()])?;
            }
            tx.commit()?;
            Ok(())
        })?;
        let max = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
            .map_err(|_| RoomError::public(ErrorCode::CONFIG_INVALID, "Invalid daily budget"))?;
        Ok(Self {
            ledger: ResolutionPersistence::new(store, max)?,
            _lock: lock,
        })
    }
    pub async fn probe(
        &mut self,
        client: &OpenRouterClient,
        config: &SquadConfig,
        model: &squad_agents::resolver::Model,
        probe: squad_agents::readiness::Probe,
    ) -> Result<Result<serde_json::Value, TransportError>, RoomError> {
        let nick = format!("contest-proof:{}:{}", model.id, probe.name());
        let tokens = squad_agents::readiness::TOKENS.min(model.output_limit);
        let ceiling = self.ledger.before_priced_probe(&nick, &model.id, 1, tokens, &model.pricing)?
            .ok_or_else(|| RoomError::new(ErrorCode::CONFIG_INVALID,"No enforceable probe price. Refresh the catalog, choose a priced model, or cancel."))?;
        let priced_client = client
            .clone()
            .with_price_limits(std::collections::BTreeMap::from([(
                model.id.clone(),
                ceiling,
            )]));
        let result = priced_client
            .contest_probe(
                model,
                probe.prompt(),
                tokens,
                model.lowest_reasoning_effort(),
                Duration::from_secs(config.ping.timeout_seconds),
            )
            .await;
        let mut attempt = ProbeAttempt::capture(tokens, &result);
        for text in [
            &mut attempt.generation_id,
            &mut attempt.response_model,
            &mut attempt.error,
        ]
        .into_iter()
        .flatten()
        {
            *text = config.openrouter_api_key.redact(text);
        }
        if model.is_free() {
            attempt
                .usage
                .get_or_insert_with(Default::default)
                .cost
                .get_or_insert(0.0);
        }
        self.ledger.after_probe(&nick, &model.id, 1, &attempt)?;
        Ok(result)
    }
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

#[cfg(test)]
mod plain_failure_tests {
    use super::*;
    #[test]
    fn selected_price_failure_names_only_working_startup_keys() {
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::NoProviderWithinPrice,
            status: Some(404),
            message: "No endpoints found".into(),
            raw: String::new(),
        };
        let detail = reason(&error);
        assert_eq!(
            FailureKind::from_detail(&detail),
            FailureKind::NoProviderWithinPrice
        );
        for text in [detail.as_str(), SELECTED_PRICE_CHOICES] {
            assert!(
                text.contains("[r] Retry scan (same cap, selected)"),
                "{text}"
            );
            assert!(text.contains("[Esc] Back"), "{text}");
            for invalid in ["[1]", "[2]", "[3]"] {
                assert!(!text.contains(invalid), "{text}");
            }
        }
        assert_eq!(
            FailureKind::NoProviderWithinPrice.sentence(),
            "No provider is available within the selected price."
        );
    }

    #[test]
    fn declined_paid_checks_have_no_new_charge() {
        let skipped = PingResult {
            readiness: None,
            nick: "member".into(),
            model: "fixture/model".into(),
            free: false,
            price_known: true,
            ok: false,
            detail: "provider error; paid scan not approved".into(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
        };
        let mut report = PingReport {
            models: vec![skipped],
            notice: None,
        };
        use squad_protocol::public_failure::{NO_MODEL_CHARGE, UNKNOWN_CHARGE};
        assert!(report.models[0].line().contains(NO_MODEL_CHARGE));
        assert_eq!(report.charge_message(), NO_MODEL_CHARGE);
        let mut attempted = report.models[0].clone();
        attempted.detail = "timed out".into();
        assert!(attempted.line().contains(UNKNOWN_CHARGE));
        report.models.push(attempted);
        assert_eq!(report.charge_message(), UNKNOWN_CHARGE);
    }

    #[test]
    fn startup_check_keeps_the_connection_cause_without_a_send_claim() {
        let detail = reason(&TransportError::RequestNotSent);
        assert_eq!(FailureKind::from_detail(&detail), FailureKind::Connection);
        assert_eq!(detail, "connection failed; could not reach OpenRouter");
    }

    #[test]
    fn classifies_status_and_provider_reason_without_leaking_payloads() {
        for (status, message, kind) in [
            (
                503,
                "Model overloaded: private/model",
                FailureKind::Overloaded,
            ),
            (503, "Unavailable", FailureKind::Unavailable),
            (400, "Rejected", FailureKind::Rejected),
            (504, "Deadline", FailureKind::TimedOut),
            (502, "Malformed response", FailureKind::BadResponse),
            (502, "", FailureKind::Other),
            (
                402,
                "Account balance is negative",
                FailureKind::NeedsCredits,
            ),
        ] {
            let detail = failure_detail(Some(status), message);
            assert_eq!(FailureKind::from_detail(&detail), kind, "{detail}");
            assert!(!detail.contains("private/model"));
            if kind == FailureKind::Other {
                assert!(detail.contains("OpenRouter gave no reason (code 502)"));
            }
            if status == 402 {
                assert!(
                    detail
                        .contains("negative account balance blocks all models, free ones included")
                );
            }
        }
        assert!(!failure_detail(Some(402), "Insufficient credits").contains("negative"));
    }
}

#[cfg(test)]
mod current_snapshot_cache_tests {
    use super::*;
    use squad_agents::resolver::Model;
    use squad_protocol::config::LoadOptions;
    use std::collections::BTreeMap;

    async fn check_cached_seat(
        current_model: bool,
        current_error: Option<&str>,
        seed_ping: bool,
    ) -> PingResult {
        let root = tempfile::tempdir().unwrap();
        let server = wiremock::MockServer::start().await;
        let config = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
                (
                    "OPENROUTER_BASE_URL".into(),
                    format!("{}/api/v1/", server.uri()),
                ),
                ("SQUAD_PING".into(), "on".into()),
            ]),
        )
        .unwrap();
        let store = Store::open(":memory:").unwrap();
        let cache =
            squad_store::model_ping::PingCache::open(&root.path().join("model-ping.db")).unwrap();
        let now = chrono::Utc::now().timestamp();
        let scope = cache_scope(&config);
        let id = "fixture/current-seat";
        if seed_ping {
            cache
                .save(&scope, id, now, "Earlier healthy answer")
                .unwrap();
        }
        let earlier_readiness = readiness::Check {
            status: readiness::Readiness::Ready,
            reason: "Earlier valid ballot".into(),
            catalog_version: readiness::VERSION.into(),
            checked_at: now,
        };
        cache
            .save(
                &format!("{scope}:{}", readiness::VERSION),
                id,
                now,
                &serde_json::to_string(&earlier_readiness).unwrap(),
            )
            .unwrap();
        let seat = PinnedModel {
            nick: "member".into(),
            configured: id.into(),
            free: true,
            model: current_model.then(|| Model {
                id: id.into(),
                context_length: 100_000,
                output_limit: 4096,
                supported_parameters: vec![],
                reasoning_efforts: vec![],
                pricing: serde_json::json!({"prompt":"0", "completion":"0"}),
            }),
            error: current_error.map(str::to_owned),
            probes: vec![],
        };
        let client = OpenRouterClient::new(&config.openrouter_base_url, "fixture-key").unwrap();
        let result = check_model(&client, &config, &seat, &store, &cache, 5_000_000, true)
            .await
            .unwrap();
        assert!(
            server.received_requests().await.unwrap().is_empty(),
            "cached availability checks and unresolved seats must not generate any provider request"
        );
        store.call(|db| {
            let totals: (i64, i64) = db.query_row(
                "SELECT COALESCE(SUM(spent_micros),0), COALESCE(SUM(reserved_micros),0) FROM spend_daily",
                [], |row| Ok((row.get(0)?, row.get(1)?)))?;
            assert_eq!(totals, (0, 0), "no calls means no accounting charge or reservation");
            Ok(())
        }).unwrap();
        result
    }

    #[tokio::test]
    async fn current_missing_model_cannot_be_revived_by_an_earlier_cached_success() {
        let result = check_cached_seat(false, Some("not found in the quoted catalog"), true).await;
        assert!(
            !result.ok && !result.price_known,
            "current absence must override the earlier healthy response"
        );
        assert!(result.detail.contains("not found"), "{}", result.detail);
        assert!(result.cached_age_seconds.is_none() && result.response.is_none());
    }

    #[tokio::test]
    async fn current_unpriced_model_keeps_its_real_reason_instead_of_not_found() {
        let result = check_cached_seat(
            false,
            Some("not checked; price unavailable in the quoted catalog"),
            false,
        )
        .await;
        assert!(!result.ok && !result.price_known);
        assert!(
            result.detail.contains("price unavailable"),
            "{}",
            result.detail
        );
        assert!(!result.detail.contains("not found"), "{}", result.detail);
        assert_eq!(result.short_reason(), "price unavailable");
        assert!(result.explanation().contains("No current price is known"));
    }

    #[tokio::test]
    async fn current_available_model_can_still_use_its_cached_success_without_calls() {
        let result = check_cached_seat(true, None, true).await;
        assert!(result.ok && result.price_known);
        assert!(result.cached_age_seconds.is_some());
        assert_eq!(result.response.as_deref(), Some("Earlier healthy answer"));
        assert_eq!(result.contest_readiness(), readiness::Readiness::Ready);
    }
}

#[cfg(test)]
mod setup_quota_reason_tests {
    use super::*;
    #[tokio::test]
    async fn third_revision_real_http_daily_identifiers_preserve_the_closed_list() {
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{method, path},
        };
        for (identifier, daily) in [
            ("free-models-per-min", false),
            ("free-models-per-day-per-minute", false),
            ("free-models-per-day-high-balance", true),
        ] {
            let server = MockServer::start().await;
            let model = format!("fixture/{identifier}");
            let reset = (chrono::Utc::now() + chrono::Duration::hours(12)).timestamp_millis();
            Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
                .respond_with(ResponseTemplate::new(429).insert_header("x-ratelimit-reset", reset.to_string()).set_body_json(serde_json::json!({"error":{"code":429,"message":format!("Rate limit exceeded: {identifier}.")}})))
                .expect(1).mount(&server).await;
            let client = OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key")
                .unwrap()
                .with_price_limits(std::collections::BTreeMap::from([(
                    model.clone(),
                    serde_json::json!({"prompt":0,"completion":0,"request":0}),
                )]));
            let error = client
                .ping(&model, 16, None, Duration::from_secs(2))
                .await
                .unwrap_err();
            let expected = if daily {
                squad_agents::openrouter::ProviderFailureKind::FreeQuotaExhausted
            } else {
                squad_agents::openrouter::ProviderFailureKind::RateLimited
            };
            assert_eq!(error.failure_kind(), Some(expected), "{identifier}");
            let detail = reason(&error);
            assert!(detail.starts_with("rate limited;"), "{detail}");
            assert_eq!(
                detail.contains("account quota reached"),
                daily,
                "{identifier}: {detail}"
            );
            let payload: squad_protocol::ErrorPayload = serde_json::from_value(serde_json::json!({"code":"RATE_LIMITED","text":detail,"retryable":false,"providerStatus":429,"providerMessage":error.provider_raw()})).unwrap();
            let db = rusqlite::Connection::open_in_memory().unwrap();
            db.execute_batch("CREATE TABLE room_meta(epoch INTEGER); INSERT INTO room_meta VALUES(1); CREATE TABLE work(work_id TEXT,epoch INTEGER,error_json TEXT); CREATE TABLE events(seq INTEGER PRIMARY KEY,epoch INTEGER,kind TEXT,payload TEXT,accepted_at TEXT); CREATE TABLE attempts(work_id TEXT,ended_at TEXT);").unwrap();
            db.execute(
                "INSERT INTO work VALUES('actual-http-ping',1,?)",
                [serde_json::to_string(&payload).unwrap()],
            )
            .unwrap();
            let pause = squad_store::free_quota::active(&db, chrono::Utc::now()).unwrap();
            assert_eq!(pause.is_some(), daily, "{identifier}: {payload:?}");
            if daily {
                assert_eq!(pause.unwrap().timestamp_millis(), reset);
            }
        }
    }
    #[test]
    fn cousin_free_daily_identifiers_remain_ordinary_rate_limit_display() {
        for message in [
            "Rate limit exceeded: free-models-per-day-per-minute.",
            "Rate limit exceeded: prefix-free-models-per-day.",
            "Rate limit exceeded: free-models-per-day_extra.",
            "Rate limit exceeded: free-models-per-day2.",
        ] {
            let error = TransportError::Failure {
                kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
                status: Some(429),
                message: message.into(),
                raw: String::new(),
            };
            let detail = reason(&error);
            assert!(
                !detail.contains("free-models-per-day"),
                "a cousin identifier is not the account daily allowance: {message}: {detail}"
            );
            assert!(!detail.contains("account quota reached"), "{detail}");
            assert!(detail.starts_with("rate limited;"), "{detail}");
        }
    }
    #[test]
    fn named_free_daily_quota_preserves_provider_cause_and_actual_reset_evidence() {
        let message =
            "Rate limit exceeded: free-models-per-day. [free-quota-reset-ms=1796342400000]";
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
            status: Some(429),
            message: message.into(),
            raw: message.into(),
        };
        let detail = reason(&error);
        assert!(detail.starts_with("rate limited"));
        assert!(detail.contains("free-models-per-day"), "{detail}");
        assert!(
            detail.contains("[free-quota-reset-ms=1796342400000]"),
            "{detail}"
        );
    }
    #[test]
    fn daily_quota_startup_detail_reports_ignored_implausible_reset() {
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::FreeQuotaExhausted,
            status: Some(429),
            message: "Quota reached. Squad ignored an implausible daily reset; private diagnostic"
                .into(),
            raw: String::new(),
        };
        let detail = reason(&error);
        assert!(detail.contains("ignored an implausible daily reset"));
        let result = PingResult {
            nick: "a".into(),
            model: "fixture/free".into(),
            free: true,
            price_known: true,
            readiness: None,
            ok: false,
            detail: detail.clone(),
            response: None,
            latency_ms: 0,
            cached_age_seconds: None,
        };
        assert!(
            result
                .explanation()
                .contains("ignored an implausible reset time")
        );
        assert!(!detail.contains("private diagnostic"));
        assert!(!detail.contains("free-quota-reset-ms="));
    }

    #[test]
    fn typed_account_quota_remains_a_setup_quota_with_generic_provider_message() {
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::FreeQuotaExhausted,
            status: Some(429),
            message: "Quota reached [free-quota-reset-ms=1796342400000]".into(),
            raw: String::new(),
        };
        let detail = reason(&error);
        assert!(detail.starts_with("rate limited"));
        assert!(detail.contains("free-models-per-day"));
        assert!(detail.contains("[free-quota-reset-ms=1796342400000]"));
    }
    #[test]
    fn daily_quota_detail_keeps_only_the_named_cause_and_validated_public_reset() {
        let synthetic_credential = ["sk", "or", "SYNTHETIC-ONLY-CANARY"].join("-");
        let message = format!(
            "free-models-per-day; private-debug-marker; PRIVATE-PROMPT-CANARY; {synthetic_credential}; [free-quota-reset-ms=1796342400000]"
        );
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
            status: Some(429),
            message: message.clone(),
            raw: message,
        };
        let detail = reason(&error);
        // These assertions intentionally never print the private test canary.
        assert!(
            !detail.contains(&synthetic_credential),
            "quota detail must not echo credential-like text"
        );
        assert!(
            !detail.contains("private-debug-marker"),
            "quota detail must omit diagnostic prose"
        );
        assert!(
            !detail.contains("PRIVATE-PROMPT-CANARY"),
            "quota detail must omit prompt echoes"
        );
        assert!(detail.contains("free-models-per-day"));
        assert!(detail.contains("[free-quota-reset-ms=1796342400000]"));
    }

    #[test]
    fn daily_quota_detail_drops_invalid_reset_tokens_without_echoing_them() {
        for value in ["not-a-timestamp", "-1", "9223372036854775807"] {
            let error = TransportError::Failure {
                kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
                status: Some(429),
                message: format!("free-models-per-day [free-quota-reset-ms={value}]"),
                raw: String::new(),
            };
            let detail = reason(&error);
            assert!(detail.contains("free-models-per-day"));
            assert!(!detail.contains("reset-ms="));
        }
    }

    #[test]
    fn ordinary_rate_limit_does_not_claim_an_account_daily_quota() {
        let error = TransportError::Failure {
            kind: squad_agents::openrouter::ProviderFailureKind::RateLimited,
            status: Some(429),
            message: "Provider is busy".into(),
            raw: String::new(),
        };
        let detail = reason(&error);
        assert!(detail.starts_with("rate limited"));
        assert!(!detail.contains("free-models-per-day") && !detail.contains("reset-ms="));
    }
}

#[cfg(test)]
mod startup_price_ceiling_tests {
    use super::*;
    use serde_json::json;
    use squad_agents::resolver::Model;
    use squad_protocol::config::LoadOptions;
    use std::collections::BTreeMap;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    #[tokio::test]
    async fn startup_unpriced_alias_reports_local_price_refusal() {
        let root = tempfile::tempdir().unwrap();
        let config = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture".into())]),
        )
        .unwrap();
        let store = Store::open(":memory:").unwrap();
        let server = MockServer::start().await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
        let cache = squad_store::model_ping::PingCache::open(&root.path().join("ping.db")).unwrap();
        let seat = PinnedModel { nick: "a".into(), configured: "fixture/alias".into(), free: true,
            error: Some("no enforceable probe price for fixture/alias. Refresh the catalog, choose a priced concrete model, or cancel".into()),
            probes: vec![], model: None };
        let result = check_model(&client, &config, &seat, &store, &cache, 500, false)
            .await
            .unwrap();
        assert!(
            result.detail.starts_with("price unavailable"),
            "{}",
            result.detail
        );
        assert_eq!(
            FailureKind::from_detail(&result.detail).short(),
            "price unavailable"
        );
        assert!(result.detail.contains("Refresh the catalog"));
        assert!(server.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn startup_ping_uses_the_prices_held_by_before_probe() {
        let root = tempfile::tempdir().unwrap();
        let server = MockServer::start().await;
        let config = SquadConfig::load_with_env(
            &LoadOptions {
                env_file: None,
                data_dir: Some(root.path().into()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &BTreeMap::from([
                ("OPENROUTER_API_KEY".into(), "fixture".into()),
                (
                    "OPENROUTER_BASE_URL".into(),
                    format!("{}/api/v1/", server.uri()),
                ),
            ]),
        )
        .unwrap();
        let store = Store::open(":memory:").unwrap();
        let pricing = json!({"prompt":"0.00000002","completion":"0.00000020"});
        // The new hold must use this scan's prices, even if stored catalog data is older.
        let saved = json!({"prompt":"0.000001","completion":"0.000002"}).to_string();
        store
            .call(move |db| {
                db.execute(
                    "INSERT INTO catalog VALUES (?,?,?,?,?,?)",
                    rusqlite::params![
                        "fixture/startup",
                        4096,
                        2048,
                        saved,
                        "[\"reasoning\"]",
                        chrono::Utc::now().to_rfc3339()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        let observed_hold = std::sync::Arc::new(std::sync::atomic::AtomicI64::new(-1));
        let observed = observed_hold.clone();
        let ledger_store = store.clone();
        Mock::given(method("POST")).respond_with(move |_: &wiremock::Request| {
            let held = ledger_store.call(|db| Ok(db.query_row(
                "SELECT amount_micros FROM reservations WHERE reservation_id LIKE 'startup:%'", [], |row|row.get::<_,i64>(0))?)).unwrap();
            observed.store(held,std::sync::atomic::Ordering::SeqCst);
            ResponseTemplate::new(200).set_body_json(json!({
                "choices":[{"message":{"content":"ping"}}],"usage":{"cost":0,"prompt_tokens":32,"completion_tokens":1}
            }))
        }).expect(1).mount(&server).await;
        let client =
            OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture").unwrap();
        let cache = squad_store::model_ping::PingCache::open(&root.path().join("ping.db")).unwrap();
        let seat = PinnedModel {
            nick: "a".into(),
            configured: "fixture/startup".into(),
            free: false,
            error: None,
            probes: vec![],
            model: Some(Model {
                id: "fixture/startup".into(),
                context_length: 4096,
                output_limit: 2048,
                supported_parameters: vec!["reasoning".into()],
                reasoning_efforts: vec!["low".into()],
                pricing: pricing.clone(),
            }),
        };
        cache
            .save(
                &format!("{}:{}", cache_scope(&config), readiness::VERSION),
                "fixture/startup",
                chrono::Utc::now().timestamp(),
                &serde_json::to_string(&readiness::Check {
                    status: readiness::Readiness::Ready,
                    reason: "Existing ballot".into(),
                    catalog_version: readiness::VERSION.into(),
                    checked_at: chrono::Utc::now().timestamp(),
                })
                .unwrap(),
            )
            .unwrap();
        check_model(&client, &config, &seat, &store, &cache, 500, true)
            .await
            .unwrap();
        let requests = server.received_requests().await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&requests[0].body).unwrap();
        assert_eq!(
            body.pointer("/provider/max_price"),
            squad_protocol::provider_price_ceiling(&pricing).as_ref()
        );
        assert_eq!(body["max_tokens"], 2048);
        assert_eq!(observed_hold.load(std::sync::atomic::Ordering::SeqCst), 411);
    }
}

#[cfg(test)]
mod public_check_line_tests {
    #[test]
    fn model_check_failure_has_a_nonspending_recommendation_and_no_provider_body() {
        let result: super::PingResult = serde_json::from_value(serde_json::json!({"nick":"member","model":"fixture/model","free":false,"ok":false,"detail":"no access sk-or-v1-private Bearer token","response":null,"latencyMs":1,"cachedAgeSeconds":null})).unwrap();
        let text = result.line();
        assert!(text.contains("Recommended"));
        assert!(text.contains("permissions"));
        assert!(text.contains("3. Exit"));
        assert!(!text.contains("sk-or-v1-private"));
        assert!(!text.contains("Bearer token"));
    }
}
