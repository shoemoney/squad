//! Who may talk to the web front end: Host and Origin checks, a one-use bootstrap token
//! (local) or a login token (remote), a session value the page sends in a header, and a failure
//! rate limit. No cookies: browsers send a cookie to every port on a host, so another service
//! on the same machine would receive it.
use super::opts::{Hidden, WebBind};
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
    sync::{Arc, Mutex},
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

/// The address a request's tries are counted against.
fn client_ip(request: &Request) -> IpAddr {
    request
        .extensions()
        .get::<PeerAddr>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |p| p.0.ip())
}

/// What became of one try at the login token.
#[derive(Debug, PartialEq)]
enum Attempt {
    Ok,
    Wrong,
    Blocked,
}

type Failures = HashMap<IpAddr, VecDeque<Instant>>;

/// How many tries this address has failed in the last minute. Only looks; never adds.
fn recent(failures: &mut Failures, key: IpAddr, now: Instant) -> usize {
    let Some(list) = failures.get_mut(&key) else {
        return 0;
    };
    if let Some(cutoff) = now.checked_sub(Duration::from_secs(60)) {
        while list.front().is_some_and(|t| *t < cutoff) {
            list.pop_front();
        }
    }
    let count = list.len();
    if count == 0 {
        failures.remove(&key);
    }
    count
}

fn record(failures: &mut Failures, key: IpAddr, now: Instant) {
    if failures.len() >= MAX_TRACKED_ADDRESSES && !failures.contains_key(&key) {
        // Forget failures that expired. If still full, forget the address with the fewest, so
        // one that is blocked or close to it goes last: it may be quiet for that very reason.
        let cutoff = now.checked_sub(Duration::from_secs(60));
        failures.retain(|_, list| {
            while cutoff.is_some_and(|c| list.front().is_some_and(|t| *t < c)) {
                list.pop_front();
            }
            !list.is_empty()
        });
        if failures.len() >= MAX_TRACKED_ADDRESSES
            && let Some(oldest) = failures
                .iter()
                .min_by_key(|(_, list)| (list.len(), list.back().copied()))
                .map(|(k, _)| *k)
        {
            failures.remove(&oldest);
        }
    }
    failures.entry(key).or_default().push_back(now);
}

