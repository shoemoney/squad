//! Who may talk to the web front end: Host and Origin checks, a one-use bootstrap token
//! (local) or a login token (remote), a session value the page sends in a header, and a failure
//! rate limit. No cookies: browsers send a cookie to every port on a host, so another service
//! on the same machine would receive it.
use super::opts::WebBind;
use crate::auth_token::{constant_time_eq, valid_token};
use axum::{
    Json,
    body::{Body, Bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

pub const SESSION_HEADER: &str = "x-squad-session";
const FAILURES_PER_MINUTE: usize = 20;
const MAX_SESSIONS: usize = 64;
/// The most addresses the failure map remembers; the oldest is dropped past this.
const MAX_TRACKED_ADDRESSES: usize = 4096;
/// A session ends after this long without a request, or this long after sign-in.
const SESSION_IDLE: Duration = Duration::from_secs(12 * 3600);
const SESSION_ABSOLUTE: Duration = Duration::from_secs(7 * 24 * 3600);
/// A local bootstrap token stops working after this long unused.
const BOOTSTRAP_TTL: Duration = Duration::from_secs(10 * 60);

/// A request body must arrive within this long, or its connection slot is given back.
const BODY_DEADLINE: Duration = Duration::from_secs(15);

/// The request body, up to `limit` bytes and only for so long.
#[allow(clippy::result_large_err)] // the error is the response to send, built once
pub(super) async fn read_body(body: Body, limit: usize) -> Result<Bytes, Response> {
    match tokio::time::timeout(BODY_DEADLINE, axum::body::to_bytes(body, limit)).await {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(_)) => Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "The body is too large.",
        )),
        Err(_) => {
            let mut response = error(
                StatusCode::REQUEST_TIMEOUT,
                "The request took too long to arrive. Send it again.",
            );
            let close = HeaderValue::from_static("close");
            response.headers_mut().insert(header::CONNECTION, close);
            Err(response)
        }
    }
}

/// The address of the peer, put on every request by the connection loop.
#[derive(Clone, Copy, Debug)]
pub struct PeerAddr(pub SocketAddr);

struct Session {
    created: Instant,
    last_seen: Instant,
    /// Cancelled when the session is removed, however that happens.
    ended: CancellationToken,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.ended.cancel();
    }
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
    limits: Limits,
    clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    hosts: Vec<String>,
    origins: Vec<String>,
    /// Local: the bootstrap token and when it was made, until it is used once. Remote: the login
    /// token, always.
    secret: Mutex<Option<(Vec<u8>, Instant)>>,
    sessions: Mutex<HashMap<String, Session>>,
    failures: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
    /// Enter in the terminal prints a new link right now (`-w local` only).
    links_on_enter: AtomicBool,
}

impl AuthState {
    pub fn new(
        mode: WebBind,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
    ) -> Arc<Self> {
        Self::with_limits(mode, hosts, origins, secret, Limits::default())
    }

    pub fn with_limits(
        mode: WebBind,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
        limits: Limits,
    ) -> Arc<Self> {
        Self::with_clock(mode, hosts, origins, secret, limits, Arc::new(Instant::now))
    }

    fn with_clock(
        mode: WebBind,
        hosts: Vec<String>,
        origins: Vec<String>,
        secret: Vec<u8>,
        limits: Limits,
        clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new(Self {
            mode,
            limits,
            secret: Mutex::new(Some((secret, clock()))),
            clock,
            hosts: hosts.into_iter().map(|h| h.to_ascii_lowercase()).collect(),
            origins: origins
                .into_iter()
                .map(|o| o.to_ascii_lowercase())
                .collect(),
            sessions: Mutex::new(HashMap::new()),
            failures: Mutex::new(HashMap::new()),
            links_on_enter: AtomicBool::new(false),
        })
    }

    pub(super) fn enter_watched(&self, on: bool) {
        self.links_on_enter.store(on, Ordering::Relaxed);
    }

