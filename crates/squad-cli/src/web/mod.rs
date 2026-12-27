//! The web front end: `squad -w` serves the same engine as the terminal app to a browser.
//!
//! One process owns one engine ([`crate::engine::spawn`], unchanged) behind one [`state::WebHub`].
//! Local mode listens on 127.0.0.1 with a one-use bootstrap token in the URL fragment; `all`
//! mode listens on every interface over TLS and refuses to start without TLS, a public https
//! origin and a long token. See docs/plans/web-frontend/.
pub mod auth;
pub mod opts;
pub mod paths;
pub mod routes;
pub mod state;
mod terminal;
mod themes;
pub mod tls;

pub use opts::{ValidatedWeb, WebBind, WebOptions, validate_options, web_env};

use crate::{
    config::{self, Config},
    engine,
    money::{Ledger, SharedLedger},
};
use hyper_util::rt::TokioIo;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    convert::Infallible,
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

const TLS_HANDSHAKE: Duration = Duration::from_secs(10);
/// A client has this long to send each request head, or the connection is closed.
const HEADER_READ: Duration = Duration::from_secs(15);
/// Open connections served at once across every listener; more are dropped before anything is read.
pub const MAX_CONNECTIONS: usize = 256;
/// Open connections from one address (IPv6 by /64); more are dropped, so one client cannot use
/// up every slot. Never above the global cap.
pub const MAX_PER_IP: usize = 32;

/// Everything `start` needs, so tests can run the server in-process.
pub struct Params {
    pub config: Config,
    pub cwd: PathBuf,
    pub ledger: SharedLedger,
    pub tuning: engine::Tuning,
    pub web: ValidatedWeb,
    pub yolo_on: bool,
    /// Where a YOLO toggle is remembered (local mode only).
    pub yolo_file: Option<PathBuf>,
    /// The connection cap (`MAX_CONNECTIONS` in `squad -w`; tests use less, since macOS gives a
    /// process only 256 open files by default).
    pub max_connections: usize,
}

