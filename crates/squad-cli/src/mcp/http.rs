//! Authenticated Streamable HTTP for native MCP clients and a TLS reverse proxy.

mod oauth;

use std::{
    future::IntoFuture,
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, uri::Authority},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::Url;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use subtle::ConstantTimeEq;

use super::SquadMcp;

const MCP_PATH: &str = "/mcp";
const METADATA_PATH: &str = "/.well-known/oauth-protected-resource/mcp";
const MAX_TOKEN_BYTES: usize = 16 * 1024;
const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// Only blocking direct contests use the lifetime of their POST response.
/// Durable run tools and negotiated tasks retain their explicit lifetimes.
#[derive(Clone)]
pub(super) struct AuthenticatedOwner {
    pub owner: String,
    pub tasks: Arc<super::tasks::Tasks>,
}

#[derive(Clone)]
pub(crate) struct RequestLifetime(pub tokio_util::sync::CancellationToken);

struct ResponseLifetime {
    body: axum::body::Body,
    lifetime: RequestLifetime,
}

impl Drop for ResponseLifetime {
    fn drop(&mut self) {
        self.lifetime.0.cancel();
    }
}

impl http_body::Body for ResponseLifetime {
    type Data = axum::body::Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>> {
        std::pin::Pin::new(&mut self.body).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }
    fn size_hint(&self) -> http_body::SizeHint {
        self.body.size_hint()
    }
}

async fn request_lifetime(mut request: Request, next: Next) -> Response {
    let lifetime = RequestLifetime(tokio_util::sync::CancellationToken::new());
    request.extensions_mut().insert(lifetime.clone());
    let response = next.run(request).await;
    let (parts, body) = response.into_parts();
    Response::from_parts(
        parts,
        axum::body::Body::new(ResponseLifetime { body, lifetime }),
    )
}

// Filter after the SDK has constructed JSON/SSE, including its own HTTP errors.
async fn outbound(
    State(backend): State<Arc<super::backend::Backend>>,
    request: Request,
    next: Next,
) -> Response {
    use futures::StreamExt;
    let response = next.run(request).await;
    let (mut parts, body) = response.into_parts();
    let sse = parts
        .headers
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes().starts_with(b"text/event-stream"));
    parts.headers.remove(header::CONTENT_LENGTH);
    let stream = async_stream::stream! {
        let mut input = body.into_data_stream();
        let mut frame = FrameBuffer::default();
        while let Some(chunk) = input.next().await {
            match chunk {
                Err(error) => { yield Err::<axum::body::Bytes, axum::Error>(error); return; }
                Ok(chunk) => {
                    for byte in chunk {
                        let complete = frame.push(byte, sse);
                        if complete {
                            yield Ok(axum::body::Bytes::from(frame.finish(sse, &backend)));
                        }
                    }
                }
            }
        }
        if !frame.pending.is_empty() || frame.overflow {
            yield Ok(axum::body::Bytes::from(frame.finish(sse, &backend)));
        }
    };
    Response::from_parts(parts, axum::body::Body::from_stream(stream))
}

#[derive(Default)]
struct FrameBuffer {
    pending: Vec<u8>,
    tail: [u8; 4],
    overflow: bool,
}
impl FrameBuffer {
    fn push(&mut self, byte: u8, sse: bool) -> bool {
        self.tail.rotate_left(1);
        self.tail[3] = byte;
        if self.pending.len() < super::wire::MAX_WIRE_BYTES {
            self.pending.push(byte);
        } else {
            self.overflow = true;
        }
        sse && (self.tail[2..] == *b"\n\n" || self.tail == *b"\r\n\r\n")
    }
    fn finish(&mut self, sse: bool, backend: &super::backend::Backend) -> Vec<u8> {
        let bytes = if self.overflow {
            let prefix = if sse {
                self.pending
                    .split(|b| *b == b'\n')
                    .find_map(|line| {
                        line.strip_prefix(b"data:")
                            .map(|line| line.trim_ascii_start())
                    })
                    .unwrap_or(&[])
            } else {
                &self.pending
            };
            let bytes = super::wire::json_bytes(&super::wire::oversized_bytes(prefix), backend);
            if sse && !bytes.is_empty() {
                [b"data: ".as_slice(), &bytes, b"\n\n"].concat()
            } else {
                bytes
            }
        } else if sse {
            super::wire::sse_bytes(&self.pending, backend)
        } else {
            super::wire::json_bytes(&self.pending, backend)
        };
        self.pending.clear();
        self.tail = [0; 4];
        self.overflow = false;
        bytes
    }
}

