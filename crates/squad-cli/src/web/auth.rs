//! Who may talk to the web front end: Host and Origin checks, a one-use bootstrap token
//! (local) or a login token (remote), session cookies, a CSRF header and a failure rate limit.
use super::opts::WebBind;
use crate::auth_token::{constant_time_eq, valid_token};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub const COOKIE: &str = "squad_session";
pub const CSRF_HEADER: &str = "x-squad-session";
const FAILURES_PER_MINUTE: usize = 20;
const MAX_SESSIONS: usize = 64;

/// The address of the peer, put on every request by the connection loop.
#[derive(Clone, Copy, Debug)]
pub struct PeerAddr(pub SocketAddr);

struct Session {
    csrf: String,
    created: Instant,
}

pub struct AuthState {
    mode: WebBind,
    tls: bool,
    hosts: Vec<String>,
    origins: Vec<String>,
    /// Local: the bootstrap token, until it is used once. Remote: the login token, always.
    secret: Mutex<Option<Vec<u8>>>,
    sessions: Mutex<HashMap<String, Session>>,
    failures: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl AuthState {
    pub fn new(
        mode: WebBind,
        tls: bool,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
    ) -> Arc<Self> {
        Arc::new(Self {
            mode,
            tls,
            hosts: hosts.into_iter().map(|h| h.to_ascii_lowercase()).collect(),
            origins: origins
                .into_iter()
                .map(|o| o.to_ascii_lowercase())
                .collect(),
            secret: Mutex::new(Some(secret)),
            sessions: Mutex::new(HashMap::new()),
            failures: Mutex::new(HashMap::new()),
        })
    }

    pub fn mode(&self) -> WebBind {
        self.mode
    }

    fn blocked(&self, ip: IpAddr) -> bool {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let list = failures.entry(ip).or_default();
        let cutoff = Instant::now() - Duration::from_secs(60);
        while list.front().is_some_and(|t| *t < cutoff) {
            list.pop_front();
        }
        list.len() >= FAILURES_PER_MINUTE
    }

    fn fail(&self, ip: IpAddr) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        failures.entry(ip).or_default().push_back(Instant::now());
    }

    fn new_session(&self) -> (String, String) {
        let id = crate::auth_token::generate();
        let csrf = crate::auth_token::generate();
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        if sessions.len() >= MAX_SESSIONS
            && let Some(oldest) = sessions
                .iter()
                .min_by_key(|(_, s)| s.created)
                .map(|(k, _)| k.clone())
        {
            sessions.remove(&oldest);
        }
        sessions.insert(
            id.clone(),
            Session {
                csrf: csrf.clone(),
                created: Instant::now(),
            },
        );
        (id, csrf)
    }

    fn session_csrf(&self, id: &str) -> Option<String> {
        let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        // Compare against every stored id so the time taken does not say how much matched.
        let mut found = None;
        for (stored, session) in sessions.iter() {
            if constant_time_eq(stored.as_bytes(), id.as_bytes()) {
                found = Some(session.csrf.clone());
            }
        }
        found
    }

    fn drop_session(&self, id: &str) {
        self.sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
    }

    /// Check a token the browser typed or the URL carried. Local tokens work once.
    fn exchange(&self, token: &str) -> bool {
        let mut secret = self.secret.lock().unwrap_or_else(|e| e.into_inner());
        let ok = valid_token(token)
            && secret
                .as_deref()
                .is_some_and(|s| constant_time_eq(s, token.as_bytes()));
        if ok && self.mode == WebBind::Local {
            *secret = None;
        }
        ok
    }

    fn bearer_ok(&self, headers: &HeaderMap) -> bool {
        if self.mode != WebBind::All {
            return false;
        }
        let Some(value) = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
        else {
            return false;
        };
        let Some((scheme, token)) = value.split_once(' ') else {
            return false;
        };
        scheme.eq_ignore_ascii_case("bearer") && self.exchange(token.trim())
    }

    fn cookie(&self, id: &str) -> String {
        format!(
            "{COOKIE}={id}; HttpOnly; SameSite=Strict; Path=/{}",
            if self.tls { "; Secure" } else { "" }
        )
    }