/// A running server.
pub struct Running {
    #[cfg(test)]
    engine_cli_off: bool,
    pub addrs: Vec<SocketAddr>,
    /// The one-use bootstrap token (`-w local` only).
    pub bootstrap_token: Option<String>,
    pub hub: Arc<state::WebHub>,
    pub tls: bool,
    pub public_origin: Option<String>,
    auth: Arc<auth::AuthState>,
    stop: CancellationToken,
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Running {
    /// The URL to open: local mode includes the bootstrap token; remote mode never prints it.
    pub fn url(&self) -> String {
        match (&self.public_origin, &self.bootstrap_token) {
            (Some(origin), _) => format!("{origin}/"),
            (None, Some(token)) => local_url(self.port(), token),
            (None, None) => String::new(),
        }
    }

    fn port(&self) -> u16 {
        self.addrs.first().map_or(0, SocketAddr::port)
    }

    /// Each Enter in the terminal prints a new one-use link (`-w local` only). False when there is
    /// no terminal to read.
    fn new_link_on_enter(&self) -> bool {
        let (auth, port) = (self.auth.clone(), self.port());
        let watched = self.auth.clone();
        terminal::on_enter(
            move || {
                if let Some(token) = auth.renew() {
                    eprintln!("Squad web: {}", local_url(port, &token));
                }
            },
            move |on| watched.enter_watched(on),
        )
    }

    pub async fn shutdown(self) {
        // Stop spending first: refuse new actions, drop any price, stop writers and debates.
        self.hub.shutdown();
        tokio::time::sleep(Duration::from_millis(200)).await;
        self.stop.cancel();
        for task in self.tasks {
            let _ = tokio::time::timeout(Duration::from_secs(5), task).await;
        }
    }
}

fn local_url(port: u16, token: &str) -> String {
    format!("http://127.0.0.1:{port}/#token={token}")
}

fn host_port(host: &str, port: u16) -> String {
    format!("{host}:{port}")
}

/// Check the folder, open the engine, bind and serve. Nothing is bound before every check passed.
pub async fn start(mut p: Params) -> Result<Running, String> {
    crate::cli_seats::gate(
        &mut p.config.cli,
        if p.web.bind == WebBind::All {
            crate::cli_seats::Surface::RemoteWeb
        } else {
            crate::cli_seats::Surface::LocalWeb
        },
    );
    let web = p.web.clone();
    let tls_config = match &web.tls {
        Some(files) => Some(tls::load_tls_config(&files.cert, &files.key)?),
        None => None,
    };
    let cwd = p
        .cwd
        .canonicalize()
        .map_err(|_| "Cannot resolve the working directory.".to_owned())?;
    let mut allow = vec![cwd.clone()];
    if let Ok(root) = crate::codepack::find_root(&cwd).canonicalize() {
        allow.push(root);
    }
    // Resolved like the paths they are compared with (on macOS /var is /private/var).
    allow.extend(
        web.allow_paths
            .iter()
            .map(|p| p.canonicalize().unwrap_or_else(|_| p.clone())),
    );
    allow.sort();
    allow.dedup();

    let cap_usd = p.config.daily_max_usd;
    let members = p.config.members.clone();
    let env_file = p.config.env_file.clone();
    #[cfg(test)]
    let engine_cli_off = p.config.cli.off;
    let (cmd, events) = engine::spawn_tuned(p.config, cwd.clone(), p.ledger.clone(), p.tuning)?;
    let local = web.bind == WebBind::Local;
    let hub = state::WebHub::start(
        state::HubConfig {
            members,
            base: cwd.clone(),
            cap_usd,
            yolo_file: p.yolo_file,
            env_file,
            allow: allow.clone(),
        },
        cmd,
        events,
        p.ledger,
        p.yolo_on,
        local,
    );

    // Bind first: the port decides which Host values are accepted.
    let listeners = bind(&web).await?;
    let addrs: Vec<SocketAddr> = listeners
        .iter()
        .filter_map(|l| l.local_addr().ok())
        .collect();
    let port = addrs.first().map_or(web.port, SocketAddr::port);

    let (hosts, origins, secret, bootstrap, public_origin) = match web.bind {
        WebBind::Local => {
            let token = crate::auth_token::generate();
            let names = ["127.0.0.1", "localhost", "[::1]"];
            (
                names.iter().map(|h| host_port(h, port)).collect::<Vec<_>>(),
                names
                    .iter()
                    .map(|h| format!("http://{}", host_port(h, port)))
                    .collect::<Vec<_>>(),
                token.clone().into_bytes(),
                Some(token),
                None,
            )
        }
        WebBind::All => {
            let origin = web.origin.clone().ok_or("The public origin is missing.")?;
            let host = origin.host_str().unwrap_or_default().to_owned();
            let mut hosts = vec![match origin.port() {
                Some(port) => host_port(&host, port),
                None => host.clone(),
            }];
            if origin.port() == Some(443) {
                hosts.push(host);
            }
            let text = opts::origin_string(&origin);
            (
                hosts,
                vec![text.clone()],
                web.token.clone().ok_or("The token is missing.")?,
                None,
                Some(text),
            )
        }
    };
    let auth = auth::AuthState::new(web.bind, hosts, origins, secret);
    let router = routes::router(Arc::new(routes::RouteState {
        hub: hub.clone(),
        auth: auth.clone(),
        base: cwd,
        allow,
        local,
    }));
    let stop = CancellationToken::new();
    let acceptor = tls_config.map(tls::acceptor);
    let slots = Arc::new(Slots::new(p.max_connections.max(1)));
    let tasks = listeners
        .into_iter()
        .map(|listener| {
            tokio::spawn(accept_loop(
                listener,
                acceptor.clone(),
                router.clone(),
                stop.clone(),
                slots.clone(),
            ))
        })
        .collect();
    Ok(Running {
        #[cfg(test)]
        engine_cli_off,
        addrs,
        bootstrap_token: bootstrap,
        hub,
        tls: acceptor_is_tls(&web),
        public_origin,
        auth,
        stop,
        tasks,
    })
}

fn acceptor_is_tls(web: &ValidatedWeb) -> bool {
    web.tls.is_some()
}

async fn bind(web: &ValidatedWeb) -> Result<Vec<TcpListener>, String> {
    let fail = |addr: SocketAddr, e: io::Error| {
        format!(
            "Squad web cannot listen on {addr}: {e}. Pick another port with --port, or stop the program using it."
        )
    };
    match web.bind {
        WebBind::Local => {
            let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), web.port);
            Ok(vec![
                TcpListener::bind(addr).await.map_err(|e| fail(addr, e))?,
            ])
        }
        WebBind::All => {
            if web.port == 0 {
                let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);
                return Ok(vec![
                    TcpListener::bind(addr).await.map_err(|e| fail(addr, e))?,
                ]);
            }
            // One listener per family: whether `::` also takes IPv4 is a system setting, so ask
            // for neither to depend on it.
            let v6 = SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), web.port);
            let v4 = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), web.port);
            each_family([(v6, listen(v6)), (v4, listen(v4))]).map_err(|(addr, e)| fail(addr, e))
        }
    }
}

