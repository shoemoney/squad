//! OpenRouter: the model listing with prices, and one streaming chat call.
//!
//! One streaming call per function call. Nothing here retries: the engine decides whether to
//! try again, and an unknown outcome is reported as possibly billed so it can be counted.
use crate::config::Config;
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};

/// Output allowance for every member and leader call.
pub const MAX_OUTPUT_TOKENS: u64 = 64_000;
/// Generation budget that grows with the allowance: 10 minutes at 8,192 tokens,
/// scaling to 30 minutes (the same rule the previous release used for long entries).
pub fn entry_generation_timeout_ms(visible_tokens: u64) -> u64 {
    (600_000 * visible_tokens)
        .div_ceil(8_192)
        .clamp(300_000, 1_800_000)
}
/// A call with no bytes at all (not even a keep-alive) for this long has stalled.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(300);

/// Anthropic bills a 1-hour cache write at twice the input price (5 minutes: 1.25x).
/// Source: https://openrouter.ai/docs/guides/best-practices/prompt-caching
pub const ANTHROPIC_1H_WRITE_MULTIPLIER: f64 = 2.0;

/// Whether `cache_control` may carry `"ttl": "1h"` for this model id.
pub fn takes_cache_ttl(model: &str) -> bool {
    model.trim_start_matches('~').starts_with("anthropic/")
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelInfo {
    pub id: String,
    pub context_length: u64,
    pub max_completion: Option<u64>,
    /// USD per token.
    pub prompt: f64,
    pub completion: f64,
    pub reasoning: Option<f64>,
    pub request: f64,
    pub supports_reasoning: bool,
    /// USD per cached input token read back (`input_cache_read`), when the model lists one.
    pub cache_read: Option<f64>,
    /// USD per input token written to the cache (`input_cache_write`), when the model lists one.
    pub cache_write: Option<f64>,
    /// USD per input token for a one-hour cache write (`input_cache_write_1h`), when listed.
    pub cache_write_1h: Option<f64>,
    /// Long-prompt price tiers (`pricing.overrides`), sorted by `min_prompt_tokens`.
    pub overrides: Vec<PriceTier>,
    /// The model accepts images as input.
    pub vision: bool,
    /// USD per image sent as input (`pricing.image`); 0 when the catalogue lists none.
    pub image: f64,
}

/// One `pricing.overrides` entry: rates that apply once a prompt reaches `min_prompt_tokens`.
/// A field the entry leaves out inherits the base rate.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceTier {
    pub min_prompt_tokens: u64,
    pub prompt: Option<f64>,
    pub completion: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
    pub cache_write_1h: Option<f64>,
    pub request: Option<f64>,
    pub reasoning: Option<f64>,
}