    fn links_on_enter(&self) -> bool {
        self.links_on_enter.load(Ordering::Relaxed)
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
        // The local link token is long and random: counting tries protects nothing there, and
        // another program on this computer could use them up.
        if self.mode == WebBind::Local {
            return;
        }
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

    fn new_session(&self) -> String {
        let id = crate::auth_token::generate();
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
                created: (self.clock)(),
                last_seen: (self.clock)(),
                ended: CancellationToken::new(),
            },
        );
        id
    }

    /// Whether this session is live, marking it as used now.
    fn live(&self, id: &str) -> bool {
        self.touch(id).is_some()
    }

    /// Mark a live session as used now: its end signal and the time left before its absolute
    /// limit. A session past its idle or absolute limit is removed.
    fn touch(&self, id: &str) -> Option<(CancellationToken, Duration)> {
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
                let left = limits.absolute - now.duration_since(session.created);
                found = Some((session.ended.clone(), left));
            }
        }
        found
    }

    /// Returns when this session ends: sign-out, expiry, or being pushed out by newer ones. While
    /// it is polled (an open event stream) the session counts as in use.
    pub async fn ended(self: Arc<Self>, id: String) {
        while let Some((ended, left)) = self.touch(&id) {
            tokio::select! {
                () = ended.cancelled() => return,
                () = tokio::time::sleep(left.min(Duration::from_secs(60))) => {}
            }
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
            && secret.as_ref().is_some_and(|(_, made)| {
                (self.clock)().duration_since(*made) > self.limits.bootstrap
            })
        {
            *secret = None;
        }
        let ok = valid_token(token)
            && secret
                .as_ref()
                .is_some_and(|(s, _)| constant_time_eq(s, token.as_bytes()));
        if ok && self.mode == WebBind::Local {
            *secret = None;
        }
        ok
    }

    /// A new one-use link token (`-w local` only). An unused earlier one stops working; sessions
    /// stay as they are.
    pub(super) fn renew(&self) -> Option<String> {
        if self.mode != WebBind::Local {
            return None;
        }
        let token = crate::auth_token::generate();
        let mut secret = self.secret.lock().unwrap_or_else(|e| e.into_inner());
        *secret = Some((token.clone().into_bytes(), (self.clock)()));
        Some(token)
    }

    fn bearer_ok(&self, headers: &HeaderMap) -> bool {
        self.mode == WebBind::All && bearer(headers).is_some_and(|token| self.exchange(token))
    }
}

pub fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

/// The live session named by the request, if any.
fn session_of(auth: &AuthState, headers: &HeaderMap) -> Option<String> {
    let id = headers.get(SESSION_HEADER)?.to_str().ok()?;
    auth.live(id).then(|| id.to_owned())
}

