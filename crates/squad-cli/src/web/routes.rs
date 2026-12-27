//! The HTTP routes: the shell page, the session and logout calls, state, the event stream,
//! actions, saved runs, repository helpers, documents, hand-off prompts and themes.
use super::{
    auth::{self, AuthState},
    paths,
    state::{ActionRequest, HubError, WebHub},
};
use axum::{
    Extension, Json, Router,
    extract::{Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post},
};
use futures_util::{Stream, StreamExt, stream};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    convert::Infallible,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, UNIX_EPOCH},
};
use tokio::sync::broadcast::error::RecvError;

const INDEX: &str = include_str!("../../web/index.html");
const JS: &str = "text/javascript; charset=utf-8";
/// Every embedded browser file, by the name the page asks for: one flat folder, no build step.
const ASSETS: &[(&str, &str, &str)] = &[
    ("seats.js", JS, include_str!("../../web/seats.js")),
    ("app.js", JS, include_str!("../../web/app.js")),
    ("core.js", JS, include_str!("../../web/core.js")),
    ("ui.js", JS, include_str!("../../web/ui.js")),
    ("icons.js", JS, include_str!("../../web/icons.js")),
    ("views.js", JS, include_str!("../../web/views.js")),
    ("run.js", JS, include_str!("../../web/run.js")),
    ("debate.js", JS, include_str!("../../web/debate.js")),
    ("fx.js", JS, include_str!("../../web/fx.js")),
    ("gpu.js", JS, include_str!("../../web/gpu.js")),
    (
        "styles.css",
        "text/css; charset=utf-8",
        include_str!("../../web/styles.css"),
    ),
];
const MAX_DOC_BYTES: u64 = 8 * 1024 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const MAX_COMPLETIONS_SCANNED: usize = 1000;

pub struct RouteState {
    pub hub: Arc<WebHub>,
    pub auth: Arc<AuthState>,
    /// Where `squad-prds/` and `squad-debates/` live.
    pub base: PathBuf,
    /// Folders the browser may name as a repository.
    pub allow: Vec<PathBuf>,
    /// Local mode: this computer's own browser may ask to open a folder.
    pub local: bool,
    pub files: FileList,
}

/// The last repository listed for the folders box, kept for a few seconds: the box asks
/// again as a path is typed, and a listing looks at every file.
#[derive(Default)]
pub struct FileList(std::sync::Mutex<Option<Listed>>);

struct Listed {
    root: PathBuf,
    at: Instant,
    files: Vec<(String, u64)>,
}

impl FileList {
    const KEPT: Duration = Duration::from_secs(5);

    fn get(
        &self,
        root: &Path,
        clock: impl Fn() -> Instant,
        read: impl FnOnce() -> Vec<(String, u64)>,
    ) -> Vec<(String, u64)> {
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(l) = kept.as_ref()
            && l.root == root
            && clock().duration_since(l.at) < Self::KEPT
        {
            return l.files.clone();
        }
        let files = read();
        *kept = Some(Listed {
            root: root.to_owned(),
            // A slow listing is kept from when it ended, or it would be out of date already.
            at: clock(),
            files: files.clone(),
        });
        files
    }
}

type Shared = Arc<RouteState>;

pub fn router(state: Shared) -> Router {
    let auth = state.auth.clone();
    // Remote mode is TLS only; tell browsers to keep it that way.
    let hsts = !state.local;
    Router::new()
        .route("/", get(index))
        .route("/assets/{file}", get(asset))
        .route("/healthz", get(healthz))
        .route(
            "/api/session",
            get(auth::session)
                .post(auth::session)
                .with_state(auth.clone()),
        )
        .route("/api/logout", post(auth::logout).with_state(auth.clone()))
        .route("/api/state", get(get_state))
        .route("/api/events", get(events))
        .route("/api/cmd", post(command))
        .route("/api/saved", get(saved))
        .route("/api/repo/complete", get(repo_complete))
        .route("/api/seats/complete", get(seats_complete))
        .route("/api/repo/scan", get(repo_scan))
        .route("/api/repo/files", get(repo_files))
        .route("/api/repo/paths", get(repo_paths))
        .route("/api/doc", get(doc))
        .route("/api/handoff", get(handoff))
        .route("/api/open-folder", post(open_folder))
        .route("/api/themes", get(themes))
        .route("/api/info", get(info))
        .layer(middleware::from_fn_with_state(auth, auth::guard))
        .layer(middleware::from_fn(move |request, next| {
            security_headers(request, next, hsts)
        }))
        .with_state(state)
}

