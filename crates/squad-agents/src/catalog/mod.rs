//! Public, credential-free free-model discovery. Repo hints never carry prices or roster state.
//! Call [`load`] with the application's root data directory, before constructing a picker.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const MODELS_URL: &str = "https://openrouter.ai/api/v1/models";
pub mod retirement;
pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/shoemoney/squad/main/catalog.json";
pub const UPDATING: &str = "Updating model catalog from repo";
pub const FAILURE_TTL: Duration = Duration::from_secs(6 * 60 * 60);
pub const TTL: Duration = Duration::from_secs(86_400);
pub const FETCH_TIMEOUT: Duration = Duration::from_secs(3);
pub const MAX_CATALOG_BYTES: usize = 256 * 1024;
pub const MAX_MODELS_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 512;
pub const MAX_NOTE_CHARS: usize = 120;
const BUILTIN_CATALOG: &[u8] = include_bytes!("builtin-catalog.json");
const BUILTIN_MODELS: &[u8] = include_bytes!("builtin-models.json");

/// Only presentation hints, keyed by an existing OpenRouter ID. Unknown fields are ignored.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Hint {
    #[serde(default)]
    pub proven: Option<Proof>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub order: Option<u32>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub recommended_judge: bool,
}
fn proof_version() -> u64 {
    1
}