/// The rates one call is billed at, after choosing the tier for its input size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    pub prompt: f64,
    pub completion: f64,
    pub reasoning: Option<f64>,
    pub request: f64,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
    pub cache_write_1h: Option<f64>,
    ttl: bool,
}
impl Rates {
    /// The highest rate a cached prompt token can be billed at. A cache write of 0 (or a
    /// missing one) never lowers it below the plain prompt price.
    pub fn cached_input_rate(&self) -> f64 {
        self.prompt.max(self.cache_write.unwrap_or(0.0))
    }
    /// The highest rate a token of the cached pack can be billed at. Anthropic gets a
    /// one-hour TTL: its listed 1-hour write rate when present, else 2x input (the listed
    /// `input_cache_write` is the 5-minute 1.25x price).
    pub fn pack_write_rate(&self) -> f64 {
        let listed = self.cached_input_rate();
        if self.ttl {
            match self.cache_write_1h {
                Some(w) if w > 0.0 => listed.max(w),
                _ => listed.max(self.prompt * ANTHROPIC_1H_WRITE_MULTIPLIER),
            }
        } else {
            listed
        }
    }
    /// What a prompt token read back from the cache costs; never more than a plain one.
    pub fn cache_read_rate(&self) -> Option<f64> {
        self.cache_read.map(|r| r.min(self.prompt))
    }
    /// Highest per-token rate an output token can be billed at.
    pub fn output_rate(&self) -> f64 {
        self.completion.max(self.reasoning.unwrap_or(0.0))
    }
}
impl ModelInfo {
    /// The rates for a call with this many input tokens: the tier with the largest
    /// `min_prompt_tokens` not above it, else the base rates. Nothing is mutated.
    pub fn rates_for(&self, input_tokens: u64) -> Rates {
        let mut r = Rates {
            prompt: self.prompt,
            completion: self.completion,
            reasoning: self.reasoning,
            request: self.request,
            cache_read: self.cache_read,
            cache_write: self.cache_write,
            cache_write_1h: self.cache_write_1h,
            ttl: self.takes_cache_ttl(),
        };
        if let Some(t) = self
            .overrides
            .iter()
            .filter(|t| t.min_prompt_tokens <= input_tokens)
            .max_by_key(|t| t.min_prompt_tokens)
        {
            r.prompt = t.prompt.unwrap_or(r.prompt);
            r.completion = t.completion.unwrap_or(r.completion);
            r.request = t.request.unwrap_or(r.request);
            if let Some(x) = t.reasoning {
                r.reasoning = Some(x);
            }
            // A cache field the tier omits scales with the tier's prompt price instead of
            // keeping the (lower) base value.
            let scale = if self.prompt > 0.0 && r.prompt > self.prompt {
                r.prompt / self.prompt
            } else {
                1.0
            };
            r.cache_read = t.cache_read.or(self.cache_read.map(|v| v * scale));
            r.cache_write = t.cache_write.or(self.cache_write.map(|v| v * scale));
            r.cache_write_1h = t.cache_write_1h.or(self.cache_write_1h.map(|v| v * scale));
        }
        r
    }
    /// The highest rate a cached prompt token can be billed at: a cache write may cost more
    /// than a plain input token, and a worst case must cover it.
    pub fn cached_input_rate(&self) -> f64 {
        self.rates_for(0).cached_input_rate()
    }
    /// Whether OpenRouter takes `cache_control.ttl` for this model: Anthropic Claude (an
    /// `anthropic/` id, or a `~anthropic/` alias). Gemini caches for a fixed five minutes with
    /// no TTL setting; other providers cache on their own terms.
    pub fn takes_cache_ttl(&self) -> bool {
        takes_cache_ttl(&self.id)
    }
    /// [`Rates::pack_write_rate`] at the base tier.
    pub fn pack_write_rate(&self) -> f64 {
        self.rates_for(0).pack_write_rate()
    }
    /// How long the pack stays cached after a call that wrote it.
    pub fn cache_lifetime(&self) -> Duration {
        if self.takes_cache_ttl() {
            Duration::from_secs(3600)
        } else {
            Duration::from_secs(300)
        }
    }
    /// What a prompt token read back from the cache costs; never more than a plain one.
    pub fn cache_read_rate(&self) -> Option<f64> {
        self.rates_for(0).cache_read_rate()
    }
    /// Highest per-token rate an output token can be billed at (base tier).
    pub fn output_rate(&self) -> f64 {
        self.rates_for(0).output_rate()
    }
    pub fn is_free(&self) -> bool {
        self.prompt == 0.0 && self.output_rate() == 0.0 && self.request == 0.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Catalog(pub BTreeMap<String, ModelInfo>);

impl Catalog {
    /// A model priced by its own exact listing entry. A `~…-latest` alias is priced by
    /// the alias entry; the usage record later names the concrete model served.
    pub fn priced(&self, id: &str) -> Result<&ModelInfo, String> {
        self.0.get(id).ok_or_else(|| {
            format!("{id} is not in OpenRouter's model list, so its price is unknown and no call was made.")
        })
    }
}

fn price(value: Option<&Value>) -> Option<f64> {
    let n = match value? {
        Value::String(s) => s.trim().parse::<f64>().ok()?,
        Value::Number(n) => n.as_f64()?,
        _ => return None,
    };
    (n.is_finite() && n >= 0.0).then_some(n)
}

fn tier_threshold(v: Option<&Value>) -> Option<u64> {
    match v? {
        Value::Number(n) => n.as_u64().or_else(|| {
            let f = n.as_f64()?;
            (f.is_finite() && f >= 0.0).then(|| f.ceil() as u64)
        }),
        Value::String(s) => {
            let f = s.trim().parse::<f64>().ok()?;
            (f.is_finite() && f >= 0.0).then(|| f.ceil() as u64)
        }
        _ => None,
    }
}

/// One override entry; `None` when the threshold or any listed price cannot be read.
fn parse_tier(o: &Value) -> Option<PriceTier> {
    let field = |k: &str| match o.get(k) {
        None | Some(Value::Null) => Some(None),
        v => price(v).map(Some),
    };
    Some(PriceTier {
        min_prompt_tokens: tier_threshold(o.get("min_prompt_tokens"))?,
        prompt: field("prompt")?,
        completion: field("completion")?,
        cache_read: field("input_cache_read")?,
        cache_write: field("input_cache_write")?,
        cache_write_1h: field("input_cache_write_1h")?,
        request: field("request")?,
        reasoning: field("internal_reasoning")?,
    })
}

/// Parse `GET /models`. An entry with a missing or malformed price is left out: unknown is
/// never treated as free.
pub fn parse_catalog(listing: &Value) -> Catalog {
    let mut map = BTreeMap::new();
    for entry in listing["data"].as_array().into_iter().flatten() {
        let Some(id) = entry["id"].as_str() else {
            continue;
        };
        let pricing = &entry["pricing"];
        let (Some(prompt), Some(completion)) = (
            price(pricing.get("prompt")),
            price(pricing.get("completion")),
        ) else {
            continue;
        };
        let reasoning = pricing
            .get("internal_reasoning")
            .and_then(|v| price(Some(v)));
        let request = match pricing.get("request") {
            None | Some(Value::Null) => 0.0,
            other => match price(other) {
                Some(n) => n,
                None => continue,
            },
        };
        let context_length = entry["context_length"]
            .as_u64()
            .or_else(|| entry["top_provider"]["context_length"].as_u64())
            .unwrap_or(0);
        if context_length == 0 {
            continue;
        }
        let supports_reasoning = entry["supported_parameters"]
            .as_array()
            .is_some_and(|p| p.iter().any(|v| v == "reasoning"));
        // A tier that cannot be read makes the whole model unpriced (never free, never base).
        let mut overrides: Vec<PriceTier> = Vec::new();
        let mut bad_tier = false;
        for o in pricing["overrides"].as_array().into_iter().flatten() {
            match parse_tier(o) {
                Some(t) => overrides.push(t),
                None => bad_tier = true,
            }
        }
        if bad_tier {
            continue;
        }
        overrides.sort_by_key(|t| t.min_prompt_tokens);
        map.insert(
            id.to_owned(),
            ModelInfo {
                id: id.to_owned(),
                context_length,
                max_completion: entry["top_provider"]["max_completion_tokens"].as_u64(),
                prompt,
                completion,
                reasoning,
                request,
                supports_reasoning,
                cache_read: pricing.get("input_cache_read").and_then(|v| price(Some(v))),
                cache_write: pricing
                    .get("input_cache_write")
                    .and_then(|v| price(Some(v))),
                cache_write_1h: pricing
                    .get("input_cache_write_1h")
                    .and_then(|v| price(Some(v))),
                overrides,
                vision: entry["architecture"]["input_modalities"]
                    .as_array()
                    .is_some_and(|m| m.iter().any(|v| v == "image")),
                image: pricing
                    .get("image")
                    .and_then(|v| price(Some(v)))
                    .unwrap_or(0.0),
            },
        );
    }
    Catalog(map)
}

pub fn http_client() -> Result<reqwest::Client, String> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        "http-referer",
        reqwest::header::HeaderValue::from_static("https://github.com/shoemoney/squad"),
    );
    headers.insert(
        "x-openrouter-title",
        reqwest::header::HeaderValue::from_static("Squad"),
    );
    reqwest::Client::builder()
        .default_headers(headers)
        .connect_timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "Cannot create the HTTP client.".to_owned())
}

