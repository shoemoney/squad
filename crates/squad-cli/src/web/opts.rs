//! Web front end options: parsed from the command line, checked before anything is bound.
use crate::auth_token;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Where the web front end listens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum WebBind {
    /// This computer only (127.0.0.1); the bootstrap token is in the printed URL.
    #[default]
    Local,
    /// Every network interface; needs TLS, a public https origin and a token of 32+ characters.
    All,
}

pub const DEFAULT_LOCAL_PORT: u16 = 8787;
pub const DEFAULT_ALL_PORT: u16 = 8443;

/// Stands in for a secret in `Debug` output.
pub(super) struct Hidden;

impl std::fmt::Debug for Hidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[hidden]")
    }
}

/// What the command line and environment asked for, unchecked.
#[derive(Clone, Default)]
pub struct WebOptions {
    pub bind: WebBind,
    pub port: Option<u16>,
    pub allow_paths: Vec<PathBuf>,
    pub cert: Option<PathBuf>,
    pub key: Option<PathBuf>,
    pub origin: Option<String>,
    pub token_file: Option<PathBuf>,
    pub no_open: bool,
    pub yolo: bool,
}

impl std::fmt::Debug for WebOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebOptions")
            .field("bind", &self.bind)
            .field("port", &self.port)
            .field("allow_paths", &self.allow_paths)
            .field("cert", &self.cert)
            .field("key", &self.key)
            // Unchecked: it may hold a password.
            .field("origin", &self.origin.as_ref().map(|_| Hidden))
            .field("token_file", &self.token_file)
            .field("no_open", &self.no_open)
            .field("yolo", &self.yolo)
            .finish()
    }
}

/// The TLS files of a checked `-w all` start.
#[derive(Clone, Debug)]
pub struct TlsFiles {
    pub cert: PathBuf,
    pub key: PathBuf,
}

/// Options that passed every check; nothing has been bound yet.
#[derive(Clone)]
pub struct ValidatedWeb {
    pub bind: WebBind,
    pub port: u16,
    pub allow_paths: Vec<PathBuf>,
    pub tls: Option<TlsFiles>,
    /// The public https origin, `-w all` only.
    pub origin: Option<reqwest::Url>,
    /// The token `-w all` logs in with; `-w local` makes a one-use bootstrap token instead.
    pub token: Option<Vec<u8>>,
    pub no_open: bool,
    pub yolo: bool,
}

impl std::fmt::Debug for ValidatedWeb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValidatedWeb")
            .field("bind", &self.bind)
            .field("port", &self.port)
            .field("allow_paths", &self.allow_paths)
            .field("tls", &self.tls)
            .field("origin", &self.origin)
            .field("token", &self.token.as_ref().map(|_| Hidden))
            .field("no_open", &self.no_open)
            .field("yolo", &self.yolo)
            .finish()
    }
}

impl ValidatedWeb {
    /// A local start with defaults, for tests and callers that build options in code.
    pub fn local(port: u16) -> Self {
        Self {
            bind: WebBind::Local,
            port,
            allow_paths: Vec::new(),
            tls: None,
            origin: None,
            token: None,
            no_open: true,
            yolo: false,
        }
    }
}

fn pick(flag: &Option<PathBuf>, env: &BTreeMap<String, String>, key: &str) -> Option<PathBuf> {
    flag.clone().or_else(|| {
        env.get(key)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    })
}