/// Additive v1 extension: old clients ignore it; absent proof means unproven.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Proof {
    /// Squad release that ran these contracts; absent on older catalog records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub squad_version: Option<String>,
    pub ballot: bool,
    pub attack: bool,
    pub ruling: bool,
    pub revise: bool,
    pub checked: String,
}
impl Proof {
    pub fn complete(&self) -> bool {
        self.ballot
            && self.attack
            && self.ruling
            && self.revise
            && chrono::NaiveDate::parse_from_str(&self.checked, "%Y-%m-%d").is_ok()
    }
}
#[derive(Deserialize)]
pub struct Catalog {
    schema_version: u64,
    #[serde(default = "proof_version")]
    proof_version: u64,
    models: BTreeMap<String, Hint>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub proven: Option<Proof>,
    pub model_id: String,
    /// Derived exclusively from OpenRouter prompt AND completion prices.
    pub free: bool,
    pub note: Option<String>,
    pub order: Option<u32>,
    pub hidden: bool,
    pub recommended_judge: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Updated {
        models_fetched: bool,
        notes_fetched: bool,
        count: usize,
        new: usize,
        gone: usize,
    },
    NotesFallback {
        count: usize,
        built_in: bool,
        reason: String,
    },
    Unchanged {
        count: usize,
    },
    Fallback {
        count: usize,
        built_in: bool,
        reason: String,
        /// True when a list was reached but could not be read; false when it could not be reached.
        unreadable: bool,
    },
    Disabled {
        count: usize,
    },
}
impl Status {
    pub fn public_cause(&self) -> Option<squad_protocol::PublicCause> {
        let text = match self {
            Self::NotesFallback { .. } => {
                "Model descriptions could not be refreshed; the included descriptions are available."
            }
            Self::Fallback {
                unreadable: true, ..
            } => {
                "The refreshed model list could not be read safely; the available local list is kept."
            }
            Self::Fallback {
                unreadable: false, ..
            } => "The model list could not be downloaded; the available local list is kept.",
            _ => return None,
        };
        Some(squad_protocol::PublicCause::source(text))
    }
    fn format_status(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Updated {
                models_fetched,
                notes_fetched,
                ..
            } => write!(
                f,
                "{}",
                match (models_fetched, notes_fetched) {
                    (true, true) => "Downloaded the latest model list and descriptions.",
                    (true, false) =>
                        "Downloaded the latest model list. Descriptions are up to date.",
                    (false, true) =>
                        "The model list is up to date. Downloaded the latest descriptions.",
                    (false, false) => "The model list and descriptions are up to date.",
                }
            ),
            Self::NotesFallback {
                built_in, reason, ..
            } => {
                let trouble = if reason.contains("512-entry limit")
                    || reason.contains("too large")
                    || reason.contains("too many")
                {
                    "Descriptions too large"
                } else if matches!(reason.as_str(), "fetch failed" | "timed out") {
                    "Could not download descriptions"
                } else {
                    "Could not read descriptions"
                };
                let copy = if *built_in { "included" } else { "saved" };
                write!(
                    f,
                    "{trouble}. Using {copy} ones. Model list is current.\n1. Recommended: inspect the local model list without generating replies: squad catalog.\n2. Repair the connection or descriptions file before refreshing: squad catalog --refresh.\n3. Exit; keep settings."
                )
            }
            Self::Unchanged { .. } => write!(f, "Model list is up to date."),
            Self::Fallback {
                built_in,
                unreadable,
                reason,
                ..
            } => {
                if reason.contains("512-entry limit")
                    || reason.contains("too large")
                    || reason.contains("too many")
                {
                    let copy = if *built_in { "included" } else { "saved" };
                    return write!(
                        f,
                        "Model list is too large. Using {copy} list. It may be out of date.\n1. Recommended: inspect the local model list and its dates without generating replies: squad catalog.\n2. Repair the connection or catalog file, then refresh: squad catalog --refresh.\n3. Exit; keep settings."
                    );
                }
                let verb = if *unreadable { "read" } else { "download" };
                if *built_in {
                    write!(
                        f,
                        "Could not {verb} models. Using this version's list. It may be out of date.\n1. Recommended: inspect the local model list and its dates without generating replies: squad catalog.\n2. Repair the connection or catalog file, then refresh: squad catalog --refresh.\n3. Exit; keep settings."
                    )
                } else {
                    write!(
                        f,
                        "Could not {verb} models. Using your saved list. It may be out of date.\n1. Recommended: inspect the local model list and its dates without generating replies: squad catalog.\n2. Repair the connection or catalog file, then refresh: squad catalog --refresh.\n3. Exit; keep settings."
                    )
                }
            }
            Self::Disabled { .. } => write!(
                f,
                "Model list updates are off. Using the list on this computer."
            ),
        }
    }
}
#[derive(Debug)]
pub struct LoadedCatalog {
    /// All catalog models with complete proof, including paid models.
    pub proven: BTreeSet<String>,
    /// Already excludes hidden, vanished, paid and non-tool models; safe picker input.
    pub candidates: Vec<Candidate>,
    pub status: Status,
}
#[derive(Clone, Debug)]
pub struct LoadOptions {
    pub data_dir: PathBuf,
    pub enabled: bool,
    pub refresh: bool,
}
impl LoadOptions {
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            enabled: true,
            refresh: false,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Models,
    Hints,
}
impl Source {
    fn limit(self) -> usize {
        match self {
            Self::Models => MAX_MODELS_BYTES,
            Self::Hints => MAX_CATALOG_BYTES,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Models => "models",
            Self::Hints => "hints",
        }
    }
    fn builtin(self) -> &'static [u8] {
        match self {
            Self::Models => BUILTIN_MODELS,
            Self::Hints => BUILTIN_CATALOG,
        }
    }
    fn valid(self, bytes: &[u8]) -> bool {
        match self {
            Self::Models => parse_models(bytes).is_ok(),
            Self::Hints => parse_catalog(bytes).is_ok(),
        }
    }
}
/// Inject for offline tests. Errors must be static diagnostics, never response bodies or URLs.
pub trait Fetcher {
    fn fetch(
        &self,
        source: Source,
    ) -> impl std::future::Future<Output = Result<Vec<u8>, &'static str>> + Send;
}
struct HttpFetcher<'a> {
    models_url: &'a str,
    hints_url: &'a str,
}
impl Fetcher for HttpFetcher<'_> {
    async fn fetch(&self, source: Source) -> Result<Vec<u8>, &'static str> {
        let url = match source {
            Source::Models => self.models_url,
            Source::Hints => self.hints_url,
        };
        fetch_url(url, source).await
    }
}
async fn fetch_url(url: &str, source: Source) -> Result<Vec<u8>, &'static str> {
    // Separate credential-free client. Attribute only OpenRouter requests;
    // the hints host receives no app headers or credentials.
    let client = reqwest::Client::builder()
        .user_agent("squad-catalog")
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .timeout(FETCH_TIMEOUT)
        .build()
        .map_err(|_| "HTTP unavailable")?;
    let mut request = client.get(url);
    if source == Source::Models {
        request = request
            .header("http-referer", env!("CARGO_PKG_REPOSITORY"))
            .header("x-openrouter-title", "Squad");
    }
    let mut response = request
        .send()
        .await
        .map_err(|_| "network unavailable")?
        .error_for_status()
        .map_err(|_| "HTTP error")?;
    if !response.status().is_success() {
        return Err("HTTP error");
    }
    if response
        .content_length()
        .is_some_and(|n| n > source.limit() as u64)
    {
        return Err("file too large");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "incomplete response")? {
        if bytes.len() + chunk.len() > source.limit() {
            return Err("file too large");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[derive(Deserialize)]
struct Models {
    data: Vec<Model>,
}
#[derive(Deserialize)]
struct Model {
    id: String,
    #[serde(default)]
    pricing: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    supported_parameters: Vec<String>,
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._:/+-".contains(&c))
}
fn zero(value: Option<&serde_json::Value>) -> bool {
    // A missing, negative, nonfinite, or unparseable price is never free.
    let Some(value) = value else {
        return false;
    };
    let text = match value {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => return false,
    };
    // Check the decimal significand directly: floating underflow must not turn a paid price into zero.
    let mantissa = text.split(['e', 'E']).next().unwrap_or("");
    text.parse::<f64>().is_ok_and(|n| n == 0.0)
        && !text.starts_with('-')
        && mantissa.bytes().any(|c| c == b'0')
        && mantissa.bytes().all(|c| b"0.+".contains(&c))
}
fn parse_models(bytes: &[u8]) -> Result<Models, &'static str> {
    if bytes.len() > MAX_MODELS_BYTES {
        return Err("file too large");
    }
    let models: Models = serde_json::from_slice(bytes).map_err(|_| "invalid models JSON")?;
    if models.data.len() > 10_000 {
        return Err("too many models");
    }
    Ok(models)
}
pub fn parse_catalog(bytes: &[u8]) -> Result<Catalog, &'static str> {
    if bytes.len() > MAX_CATALOG_BYTES {
        return Err("file too large");
    }
    // Read the version before the entries: future shapes are ignored as a whole.
    let mut value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "invalid catalog JSON")?;
    if value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        != Some(1)
    {
        return Err("unsupported schema");
    }
    // Future proof shapes must not prevent use of the unchanged presentation hints.
    if value
        .get("proof_version")
        .is_some_and(|v| v.as_u64() != Some(1))
    {
        if let Some(models) = value
            .get_mut("models")
            .and_then(serde_json::Value::as_object_mut)
        {
            for hint in models
                .values_mut()
                .filter_map(serde_json::Value::as_object_mut)
            {
                hint.remove("proven");
            }
        }
        value["proof_version"] = serde_json::json!(1);
    }
    let mut catalog: Catalog =
        serde_json::from_value(value).map_err(|_| "invalid catalog entries")?;
    if catalog.models.len() > MAX_ENTRIES {
        return Err("catalog exceeds 512-entry limit");
    }
    catalog.models.retain(|id, _| valid_id(id));
    for hint in catalog.models.values_mut() {
        hint.note = sanitize_note(&hint.note);
        if catalog.proof_version != 1 {
            hint.proven = None;
        }
    }
    Ok(catalog)
}
/// Removes terminal control strings (CSI, OSC, DCS and their C1 forms) and controls.
pub fn sanitize_note(note: &str) -> String {
    let mut chars = note.chars().peekable();
    let mut output = String::new();
    while let Some(c) = chars.next() {
        let code = if c == '\u{1b}' { chars.next() } else { Some(c) };
        match code {
            Some('[') if c == '\u{1b}' => {
                for x in chars.by_ref() {
                    if ('@'..='~').contains(&x) {
                        break;
                    }
                }
            }
            Some('\u{9b}') => {
                for x in chars.by_ref() {
                    if ('@'..='~').contains(&x) {
                        break;
                    }
                }
            }
            Some(']' | 'P' | 'X' | '^' | '_') if c == '\u{1b}' => skip_string(&mut chars),
            Some('\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}') => skip_string(&mut chars),
            _ if c == '\u{1b}' => {
                // Consume any remaining intermediate bytes of other ESC sequences.
                if code.is_some_and(|x| (' '..='/').contains(&x)) {
                    while chars.peek().is_some_and(|x| (' '..='/').contains(x)) {
                        chars.next();
                    }
                    chars.next();
                }
            }
            _ if c.is_control()
                || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}') =>
                {}
            _ => output.push(c),
        }
    }
    output.trim().chars().take(MAX_NOTE_CHARS).collect()
}
fn skip_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while let Some(c) = chars.next() {
        if c == '\u{7}' || c == '\u{9c}' {
            break;
        }
        if c == '\u{1b}' && chars.peek() == Some(&'\\') {
            chars.next();
            break;
        }
    }
}
pub fn merge(models: &[u8], catalog: &Catalog) -> Result<Vec<Candidate>, &'static str> {
    if catalog.schema_version != 1 {
        return Err("Unsupported saved catalog schema version");
    }
    let mut seen = BTreeSet::new();
    let mut candidates = Vec::new();
    for model in parse_models(models)?.data {
        if !valid_id(&model.id)
            || !zero(model.pricing.get("prompt"))
            || !zero(model.pricing.get("completion"))
            || !model.pricing.values().all(|v| zero(Some(v)))
            || !model.supported_parameters.iter().any(|p| p == "tools")
            || !seen.insert(model.id.clone())
        {
            continue;
        }
        let hint = catalog.models.get(&model.id).cloned().unwrap_or_default();
        if hint.hidden {
            continue;
        }
        candidates.push(Candidate {
            proven: hint.proven,
            model_id: model.id,
            free: true,
            note: (!hint.note.is_empty()).then_some(hint.note),
            order: hint.order,
            hidden: false,
            recommended_judge: hint.recommended_judge,
        });
    }
    // Stable sort preserves endpoint order among unranked/equally ranked models.
    candidates.sort_by_key(|c| (c.order.is_none(), c.order.unwrap_or(0)));
    Ok(candidates)
}