    fn expired_cookie(&self) -> String {
        format!(
            "{COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{}",
            if self.tls { "; Secure" } else { "" }
        )
    }
}

pub fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn cookie_value(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .map(|(_, value)| value.to_owned())
}

fn is_public(path: &str) -> bool {
    path == "/" || path == "/healthz" || path == "/api/session" || path.starts_with("/assets/")
}

/// Who made the request, once it passed `guard`.
#[derive(Clone, Debug)]
pub struct Authed {
    pub session: Option<String>,
}

pub async fn guard(
    State(auth): State<Arc<AuthState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    let host_ok = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| auth.hosts.contains(&h.to_ascii_lowercase()));
    if !host_ok {
        return error(StatusCode::FORBIDDEN, "That Host is not allowed.");
    }
    if let Some(origin) = headers.get(header::ORIGIN) {
        let origin_ok = origin
            .to_str()
            .is_ok_and(|o| auth.origins.contains(&o.to_ascii_lowercase()));
        if !origin_ok {
            return error(StatusCode::FORBIDDEN, "That Origin is not allowed.");
        }
    }
    let path = request.uri().path().to_owned();
    if is_public(&path) {
        return next.run(request).await;
    }
    let ip = request
        .extensions()
        .get::<PeerAddr>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |p| p.0.ip());
    if auth.blocked(ip) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed attempts. Wait a minute.",
        );
    }
    let headers = request.headers();
    let session = cookie_value(headers);
    let csrf = session.as_deref().and_then(|id| auth.session_csrf(id));
    let authed = if let Some(csrf) = csrf {
        let safe = matches!(
            *request.method(),
            Method::GET | Method::HEAD | Method::OPTIONS
        );
        if !safe {
            let sent = headers
                .get(CSRF_HEADER)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            if !constant_time_eq(csrf.as_bytes(), sent.as_bytes()) {
                return error(
                    StatusCode::FORBIDDEN,
                    "The CSRF header is missing or wrong.",
                );
            }
        }
        Authed { session }
    } else if auth.bearer_ok(headers) {
        Authed { session: None }
    } else {
        if headers.contains_key(header::AUTHORIZATION) {
            auth.fail(ip);
        }
        let mut response = error(StatusCode::UNAUTHORIZED, "Sign in first.");
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return response;
    };
    request.extensions_mut().insert(authed);
    next.run(request).await
}

/// `POST /api/session` with `{"token": "..."}`: trade the token for a cookie and a CSRF value.
pub async fn session(State(auth): State<Arc<AuthState>>, request: Request) -> Response {
    let ip = request
        .extensions()
        .get::<PeerAddr>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |p| p.0.ip());
    if request.method() != Method::POST {
        return error(StatusCode::METHOD_NOT_ALLOWED, "Use POST.");
    }
    if auth.blocked(ip) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed attempts. Wait a minute.",
        );
    }
    let Ok(bytes) = axum::body::to_bytes(request.into_body(), 64 * 1024).await else {
        return error(StatusCode::BAD_REQUEST, "The body is too large.");
    };
    let token = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v.get("token").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default();
    if !auth.exchange(&token) {
        auth.fail(ip);
        return error(
            StatusCode::UNAUTHORIZED,
            "That token is not valid (a local token works once).",
        );
    }
    let (id, csrf) = auth.new_session();
    let mut response = Json(json!({
        "ok": true,
        "csrf": csrf,
        "mode": match auth.mode { WebBind::Local => "local", WebBind::All => "all" },
    }))
    .into_response();
    if let Ok(value) = HeaderValue::from_str(&auth.cookie(&id)) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// `POST /api/logout`
pub async fn logout(State(auth): State<Arc<AuthState>>, request: Request) -> Response {
    if let Some(Authed { session: Some(id) }) = request.extensions().get::<Authed>() {
        auth.drop_session(id);
    }
    let mut response = Json(json!({ "ok": true })).into_response();
    if let Ok(value) = HeaderValue::from_str(&auth.expired_cookie()) {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}