/// A listener for this address's family only.
fn listen(addr: SocketAddr) -> io::Result<TcpListener> {
    let socket = Socket::new(Domain::for_address(addr), Type::STREAM, Some(Protocol::TCP))?;
    if addr.is_ipv6() {
        socket.set_only_v6(true)?;
    }
    // As `TcpListener::bind` does: a restart need not wait for old connections to time out.
    #[cfg(unix)]
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&addr.into())?;
    socket.listen(1024)?;
    TcpListener::from_std(socket.into())
}

/// Keep what could be bound. A family this machine does not have is skipped, unless it is the
/// only one left; any other error is real.
fn each_family<T>(
    tried: [(SocketAddr, io::Result<T>); 2],
) -> Result<Vec<T>, (SocketAddr, io::Error)> {
    let mut open = Vec::new();
    let mut missing = None;
    for (addr, result) in tried {
        match result {
            Ok(listener) => open.push(listener),
            Err(e) if no_such_family(&e) => missing = Some((addr, e)),
            Err(e) => return Err((addr, e)),
        }
    }
    match missing {
        Some(failed) if open.is_empty() => Err(failed),
        _ => Ok(open),
    }
}

fn no_such_family(e: &io::Error) -> bool {
    #[cfg(unix)]
    if matches!(
        e.raw_os_error(),
        Some(libc::EAFNOSUPPORT | libc::EPROTONOSUPPORT)
    ) {
        return true;
    }
    e.kind() == io::ErrorKind::AddrNotAvailable
}

async fn accept_loop(
    listener: TcpListener,
    acceptor: Option<tokio_rustls::TlsAcceptor>,
    router: axum::Router,
    stop: CancellationToken,
    slots: Arc<Slots>,
) {
    loop {
        let (stream, peer) = tokio::select! {
            () = stop.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok(pair) => pair,
                Err(_) => {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    continue;
                }
            },
        };
        // At the cap the connection is dropped before anything is read from it.
        let Some(permit) = slots.acquire(peer.ip()) else {
            continue;
        };
        let (router, acceptor, stop) = (router.clone(), acceptor.clone(), stop.clone());
        tokio::spawn(async move {
            let _permit = permit;
            let _ = stream.set_nodelay(true);
            match acceptor {
                Some(acceptor) => {
                    // Plain HTTP on this port fails the handshake and the connection is dropped.
                    let Ok(Ok(tls)) =
                        tokio::time::timeout(TLS_HANDSHAKE, acceptor.accept(stream)).await
                    else {
                        return;
                    };
                    serve_connection(TokioIo::new(tls), peer, router, stop).await;
                }
                None => serve_connection(TokioIo::new(stream), peer, router, stop).await,
            }
        });
    }
}

/// The connection caps: one across everything, one per client address.
struct Slots {
    global: Arc<tokio::sync::Semaphore>,
    per_ip: Arc<Mutex<std::collections::HashMap<IpAddr, usize>>>,
    ip_cap: usize,
}