pub struct HttpOptions {
    pub listen: SocketAddr,
    pub allow_remote: bool,
    /// The exact client-facing /mcp URL. The TLS proxy must preserve its Host.
    pub public_url: Url,
    pub auth: AuthOptions,
}

pub enum AuthOptions {
    /// File containing a single bearer token, readable only by its owner.
    BearerFile(PathBuf),
    OAuth(OAuthOptions),
}

/// An external OAuth authorization server or OIDC provider owns login, client
/// registration, and access-token issuance. Configure a dedicated audience for
/// Squad's JWT access tokens, separate from every OAuth client's ID-token audience.
pub struct OAuthOptions {
    pub issuer: Url,
    pub audience: String,
    pub owner_subject: String,
}

enum Auth {
    Bearer(Vec<u8>),
    OAuth {
        verifier: Box<oauth::Verifier>,
        challenge: HeaderValue,
    },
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
    let app = router(server, &options, config).await?;
    let stopped = shutdown.clone();
    let serving = axum::serve(listener, app)
        .with_graceful_shutdown(async move { stopped.cancelled().await })
        .into_future();
    tokio::pin!(serving);
    eprintln!("Squad MCP HTTP listening on {address}/mcp");

    let result = tokio::select! {
        result = &mut serving => result,
        () = shutdown_signal() => {
            shutdown.cancel();
            tokio::time::timeout(SHUTDOWN_GRACE, serving).await.unwrap_or(Ok(()))
        }
    };
    result.map_err(|error| format!("MCP HTTP server failed: {}", error.kind()))
}

pub async fn router(
    server: SquadMcp,
    options: &HttpOptions,
    config: StreamableHttpServerConfig,
) -> Result<Router, String> {
    validate_options(options)?;
    let auth = match &options.auth {
        AuthOptions::BearerFile(path) => Auth::Bearer(read_token_file(path)?),
        AuthOptions::OAuth(settings) => {
            let verifier = oauth::Verifier::discover(settings).await?;
            let mut metadata_url = options.public_url.clone();
            metadata_url.set_path(METADATA_PATH);
            let challenge =
                HeaderValue::from_str(&format!("Bearer resource_metadata=\"{metadata_url}\""))
                    .map_err(|_| "invalid MCP resource metadata URL".to_owned())?;
            Auth::OAuth {
                verifier: Box::new(verifier),
                challenge,
            }
        }
    };
    authenticated_router(server, options, config, auth)
}

fn authenticated_router(
    server: SquadMcp,
    options: &HttpOptions,
    config: StreamableHttpServerConfig,
    auth: Auth,
) -> Result<Router, String> {
    let endpoint = Endpoint::new(&options.public_url)?;
    let mut app = Router::new();
    if let Auth::OAuth { verifier, .. } = &auth {
        let metadata = serde_json::json!({
            "resource": options.public_url.as_str(),
            "authorization_servers": [verifier.issuer()],
            "bearer_methods_supported": ["header"]
        });
        app = app.route(METADATA_PATH, get(move || async move { Json(metadata) }));
    }
    let config = config
        .with_allowed_hosts([endpoint.host.clone()])
        .with_allowed_origins([endpoint.origin.clone()])
        .with_max_request_body_bytes(MAX_REQUEST_BYTES);
    let backend = server.backend.clone();
    // This endpoint admits exactly one configured principal. Its server-generated
    // identity survives token refresh and per-request SDK handler construction.
    let principal = AuthenticatedOwner {
        owner: server.session_owner.clone(),
        tasks: server.tasks.clone(),
    };
    let service: StreamableHttpService<_, LocalSessionManager> =
        StreamableHttpService::new(move || Ok(server.new_session()), Arc::default(), config);
    let mcp = Router::new()
        .route_service(MCP_PATH, service)
        .route_layer(middleware::from_fn(request_lifetime))
        .route_layer(middleware::from_fn_with_state(
            (Arc::new(auth), principal),
            authorize,
        ));

    Ok(app
        .merge(mcp)
        .layer(middleware::from_fn_with_state(endpoint, check_endpoint))
        .layer(middleware::from_fn_with_state(backend, outbound)))
}