fn authorization(config: &Config) -> Result<reqwest::header::HeaderValue, String> {
    let mut value =
        reqwest::header::HeaderValue::from_str(&format!("Bearer {}", config.api_key.expose()))
            .map_err(|_| "OPENROUTER_API_KEY has characters a header cannot hold.".to_owned())?;
    value.set_sensitive(true);
    Ok(value)
}

pub async fn fetch_catalog(http: &reqwest::Client, config: &Config) -> Result<Catalog, String> {
    let response = http
        .get(format!("{}models", config.base_url))
        .header(reqwest::header::AUTHORIZATION, authorization(config)?)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|_| {
            "Could not reach OpenRouter for the model list. Check your connection.".to_owned()
        })?;
    if !response.status().is_success() {
        return Err(format!(
            "OpenRouter's model list answered HTTP {}.",
            response.status().as_u16()
        ));
    }
    let listing: Value = response
        .json()
        .await
        .map_err(|_| "OpenRouter's model list was not readable.".to_owned())?;
    Ok(parse_catalog(&listing))
}

#[derive(Clone, Debug)]
pub struct ChatRequest {
    pub model: String,
    pub system: Option<String>,
    pub user: String,
    /// A stable first block (the code pack), marked for prompt caching. It leads the system
    /// message so every call of a run shares the same cached prefix.
    pub prefix: Option<std::sync::Arc<String>>,
    pub max_tokens: u64,
    /// Reasoning effort to ask for ("low", "high"), or none for models without reasoning.
    pub reasoning: Option<&'static str>,
    /// Per-million-token ceiling sent as `provider.max_price`.
    pub max_price: Option<(f64, f64, f64)>,
    /// USD per image the model charges; capped in `max_price` when the request carries images.
    pub image_price: f64,
    /// Screenshots (base64 data URLs) sent with the user message as `image_url` parts.
    pub images: Option<std::sync::Arc<Vec<String>>>,
}
impl ChatRequest {
    pub fn body(&self) -> Value {
        let mut messages = Vec::new();
        match (&self.prefix, &self.system) {
            (Some(prefix), system) => {
                // Anthropic's default cache lives five minutes; a run re-reads the pack for longer
                // than that, so ask for the one-hour cache there. Gemini has no TTL setting.
                let control = if takes_cache_ttl(&self.model) {
                    json!({"type": "ephemeral", "ttl": "1h"})
                } else {
                    json!({"type": "ephemeral"})
                };
                let mut parts = vec![json!({
                    "type": "text",
                    "text": prefix.as_str(),
                    "cache_control": control,
                })];
                if let Some(system) = system {
                    parts.push(json!({"type":"text","text":system}));
                }
                messages.push(json!({"role":"system","content":parts}));
            }
            (None, Some(system)) => messages.push(json!({"role":"system","content":system})),
            (None, None) => {}
        }
        match self.images.as_deref().filter(|i| !i.is_empty()) {
            Some(images) => {
                let mut parts = vec![json!({"type":"text","text":self.user})];
                parts.extend(
                    images
                        .iter()
                        .map(|url| json!({"type":"image_url","image_url":{"url":url}})),
                );
                messages.push(json!({"role":"user","content":parts}));
            }
            None => messages.push(json!({"role":"user","content":self.user})),
        }
        let mut body = json!({
            "model": self.model,
            "messages": messages,
            "stream": true,
            "max_tokens": self.max_tokens,
            "usage": {"include": true},
            "plugins": [{"id":"web","enabled":false}],
        });
        if let Some(effort) = self.reasoning {
            body["reasoning"] = json!({ "effort": effort });
        }
        if let Some((prompt, completion, request)) = self.max_price {
            let mut cap = json!({"prompt":prompt,"completion":completion,"request":request});
            if self.image_price > 0.0 && self.images.as_deref().is_some_and(|i| !i.is_empty()) {
                // OpenRouter's documented `max_price.image` (USD per image).
                cap["image"] = json!(self.image_price);
            }
            body["provider"] = json!({ "max_price": cap });
        }
        body
    }
}