/// Held while a connection is open; frees both slots when dropped.
struct Slot {
    _global: tokio::sync::OwnedSemaphorePermit,
    per_ip: Arc<Mutex<std::collections::HashMap<IpAddr, usize>>>,
    key: IpAddr,
}

impl Slots {
    fn new(max: usize) -> Self {
        Self {
            global: Arc::new(tokio::sync::Semaphore::new(max)),
            per_ip: Arc::new(Mutex::new(std::collections::HashMap::new())),
            ip_cap: MAX_PER_IP.min(max),
        }
    }

    fn acquire(&self, ip: IpAddr) -> Option<Slot> {
        let key = auth::rate_key(ip);
        let mut counts = self.per_ip.lock().unwrap_or_else(|e| e.into_inner());
        if counts.get(&key).copied().unwrap_or(0) >= self.ip_cap {
            return None;
        }
        let permit = self.global.clone().try_acquire_owned().ok()?;
        *counts.entry(key).or_insert(0) += 1;
        Some(Slot {
            _global: permit,
            per_ip: self.per_ip.clone(),
            key,
        })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut counts = self.per_ip.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = counts.get_mut(&self.key) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                counts.remove(&self.key);
            }
        }
    }
}

async fn serve_connection<I>(
    io: TokioIo<I>,
    peer: SocketAddr,
    router: axum::Router,
    stop: CancellationToken,
) where
    I: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let service =
        hyper::service::service_fn(move |mut request: hyper::Request<hyper::body::Incoming>| {
            let router = router.clone();
            async move {
                request.extensions_mut().insert(auth::PeerAddr(peer));
                let response = router
                    .oneshot(request)
                    .await
                    .unwrap_or_else(|never: Infallible| match never {});
                Ok::<_, Infallible>(response)
            }
        });
    // hyper only enforces the header timeout when it has a timer.
    let connection = hyper::server::conn::http1::Builder::new()
        .timer(hyper_util::rt::TokioTimer::new())
        .header_read_timeout(HEADER_READ)
        .serve_connection(io, service);
    tokio::select! {
        _ = connection => {}
        () = stop.cancelled() => {}
    }
}

/// `squad -w`: check, announce, serve until Ctrl+C or SIGTERM. Returns the exit code.
pub async fn run(config: Config, web: ValidatedWeb, open: Option<PathBuf>) -> Result<u8, String> {
    let env = config::process_env();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::open(&config.data_dir)));
    let cwd = std::env::current_dir().map_err(|_| "Cannot resolve the working directory.")?;
    let yolo_on =
        config::yolo_at_start(web.yolo, config.env_file.as_deref(), config.env_trust, &env);
    // A foreign launch-folder file is never written to, so the toggle cannot plant SET_YOLO=1 in it.
    let yolo_file = (config.env_trust != config::EnvTrust::LaunchForeign)
        .then(|| {
            config
                .env_file
                .clone()
                .or_else(|| config::default_env_file(&env))
        })
        .flatten();
    if let Some(warning) = web
        .tls
        .as_ref()
        .and_then(|f| opts::loose_key_warning(&f.key))
    {
        eprintln!("{warning}");
    }
    let cap = config.daily_max_usd;
    let local = web.bind == WebBind::Local;
    let no_open = web.no_open;
    let running = start(Params {
        config,
        cwd,
        ledger,
        tuning: engine::Tuning::default(),
        web,
        yolo_on,
        yolo_file,
        max_connections: MAX_CONNECTIONS,
    })
    .await?;
    let url = running.url();
    eprintln!("Squad web: {url}");
    if local {
        eprintln!(
            "Open that link in your browser within 10 minutes. It works once; Squad keeps you signed in after that."
        );
        if running.new_link_on_enter() {
            eprintln!("Press Enter here for a new link.");
        }
    } else {
        eprintln!(
            "Listening on {} over TLS. Sign in with your token (it is never printed).",
            running
                .addrs
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    eprintln!(
        "YOLO mode: {} (the daily cap of ${cap} always applies). Ctrl+C stops the server.",
        if yolo_on { "ON" } else { "off" }
    );
    if let Some(folder) = open {
        // `--open`: the same as picking that folder under "Open a saved plan".
        let request = state::ActionRequest {
            request_id: None,
            expected_revision: None,
            action: state::WebAction::Open {
                folder: folder.display().to_string(),
            },
        };
        if let Err(e) = running.hub.dispatch(request) {
            eprintln!("Squad web: could not open {}: {e:?}", folder.display());
        }
    }
    let run_dir = config::data_dir(&config::process_env()).map(|d| d.join("run"));
    if let Some(dir) = &run_dir {
        clean_stale_redirects(dir);
    }
    let page = if local && !no_open {
        run_dir.and_then(|dir| open_browser(&url, &dir))
    } else {
        None
    };
    crate::mcp::shutdown_signal().await;
    eprintln!("Squad web: stopping.");
    running.shutdown().await;
    if let Some(page) = page {
        let _ = std::fs::remove_file(page);
    }
    Ok(0)
}

/// Open the page without the token showing in another user's process list: a private (0600)
/// page that redirects to the link is opened instead, then deleted after a short wait.
fn open_browser(url: &str, dir: &std::path::Path) -> Option<PathBuf> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let Some(file) = redirect_file(url, dir) else {
        eprintln!("Squad web: could not prepare the browser page; open the link above yourself.");
        return None;
    };
    let _ = std::process::Command::new(program)
        .arg(&file)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let late = file.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        let _ = std::fs::remove_file(late);
    });
    Some(file)
}