async fn security_headers(request: Request, next: Next, hsts: bool) -> Response {
    let api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;
    let h = response.headers_mut();
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    );
    if hsts {
        h.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=86400"),
        );
    }
    if api {
        h.entry(header::CACHE_CONTROL)
            .or_insert(HeaderValue::from_static("no-store"));
    } else {
        // The page and its scripts change with every upgrade: always revalidate (ETag-less, so a plain refetch).
        h.entry(header::CACHE_CONTROL)
            .or_insert(HeaderValue::from_static("no-cache"));
    }
    response
}

fn text(body: &'static str, content_type: &'static str) -> Response {
    (
        [(header::CONTENT_TYPE, HeaderValue::from_static(content_type))],
        body,
    )
        .into_response()
}

async fn index() -> Response {
    text(INDEX, "text/html; charset=utf-8")
}

async fn asset(axum::extract::Path(file): axum::extract::Path<String>) -> Response {
    match ASSETS.iter().find(|(name, _, _)| *name == file) {
        Some((_, kind, body)) => text(body, kind),
        None => auth::error(StatusCode::NOT_FOUND, "No such file."),
    }
}

async fn healthz() -> Json<Value> {
    Json(json!({"ok": true}))
}

async fn get_state(State(app): State<Shared>) -> Json<Value> {
    Json(app.hub.snapshot())
}

async fn events(
    State(app): State<Shared>,
    authed: Option<Extension<auth::Authed>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let last = headers
        .get("last-event-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    // The stream stops when the session does; until then it keeps the session from idling out.
    let session = authed.and_then(|Extension(a)| a.session);
    let auth = app.auth.clone();
    let ended = async move {
        match session {
            Some(id) => auth.ended(id).await,
            // A login header, not a session: nothing to sign out of.
            None => std::future::pending().await,
        }
    };
    let sub = app.hub.subscribe(last);
    let hub = app.hub.clone();
    let first = stream::iter(sub.first);
    let live = stream::unfold((sub.live, hub), |(mut rx, hub)| async move {
        match rx.recv().await {
            Ok(event) => Some((event, (rx, hub))),
            // Fell behind: send everything again as a snapshot and carry on.
            Err(RecvError::Lagged(_)) => Some((hub.resync_event(), (rx, hub))),
            Err(RecvError::Closed) => None,
        }
    });
    let mut sent: u64 = 0;
    let body = first
        .chain(live)
        .filter(move |event| {
            // A snapshot carries the id of the last event it includes; never send an older one.
            let fresh = event.id > sent || matches!(event.name, "snapshot" | "resync");
            if fresh {
                sent = sent.max(event.id);
            }
            std::future::ready(fresh)
        })
        .map(|event| {
            Ok::<_, Infallible>(
                Event::default()
                    .id(event.id.to_string())
                    .event(event.name)
                    .data(event.data.to_string()),
            )
        })
        .take_until(ended);
    let boxed: std::pin::Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>> =
        Box::pin(body);
    let sse = Sse::new(boxed).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("heartbeat"),
    );
    (
        [
            ("x-accel-buffering", "no"),
            ("cache-control", "no-cache, no-store"),
        ],
        sse,
    )
}

fn hub_error(error: HubError) -> Response {
    match error {
        HubError::Bad(m) => auth::error(StatusCode::BAD_REQUEST, &m),
        HubError::Forbidden(m) => auth::error(StatusCode::FORBIDDEN, &m),
        HubError::Conflict(m) => auth::error(StatusCode::CONFLICT, &m),
    }
}