/// The token of an `Authorization: Bearer` header. Other schemes belong to someone else, such as
/// a reverse proxy's own password.
fn bearer(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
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
    // A live session is never rate limited: only credential attempts count, so someone sharing
    // the owner's address cannot lock the owner out.
    let headers = request.headers();
    let session = session_of(&auth, headers);
    // Only a Bearer header is a try at Squad's token. Anything else would use up the tries the
    // owner needs to sign in.
    let login_header = bearer(headers).is_some();
    let authed = if session.is_some() {
        Authed { session }
    } else if login_header && auth.blocked(ip) {
        return error(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed attempts. Wait a minute.",
        );
    } else if auth.bearer_ok(headers) {
        Authed { session: None }
    } else {
        if login_header {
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

/// `GET /api/session`: whether the session in the header is live. `POST /api/session` with
/// `{"token": "..."}`: trade the token for a session.
pub async fn session(State(auth): State<Arc<AuthState>>, request: Request) -> Response {
    let ip = request
        .extensions()
        .get::<PeerAddr>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |p| p.0.ip());
    if request.method() == Method::GET {
        let mut response = if session_of(&auth, request.headers()).is_some() {
            Json(json!({"ok": true, "mode": auth.mode_name()})).into_response()
        } else if auth.mode == WebBind::Local {
            // Tells the page not to ask for a token: only the one-use link works here.
            let body = json!({
                "error": "Sign in first.",
                "mode": auth.mode_name(),
                "links_on_enter": auth.links_on_enter(),
            });
            (StatusCode::UNAUTHORIZED, Json(body)).into_response()
        } else {
            error(StatusCode::UNAUTHORIZED, "Sign in first.")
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
    let bytes = match read_body(request.into_body(), 64 * 1024).await {
        Ok(bytes) => bytes,
        Err(response) => return response,
    };
    let token = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v.get("token").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default();
    if !auth.exchange(&token) {
        auth.fail(ip);
        let why = match auth.mode {
            WebBind::Local if auth.links_on_enter() => {
                "This link has expired or was already used. Press Enter in the terminal that runs Squad for a new link (if Squad is in the background, run fg first)."
            }
            WebBind::Local => {
                "This link has expired or was already used. Restart Squad for a new link."
            }
            WebBind::All => "That token is not valid.",
        };
        return error(StatusCode::UNAUTHORIZED, why);
    }
    let mut response = Json(json!({
        "ok": true,
        "session": auth.new_session(),
        "mode": auth.mode_name(),
    }))
    .into_response();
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
    Json(json!({ "ok": true })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(mode: WebBind, limits: Limits) -> Arc<AuthState> {
        AuthState::with_limits(mode, vec!["h".into()], vec![], b"a".repeat(64), limits)
    }

    #[test]
    fn the_failure_map_is_capped_and_ipv6_is_keyed_by_slash_64() {
        let auth = state(WebBind::All, Limits::default());
        for i in 0..(MAX_TRACKED_ADDRESSES as u32 + 500) {
            auth.fail(IpAddr::from(std::net::Ipv4Addr::from(i + 1)));
        }
        assert!(auth.tracked() <= MAX_TRACKED_ADDRESSES);
        let fresh = state(WebBind::All, Limits::default());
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
        let now = Arc::new(Mutex::new(Instant::now()));
        let clock = now.clone();
        let advance = |ms| *now.lock().unwrap() += Duration::from_millis(ms);
        let remote = AuthState::with_clock(
            WebBind::All,
            vec![],
            vec![],
            b"a".repeat(64),
            Limits {
                idle: Duration::from_millis(50),
                absolute: Duration::from_millis(200),
                ..Limits::default()
            },
            Arc::new(move || *clock.lock().unwrap()),
        );
        let id = remote.new_session();
        advance(50);
        assert!(!remote.live(&id), "idle");
        // Use (a request, or an open event stream) keeps it from idling out, up to the absolute
        // limit and no further.
        let id = remote.new_session();
        for _ in 0..4 {
            advance(49);
            assert!(remote.live(&id));
        }
        advance(4);
        assert!(!remote.live(&id), "absolute");
    }

    #[test]
    fn local_sessions_never_idle_out_but_keep_the_absolute_limit() {
        let now = Arc::new(Mutex::new(Instant::now()));
        let clock = now.clone();
        let local = AuthState::with_clock(
            WebBind::Local,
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
        let id = local.new_session();
        *now.lock().unwrap() += Duration::from_millis(80);
        assert!(local.live(&id));
        *now.lock().unwrap() += Duration::from_millis(119);
        assert!(local.live(&id));
        *now.lock().unwrap() += Duration::from_millis(1);
        assert!(!local.live(&id), "absolute expiry is exact, even after use");
    }

    #[tokio::test]
    async fn a_session_signals_its_end_on_expiry_and_when_pushed_out() {
        let wait = Duration::from_secs(5);
        let short = state(
            WebBind::Local,
            Limits {
                absolute: Duration::from_millis(100),
                ..Limits::default()
            },
        );
        let id = short.new_session();
        tokio::time::timeout(wait, short.clone().ended(id.clone()))
            .await
            .expect("ends at its limit with no request");
        assert!(!short.live(&id));
        let full = state(WebBind::Local, Limits::default());
        let oldest = full.new_session();
        let ended = tokio::spawn(full.clone().ended(oldest));
        tokio::task::yield_now().await;
        for _ in 0..MAX_SESSIONS {
            full.new_session();
        }
        tokio::time::timeout(wait, ended)
            .await
            .expect("ends when pushed out")
            .unwrap();
    }

    #[test]
    fn a_renewed_link_token_starts_its_own_ten_minutes() {
        let short = Limits {
            bootstrap: Duration::from_millis(100),
            ..Limits::default()
        };
        let local = state(WebBind::Local, short);
        std::thread::sleep(Duration::from_millis(150));
        let token = local.renew().expect("local mode");
        assert!(local.exchange(&token));
        assert!(!local.exchange(&token), "still one use");
        assert!(state(WebBind::All, short).renew().is_none());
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