/// Per-million ceiling from per-token prices, free of float noise.
pub fn per_million(per_token: f64) -> f64 {
    (per_token * 1e12).round() / 1e6
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheTokens {
    pub read: Option<u64>,
    pub write: Option<u64>,
}
fn cache_tokens(usage: &Value, previous: Option<&CacheTokens>) -> Option<Box<CacheTokens>> {
    let details = &usage["prompt_tokens_details"];
    if !details.is_object() {
        return previous.cloned().map(Box::new);
    }
    Some(Box::new(CacheTokens {
        read: details["cached_tokens"]
            .as_u64()
            .or_else(|| previous.and_then(|c| c.read)),
        write: details["cache_write_tokens"]
            .as_u64()
            .or_else(|| previous.and_then(|c| c.write)),
    }))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Usage {
    pub cache: Option<Box<CacheTokens>>,
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    /// Dollars billed, as reported by OpenRouter.
    pub cost: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Completion {
    pub text: String,
    pub finish_reason: Option<String>,
    pub usage: Option<Usage>,
    pub served_model: Option<String>,
}
impl Completion {
    pub fn truncated(&self) -> bool {
        self.finish_reason.as_deref() == Some("length")
    }
}

/// How far a failed call got, which decides what we may say about its cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Proven not to have reached OpenRouter (connection never opened).
    No,
    /// OpenRouter refused the request outright (HTTP error before any output).
    Refused,
    /// The request went out and the outcome is unknown: it may have been billed.
    Unknown,
}
#[derive(Clone, Debug)]
pub struct CallError {
    pub cli: Option<crate::cli_seats::health::CliOutcome>,
    pub message: String,
    pub sent: Sent,
    /// Dollars reported before the failure, when OpenRouter said.
    pub usage: Option<Usage>,
    /// The HTTP status of a refusal, when there was one.
    pub status: Option<u16>,
    /// The provider's `Retry-After`, when it gave one.
    pub retry_after: Option<Duration>,
}
impl CallError {
    fn new(message: impl Into<String>, sent: Sent) -> Self {
        Self {
            cli: None,
            message: message.into(),
            sent,
            usage: None,
            status: None,
            retry_after: None,
        }
    }
}

/// The longest an HTTP error body may take to arrive.
const ERROR_BODY_TIMEOUT: Duration = Duration::from_secs(30);

/// An error response's body, or nothing when it stalls past `room`: a stalled error body must
/// not hang the call, and the status already says what went wrong.
async fn read_error_body(response: reqwest::Response, room: Duration) -> String {
    tokio::time::timeout(room, response.text())
        .await
        .map(Result::unwrap_or_default)
        .unwrap_or_default()
}

/// New text from one network read: answer text and reasoning, kept apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub text: String,
    pub reasoning: String,
}
impl Delta {
    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && self.reasoning.is_empty()
    }
}