async fn command(State(app): State<Shared>, body: axum::body::Body) -> Response {
    let body = match auth::read_body(body, MAX_BODY_BYTES).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let request: ActionRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(e) => {
            return auth::error(
                StatusCode::BAD_REQUEST,
                &format!("Cannot read that action: {e}"),
            );
        }
    };
    match app.hub.dispatch(request) {
        Ok(value) => Json(value).into_response(),
        Err(e) => hub_error(e),
    }
}

async fn saved(State(app): State<Shared>) -> Response {
    let base = app.base.clone();
    let rows = tokio::task::spawn_blocking(move || {
        crate::start::scan(&base)
            .into_iter()
            .map(|r| {
                let rel = r.path.strip_prefix(&base).map_or_else(
                    |_| r.path.display().to_string(),
                    |p| p.display().to_string(),
                );
                (rel, r)
            })
            // Never list a run the page would refuse to open, such as one behind a link.
            .filter(|(rel, _)| paths::confine_artifact(&base, rel).is_ok())
            .collect::<Vec<_>>()
    })
    .await;
    saved_answer(rows)
}

/// A scan that crashed is not an empty history, and must not look like one.
fn saved_answer(
    scanned: Result<Vec<(String, crate::start::RunRow)>, tokio::task::JoinError>,
) -> Response {
    let Ok(rows) = scanned else {
        return auth::error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The saved runs could not be read. Your files were not changed. Try again (recommended), or restart Squad.",
        );
    };
    let rows: Vec<Value> = rows
        .iter()
        .map(|(rel, r)| {
            json!({
                "name": r.name,
                "path": rel,
                "modified": r.modified.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
                "writers": r.writers,
                "ultimate": r.ultimate,
                "v2": r.v2,
                "mode": r.mode.key(),
                "debate": r.debate,
                "summary": r.summary,
            })
        })
        .collect();
    Json(json!({"runs": rows})).into_response()
}

#[derive(Deserialize)]
struct Q {
    q: Option<String>,
    path: Option<String>,
}

async fn seats_complete(State(app): State<Shared>, Query(q): Query<Q>) -> Json<Value> {
    let paths = if app.local {
        tokio::task::spawn_blocking(move || {
            crate::cli_seats::walkthrough::complete_paths(q.q.as_deref().unwrap_or_default())
        })
        .await
        .unwrap_or_default()
    } else {
        Vec::new()
    };
    Json(json!({"paths": paths}))
}

async fn repo_complete(State(app): State<Shared>, Query(q): Query<Q>) -> Json<Value> {
    let input = q.q.unwrap_or_default();
    let allow = app.allow.clone();
    let items = tokio::task::spawn_blocking(move || {
        // Filter before cutting down, or folders that sort late are never offered.
        crate::codepack::complete_dirs(&input, MAX_COMPLETIONS_SCANNED)
            .into_iter()
            // Never name a folder the browser could not open anyway.
            .filter(|c| {
                Path::new(c)
                    .canonicalize()
                    .is_ok_and(|p| allow.iter().any(|root| p.starts_with(root)))
            })
            .take(20)
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default();
    Json(json!({"items": items}))
}

fn confine(app: &RouteState, raw: Option<&str>) -> Result<PathBuf, String> {
    paths::confine_repo(raw.unwrap_or_default(), &app.base, &app.allow)
}

async fn repo_scan(State(app): State<Shared>, Query(q): Query<Q>) -> Response {
    let root = match confine(&app, q.path.as_deref()) {
        Ok(root) => root,
        Err(m) => return auth::error(StatusCode::FORBIDDEN, &m),
    };
    let base = app.base.clone();
    let rooms = app.hub.plan_rooms();
    let result = tokio::task::spawn_blocking(move || {
        crate::codepack::build(&root, &crate::codepack::PackOptions::default()).map(|pack| {
            // The number the terminal's repository screen shows.
            let about = crate::codeui::plan_tokens(&rooms, pack.text_size());
            json!({
                "tokens_about": crate::codepack::fmt_tokens(about.unwrap_or(pack.est_tokens)),
                "root": root.display().to_string(),
                "name": pack.name,
                "files": pack.files.len(),
                "skipped": pack.skipped.len(),
                "lines": pack.lines(),
                "tokens": pack.tokens,
                "bytes": pack.bytes,
                "earlier_review": crate::codepack::find_review_prd(&base, &root).is_some(),
                "git": crate::codepack::is_git_repo(&root),
            })
        })
    })
    .await;
    match result {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(m)) => auth::error(StatusCode::BAD_REQUEST, &m),
        Err(_) => auth::error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The scan stopped unexpectedly.",
        ),
    }
}