/// Remove redirect pages a killed run left behind (anything over a minute old).
fn clean_stale_redirects(dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(60));
        if name.starts_with("squad-open-") && name.ends_with(".html") && old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// The page lives under Squad's own data folder, not /tmp: snap-packaged browsers cannot read /tmp.
fn redirect_file(url: &str, dir: &std::path::Path) -> Option<PathBuf> {
    use std::io::Write;
    std::fs::create_dir_all(dir).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    let path = dir.join(format!(
        "squad-open-{}.html",
        &crate::auth_token::generate()[..16]
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).ok()?;
    let page = format!(
        "<!doctype html><meta charset=\"utf-8\"><meta http-equiv=\"refresh\" content=\"0;url={url}\"><title>Squad</title><a href=\"{url}\">Open Squad</a>"
    );
    file.write_all(page.as_bytes()).ok()?;
    Some(path)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_redirect_page_is_private_and_holds_the_link() {
        let dir = std::env::temp_dir().join(format!("squad-run-test-{}", std::process::id()));
        let path = super::redirect_file("http://127.0.0.1:1/#token=abc", &dir).unwrap();
        assert!(path.starts_with(&dir));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("url=http://127.0.0.1:1/#token=abc"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn stale_redirect_pages_are_cleaned_and_fresh_ones_kept() {
        let dir = std::env::temp_dir().join(format!("squad-stale-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = dir.join("squad-open-old.html");
        let fresh = dir.join("squad-open-fresh.html");
        let other = dir.join("notes.txt");
        for f in [&old, &fresh, &other] {
            std::fs::write(f, "x").unwrap();
        }
        let file = std::fs::File::options().write(true).open(&old).unwrap();
        file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600))
            .unwrap();
        super::clean_stale_redirects(&dir);
        assert!(!old.exists() && fresh.exists() && other.exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_address_cannot_take_every_connection_slot() {
        let slots = super::Slots::new(100);
        let a: std::net::IpAddr = "10.0.0.1".parse().unwrap();
        let b: std::net::IpAddr = "10.0.0.2".parse().unwrap();
        let held: Vec<_> = (0..super::MAX_PER_IP)
            .map(|_| slots.acquire(a).unwrap())
            .collect();
        assert!(slots.acquire(a).is_none());
        assert!(slots.acquire(b).is_some());
        drop(held);
        assert!(slots.acquire(a).is_some());
    }
}

#[cfg(test)]
mod bind_tests {
    use super::*;

    fn all(port: u16) -> ValidatedWeb {
        let mut web = ValidatedWeb::local(port);
        web.bind = WebBind::All;
        web
    }

    /// A port taken on one family only, or `None` where this machine lacks that family.
    fn taken(addr: &str) -> Option<(std::net::TcpListener, u16)> {
        let holder = std::net::TcpListener::bind(addr).ok()?;
        let port = holder.local_addr().ok()?.port();
        Some((holder, port))
    }

    #[tokio::test]
    async fn each_family_has_its_own_listener() {
        if taken("[::1]:0").is_none() {
            return;
        }
        let port = taken("0.0.0.0:0").unwrap().1;
        let open = bind(&all(port)).await.unwrap();
        let addrs: Vec<String> = open
            .iter()
            .map(|l| l.local_addr().unwrap().to_string())
            .collect();
        assert_eq!(addrs, [format!("[::]:{port}"), format!("0.0.0.0:{port}")]);
    }

    #[tokio::test]
    async fn a_port_taken_on_either_family_is_reported() {
        // Held on every address: macOS lets a loopback holder and a wildcard share a port.
        for (held, named) in [("[::]:0", "[::]"), ("0.0.0.0:0", "0.0.0.0")] {
            let Some((_holder, port)) = taken(held) else {
                continue;
            };
            let error = bind(&all(port)).await.expect_err(held);
            assert!(error.contains(&format!("{named}:{port}")), "{error}");
        }
    }

    #[test]
    fn a_missing_family_is_skipped_and_any_other_error_is_not() {
        let at: SocketAddr = "0.0.0.0:1".parse().unwrap();
        let missing = || io::Error::from(io::ErrorKind::AddrNotAvailable);
        let busy = || io::Error::from(io::ErrorKind::AddrInUse);
        let one = each_family([(at, Err(missing())), (at, Ok(4))]);
        assert_eq!(one.unwrap(), [4]);
        assert!(each_family::<u8>([(at, Err(missing())), (at, Err(missing()))]).is_err());
        assert!(each_family([(at, Ok(6)), (at, Err(busy()))]).is_err());
        assert!(each_family([(at, Err(busy())), (at, Ok(4))]).is_err());
    }
}

#[cfg(test)]
mod seat_gate_tests {
    use super::*;
    #[tokio::test]
    async fn web_start_gates_remote_and_preserves_local_off_setting() {
        for (bind, off) in [
            (WebBind::Local, false),
            (WebBind::Local, true),
            (WebBind::All, false),
        ] {
            let t = tempfile::tempdir().unwrap();
            let env = [
                ("OPENROUTER_API_KEY".into(), "synthetic-key-abcdefgh".into()),
                ("HOME".into(), t.path().display().to_string()),
                (
                    "SQUAD_DATA_DIR".into(),
                    t.path().join("data").display().to_string(),
                ),
            ]
            .into();
            let mut config = config::from_entries(&[], &env, None).unwrap();
            config.cli.off = off;
            let mut web = ValidatedWeb::local(0);
            web.bind = bind;
            if bind == WebBind::All {
                let rcgen::CertifiedKey { cert, key_pair } =
                    rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
                let cert_path = t.path().join("cert.pem");
                let key_path = t.path().join("key.pem");
                std::fs::write(&cert_path, cert.pem()).unwrap();
                std::fs::write(&key_path, key_pair.serialize_pem()).unwrap();
                web.tls = Some(opts::TlsFiles {
                    cert: cert_path,
                    key: key_path,
                });
                web.origin = Some("https://localhost".parse().unwrap());
                web.token = Some(vec![b'x'; 32]);
            }
            let running = start(Params {
                config,
                cwd: t.path().into(),
                ledger: Arc::new(Mutex::new(Ledger::in_memory())),
                tuning: engine::Tuning::default(),
                web,
                yolo_on: false,
                yolo_file: None,
                max_connections: 2,
            })
            .await
            .unwrap();
            assert_eq!(running.engine_cli_off, off || bind == WebBind::All);
            running.shutdown().await;
        }
    }
}