/// The numeric `code` of an error object, when it has one.
fn error_code(error: &Value) -> Option<u16> {
    error["code"]
        .as_u64()
        .or_else(|| error["code"].as_str().and_then(|c| c.parse().ok()))
        .and_then(|c| u16::try_from(c).ok())
}

/// True when an error message says the prompt did not fit the model's context window: Anthropic
/// ("prompt is too long: N tokens > M maximum"), OpenAI ("context_length_exceeded", "maximum
/// context length"), and OpenRouter's generic wording. A retry cannot fix any of these.
pub(crate) fn is_context_overflow(message: &str) -> bool {
    let m = message.to_lowercase();
    [
        "prompt is too long",
        "context_length_exceeded",
        "maximum context length",
        "context length exceeded",
        "exceeds the context window",
        "exceeds the maximum context",
        "input is too long",
        "input length and `max_tokens` exceed context limit",
        "context window exceeded",
    ]
    .iter()
    .any(|t| m.contains(t))
}

/// The code that decides whether a retry can help. OpenRouter sometimes wraps a temporary
/// upstream fault (rate limit, overload) in a top-level 400 or 422; when the provider's own
/// raw error, or the message, says it was temporary, report that instead (429 or 503).
pub(crate) fn effective_code(top: Option<u16>, error: &Value) -> Option<u16> {
    if !matches!(top, Some(400 | 422)) {
        return top;
    }
    let raw = match &error["metadata"]["raw"] {
        Value::String(s) => serde_json::from_str::<Value>(s).unwrap_or(Value::String(s.clone())),
        other => other.clone(),
    };
    let nested = |v: &Value| -> Option<u16> {
        [
            &v["error"]["code"],
            &v["code"],
            &v["error"]["status"],
            &v["status"],
        ]
        .into_iter()
        .find_map(|c| {
            c.as_u64()
                .or_else(|| c.as_str().and_then(|s| s.parse().ok()))
                .and_then(|c| u16::try_from(c).ok())
        })
    };
    if let Some(code) = nested(&raw)
        && (code == 429 || (500..=599).contains(&code))
    {
        return Some(code);
    }
    let mut text = error["message"].as_str().unwrap_or("").to_lowercase();
    match &raw {
        Value::String(s) => text.push_str(&s.to_lowercase()),
        other => {
            text.push_str(
                &other["error"]["message"]
                    .as_str()
                    .unwrap_or("")
                    .to_lowercase(),
            );
            text.push_str(&other["message"].as_str().unwrap_or("").to_lowercase());
        }
    }
    const TEMPORARY: [&str; 6] = [
        "rate limit",
        "rate-limit",
        "overloaded",
        "temporarily unavailable",
        "too many requests",
        "try again later",
    ];
    if TEMPORARY.iter().any(|t| text.contains(t)) {
        return Some(429);
    }
    top
}