async fn repo_files(State(app): State<Shared>, Query(q): Query<Q>) -> Response {
    let root = match confine(&app, q.path.as_deref()) {
        Ok(root) => root,
        Err(m) => return auth::error(StatusCode::FORBIDDEN, &m),
    };
    let result = tokio::task::spawn_blocking(move || {
        crate::codepack::build(&root, &crate::codepack::PackOptions::default()).map(|pack| {
            json!({
                "kept": pack.files.iter().map(|f| json!({"path": f.path, "lines": f.lines, "bytes": f.bytes})).collect::<Vec<_>>(),
                "skipped": pack.skipped.iter().map(|s| json!({"path": s.path, "why": s.why})).collect::<Vec<_>>(),
            })
        })
    })
    .await;
    match result {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(m)) => auth::error(StatusCode::BAD_REQUEST, &m),
        Err(_) => auth::error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The scan stopped unexpectedly.",
        ),
    }
}

#[derive(Deserialize)]
struct Typed {
    path: Option<String>,
    typed: Option<String>,
}

/// The folders box of a code too big for the plans: the terminal's suggestions, sizes and fits.
async fn repo_paths(State(app): State<Shared>, Query(q): Query<Typed>) -> Response {
    let root = match confine(&app, q.path.as_deref()) {
        Ok(root) => root,
        Err(m) => return auth::error(StatusCode::FORBIDDEN, &m),
    };
    let rooms = app.hub.run_rooms();
    let typed = q.typed.unwrap_or_default();
    let found = tokio::task::spawn_blocking(move || {
        let files = app.files.get(&root, Instant::now, || {
            crate::codepack::readable_files(&root)
        });
        crate::codeui::folders_box(&root, files, &rooms, &typed)
    })
    .await;
    let Ok(found) = found else {
        return auth::error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The folder list stopped unexpectedly. Type the folders by hand (recommended).",
        );
    };
    let rows: Vec<Value> = found
        .rows
        .iter()
        .map(|(path, bytes, fits)| {
            let size = crate::codepack::fmt_bytes(*bytes);
            json!({"path": path, "size": size, "fits": fits})
        })
        .collect();
    let line = found
        .line
        .map(|(text, fits)| json!({"text": text, "fits": fits}));
    Json(json!({"rows": rows, "line": line})).into_response()
}

