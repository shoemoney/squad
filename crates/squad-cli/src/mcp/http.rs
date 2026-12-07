//! Authenticated Streamable HTTP for native MCP clients and a TLS reverse proxy: a bearer token
//! read from a private file, a loopback-only listener, and Host and Origin checks.
use super::SquadMcp;
use axum::{
    Router,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, uri::Authority},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use reqwest::Url;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use std::{
    future::IntoFuture,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use subtle::ConstantTimeEq;

const MCP_PATH: &str = "/mcp";
const MAX_TOKEN_BYTES: usize = 16 * 1024;
const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

pub struct HttpOptions {
    pub listen: SocketAddr,
    pub allow_remote: bool,
    /// The exact client-facing /mcp URL. The TLS proxy must preserve its Host.
    pub public_url: Url,
    /// File holding a single bearer token, readable only by its owner.
    pub token_file: PathBuf,
}

pub async fn serve(server: SquadMcp, mut options: HttpOptions) -> Result<(), String> {
    validate_options(&options)?;
    let listener = tokio::net::TcpListener::bind(options.listen)
        .await
        .map_err(|error| format!("could not bind MCP HTTP listener: {}", error.kind()))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("could not read MCP HTTP listener address: {}", error.kind()))?;
    // An inferred loopback URL can use an ephemeral port for local clients.
    if options.public_url.scheme() == "http" && options.public_url.port() == Some(0) {
        options
            .public_url
            .set_port(Some(address.port()))
            .map_err(|()| "could not set the MCP HTTP listener port".to_owned())?;
    }
    options.listen = address;
    let config = StreamableHttpServerConfig::default();
    let shutdown = config.cancellation_token.clone();
    let app = router(server, &options, config)?;
    let stopped = shutdown.clone();
    let serving = axum::serve(listener, app)
        .with_graceful_shutdown(async move { stopped.cancelled().await })
        .into_future();
    tokio::pin!(serving);
    eprintln!("Squad MCP HTTP listening on http://{address}{MCP_PATH}");
    let result = tokio::select! {
        result = &mut serving => result,
        () = super::shutdown_signal() => {
            shutdown.cancel();
            tokio::time::timeout(SHUTDOWN_GRACE, serving).await.unwrap_or(Ok(()))
        }
    };
    result.map_err(|error| format!("MCP HTTP server failed: {}", error.kind()))
}

pub fn router(
    server: SquadMcp,
    options: &HttpOptions,
    config: StreamableHttpServerConfig,
) -> Result<Router, String> {
    validate_options(options)?;
    let token = read_token_file(&options.token_file)?;
    let endpoint = Endpoint::new(&options.public_url)?;
    let config = config
        .with_allowed_hosts([endpoint.host.clone()])
        .with_allowed_origins([endpoint.origin.clone()])
        .with_max_request_body_bytes(MAX_REQUEST_BYTES + 2);
    let service: StreamableHttpService<_, LocalSessionManager> =
        StreamableHttpService::new(move || Ok(server.new_session()), Arc::default(), config);
    let mcp = Router::new()
        .route_service(MCP_PATH, service)
        .route_layer(middleware::from_fn_with_state(Arc::new(token), authorize));
    Ok(mcp.layer(middleware::from_fn_with_state(endpoint, check_endpoint)))
}

fn validate_options(options: &HttpOptions) -> Result<(), String> {
    let url = &options.public_url;
    let is_local_http = url.scheme() == "http" && is_loopback_url(url);
    if url.path() != MCP_PATH || !plain_url(url) || !(url.scheme() == "https" || is_local_http) {
        return Err(
            "MCP public URL must be an HTTPS /mcp URL (HTTP is allowed for loopback)".to_owned(),
        );
    }
    if !options.listen.ip().is_loopback() && url.scheme() != "https" {
        return Err("Non-loopback HTTP requires an HTTPS --public-url and --allow-remote; use loopback, configure a TLS proxy, or stop the server".to_owned());
    }
    if !options.listen.ip().is_loopback() && !options.allow_remote {
        return Err("MCP HTTP must listen on loopback; --allow-remote explicitly permits other interfaces behind an HTTPS reverse proxy".to_owned());
    }
    if is_local_http && url.port_or_known_default() != Some(options.listen.port()) {
        return Err("loopback MCP public URL port must match the listener".to_owned());
    }
    Ok(())
}

fn plain_url(url: &Url) -> bool {
    url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
}

fn is_loopback_url(url: &Url) -> bool {
    url.host_str().is_some_and(|host| {
        host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    })
}

#[derive(Clone)]
struct Endpoint {
    host: String,
    port: u16,
    scheme_port: u16,
    origin: String,
}

impl Endpoint {
    fn new(url: &Url) -> Result<Self, String> {
        let host = url
            .host_str()
            .ok_or("missing MCP public URL hostname")?
            .to_owned();
        let scheme_port = if url.scheme() == "https" { 443 } else { 80 };
        Ok(Self {
            host,
            port: url.port().unwrap_or(scheme_port),
            scheme_port,
            origin: url.origin().ascii_serialization(),
        })
    }