fn validate_options(options: &HttpOptions) -> Result<(), String> {
    let url = &options.public_url;
    let is_local_http = url.scheme() == "http"
        && matches!(&options.auth, AuthOptions::BearerFile(_))
        && is_loopback_url(url);
    if url.path() != MCP_PATH || !plain_url(url) || !(url.scheme() == "https" || is_local_http) {
        return Err(
            "MCP public URL must be an HTTPS /mcp URL (HTTP is allowed for loopback bearer mode)"
                .to_owned(),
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

fn connection_failure(status: StatusCode, cause: &str, repair: &str) -> Response {
    let message = format!(
        "{cause}\nNo review work started. This request started no generation calls and incurred no generation charges; already accepted work may still run.\n1. Recommended: {repair}\n2. Connection help: run squad mcp --help or read docs/mcp.md.\n3. Disconnect; keep existing work."
    );
    (status, Json(serde_json::json!({"isError":true,"code":status.as_u16(),"message":message,"fix":repair,
        "options":[
            {"key":"1","label":"Recommended: repair the connection","selected":true,"action":"repair_connection","description":repair},
            {"key":"2","label":"Connection help","selected":false,"action":"help","command":"squad mcp --help"},
            {"key":"3","label":"Disconnect","selected":false,"action":"disconnect"}
        ]}))).into_response()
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
        return connection_failure(
            StatusCode::FORBIDDEN,
            "The client URL does not match this Squad tool server.",
            "Use the exact /mcp URL, Host and port configured for this server.",
        );
    }
    let origins = request.headers().get_all(header::ORIGIN);
    let mut origins = origins.iter();
    if origins
        .next()
        .is_some_and(|origin| origin.as_bytes() != endpoint.origin.as_bytes())
        || origins.next().is_some()
    {
        return connection_failure(
            StatusCode::FORBIDDEN,
            "The client origin is not allowed by this Squad tool server.",
            "Use this server's configured client URL and matching Origin; check the reverse proxy settings.",
        );
    }
    if request.uri().query().is_some() {
        return connection_failure(
            StatusCode::BAD_REQUEST,
            "The Squad tool-server URL must not include a query string.",
            "Remove the query string from the /mcp URL. Send Squad server sign-in through Authorization, not the URL.",
        );
    }
    next.run(request).await
}

async fn authorize(
    State((auth, principal)): State<(Arc<Auth>, AuthenticatedOwner)>,
    mut request: Request,
    next: Next,
) -> Response {
    let authenticated = match bearer(request.headers()) {
        Some(token) => match auth.as_ref() {
            Auth::Bearer(expected) => bool::from(token.as_bytes().ct_eq(expected)),
            Auth::OAuth { verifier, .. } => verifier.accepts(token).await,
        },
        None => false,
    };
    if !authenticated {
        let challenge = match auth.as_ref() {
            Auth::Bearer(_) => HeaderValue::from_static("Bearer"),
            Auth::OAuth { challenge, .. } => challenge.clone(),
        };
        let mut response = connection_failure(
            StatusCode::UNAUTHORIZED,
            "Sign-in to the Squad tool server failed.",
            "Sign in again with this server's access token, not your OpenRouter key; use this server's configured token file or OAuth sign-in.",
        );
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, challenge);
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return response;
    }
    request.headers_mut().remove(header::AUTHORIZATION);
    request.extensions_mut().insert(principal);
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

#[cfg(unix)]
fn read_token_file(path: &Path) -> Result<Vec<u8>, String> {
    use std::{
        fs::OpenOptions,
        io::Read,
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
    };
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| "could not open MCP bearer token file".to_owned())?;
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

async fn shutdown_signal() {
    #[cfg(unix)]
    if let Ok(mut terminate) =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
    {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
        return;
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// Generate once with owner-only access; existing tokens are validated by the auth loader.
pub fn ensure_token(path: &Path) -> Result<(), String> {
    use std::io::{Read, Write};
    if path.symlink_metadata().is_ok() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "Cannot create token directory")?;
    }
    let mut bytes = [0u8; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut bytes))
        .map_err(|_| "Cannot obtain secure randomness for HTTP token")?;
    let token = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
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
        "Squad MCP HTTP bearer token file created: {}\nConfigure the client Authorization header using this private file; Ctrl+C stops the server.",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn modern_http_continuations_use_authenticated_identity() {
        async fn endpoint(server: SquadMcp, token: &str) -> (String, tokio::task::JoinHandle<()>) {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let options = HttpOptions {
                listen: address,
                allow_remote: false,
                public_url: Url::parse(&format!("http://{address}/mcp")).unwrap(),
                auth: AuthOptions::BearerFile("unused".into()),
            };
            let app = authenticated_router(
                server,
                &options,
                StreamableHttpServerConfig::default(),
                Auth::Bearer(token.as_bytes().to_vec()),
            )
            .unwrap();
            let task = tokio::spawn(async move {
                axum::serve(listener, app).await.unwrap();
            });
            (format!("http://{address}/mcp"), task)
        }
        async fn call(
            url: &str,
            token: &str,
            name: &str,
            args: serde_json::Value,
        ) -> serde_json::Value {
            let text = reqwest::Client::new()
                .post(url)
                .bearer_auth(token)
                .header("accept", "application/json, text/event-stream")
                .header("MCP-Protocol-Version", "2026-07-28")
                .header("Mcp-Method", "tools/call")
                .header("Mcp-Name", name)
                .json(
                    &serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
                    "name":name,"arguments":args,"_meta":{
                        "io.modelcontextprotocol/protocolVersion":"2026-07-28",
                        "io.modelcontextprotocol/clientInfo":{"name":"fixture","version":"1"},
                        "io.modelcontextprotocol/clientCapabilities":{}
                    }}}),
                )
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            let text = text
                .lines()
                .find_map(|line| line.strip_prefix("data: "))
                .unwrap_or(&text);
            let value: serde_json::Value = serde_json::from_str(text).unwrap();
            assert!(value.get("error").is_none(), "{value}");
            value["result"]["structuredContent"].clone()
        }
        let backend = Arc::new(super::super::backend::Backend::new(
            Err("fixture".into()),
            false,
        ));
        let server = SquadMcp::new(backend);
        let a_token = "a".repeat(32);
        let b_token = "b".repeat(32);
        let (a, a_task) = endpoint(server.clone(), &a_token).await;
        let (b, b_task) = endpoint(server.new_session(), &b_token).await;
        let mut args = serde_json::json!({"subject":"fixture"});
        args["x".repeat(150_000)] = serde_json::json!(true);
        let marker = call(&a, &a_token, "squad_grill", args).await;
        assert_eq!(marker["code"], "RESPONSE_TRUNCATED");
        let id = marker["result_id"].clone();
        let mut offset = 0;
        let mut joined = String::new();
        loop {
            let chunk = call(
                &a,
                &a_token,
                "squad_result_read",
                serde_json::json!({"result_id":id,"offset":offset}),
            )
            .await;
            assert!(chunk["data"].is_string(), "{chunk}");
            joined.push_str(chunk["data"].as_str().unwrap());
            offset = chunk["next_offset"].as_u64().unwrap();
            if chunk["done"] == true {
                break;
            }
        }
        assert_eq!(offset, marker["total_bytes"].as_u64().unwrap());
        let recovered: serde_json::Value = serde_json::from_str(&joined).unwrap();
        assert_eq!(recovered["isError"], true);
        let foreign = call(
            &b,
            &b_token,
            "squad_result_read",
            serde_json::json!({"result_id":id,"offset":0}),
        )
        .await;
        let unknown = call(
            &b,
            &b_token,
            "squad_result_read",
            serde_json::json!({"result_id":"unknown","offset":0}),
        )
        .await;
        assert_eq!(foreign, unknown);
        assert_eq!(foreign["code"], "RESULT_EXPIRED");
        a_task.abort();
        b_task.abort();
    }

    #[test]
    fn outbound_frame_buffer_never_grows_past_the_wire_budget() {
        let backend = super::super::backend::Backend::new(Err("fixture".into()), false);
        let mut frame = FrameBuffer::default();
        let prefix =
            br#"data: {"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":""#;
        for byte in prefix
            .iter()
            .copied()
            .chain(std::iter::repeat_n(b'x', 1024 * 1024))
            .chain(b"\n\n".iter().copied())
        {
            if frame.push(byte, true) {
                assert!(frame.pending.len() <= super::super::wire::MAX_WIRE_BYTES);
                let output = frame.finish(true, &backend);
                let text = std::str::from_utf8(&output)
                    .unwrap()
                    .trim()
                    .strip_prefix("data: ")
                    .unwrap();
                let value: serde_json::Value = serde_json::from_str(text).unwrap();
                assert_eq!(value["id"], 7);
                assert_eq!(value["result"]["isError"], true);
                assert_eq!(
                    value["result"]["structuredContent"]["code"],
                    "WIRE_MESSAGE_TOO_LARGE"
                );
            }
        }
        assert!(frame.pending.is_empty());
    }

    #[tokio::test]
    async fn connection_failures_have_plain_choices_and_keep_http_codes() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let options = HttpOptions {
            listen: address,
            allow_remote: false,
            public_url: Url::parse(&format!("http://{address}/mcp")).unwrap(),
            auth: AuthOptions::BearerFile("unused".into()),
        };
        let server = SquadMcp::new(Arc::new(super::super::backend::Backend::new(
            Err("fixture".into()),
            false,
        )));
        let token = "a".repeat(32);
        let app = authenticated_router(
            server,
            &options,
            StreamableHttpServerConfig::default(),
            Auth::Bearer(token.as_bytes().to_vec()),
        )
        .unwrap();
        let task = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        for (kind, status, cause) in [
            ("auth", 401, "Sign-in to the Squad tool server failed."),
            (
                "host",
                403,
                "The client URL does not match this Squad tool server.",
            ),
            (
                "origin",
                403,
                "The client origin is not allowed by this Squad tool server.",
            ),
            (
                "query",
                400,
                "The Squad tool-server URL must not include a query string.",
            ),
        ] {
            let url = format!(
                "http://{address}/mcp{}",
                if kind == "query" {
                    "?token=synthetic-private-value"
                } else {
                    ""
                }
            );
            let mut request = reqwest::Client::new()
                .post(url)
                .header("accept", "application/json, text/event-stream");
            if kind != "auth" {
                request = request.bearer_auth(&token);
            }
            if kind == "host" {
                request = request.header("Host", "wrong.invalid");
            }
            if kind == "origin" {
                request = request.header("Origin", "https://wrong.invalid");
            }
            let response = request
                .json(&serde_json::json!({"jsonrpc":"2.0","id":1,"method":"ping"}))
                .send()
                .await
                .unwrap();
            assert_eq!(response.status().as_u16(), status);
            if kind == "auth" {
                assert_eq!(response.headers()[header::WWW_AUTHENTICATE], "Bearer");
                assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            }
            let text = response.text().await.unwrap();
            let value: serde_json::Value =
                serde_json::from_str(&text).unwrap_or_else(|_| panic!("{kind}: {text}"));
            assert_eq!(value["isError"], true);
            assert_eq!(value["code"], status);
            assert!(value["message"].as_str().unwrap().starts_with(cause));
            assert!(
                value["message"]
                    .as_str()
                    .unwrap()
                    .contains("No review work started")
            );
            assert!(
                value["message"]
                    .as_str()
                    .unwrap()
                    .contains("incurred no generation charges")
            );
            for phrase in [
                "1. Recommended:",
                "2.",
                "Connection help",
                "3.",
                "Disconnect",
            ] {
                assert!(
                    value["message"].as_str().unwrap().contains(phrase),
                    "{value}"
                );
            }
            if kind == "auth" {
                assert!(
                    value["message"]
                        .as_str()
                        .unwrap()
                        .contains("not your OpenRouter key")
                );
            }
            if kind == "auth" {
                assert!(
                    value["message"]
                        .as_str()
                        .unwrap()
                        .contains("configured token file"),
                    "{value}"
                );
            }
            assert_eq!(
                value["options"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|c| c["selected"] == true)
                    .count(),
                1
            );
            assert!(!text.contains("synthetic-private-value"));
            assert!(!text.contains(&token));
        }
        task.abort();
    }

    #[test]
    fn authorization_requires_one_bearer_header() {
        let mut headers = HeaderMap::new();
        assert!(bearer(&headers).is_none());
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("bEaReR  0123456789abcdef0123456789abcdef"),
        );
        assert_eq!(bearer(&headers), Some("0123456789abcdef0123456789abcdef"));
        headers.append(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer other"),
        );
        assert!(bearer(&headers).is_none());
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer first second"),
        );
        assert!(bearer(&headers).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn bearer_token_requires_at_least_32_bytes() {
        use std::{fs, os::unix::fs::PermissionsExt};
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("token");
        for length in [1, 31, 32, 64] {
            fs::write(&path, "a".repeat(length)).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(valid_token(&"a".repeat(length)), length >= 32);
            if length < 32 {
                assert_eq!(
                    read_token_file(&path).unwrap_err(),
                    "MCP bearer token file must contain one valid bearer token of at least 32 bytes"
                );
            } else {
                assert_eq!(read_token_file(&path).unwrap().len(), length);
            }
        }
    }

    #[test]
    fn authority_requires_the_public_hostname_and_port() {
        let endpoint = Endpoint::new(&Url::parse("https://squad.example/mcp").unwrap()).unwrap();
        assert!(endpoint.accepts_authority(&"SQUAD.EXAMPLE".parse().unwrap()));
        assert!(endpoint.accepts_authority(&"squad.example:443".parse().unwrap()));
        for value in [
            "rebind.example",
            "squad.example:444",
            "squad.example:65536",
            "user@squad.example",
        ] {
            assert!(
                !value
                    .parse()
                    .is_ok_and(|authority| endpoint.accepts_authority(&authority))
            );
        }
        let endpoint = Endpoint::new(&Url::parse("http://[::1]:8787/mcp").unwrap()).unwrap();
        assert!(endpoint.accepts_authority(&"[::1]:8787".parse().unwrap()));
        assert!(!endpoint.accepts_authority(&"[::1]".parse().unwrap()));
    }

    #[test]
    fn remote_bind_requires_explicit_opt_in_and_https() {
        let mut options = HttpOptions {
            listen: "0.0.0.0:8790".parse().unwrap(),
            allow_remote: false,
            public_url: Url::parse("https://squad.example/mcp").unwrap(),
            auth: AuthOptions::BearerFile("test-token".into()),
        };
        assert!(validate_options(&options).is_err());
        options.allow_remote = true;
        assert!(validate_options(&options).is_ok());
        options.public_url = Url::parse("http://127.0.0.1:8790/mcp").unwrap();
        assert!(validate_options(&options).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn generated_bearer_is_private_and_not_replaced() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("token");
        ensure_token(&path).unwrap();
        let before = read_token_file(&path).unwrap();
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(before.len(), 64);
        ensure_token(&path).unwrap();
        assert_eq!(read_token_file(&path).unwrap(), before);
    }

    #[cfg(unix)]
    #[test]
    fn bearer_file_rejects_public_permissions_and_symlinks() {
        use std::{
            fs,
            os::unix::fs::{PermissionsExt, symlink},
        };

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("token");
        fs::write(&path, b"0123456789abcdef0123456789abcdef\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(read_token_file(&path).is_err());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(
            read_token_file(&path).unwrap(),
            b"0123456789abcdef0123456789abcdef"
        );
        let link = directory.path().join("link");
        symlink(path, &link).unwrap();
        assert!(read_token_file(&link).is_err());
    }
}
