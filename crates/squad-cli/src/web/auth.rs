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

pub const CSRF_HEADER: &str = "x-squad-session";
const FAILURES_PER_MINUTE: usize = 20;
const MAX_SESSIONS: usize = 64;
/// The most addresses the failure map remembers; the oldest is dropped past this.
const MAX_TRACKED_ADDRESSES: usize = 4096;
/// A session ends after this long without a request, or this long after sign-in.
const SESSION_IDLE: Duration = Duration::from_secs(12 * 3600);
const SESSION_ABSOLUTE: Duration = Duration::from_secs(7 * 24 * 3600);
/// A local bootstrap token stops working after this long unused.
const BOOTSTRAP_TTL: Duration = Duration::from_secs(10 * 60);

/// The address of the peer, put on every request by the connection loop.
#[derive(Clone, Copy, Debug)]
pub struct PeerAddr(pub SocketAddr);

struct Session {
    csrf: String,
    created: Instant,
    last_seen: Instant,
}

/// Limits that tests shorten.
#[derive(Clone, Copy)]
pub struct Limits {
    pub idle: Duration,
    pub absolute: Duration,
    pub bootstrap: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            idle: SESSION_IDLE,
            absolute: SESSION_ABSOLUTE,
            bootstrap: BOOTSTRAP_TTL,
        }
    }
}

/// Failures are counted per address; an IPv6 client owns a whole /64, so it cannot dodge the
/// limit by rotating through its own prefix.
pub(super) fn rate_key(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let mut octets = v6.octets();
            octets[8..].fill(0);
            IpAddr::V6(octets.into())
        }
        v4 => v4,
    }
}

pub struct AuthState {
    mode: WebBind,
    tls: bool,
    cookie_name: String,
    limits: Limits,
    started: Instant,
    clock: Arc<dyn Fn() -> Instant + Send + Sync>,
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
        port: u16,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
    ) -> Arc<Self> {
        Self::with_limits(mode, tls, port, hosts, origins, secret, Limits::default())
    }

    /// The cookie is named for the port, so two `squad -w` on one machine (and other local
    /// services) never overwrite or receive each other's. Remote mode uses the `__Host-` prefix,
    /// which browsers only accept with Secure, Path=/ and no Domain.
    pub fn with_limits(
        mode: WebBind,
        tls: bool,
        port: u16,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
        limits: Limits,
    ) -> Arc<Self> {
        Self::with_clock(
            mode,
            tls,
            port,
            hosts,
            origins,
            secret,
            limits,
            Arc::new(Instant::now),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn with_clock(
        mode: WebBind,
        tls: bool,
        port: u16,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
        limits: Limits,
        clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    ) -> Arc<Self> {
        let cookie_name = match mode {
            WebBind::All => format!("__Host-squad_session_{port}"),
            WebBind::Local => format!("squad_session_{port}"),
        };
        Arc::new(Self {
            mode,
            tls,
            cookie_name,
            limits,
            started: clock(),
            clock,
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

    fn mode_name(&self) -> &'static str {
        match self.mode {
            WebBind::Local => "local",
            WebBind::All => "all",
        }
    }

    pub fn mode(&self) -> WebBind {
        self.mode
    }

    /// Whether this address has used up its credential attempts. Only looks; never adds.
    fn blocked(&self, ip: IpAddr) -> bool {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let key = rate_key(ip);
        let cutoff = (self.clock)().checked_sub(Duration::from_secs(60));
        let Some(list) = failures.get_mut(&key) else {
            return false;
        };
        if let Some(cutoff) = cutoff {
            while list.front().is_some_and(|t| *t < cutoff) {
                list.pop_front();
            }
        }
        if list.is_empty() {
            failures.remove(&key);
            return false;
        }
        list.len() >= FAILURES_PER_MINUTE
    }

    fn fail(&self, ip: IpAddr) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let now = (self.clock)();
        if failures.len() >= MAX_TRACKED_ADDRESSES {
            // Forget addresses whose failures all expired, then the quietest one if still full.
            let cutoff = now.checked_sub(Duration::from_secs(60));
            failures.retain(|_, list| cutoff.is_none_or(|c| list.back().is_some_and(|t| *t >= c)));
            if failures.len() >= MAX_TRACKED_ADDRESSES
                && let Some(oldest) = failures
                    .iter()
                    .min_by_key(|(_, list)| list.back().copied())
                    .map(|(k, _)| *k)
            {
                failures.remove(&oldest);
            }
        }
        failures.entry(rate_key(ip)).or_default().push_back(now);
    }

    #[cfg(test)]
    fn tracked(&self) -> usize {
        self.failures.lock().unwrap().len()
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
                created: (self.clock)(),
                last_seen: (self.clock)(),
            },
        );
        (id, csrf)
    }

    /// The CSRF value of a live session; a session past its idle or absolute limit is removed.
    fn session_csrf(&self, id: &str) -> Option<String> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let now = (self.clock)();
        let limits = self.limits;
        // Local mode has no way back in after an idle expiry (the bootstrap link is one-use),
        // so only the absolute limit applies there; `-w all` also ends sessions after idling.
        let idles = self.mode == WebBind::All;
        sessions.retain(|_, s| {
            now.duration_since(s.created) < limits.absolute
                && (!idles || now.duration_since(s.last_seen) < limits.idle)
        });
        // Compare against every stored id so the time taken does not say how much matched.
        let mut found = None;
        for (stored, session) in sessions.iter_mut() {
            if constant_time_eq(stored.as_bytes(), id.as_bytes()) {
                session.last_seen = now;
                found = Some(session.csrf.clone());
            }
        }
        found
    }

    /// Mark a session as in use now (an open event stream does this), unless it has expired.
    pub fn touch(&self, id: &str) {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(s) = sessions.get_mut(id) {
            s.last_seen = (self.clock)();
        }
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
        if self.mode == WebBind::Local
            && (self.clock)().duration_since(self.started) > self.limits.bootstrap
        {
            *secret = None;
        }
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
            "{}={id}; HttpOnly; SameSite=Strict; Path=/{}",
            self.cookie_name,
            if self.tls { "; Secure" } else { "" }
        )
    }

    fn expired_cookie(&self) -> String {
        format!(
            "{}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{}",
            self.cookie_name,
            if self.tls { "; Secure" } else { "" }
        )
    }
}