    fn accepts_authority(&self, authority: &Authority) -> bool {
        authority.as_str().split_once('@').is_none()
            && authority.host().eq_ignore_ascii_case(&self.host)
            && match authority.port_u16() {
                Some(port) => port == self.port,
                None => {
                    self.port == self.scheme_port
                        && authority.as_str().eq_ignore_ascii_case(&self.host)
                }
            }
    }
}

async fn check_endpoint(
    State(endpoint): State<Endpoint>,
    request: Request,
    next: Next,
) -> Response {
    let hosts = request.headers().get_all(header::HOST);
    let mut hosts = hosts.iter();
    let host = hosts.next();
    let authority = request.uri().authority();
    if hosts.next().is_some()
        || (host.is_none() && authority.is_none())
        || host.is_some_and(|value| {
            !value
                .to_str()
                .ok()
                .and_then(|host| host.parse::<Authority>().ok())
                .is_some_and(|host| endpoint.accepts_authority(&host))
        })
        || authority.is_some_and(|authority| !endpoint.accepts_authority(authority))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let origins = request.headers().get_all(header::ORIGIN);
    let mut origins = origins.iter();
    if origins
        .next()
        .is_some_and(|origin| origin.as_bytes() != endpoint.origin.as_bytes())
        || origins.next().is_some()
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if request.uri().query().is_some() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    next.run(request).await
}

async fn authorize(
    State(expected): State<Arc<Vec<u8>>>,
    mut request: Request,
    next: Next,
) -> Response {
    let authenticated = bearer(request.headers())
        .is_some_and(|token| bool::from(token.as_bytes().ct_eq(expected.as_slice())));
    if !authenticated {
        return (
            StatusCode::UNAUTHORIZED,
            [
                (header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer")),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
        )
            .into_response();
    }
    request.headers_mut().remove(header::AUTHORIZATION);
    next.run(request).await
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    let values = headers.get_all(header::AUTHORIZATION);
    let mut values = values.iter();
    let (scheme, token) = values.next()?.to_str().ok()?.split_once(' ')?;
    let token = token.trim_start_matches(' ');
    (values.next().is_none() && scheme.eq_ignore_ascii_case("bearer") && valid_token(token))
        .then_some(token)
}

fn valid_token(token: &str) -> bool {
    let value = token.trim_end_matches('=');
    !value.is_empty()
        && (32..=MAX_TOKEN_BYTES).contains(&token.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~+/".contains(&byte))
}

/// The token file must be a private (0600) regular file that is not a symbolic link.
#[cfg(unix)]
fn read_token_file(path: &Path) -> Result<Vec<u8>, String> {
    use std::{io::Read, os::unix::fs::PermissionsExt};
    let link = std::fs::symlink_metadata(path)
        .map_err(|_| "could not open MCP bearer token file".to_owned())?;
    if link.file_type().is_symlink() {
        return Err("MCP bearer token file must not be a symbolic link".to_owned());
    }
    let file =
        std::fs::File::open(path).map_err(|_| "could not open MCP bearer token file".to_owned())?;
    let metadata = file
        .metadata()
        .map_err(|_| "could not inspect MCP bearer token file".to_owned())?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 {
        return Err("MCP bearer token file must be a private regular file (chmod 600)".to_owned());
    }
    let mut contents = String::new();
    file.take((MAX_TOKEN_BYTES + 3) as u64)
        .read_to_string(&mut contents)
        .map_err(|_| "could not read MCP bearer token file".to_owned())?;
    let token = contents
        .strip_suffix("\r\n")
        .or_else(|| contents.strip_suffix('\n'))
        .unwrap_or(&contents);
    if !valid_token(token) {
        return Err(
            "MCP bearer token file must contain one valid bearer token of at least 32 bytes"
                .to_owned(),
        );
    }
    Ok(token.as_bytes().to_vec())
}

#[cfg(not(unix))]
fn read_token_file(_path: &Path) -> Result<Vec<u8>, String> {
    Err("MCP bearer token files require Unix file permissions".to_owned())
}

/// Generate once with owner-only access; an existing token is validated when the server starts.
pub fn ensure_token(path: &Path) -> Result<(), String> {
    use rand::Rng;
    use std::io::Write;
    if path.symlink_metadata().is_ok() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "Cannot create token directory")?;
    }
    let mut rng = rand::rng();
    let token: String = (0..32)
        .map(|_| format!("{:02x}", rng.random::<u8>()))
        .collect();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Cannot create private HTTP token file")?;
    file.write_all(token.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|_| "Cannot save HTTP token")?;
    eprintln!(
        "Squad MCP HTTP bearer token file created: {}\nSend it as `Authorization: Bearer <contents>`; Ctrl+C stops the server.",
        path.display()
    );
    Ok(())
}