/// What OpenRouter said went wrong, as plainly as it said it: status, message, the
/// provider's name and the provider's own raw text when there is one.
pub fn error_detail(error: &Value, config: &Config) -> String {
    let message = error["message"].as_str().unwrap_or("").trim();
    let mut parts = Vec::new();
    if let Some(code) = error["code"]
        .as_u64()
        .or_else(|| error["code"].as_str().and_then(|c| c.parse().ok()))
    {
        parts.push(format!("HTTP {code}"));
    }
    if !message.is_empty() {
        parts.push(message.to_owned());
    }
    let metadata = &error["metadata"];
    if let Some(name) = metadata["provider_name"].as_str() {
        parts.push(format!("(provider {name})"));
    }
    let raw = match &metadata["raw"] {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if !raw.trim().is_empty() && raw.trim() != message {
        parts.push(format!("Provider said: {}", raw.trim()));
    }
    let text = parts.join(" ");
    config.api_key.redact(&text).chars().take(600).collect()
}

fn http_failure(status: u16, body: &str, config: &Config) -> String {
    let parsed: Option<Value> = serde_json::from_str(body).ok();
    let detail = parsed
        .as_ref()
        .map(|v| error_detail(&v["error"], config))
        .unwrap_or_default();
    let meaning = match status {
        401 => "OpenRouter rejected the key (HTTP 401). Check OPENROUTER_API_KEY.",
        402 => "OpenRouter says the account is out of credits (HTTP 402).",
        403 => "OpenRouter refused the request (HTTP 403).",
        404 => "OpenRouter has no endpoint for this model right now (HTTP 404).",
        408 => "OpenRouter timed out (HTTP 408).",
        429 => "The model is rate limited (HTTP 429).",
        500..=599 => "The model provider failed (HTTP 5xx).",
        _ => "OpenRouter refused the request.",
    };
    if detail.is_empty() {
        meaning.to_owned()
    } else {
        format!("{meaning} {detail}")
    }
}

/// Stream one chat completion, once. `on_delta` gets the new text after every network read.
pub async fn stream_chat(
    http: &reqwest::Client,
    config: &Config,
    request: &ChatRequest,
    total: Duration,
    on_delta: impl FnMut(Delta),
) -> Result<Completion, CallError> {
    stream_chat_flagged(http, config, request, total, None, on_delta).await
}

/// [`stream_chat`] that sets `dispatched` immediately before the HTTP request is first polled.
/// A call dropped while the flag is still false never opened a connection, so it cost nothing;
/// once it is set the request may be billable, and response headers are never the boundary.
pub async fn stream_chat_flagged(
    http: &reqwest::Client,
    config: &Config,
    request: &ChatRequest,
    total: Duration,
    dispatched: Option<&std::sync::atomic::AtomicBool>,
    mut on_delta: impl FnMut(Delta),
) -> Result<Completion, CallError> {
    let started = tokio::time::Instant::now();
    let auth = authorization(config).map_err(|m| CallError::new(m, Sent::No))?;
    let send = http
        .post(format!("{}chat/completions", config.base_url))
        .header(reqwest::header::AUTHORIZATION, auth)
        .json(&request.body())
        .send();
    let send = async {
        if let Some(flag) = dispatched {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        send.await
    };
    let response = match tokio::time::timeout(total, send).await {
        Err(_) => {
            return Err(CallError::new(
                "OpenRouter did not answer within the time limit; the call may have been billed.",
                Sent::Unknown,
            ));
        }
        Ok(Err(error)) if error.is_connect() => {
            return Err(CallError::new(
                "Could not connect to OpenRouter; nothing was sent.",
                Sent::No,
            ));
        }
        Ok(Err(_)) => {
            return Err(CallError::new(
                "The connection to OpenRouter broke while sending; the call may have been billed.",
                Sent::Unknown,
            ));
        }
        Ok(Ok(response)) => response,
    };
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(|s| Duration::from_secs(s.min(60)));
        let room = total
            .saturating_sub(started.elapsed())
            .min(ERROR_BODY_TIMEOUT);
        let body = read_error_body(response, room).await;
        let body: String = body.chars().take(4000).collect();
        let mut failure = CallError::new(http_failure(status, &body, config), Sent::Refused);
        let parsed: Option<Value> = serde_json::from_str(&body).ok();
        failure.status = match &parsed {
            Some(v) => effective_code(Some(status), &v["error"]),
            None => Some(status),
        };
        failure.retry_after = retry_after;
        return Err(failure);
    }
    let mut completion = Completion::default();
    let mut buffer = Vec::<u8>::new();
    let mut done = false;
    // True once any answer or reasoning text has streamed; keep-alives do not count.
    let mut any_output = false;
    let mut stream = response.bytes_stream();
    while !done {
        let remaining = total.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err(CallError::new(
                "The model ran past its time limit; the call may have been billed.",
                Sent::Unknown,
            ));
        }
        let wait = remaining.min(IDLE_TIMEOUT);
        let chunk = match tokio::time::timeout(wait, stream.next()).await {
            Err(_) => {
                return Err(CallError::new(
                    if wait == IDLE_TIMEOUT {
                        "The model went silent for 5 minutes; the call may have been billed."
                    } else {
                        "The model ran past its time limit; the call may have been billed."
                    },
                    Sent::Unknown,
                ));
            }
            Ok(None) => break,
            Ok(Some(Err(_))) => {
                return Err(CallError::new(
                    "The connection broke mid-answer; the call may have been billed.",
                    Sent::Unknown,
                ));
            }
            Ok(Some(Ok(bytes))) => bytes,
        };
        buffer.extend_from_slice(&chunk);
        let mut fresh = Delta::default();
        while let Some(end) = buffer.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buffer.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim();
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                done = true;
                break;
            }
            let Ok(value) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            if let Some(error) = value.get("error") {
                let mut detail = error_detail(error, config);
                if detail.is_empty() {
                    detail = "The provider reported an error.".to_owned();
                }
                if !fresh.is_empty() {
                    on_delta(std::mem::take(&mut fresh));
                }
                // A 429 or 404 that arrives before any streamed text is a refusal: free.
                let code = effective_code(error_code(error), error);
                if !any_output && matches!(code, Some(429 | 404)) {
                    let mut failure = CallError::new(detail, Sent::Refused);
                    failure.status = code;
                    return Err(failure);
                }
                let mut failure = CallError::new(
                    format!("{detail} The call may have been billed."),
                    Sent::Unknown,
                );
                failure.status = code;
                failure.usage = completion.usage.clone();
                return Err(failure);
            }
            if let Some(model) = value["model"].as_str() {
                completion.served_model = Some(model.to_owned());
            }
            let choice = &value["choices"][0];
            if let Some(text) = choice["delta"]["content"].as_str() {
                any_output |= !text.is_empty();
                completion.text.push_str(text);
                fresh.text.push_str(text);
            }
            for key in ["reasoning", "reasoning_content"] {
                if let Some(thought) = choice["delta"][key].as_str() {
                    any_output |= !thought.is_empty();
                    fresh.reasoning.push_str(thought);
                }
            }
            if let Some(reason) = choice["finish_reason"].as_str() {
                completion.finish_reason = Some(reason.to_owned());
            }
            if value["usage"].is_object() {
                let usage = &value["usage"];
                completion.usage = Some(Usage {
                    cache: cache_tokens(
                        usage,
                        completion.usage.as_ref().and_then(|u| u.cache.as_deref()),
                    ),
                    prompt_tokens: usage["prompt_tokens"].as_u64(),
                    completion_tokens: usage["completion_tokens"].as_u64(),
                    cost: usage["cost"]
                        .as_f64()
                        .filter(|c| c.is_finite() && *c >= 0.0),
                });
            }
        }
        if !fresh.is_empty() {
            on_delta(fresh);
        }
    }
    if completion.text.trim().is_empty() {
        let mut failure = CallError::new(
            "The model returned an empty answer; the call may have been billed.",
            Sent::Unknown,
        );
        failure.usage = completion.usage;
        return Err(failure);
    }
    if completion.finish_reason.is_none() && !done {
        let mut failure = CallError::new(
            "The answer stopped before it finished; the call may have been billed.",
            Sent::Unknown,
        );
        failure.usage = completion.usage;
        return Err(failure);
    }
    Ok(completion)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn phase3_cache_usage_preserves_partial_reports_and_distinguishes_missing_from_zero() {
        let none = cache_tokens(&serde_json::json!({"cost":0.01}), None);
        assert!(none.is_none());
        let first = cache_tokens(&serde_json::json!({"prompt_tokens_details":{"cached_tokens":1024,"cache_write_tokens":256}}), None).unwrap();
        let later = cache_tokens(&serde_json::json!({"cost":0.02}), Some(&first)).unwrap();
        assert_eq!((later.read, later.write), (Some(1024), Some(256)));
        let zero = cache_tokens(
            &serde_json::json!({"prompt_tokens_details":{"cached_tokens":0}}),
            Some(&later),
        )
        .unwrap();
        assert_eq!((zero.read, zero.write), (Some(0), Some(256)));
        let absent = cache_tokens(&serde_json::json!({"prompt_tokens_details":{}}), None).unwrap();
        assert_eq!((absent.read, absent.write), (None, None));
    }
    #[test]
    fn openrouter_errors_have_no_cli_outcome() {
        assert!(
            super::CallError::new("fixture", super::Sent::No)
                .cli
                .is_none()
        );
    }
    #[tokio::test]
    async fn a_stalled_error_body_gives_up_instead_of_hanging() {
        use tokio::io::AsyncWriteExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            // Promise 100 bytes, send 5, then go quiet.
            let _ = sock
                .write_all(b"HTTP/1.1 500 Oops\r\nContent-Length: 100\r\n\r\nhello")
                .await;
            tokio::time::sleep(Duration::from_secs(60)).await;
        });
        let response = reqwest::get(format!("http://{addr}/")).await.unwrap();
        let started = std::time::Instant::now();
        let body = read_error_body(response, Duration::from_millis(300)).await;
        assert!(body.is_empty());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn a_wrapped_upstream_rate_limit_is_retryable() {
        let e = json!({"code": 400, "message": "Provider returned error",
            "metadata": {"provider_name": "Google", "raw": "{\"error\":{\"code\":429,\"message\":\"Resource exhausted\"}}"}});
        assert_eq!(effective_code(error_code(&e), &e), Some(429));
        let e = json!({"code": 422, "message": "x",
            "metadata": {"raw": {"error": {"code": 503, "message": "down"}}}});
        assert_eq!(effective_code(error_code(&e), &e), Some(503));
    }

    #[test]
    fn overload_wording_is_retryable_but_a_real_bad_request_is_not() {
        let e = json!({"code": 400, "message": "Provider returned error",
            "metadata": {"raw": "The model is overloaded. Please try again later."}});
        assert_eq!(effective_code(error_code(&e), &e), Some(429));
        let e = json!({"code": 400, "message": "Provider is temporarily unavailable"});
        assert_eq!(effective_code(error_code(&e), &e), Some(429));
        let bad = json!({"code": 400, "message": "Invalid parameter: max_tokens",
            "metadata": {"raw": "{\"error\":{\"code\":400,\"message\":\"bad\"}}"}});
        assert_eq!(effective_code(error_code(&bad), &bad), Some(400));
        let auth = json!({"code": 401, "message": "rate limit"});
        assert_eq!(effective_code(error_code(&auth), &auth), Some(401));
    }

    #[test]
    fn a_context_length_rejection_is_a_plain_400_that_retrying_cannot_fix() {
        let e = json!({"code": 400, "message": "This model's maximum context length is 1000000 tokens. However, you requested 1100000 tokens"});
        let code = effective_code(error_code(&e), &e);
        assert_eq!(code, Some(400));
        assert!(crate::engine::retry_cannot_help(code));
    }

    #[test]
    fn every_provider_wording_of_a_too_long_prompt_is_recognised() {
        for m in [
            "HTTP 400 {\"type\":\"invalid_request_error\",\"message\":\"prompt is too long: 1089427 tokens > 1000000 maximum\"}",
            "{\"code\":\"context_length_exceeded\"}",
            "This model's maximum context length is 1000000 tokens",
            "Input is too long for requested model",
        ] {
            assert!(is_context_overflow(m), "{m}");
        }
        assert!(!is_context_overflow("Invalid parameter: max_tokens"));
        let e =
            json!({"code": 400, "message": "prompt is too long: 1089427 tokens > 1000000 maximum"});
        assert_eq!(effective_code(error_code(&e), &e), Some(400));
    }

    #[test]
    fn the_catalogue_reads_the_per_image_price_and_a_request_carries_the_images() {
        let listing = json!({"data": [
            {"id": "a/seeing", "context_length": 100000, "pricing": {"prompt": "0.000001", "completion": "0.000002", "image": "0.0048"},
             "architecture": {"input_modalities": ["text", "image"]}},
            {"id": "b/blind", "context_length": 100000, "pricing": {"prompt": "0.000001", "completion": "0.000002"},
             "architecture": {"input_modalities": ["text"]}},
        ]});
        let catalog = parse_catalog(&listing);
        let seeing = catalog.priced("a/seeing").unwrap();
        assert!(seeing.vision && (seeing.image - 0.0048).abs() < 1e-12);
        let blind = catalog.priced("b/blind").unwrap();
        assert!(!blind.vision && blind.image == 0.0);
        let mut request = packed("a/seeing");
        request.images = Some(std::sync::Arc::new(vec![
            "data:image/png;base64,AAA".into(),
            "data:image/png;base64,BBB".into(),
        ]));
        let body = request.body();
        let user = &body["messages"][1]["content"];
        assert_eq!(user[0], json!({"type": "text", "text": "u"}));
        assert_eq!(
            user[1],
            json!({"type": "image_url", "image_url": {"url": "data:image/png;base64,AAA"}})
        );
        assert_eq!(user.as_array().unwrap().len(), 3);
        // No images: the user message stays a plain string.
        assert_eq!(packed("a/seeing").body()["messages"][1]["content"], "u");
    }

    fn packed(model: &str) -> ChatRequest {
        ChatRequest {
            model: model.into(),
            system: Some("sys".into()),
            user: "u".into(),
            prefix: Some(std::sync::Arc::new("PACK".into())),
            max_tokens: 1024,
            reasoning: None,
            max_price: None,
            image_price: 0.0,
            images: None,
        }
    }

    #[test]
    fn max_price_caps_the_image_price_only_when_images_go_out() {
        let mut r = packed("a/seeing");
        r.max_price = Some((1.0, 2.0, 0.0));
        r.image_price = 0.0048;
        assert!(r.body()["provider"]["max_price"].get("image").is_none());
        r.images = Some(std::sync::Arc::new(vec![
            "data:image/png;base64,AAA".into(),
        ]));
        assert_eq!(r.body()["provider"]["max_price"]["image"], 0.0048);
    }

    #[test]
    fn the_pack_asks_for_a_one_hour_cache_on_anthropic_only() {
        for model in ["anthropic/claude-opus-5", "~anthropic/claude-opus-latest"] {
            let body = packed(model).body();
            let control = &body["messages"][0]["content"][0]["cache_control"];
            assert_eq!(
                control,
                &json!({"type": "ephemeral", "ttl": "1h"}),
                "{model}"
            );
        }
        for model in [
            "google/gemini-3-pro",
            "~google/gemini-pro-latest",
            "openai/gpt-6.1",
            "x-ai/grok-5",
            "deepseek/deepseek-v4",
            "~v/m-latest",
        ] {
            let body = packed(model).body();
            let control = &body["messages"][0]["content"][0]["cache_control"];
            assert_eq!(control, &json!({"type": "ephemeral"}), "{model} has no ttl");
        }
        // No pack, no cache marker at all.
        let mut plain = packed("anthropic/claude-opus-5");
        plain.prefix = None;
        assert!(!plain.body().to_string().contains("cache_control"));
    }
}