#[derive(Serialize, Deserialize)]
struct Cache {
    fetched_at: u64,
    body: String,
}
fn read_bounded(path: &Path, limit: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= limit).then_some(bytes)
}
fn read_cache(dir: &Path, source: Source) -> Option<Cache> {
    let bytes = read_bounded(
        &dir.join(format!("{}.json", source.name())),
        source.limit() * 6 + 1024,
    )?;
    let cache: Cache = serde_json::from_slice(&bytes).ok()?;
    source.valid(cache.body.as_bytes()).then_some(cache)
}
// Private callers append a fixed cache filename under data_dir/catalog, so
// even an empty or root data_dir yields a path with a parent directory.
fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().expect("cache parent"))?;
    // Unique sibling temporary file; rename keeps a failed write from poisoning last good data.
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().expect("cache parent"))?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
struct Resolved {
    bytes: Vec<u8>,
    fallback: Option<(&'static str, bool)>,
    fetched: bool,
    attempted: bool,
}
async fn resolve(
    options: &LoadOptions,
    dir: &Path,
    source: Source,
    now: u64,
    fetcher: &impl Fetcher,
) -> Resolved {
    let cache = read_cache(dir, source);
    if let Some(cache) = &cache
        && (!options.enabled
            || (!options.refresh
                && now >= cache.fetched_at
                && now - cache.fetched_at < TTL.as_secs()))
    {
        return Resolved {
            bytes: cache.body.as_bytes().to_vec(),
            fallback: None,
            fetched: false,
            attempted: false,
        };
    }
    let failure_path = dir.join("hints-failed.json");
    let recent_failure = source == Source::Hints
        && !options.refresh
        && read_bounded(&failure_path, 64)
            .and_then(|bytes| serde_json::from_slice::<u64>(&bytes).ok())
            .is_some_and(|failed_at| now >= failed_at && now - failed_at < FAILURE_TTL.as_secs());
    let attempted = options.enabled && !recent_failure;
    let reason = if attempted {
        match tokio::time::timeout(FETCH_TIMEOUT, fetcher.fetch(source)).await {
            Ok(Ok(bytes)) if source.valid(&bytes) => {
                let cache = Cache {
                    fetched_at: now,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                };
                if let Ok(encoded) = serde_json::to_vec(&cache) {
                    let _ = save(&dir.join(format!("{}.json", source.name())), &encoded);
                }
                if source == Source::Hints {
                    let _ = std::fs::remove_file(&failure_path);
                }
                return Resolved {
                    bytes,
                    fallback: None,
                    fetched: true,
                    attempted: true,
                };
            }
            Ok(Ok(bytes)) => match source {
                Source::Models => parse_models(&bytes).err(),
                Source::Hints => parse_catalog(&bytes).err(),
            }
            .unwrap_or("invalid data"),
            Ok(Err(_)) => "fetch failed",
            Err(_) => "timed out",
        }
    } else {
        "updates disabled"
    };
    if attempted && source == Source::Hints {
        let _ = save(&failure_path, now.to_string().as_bytes());
    }
    match cache {
        Some(cache) => Resolved {
            bytes: cache.body.into_bytes(),
            fallback: Some((reason, false)),
            fetched: false,
            attempted,
        },
        None => Resolved {
            bytes: source.builtin().to_vec(),
            fallback: Some((reason, true)),
            fetched: false,
            attempted,
        },
    }
}
/// Bounded concurrent GETs with per-source last-good / built-in fallback. Never returns an error.
pub async fn load(options: &LoadOptions) -> LoadedCatalog {
    load_from_urls(options, MODELS_URL, CATALOG_URL).await
}
/// Explicit transport injection; the CLI restricts test URL overrides to loopback.
pub async fn load_from_urls(
    options: &LoadOptions,
    models_url: &str,
    hints_url: &str,
) -> LoadedCatalog {
    load_with(
        options,
        &HttpFetcher {
            models_url,
            hints_url,
        },
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
    .await
}
/// Deterministic clock and transport seam; no process environment is read here.
pub async fn load_with(options: &LoadOptions, fetcher: &impl Fetcher, now: u64) -> LoadedCatalog {
    let dir = options.data_dir.join("catalog");
    let previous = read_bounded(&dir.join("previous.json"), MAX_CATALOG_BYTES)
        .and_then(|bytes| serde_json::from_slice::<BTreeSet<String>>(&bytes).ok());
    let (models, hints) = tokio::join!(
        resolve(options, &dir, Source::Models, now, fetcher),
        resolve(options, &dir, Source::Hints, now, fetcher)
    );
    // resolve admits only Source::valid bytes or the validated embedded source;
    // these owned byte vectors cannot change between admission and parsing.
    let catalog = parse_catalog(&hints.bytes).expect("validated source or built-in catalog");
    let candidates = merge(&models.bytes, &catalog).expect("validated source or built-in models");
    let ids: BTreeSet<_> = candidates.iter().map(|c| c.model_id.clone()).collect();
    let count = ids.len();
    let status = if !options.enabled {
        Status::Disabled { count }
    } else if let Some((reason, built_in)) = models.fallback {
        Status::Fallback {
            count,
            built_in,
            reason: reason.into(),
            unreadable: !matches!(reason, "fetch failed" | "timed out" | "updates disabled"),
        }
    } else if let Some((reason, built_in)) = hints.fallback {
        if hints.attempted || models.fetched {
            Status::NotesFallback {
                count,
                built_in,
                reason: reason.into(),
            }
        } else {
            Status::Unchanged { count }
        }
    } else if !models.fetched && !hints.fetched {
        Status::Unchanged { count }
    } else {
        Status::Updated {
            models_fetched: models.fetched,
            notes_fetched: hints.fetched,
            count,
            new: previous
                .as_ref()
                .map_or(0, |old| ids.difference(old).count()),
            gone: previous
                .as_ref()
                .map_or(0, |old| old.difference(&ids).count()),
        }
    };
    // Failed/disabled refreshes must not replace the comparison baseline with stale built-ins.
    if options.enabled
        && previous.as_ref() != Some(&ids)
        && models.fallback.is_none()
        && let Ok(bytes) = serde_json::to_vec(&ids)
    {
        let _ = save(&dir.join("previous.json"), &bytes);
    }
    let proven = catalog
        .models
        .iter()
        .filter(|(_, h)| !h.hidden && h.proven.as_ref().is_some_and(Proof::complete))
        .map(|(id, _)| id.clone())
        .collect();
    LoadedCatalog {
        candidates,
        status,
        proven,
    }
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    #[tokio::test]
    async fn public_get_attributes_only_provider_and_rejects_redirects_and_oversize() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/models"))
            .respond_with(ResponseTemplate::new(200).set_body_string("{\"data\":[]}"))
            .mount(&server)
            .await;
        let bytes = fetch_url(&format!("{}/models", server.uri()), Source::Models)
            .await
            .unwrap();
        assert!(parse_models(&bytes).is_ok());
        let requests = server.received_requests().await.unwrap();
        let request = &requests[0];
        assert!(request.body.is_empty());
        assert!(request.url.query().is_none());
        assert_eq!(request.headers.get("user-agent").unwrap(), "squad-catalog");
        for header in ["authorization", "cookie", "referer", "x-title"] {
            assert!(!request.headers.contains_key(header));
        }
        assert_eq!(
            request.headers.get("http-referer").unwrap(),
            env!("CARGO_PKG_REPOSITORY")
        );
        assert_eq!(request.headers.get("x-openrouter-title").unwrap(), "Squad");
        for (endpoint, template) in [
            ("/missing", ResponseTemplate::new(404)),
            (
                "/redirect",
                ResponseTemplate::new(302)
                    .insert_header("location", format!("{}/models", server.uri())),
            ),
            (
                "/large",
                ResponseTemplate::new(200).set_body_bytes(vec![b' '; MAX_CATALOG_BYTES + 1]),
            ),
        ] {
            Mock::given(path(endpoint))
                .respond_with(template)
                .mount(&server)
                .await;
            let result = fetch_url(&format!("{}{endpoint}", server.uri()), Source::Hints).await;
            assert!(result.is_err() || parse_catalog(&result.unwrap()).is_err());
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 4);
        for request in &requests[1..] {
            for header in [
                "authorization",
                "cookie",
                "http-referer",
                "x-openrouter-title",
            ] {
                assert!(
                    !request.headers.contains_key(header),
                    "app headers must stay off the hints host"
                );
            }
        }
    }
}

#[cfg(test)]
mod hostile_catalog_tests {
    use super::*;
    #[test]
    fn an_unsupported_typed_catalog_version_returns_an_error() {
        let mut catalog = parse_catalog(BUILTIN_CATALOG).unwrap();
        catalog.schema_version = 2;
        assert!(
            merge(BUILTIN_MODELS, &catalog)
                .unwrap_err()
                .contains("schema version")
        );
    }
}

#[cfg(test)]
mod property_tests {
    use proptest::prelude::*;
    proptest! {
        #![proptest_config(squad_test_support::property::config())]
        #[test]
        fn property_catalog_decode(bytes in prop_oneof![
            prop::collection::vec(any::<u8>(), 0..4096),
            squad_test_support::property::mutated(include_bytes!("builtin-catalog.json")),
            squad_test_support::property::mutated(include_bytes!("builtin-models.json"))
        ]) {
            if let Err(error) = super::parse_catalog(&bytes) { prop_assert!(!error.is_empty()); }
            if let Err(error) = super::parse_models(&bytes) { prop_assert!(!error.is_empty()); }
        }
    }
}

#[cfg(test)]
mod public_fallback_tests {
    #[test]
    fn descriptions_fallback_also_has_choices_without_provider_diagnostics() {
        let text = super::Status::NotesFallback {
            count: 1,
            built_in: true,
            reason: "Bearer private-token".into(),
        }
        .to_string();
        assert!(text.contains("Model list is current"));
        assert!(text.contains("Recommended:"));
        assert!(text.contains("3. Exit"));
        assert!(!text.contains("private-token"));
    }
    #[test]
    fn every_fallback_has_nonspending_inspection_and_an_exit() {
        for built_in in [false, true] {
            for reason in [
                "fetch failed",
                "model list too large",
                "sk-or-v1-private Bearer token",
            ] {
                let status = super::Status::Fallback {
                    count: 0,
                    built_in,
                    reason: reason.into(),
                    unreadable: false,
                };
                let text = status.to_string();
                assert!(text.contains("Recommended: inspect the local model list"));
                assert!(text.contains("Repair the connection or catalog file"));
                assert!(text.contains("3. Exit"));
                assert!(!text.contains("sk-or-v1-private"));
                assert!(
                    text.contains(if built_in {
                        "this version's list"
                    } else {
                        "your saved list"
                    }) || text.contains("list is too large")
                );
            }
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_status(f)?;
        if matches!(self, Self::Fallback { .. } | Self::NotesFallback { .. }) {
            write!(
                f,
                "\nCatalog operation: {}",
                squad_protocol::public_failure::NO_MODEL_CHARGE
            )?;
        }
        Ok(())
    }
}