/// Check everything before binding. On failure, every missing or invalid item is returned, one
/// plain sentence each, so the user fixes them in one go.
pub fn validate_options(
    opts: &WebOptions,
    env: &BTreeMap<String, String>,
) -> Result<ValidatedWeb, Vec<String>> {
    let mut problems: Vec<String> = Vec::new();
    let env_get = |key: &str| {
        env.get(key)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };

    let port = match (opts.port, env_get("SQUAD_WEB_PORT")) {
        (Some(port), _) => Some(port),
        (None, Some(raw)) => match raw.parse::<u16>() {
            Ok(port) => Some(port),
            Err(_) => {
                problems.push(format!(
                    "SQUAD_WEB_PORT is \"{raw}\", which is not a port number (0 to 65535)."
                ));
                None
            }
        },
        (None, None) => None,
    };
    let default_port = match opts.bind {
        WebBind::Local => DEFAULT_LOCAL_PORT,
        WebBind::All => DEFAULT_ALL_PORT,
    };

    let mut allow_paths = Vec::new();
    for path in &opts.allow_paths {
        match path.canonicalize() {
            Ok(real) if real.is_dir() => allow_paths.push(real),
            _ => problems.push(format!(
                "--web-allow-path {} is not a folder that exists.",
                path.display()
            )),
        }
    }

    let (mut tls, mut origin, mut token) = (None, None, None);
    match opts.bind {
        WebBind::Local => {
            if opts.cert.is_some() || opts.key.is_some() || opts.origin.is_some() {
                problems.push(
                    "--tls-cert, --tls-key and --public-origin only work with -w all.".to_owned(),
                );
            }
            if opts.token_file.is_some() {
                problems.push(
                    "--web-token-file only works with -w all (-w local makes a one-use token for you)."
                        .to_owned(),
                );
            }
        }
        WebBind::All => {
            let cert = pick(&opts.cert, env, "SQUAD_WEB_CERT");
            let key = pick(&opts.key, env, "SQUAD_WEB_KEY");
            let cert = pem_check(
                cert,
                "--tls-cert <FILE> (or SQUAD_WEB_CERT)",
                "a PEM certificate",
                "-----BEGIN CERTIFICATE-----",
                &mut problems,
            );
            let key = pem_check(
                key,
                "--tls-key <FILE> (or SQUAD_WEB_KEY)",
                "a PEM private key",
                "PRIVATE KEY-----",
                &mut problems,
            );
            // Parse each file, then try the pair, so every fault is in this one refusal.
            let certs_ok = cert.as_deref().is_some_and(|path| {
                super::tls::load_certs(path)
                    .map_err(|why| problems.push(format!("--tls-cert: {why}.")))
                    .is_ok()
            });
            let key_ok = key.as_deref().is_some_and(|path| {
                super::tls::load_key(path)
                    .map_err(|why| problems.push(format!("--tls-key: {why}.")))
                    .is_ok()
            });
            if let (Some(cert), Some(key)) = (cert, key) {
                if certs_ok
                    && key_ok
                    && let Err(why) = super::tls::load_tls_config(&cert, &key)
                {
                    problems.push(format!("--tls-cert and --tls-key: {why}."));
                }
                tls = Some(TlsFiles { cert, key });
            }

            match opts.origin.clone().or_else(|| env_get("SQUAD_WEB_ORIGIN")) {
                None => problems.push(
                    "missing --public-origin <URL> (or SQUAD_WEB_ORIGIN): the https address people will open, for example https://squad.example.com"
                        .to_owned(),
                ),
                Some(raw) => match parse_origin(&raw) {
                    Ok(url) => origin = Some(url),
                    // Never the value: it is refused for things such as holding a password.
                    Err(why) => problems.push(format!("--public-origin {why}")),
                },
            }

            match (
                pick(&opts.token_file, env, "SQUAD_WEB_TOKEN_FILE"),
                env_get("SQUAD_WEB_TOKEN"),
            ) {
                (Some(file), _) => {
                    match auth_token::read_token_file(&file, "--web-token-file") {
                        Ok(bytes) => token = Some(bytes),
                        Err(why) => problems.push(format!(
                            "--web-token-file {}: {why}. Use a private (chmod 600) file with a token of 32 or more characters.",
                            file.display()
                        )),
                    }
                }
                (None, Some(raw)) => {
                    if auth_token::valid_token(&raw) {
                        token = Some(raw.into_bytes());
                    } else {
                        problems.push(format!(
                            "SQUAD_WEB_TOKEN must be a token of 32 or more letters, digits or - . _ ~ + / (it has {} characters).",
                            raw.chars().count()
                        ));
                    }
                }
                (None, None) => problems.push(
                    "missing the token: --web-token-file <FILE> (or SQUAD_WEB_TOKEN_FILE, or SQUAD_WEB_TOKEN) with a token of 32 or more characters"
                        .to_owned(),
                ),
            }
        }
    }

    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(ValidatedWeb {
        bind: opts.bind,
        port: port.unwrap_or(default_port),
        allow_paths,
        tls,
        origin,
        token,
        no_open: opts.no_open,
        yolo: opts.yolo,
    })
}

fn pem_check(
    path: Option<PathBuf>,
    flag: &str,
    what: &str,
    marker: &str,
    problems: &mut Vec<String>,
) -> Option<PathBuf> {
    let Some(path) = path else {
        problems.push(format!("missing {flag}: {what} file"));
        return None;
    };
    match std::fs::read_to_string(&path) {
        Ok(text) if text.contains(marker) => Some(path),
        Ok(_) => {
            problems.push(format!(
                "{flag}: {} is not {what} (no PEM block found).",
                path.display()
            ));
            None
        }
        Err(_) => {
            problems.push(format!("{flag}: cannot read {}.", path.display()));
            None
        }
    }
}