/// Markdown to HTML with every raw HTML tag shown as text and unsafe link targets removed.
pub fn render_markdown(markdown: &str) -> String {
    use pulldown_cmark::{CowStr, Event, Options, Parser, Tag};
    fn safe(url: &str) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        // `//host` leaves this site without naming a scheme.
        if lower.starts_with("//") {
            return false;
        }
        match lower.split_once(':') {
            // After `/`, `?` or `#` a colon is part of the address, not the end of a scheme.
            Some((scheme, _)) if !scheme.contains(['/', '?', '#']) => {
                matches!(scheme, "http" | "https" | "mailto")
            }
            _ => true,
        }
    }
    let parser = Parser::new_ext(
        markdown,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
    )
    .map(|event| match event {
        Event::Html(h) | Event::InlineHtml(h) => Event::Text(h),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe(&dest_url) => Event::Start(Tag::Link {
            link_type,
            dest_url: CowStr::Borrowed("#"),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe(&dest_url) => Event::Start(Tag::Image {
            link_type,
            dest_url: CowStr::Borrowed("#"),
            title,
            id,
        }),
        other => other,
    });
    let mut out = String::new();
    pulldown_cmark::html::push_html(&mut out, parser);
    out
}

fn no_artifact(why: paths::NoArtifact) -> Response {
    match why {
        paths::NoArtifact::Missing(m) => auth::error(StatusCode::NOT_FOUND, &m),
        paths::NoArtifact::Refused(m) => auth::error(StatusCode::FORBIDDEN, &m),
    }
}

#[derive(Debug, PartialEq)]
enum DocError {
    TooLarge,
    Unreadable,
}

/// The document's text. The limit holds while reading, so a file that grows cannot pass it.
fn read_capped(source: impl std::io::Read) -> Result<String, DocError> {
    use std::io::Read;
    let mut bytes = Vec::new();
    source
        .take(MAX_DOC_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| DocError::Unreadable)?;
    if bytes.len() as u64 > MAX_DOC_BYTES {
        return Err(DocError::TooLarge);
    }
    String::from_utf8(bytes).map_err(|_| DocError::Unreadable)
}

async fn doc(State(app): State<Shared>, Query(q): Query<Q>) -> Response {
    let path = match paths::confine_artifact(&app.base, q.path.as_deref().unwrap_or_default()) {
        Ok(p) => p,
        Err(why) => return no_artifact(why),
    };
    // Only a regular file is opened: opening a pipe would wait for its writer.
    let opened = path.is_file().then(|| std::fs::File::open(&path).ok());
    let markdown = match opened.flatten().map(read_capped) {
        Some(Ok(markdown)) => markdown,
        Some(Err(DocError::TooLarge)) => {
            return auth::error(
                StatusCode::NOT_FOUND,
                "That file is over 8 MiB, the most the web page opens. Read it on the computer that runs Squad.",
            );
        }
        _ => {
            return auth::error(
                StatusCode::NOT_FOUND,
                "That file is not a readable document.",
            );
        }
    };
    let html = render_markdown(&markdown);
    Json(json!({"path": q.path, "markdown": markdown, "html": html})).into_response()
}

async fn handoff(State(app): State<Shared>, Query(q): Query<Q>) -> Response {
    let plan = match paths::confine_artifact(&app.base, q.path.as_deref().unwrap_or_default()) {
        Ok(p) if p.is_file() => p,
        Ok(_) => return auth::error(StatusCode::BAD_REQUEST, "Name the plan file."),
        Err(why) => return no_artifact(why),
    };
    let slug = plan
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let code = plan
        .parent()
        .and_then(crate::files::read_code_info)
        .map(|c| (crate::modes::Mode::from_key(&c.mode), PathBuf::from(c.repo)));
    let prompt = match &code {
        Some((mode, repo)) => crate::handoff::code_prompt(*mode, repo, &plan),
        None => crate::handoff::prompt(&plan, &slug),
    };
    Json(json!({"prompt": prompt, "title": crate::handoff::TITLE, "slug": slug})).into_response()
}

async fn open_folder(State(app): State<Shared>, body: axum::body::Body) -> Response {
    if !app.local {
        return auth::error(
            StatusCode::FORBIDDEN,
            "Opening a folder only works when Squad runs on this computer (-w local).",
        );
    }
    let body = match auth::read_body(body, MAX_BODY_BYTES).await {
        Ok(body) => body,
        Err(response) => return response,
    };
    let raw = serde_json::from_slice::<Value>(&body)
        .ok()
        .and_then(|v| v.get("path").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default();
    let path = match paths::confine_artifact(&app.base, &raw) {
        Ok(p) if p.is_dir() => p,
        Ok(p) => p
            .parent()
            .map_or_else(|| app.base.clone(), Path::to_path_buf),
        Err(why) => return no_artifact(why),
    };
    match crate::handoff::open_folder(&path) {
        Ok(m) => Json(json!({"ok": true, "message": m})).into_response(),
        Err(m) => auth::error(StatusCode::BAD_REQUEST, &m),
    }
}

/// What the page needs to know about where it runs: the working folder (the repository picker
/// starts there), whether "open folder" works, and the version.
async fn info(State(app): State<Shared>) -> Json<Value> {
    let base = app.base.clone();
    let start = tokio::task::spawn_blocking(move || crate::codepack::find_root(&base))
        .await
        .unwrap_or_else(|_| app.base.clone());
    let start = if app.allow.iter().any(|root| start.starts_with(root)) {
        start
    } else {
        app.base.clone()
    };
    Json(json!({
        "base": app.base.display().to_string(),
        "repo_start": start.display().to_string(),
        "local": app.local,
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn themes() -> Json<Value> {
    Json(super::themes::themes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_list_is_read_again_for_another_root_or_after_a_while() {
        let list = FileList::default();
        let reads = std::cell::Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            Vec::new()
        };
        let start = Instant::now();
        let after = |secs| move || start + Duration::from_secs(secs);
        list.get(Path::new("a"), after(0), read);
        list.get(Path::new("a"), after(4), read);
        assert_eq!(reads.get(), 1);
        list.get(Path::new("b"), after(4), read);
        list.get(Path::new("b"), after(10), read);
        assert_eq!(reads.get(), 3);
    }

    #[test]
    fn a_slow_listing_is_kept_from_when_it_ended() {
        let list = FileList::default();
        let now = std::cell::Cell::new(Instant::now());
        let reads = std::cell::Cell::new(0);
        let slow = || {
            reads.set(reads.get() + 1);
            now.set(now.get() + Duration::from_secs(6));
            Vec::new()
        };
        list.get(Path::new("a"), || now.get(), slow);
        now.set(now.get() + Duration::from_secs(1));
        list.get(Path::new("a"), || now.get(), slow);
        assert_eq!(reads.get(), 1);
    }

    #[test]
    fn reading_stops_at_the_limit_however_much_there_is() {
        let endless = std::io::repeat(b'a');
        assert_eq!(read_capped(endless), Err(DocError::TooLarge));
        assert_eq!(read_capped(&b"plan"[..]).as_deref(), Ok("plan"));
    }

    #[test]
    fn links_keep_colons_in_their_address_and_never_leave_by_two_slashes() {
        let html = render_markdown("[a](#step:2) [b](page?a:b) [c](//host/x) [d](javascript:x)");
        for kept in [r##"href="#step:2""##, r#"href="page?a:b""#] {
            assert!(html.contains(kept), "{html}");
        }
        assert_eq!(html.matches(r##"href="#""##).count(), 2, "{html}");
    }

    #[tokio::test]
    async fn a_remote_open_folder_is_refused_before_its_body_is_read() {
        let (cmd, _commands) = tokio::sync::mpsc::unbounded_channel();
        let (_events, events) = tokio::sync::mpsc::unbounded_channel();
        let folder = tempfile::tempdir().unwrap();
        let config = super::super::state::HubConfig {
            members: Vec::new(),
            base: folder.path().into(),
            cap_usd: 1.0,
            yolo_file: None,
            env_file: None,
            allow: Vec::new(),
        };
        let ledger = Arc::new(std::sync::Mutex::new(crate::money::Ledger::in_memory()));
        let app = Arc::new(RouteState {
            hub: WebHub::start(config, cmd, events, ledger, false, false),
            auth: AuthState::new(super::super::WebBind::All, vec![], vec![], vec![b'a'; 32]),
            base: folder.path().into(),
            allow: Vec::new(),
            local: false,
            files: Default::default(),
        });
        let never = stream::pending::<Result<axum::body::Bytes, std::io::Error>>();
        let body = axum::body::Body::from_stream(never);
        let answer = tokio::time::timeout(Duration::from_secs(1), open_folder(State(app), body));
        assert_eq!(answer.await.unwrap().status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn a_scan_that_crashed_is_an_error_and_not_an_empty_history() {
        let crashed = tokio::task::spawn_blocking(|| panic!("scan")).await;
        let answer = saved_answer(crashed);
        assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = axum::body::to_bytes(answer.into_body(), 1024).await;
        let body: Value = serde_json::from_slice(&body.unwrap()).unwrap();
        assert!(body.get("runs").is_none());
        assert!(body["error"].as_str().unwrap().contains("not changed"));
    }
}