/// The request body, up to `limit` bytes and only for so long.
#[allow(clippy::result_large_err)] // the error is the response to send, built once
pub(super) async fn read_body(body: Body, limit: usize) -> Result<Bytes, Response> {
    match tokio::time::timeout(BODY_DEADLINE, axum::body::to_bytes(body, limit)).await {
        Ok(Ok(bytes)) => Ok(bytes),
        Ok(Err(e)) if e.to_string().contains("length limit") => Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "The body is too large.",
        )),
        Ok(Err(_)) => Err(error(
            StatusCode::BAD_REQUEST,
            "The body could not be read. Send it again.",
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

    /// Whether this address has used up its credential attempts.
    fn blocked(&self, ip: IpAddr) -> bool {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        recent(&mut failures, rate_key(ip), (self.clock)()) >= FAILURES_PER_MINUTE
    }

    /// Check, compare and count as one step, so tries made at the same moment cannot all pass
    /// the limit. The local link token is long and random: counting tries protects nothing
    /// there, and another program on this computer could use them up.
    fn attempt(&self, ip: IpAddr, token: &str) -> Attempt {
        if self.mode == WebBind::Local {
            return if self.exchange(token) {
                Attempt::Ok
            } else {
                Attempt::Wrong
            };
        }
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let (key, now) = (rate_key(ip), (self.clock)());
        if recent(&mut failures, key, now) >= FAILURES_PER_MINUTE {
            Attempt::Blocked
        } else if self.exchange(token) {
            Attempt::Ok
        } else {
            record(&mut failures, key, now);
            Attempt::Wrong
        }
    }

    #[cfg(test)]
    fn tracked(&self) -> usize {
        self.failures.lock().unwrap().len()
    }

    fn new_session(&self) -> String {
        let id = crate::auth_token::generate();
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        // Ended ones make room first.
        self.prune(&mut sessions);
        if sessions.len() >= MAX_SESSIONS
            && let Some(oldest) = sessions
                .iter()
                .min_by_key(|(_, s)| s.last_seen)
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

    /// Remove the sessions past their idle or absolute limit, and say what time that was.
    fn prune(&self, sessions: &mut HashMap<String, Session>) -> Instant {
        let now = (self.clock)();
        let limits = self.limits;
        // Local mode has no way back in after an idle expiry (the bootstrap link is one-use),
        // so only the absolute limit applies there; `-w all` also ends sessions after idling.
        let idles = self.mode == WebBind::All;
        sessions.retain(|_, s| {
            now.duration_since(s.created) < limits.absolute
                && (!idles || now.duration_since(s.last_seen) < limits.idle)
        });
        now
    }

    /// Whether this session is live, marking it as used now.
    fn live(&self, id: &str) -> bool {
        self.touch(id).is_some()
    }

    /// Mark a live session as used now: its end signal and the time left before its absolute
    /// limit. A session past its idle or absolute limit is removed.
    fn touch(&self, id: &str) -> Option<(CancellationToken, Duration)> {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let now = self.prune(&mut sessions);
        let limits = self.limits;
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
}

pub fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

fn too_many() -> Response {
    error(
        StatusCode::TOO_MANY_REQUESTS,
        "Too many failed attempts. Wait a minute.",
    )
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
#[derive(Clone)]
pub struct Authed {
    pub session: Option<String>,
}

impl std::fmt::Debug for Authed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Authed")
            .field("session", &self.session.as_ref().map(|_| Hidden))
            .finish()
    }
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
    let ip = client_ip(&request);
    // A live session is never rate limited. Signing in is: behind a proxy every client has the
    // proxy's address, so a stranger's wrong tries can block new sign-ins there; limit tries at
    // the proxy.
    let headers = request.headers();
    let session = session_of(&auth, headers);
    let authed = if session.is_some() {
        Authed { session }
    } else {
        // Only a Bearer header is a try at Squad's token, and only `-w all` takes one: anything
        // else would use up the tries, or the one-use link, that the owner needs to sign in.
        let token = bearer(headers).filter(|_| auth.mode == WebBind::All);
        match token.map(|token| auth.attempt(ip, token)) {
            Some(Attempt::Ok) => Authed { session: None },
            Some(Attempt::Blocked) => return too_many(),
            Some(Attempt::Wrong) | None => {
                let mut response = error(StatusCode::UNAUTHORIZED, "Sign in first.");
                response
                    .headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                return response;
            }
        }
    };
    request.extensions_mut().insert(authed);
    next.run(request).await
}

/// `GET /api/session`: whether the session in the header is live. `POST /api/session` with
/// `{"token": "..."}`: trade the token for a session.
pub async fn session(State(auth): State<Arc<AuthState>>, request: Request) -> Response {
    let ip = client_ip(&request);
    if matches!(*request.method(), Method::GET | Method::HEAD) {
        let mut response = if session_of(&auth, request.headers()).is_some() {
            Json(json!({"ok": true, "mode": auth.mode_name()})).into_response()
        } else if auth.mode == WebBind::Local {
            // Tells the page not to ask for a token: only the one-use link works here.
            let body = json!({"error": "Sign in first.", "mode": auth.mode_name()});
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
    // A cheap refusal before the body is read; `attempt` is what counts.
    if auth.blocked(ip) {
        return too_many();
    }
    let bytes = match read_body(request.into_body(), 64 * 1024).await {
        Ok(bytes) => bytes,
        Err(response) => return response,
    };
    let token = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v.get("token").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default();
    let tried = auth.attempt(ip, &token);
    if tried == Attempt::Blocked {
        return too_many();
    }
    if tried == Attempt::Wrong {
        let why = match auth.mode {
            // The same words as the page's (app.js, NEW_LINK).
            WebBind::Local => {
                "This link has expired or was already used. Press Enter in the terminal that runs Squad for a new link (recommended). No terminal, Enter does nothing, or Squad is not running? Start it again. Or close this tab."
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
            auth.attempt(IpAddr::from(std::net::Ipv4Addr::from(i + 1)), "wrong");
        }
        assert!(auth.tracked() <= MAX_TRACKED_ADDRESSES);
        let fresh = state(WebBind::All, Limits::default());
        for i in 0..FAILURES_PER_MINUTE as u16 {
            let ip: IpAddr = format!("2001:db8:1:2:{i:x}::{i:x}").parse().unwrap();
            fresh.attempt(ip, "wrong");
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

    #[tokio::test(start_paused = true)]
    async fn a_session_signals_its_end_on_expiry_and_when_pushed_out() {
        let wait = Duration::from_secs(5);
        let short = AuthState::with_clock(
            WebBind::Local,
            vec![],
            vec![],
            b"a".repeat(64),
            Limits {
                absolute: Duration::from_millis(100),
                ..Limits::default()
            },
            Arc::new(|| tokio::time::Instant::now().into_std()),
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

    /// A clock the test moves, and the state that reads it.
    fn clocked(
        mode: WebBind,
        limits: Limits,
    ) -> (Arc<AuthState>, impl Fn(u64), Arc<Mutex<Instant>>) {
        let now = Arc::new(Mutex::new(Instant::now()));
        let (read, moved) = (now.clone(), now.clone());
        let auth = AuthState::with_clock(
            mode,
            vec![],
            vec![],
            b"a".repeat(64),
            limits,
            Arc::new(move || *read.lock().unwrap()),
        );
        let advance = move |ms| *moved.lock().unwrap() += Duration::from_millis(ms);
        (auth, advance, now)
    }

    #[test]
    fn a_renewed_link_token_starts_its_own_ten_minutes() {
        let short = Limits {
            bootstrap: Duration::from_millis(100),
            ..Limits::default()
        };
        let (local, advance, _) = clocked(WebBind::Local, short);
        advance(150);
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
        let (local, advance, _) = clocked(WebBind::Local, short);
        advance(60);
        assert!(!local.exchange(&token), "an old bootstrap token is dead");
        let (remote, advance, _) = clocked(WebBind::All, short);
        advance(60);
        assert!(remote.exchange(&token));
        assert!(remote.exchange(&token));
    }

    fn post(body: Body) -> Request {
        Request::post("/api/session").body(body).unwrap()
    }

    #[tokio::test]
    async fn tries_that_arrive_together_cannot_pass_the_limit() {
        let auth = state(WebBind::All, Limits::default());
        let (go, gate) = tokio::sync::watch::channel(false);
        let tries: Vec<_> = (0..100)
            .map(|_| {
                let mut gate = gate.clone();
                let body = Body::from_stream(futures_util::stream::once(async move {
                    let _ = gate.wait_for(|open| *open).await;
                    Ok::<_, std::io::Error>(r#"{"token":"wrong"}"#)
                }));
                tokio::spawn(session(State(auth.clone()), post(body)))
            })
            .collect();
        // Every one is past the first look and waiting for its body.
        tokio::time::sleep(Duration::from_millis(20)).await;
        go.send(true).unwrap();
        let mut said = HashMap::new();
        for one in tries {
            *said.entry(one.await.unwrap().status()).or_insert(0) += 1;
        }
        assert_eq!(said[&StatusCode::UNAUTHORIZED], FAILURES_PER_MINUTE);
        assert_eq!(
            said[&StatusCode::TOO_MANY_REQUESTS],
            100 - FAILURES_PER_MINUTE
        );
    }

    #[test]
    fn a_full_map_never_forgets_the_address_it_is_counting() {
        let (auth, advance, _) = clocked(WebBind::All, Limits::default());
        let counted = IpAddr::from([10, 255, 255, 255]);
        for _ in 1..FAILURES_PER_MINUTE {
            auth.attempt(counted, "wrong");
        }
        advance(1);
        // One more than the map holds.
        for i in 1..=MAX_TRACKED_ADDRESSES as u32 {
            auth.attempt(IpAddr::from(std::net::Ipv4Addr::from(i)), "wrong");
        }
        assert_eq!(auth.tracked(), MAX_TRACKED_ADDRESSES);
        assert_eq!(auth.attempt(counted, "wrong"), Attempt::Wrong);
        assert!(auth.blocked(counted), "its count was not reset");
    }

    #[test]
    fn a_full_map_keeps_a_blocked_address_blocked() {
        let (auth, advance, _) = clocked(WebBind::All, Limits::default());
        let blocked = IpAddr::from([10, 255, 255, 255]);
        for _ in 0..FAILURES_PER_MINUTE {
            auth.attempt(blocked, "wrong");
        }
        advance(1);
        for i in 1..=MAX_TRACKED_ADDRESSES as u32 {
            auth.attempt(IpAddr::from(std::net::Ipv4Addr::from(i)), "wrong");
        }
        assert_eq!(auth.tracked(), MAX_TRACKED_ADDRESSES);
        assert_eq!(auth.attempt(blocked, "wrong"), Attempt::Blocked);
    }

    #[test]
    fn failures_that_expired_do_not_keep_an_address_in_a_full_map() {
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        let ip = |i: u32| IpAddr::from(std::net::Ipv4Addr::from(i));
        let mut failures = Failures::new();
        // Nineteen old failures and a late one: one is left when the map is full.
        for _ in 1..FAILURES_PER_MINUTE {
            record(&mut failures, ip(0), at(0));
        }
        record(&mut failures, ip(0), at(58));
        for i in 1..MAX_TRACKED_ADDRESSES as u32 {
            record(&mut failures, ip(i), at(59));
            record(&mut failures, ip(i), at(59));
        }
        record(&mut failures, ip(u32::MAX), at(61));
        assert_eq!(failures.len(), MAX_TRACKED_ADDRESSES);
        assert!(!failures.contains_key(&ip(0)));
    }

    #[test]
    fn tries_on_many_threads_cannot_pass_the_limit() {
        for _ in 0..50 {
            let (auth, _, _) = clocked(WebBind::All, Limits::default());
            let start = std::sync::Barrier::new(FAILURES_PER_MINUTE * 3);
            let wrong = std::thread::scope(|s| {
                let tries: Vec<_> = (0..FAILURES_PER_MINUTE * 3)
                    .map(|_| {
                        s.spawn(|| {
                            start.wait();
                            auth.attempt(IpAddr::from([10, 0, 0, 1]), "wrong") == Attempt::Wrong
                        })
                    })
                    .collect();
                tries
                    .into_iter()
                    .map(|t| t.join().unwrap())
                    .filter(|w| *w)
                    .count()
            });
            assert_eq!(wrong, FAILURES_PER_MINUTE);
        }
    }

    #[test]
    fn a_full_table_drops_the_session_unused_for_longest() {
        let (auth, advance, _) = clocked(WebBind::All, Limits::default());
        let first = auth.new_session();
        advance(1);
        let unused = auth.new_session();
        advance(1);
        for _ in 2..MAX_SESSIONS {
            auth.new_session();
        }
        assert!(auth.live(&first));
        auth.new_session();
        assert!(auth.live(&first), "it is in use, though it is the oldest");
        assert!(!auth.live(&unused));
    }

    #[test]
    fn a_full_table_drops_an_ended_session_before_a_live_one() {
        let limits = Limits {
            idle: Duration::from_millis(50),
            ..Limits::default()
        };
        let (auth, advance, _) = clocked(WebBind::All, limits);
        let oldest = auth.new_session();
        advance(1);
        let quiet = auth.new_session();
        let busy: Vec<_> = (2..MAX_SESSIONS).map(|_| auth.new_session()).collect();
        advance(40);
        for id in busy.iter().chain([&oldest]) {
            assert!(auth.live(id));
        }
        advance(20); // only the quiet one has now idled out
        auth.new_session();
        assert!(auth.live(&oldest));
        assert!(!auth.live(&quiet));
    }

    #[tokio::test]
    async fn head_asks_about_the_session_like_get() {
        let auth = state(WebBind::All, Limits::default());
        let head = Request::head("/api/session").body(Body::empty()).unwrap();
        let answer = session(State(auth), head).await;
        assert_eq!(answer.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn only_a_body_over_the_limit_is_called_too_large() {
        let large = read_body(Body::from("12345"), 4).await.unwrap_err();
        assert_eq!(large.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let broken = Body::from_stream(futures_util::stream::once(async {
            Err::<Bytes, _>(std::io::Error::other("connection reset"))
        }));
        let broken = read_body(broken, 4).await.unwrap_err();
        assert_eq!(broken.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn debug_output_never_shows_the_session() {
        let show = |id: &str| {
            let session = Some(id.to_owned());
            format!("{:?}", Authed { session })
        };
        assert_eq!(show("one"), show("two"));
        assert!(show("one").contains("[hidden]"), "{}", show("one"));
    }
}