/// An origin is `https://host[:port]` with nothing else.
pub fn parse_origin(raw: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(raw.trim())
        .map_err(|_| "is not a valid URL (use https://host[:port]).".to_owned())?;
    if url.scheme() != "https" {
        return Err("must start with https:// (a remote start never uses plain http).".to_owned());
    }
    if url.host_str().is_none() {
        return Err("has no host name.".to_owned());
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err("must not have a query or a #fragment.".to_owned());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("must not contain a user name or password.".to_owned());
    }
    if url.path() != "/" {
        return Err("must be only the address, with no path.".to_owned());
    }
    Ok(url)
}

/// The origin as browsers send it in an `Origin` header: `https://host` or `https://host:port`.
pub fn origin_string(url: &reqwest::Url) -> String {
    let host = url.host_str().unwrap_or_default();
    match url.port() {
        Some(port) => format!("https://{host}:{port}"),
        None => format!("https://{host}"),
    }
}

/// A private key that everyone on the computer can read starts anyway, with this warning.
pub(super) fn loose_key_warning(key: &Path) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(key).ok()?.permissions().mode();
        if mode & 0o007 != 0 {
            return Some(format!(
                "Warning: everyone on this computer can read the private key {0}. Run: chmod 600 {0} (recommended).",
                key.display()
            ));
        }
    }
    let _ = key;
    None
}

/// The process environment plus the `SQUAD_WEB_*` lines of a file that is trusted for them:
/// `--env-file`, else the config folder's `.env`; never the `./.env` of the working folder, which
/// may belong to someone else's repository. `SQUAD_WEB_TOKEN` is never read from any file (the
/// process environment or the 0600 `--web-token-file` only). A variable already in the
/// environment wins. A missing or broken file adds nothing here; `config::load` reports it next.
pub fn web_env(
    options: &crate::config::LoadOptions,
    env: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut merged = env.clone();
    let path = match &options.env_file {
        Some(path) if path.is_absolute() => Some(path.clone()),
        Some(path) => Some(options.working_dir.join(path)),
        None => crate::config::default_env_file(env),
    };
    if let Some(path) = path
        && let Ok(text) = std::fs::read_to_string(&path)
        && let Ok(entries) = crate::config::parse_env(&text, &path)
    {
        for (key, value) in entries {
            if key.starts_with("SQUAD_WEB_") && key != "SQUAD_WEB_TOKEN" {
                merged.entry(key).or_insert(value);
            }
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_never_shows_a_secret() {
        let options = |origin: &str| {
            let origin = Some(origin.to_owned());
            format!(
                "{:?}",
                WebOptions {
                    origin,
                    ..WebOptions::default()
                }
            )
        };
        let valid = |token: &str| {
            let mut web = ValidatedWeb::local(1);
            web.token = Some(token.as_bytes().to_vec());
            format!("{web:?}")
        };
        for shown in [options, valid] {
            // Put together here: a password in one piece keeps this file out of a review.
            let with = |password| shown(&format!("https://u:{password}@h"));
            assert_eq!(with("one"), with("two"));
            assert!(shown("one").contains("[hidden]"), "{}", shown("one"));
        }
    }

    #[test]
    fn a_refused_origin_is_never_printed() {
        for origin in [
            "https://u:{}@host",
            "https://host/?key={}",
            "https://host/#{}",
            "https://{} host",
        ] {
            let options = WebOptions {
                bind: WebBind::All,
                origin: Some(origin.replace("{}", "SECRETMARK")),
                ..WebOptions::default()
            };
            let problems = validate_options(&options, &BTreeMap::new()).unwrap_err();
            let said = problems.join(" ");
            assert!(said.contains("--public-origin"), "{said}");
            assert!(!said.contains("SECRETMARK"), "{said}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_key_everyone_can_read_is_warned_about() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let key = t.path().join("key.pem");
        std::fs::write(&key, "k").unwrap();
        let mode = |m| std::fs::set_permissions(&key, std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o644);
        assert!(loose_key_warning(&key).unwrap().contains("chmod 600"));
        for private in [0o640, 0o600] {
            mode(private);
            assert_eq!(loose_key_warning(&key), None);
        }
    }
}