pub fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(n, _)| *n == name)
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
    // A valid cookie is never rate limited: only credential attempts count, so someone sharing
    // the owner's address cannot lock the owner out.
    let headers = request.headers();
    let session = cookie_value(headers, &auth.cookie_name);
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
    } else if headers.contains_key(header::AUTHORIZATION) && auth.blocked(ip) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed attempts. Wait a minute.",
        );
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

/// `GET /api/session`: with a live session cookie, the CSRF value again (a page reload loses
/// it). `POST /api/session` with `{"token": "..."}`: trade the token for a cookie and a CSRF value.
pub async fn session(State(auth): State<Arc<AuthState>>, request: Request) -> Response {
    let ip = request
        .extensions()
        .get::<PeerAddr>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |p| p.0.ip());
    if request.method() == Method::GET {
        let csrf = cookie_value(request.headers(), &auth.cookie_name)
            .and_then(|id| auth.session_csrf(&id));
        let mut response = match csrf {
            Some(csrf) => {
                Json(json!({"ok": true, "csrf": csrf, "mode": auth.mode_name()})).into_response()
            }
            None => error(StatusCode::UNAUTHORIZED, "Sign in first."),
        };
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return response;
    }
    if request.method() != Method::POST {
        return error(StatusCode::METHOD_NOT_ALLOWED, "Use GET or POST.");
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
        "mode": auth.mode_name(),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn state(mode: WebBind, limits: Limits) -> Arc<AuthState> {
        AuthState::with_limits(
            mode,
            mode == WebBind::All,
            4242,
            vec!["h".into()],
            vec![],
            b"a".repeat(64),
            limits,
        )
    }

    #[test]
    fn the_cookie_name_carries_the_port_and_remote_uses_host_prefix() {
        let local = state(WebBind::Local, Limits::default());
        assert!(local.cookie("x").starts_with("squad_session_4242=x;"));
        assert!(!local.cookie("x").contains("Secure"));
        let all = state(WebBind::All, Limits::default());
        let cookie = all.cookie("x");
        assert!(
            cookie.starts_with("__Host-squad_session_4242=x;"),
            "{cookie}"
        );
        assert!(cookie.contains("; Secure") && cookie.contains("Path=/"));
        assert!(!cookie.contains("Domain"));
    }

    #[test]
    fn the_failure_map_is_capped_and_ipv6_is_keyed_by_slash_64() {
        let auth = state(WebBind::Local, Limits::default());
        for i in 0..(MAX_TRACKED_ADDRESSES as u32 + 500) {
            auth.fail(IpAddr::from(std::net::Ipv4Addr::from(i + 1)));
        }
        assert!(auth.tracked() <= MAX_TRACKED_ADDRESSES);
        let fresh = state(WebBind::Local, Limits::default());
        for i in 0..FAILURES_PER_MINUTE as u16 {
            let ip: IpAddr = format!("2001:db8:1:2:{i:x}::{i:x}").parse().unwrap();
            fresh.fail(ip);
        }
        let sibling: IpAddr = "2001:db8:1:2:ffff::1".parse().unwrap();
        assert!(fresh.blocked(sibling), "one /64 shares a budget");
        let other: IpAddr = "2001:db8:1:3::1".parse().unwrap();
        assert!(!fresh.blocked(other));
        // Looking never adds an entry.
        assert_eq!(fresh.tracked(), 1);
    }

    #[test]
    fn sessions_end_after_idle_and_absolute_limits() {
        let idle = state(
            WebBind::All,
            Limits {
                idle: Duration::from_millis(50),
                ..Limits::default()
            },
        );
        let (id, csrf) = idle.new_session();
        assert_eq!(idle.session_csrf(&id), Some(csrf));
        std::thread::sleep(Duration::from_millis(80));
        assert_eq!(idle.session_csrf(&id), None);
        // `touch` (an open event stream) keeps an idle-limited session alive.
        let (id, csrf) = idle.new_session();
        for _ in 0..4 {
            std::thread::sleep(Duration::from_millis(30));
            idle.touch(&id);
        }
        assert_eq!(idle.session_csrf(&id), Some(csrf));
        let absolute = state(
            WebBind::Local,
            Limits {
                absolute: Duration::from_millis(120),
                ..Limits::default()
            },
        );
        let (id, _) = absolute.new_session();
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(50));
            let _ = absolute.session_csrf(&id);
        }
        assert_eq!(
            absolute.session_csrf(&id),
            None,
            "touching does not extend it"
        );
    }

    #[test]
    fn local_sessions_never_idle_out_but_keep_the_absolute_limit() {
        let now = Arc::new(Mutex::new(Instant::now()));
        let clock = now.clone();
        let local = AuthState::with_clock(
            WebBind::Local,
            false,
            8080,
            vec![],
            vec![],
            b"a".repeat(64),
            Limits {
                idle: Duration::from_millis(30),
                absolute: Duration::from_millis(200),
                ..Limits::default()
            },
            Arc::new(move || *clock.lock().unwrap()),
        );
        let (id, csrf) = local.new_session();
        *now.lock().unwrap() += Duration::from_millis(80);
        assert_eq!(local.session_csrf(&id), Some(csrf.clone()));
        *now.lock().unwrap() += Duration::from_millis(119);
        local.touch(&id);
        assert_eq!(local.session_csrf(&id), Some(csrf));
        *now.lock().unwrap() += Duration::from_millis(1);
        assert_eq!(
            local.session_csrf(&id),
            None,
            "absolute expiry is exact, even after touch"
        );
    }

    #[test]
    fn the_bootstrap_token_expires_but_the_remote_login_token_does_not() {
        let short = Limits {
            bootstrap: Duration::from_millis(30),
            ..Limits::default()
        };
        let token = String::from_utf8(b"a".repeat(64)).unwrap();
        let local = state(WebBind::Local, short);
        std::thread::sleep(Duration::from_millis(60));
        assert!(!local.exchange(&token), "an old bootstrap token is dead");
        let remote = state(WebBind::All, short);
        std::thread::sleep(Duration::from_millis(60));
        assert!(remote.exchange(&token));
        assert!(remote.exchange(&token));
    }
}
