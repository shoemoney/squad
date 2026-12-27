//! The web start flags: parsing, the `-w all` refusal that names every missing item, and the
//! compiled binary for each row of the owner's flag table (`-y`, `-w`, `-w local`, `-w all`,
//! and their combinations). No model is ever called.
use clap::Parser;
use squad::{
    cli::Cli,
    config::LoadOptions,
    web::{WebBind, WebOptions, validate_options, web_env},
};
use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, channel},
    time::Duration,
};

fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("squad").chain(args.iter().copied()))
}

// ---- parsing ----

#[test]
fn w_alone_means_local() {
    for args in [&["-w"][..], &["--web"], &["-w", "local"], &["--web=local"]] {
        let cli = parse(args).unwrap();
        assert_eq!(cli.web_scope(), Some(WebBind::Local), "{args:?}");
    }
}

#[test]
fn w_all_and_the_yolo_combinations_parse_in_any_order() {
    let combos: [(&[&str], WebBind, bool); 6] = [
        (&["-w", "all"], WebBind::All, false),
        (&["-y", "-w", "all"], WebBind::All, true),
        (&["-w", "all", "-y"], WebBind::All, true),
        (&["--web=all", "--yolo"], WebBind::All, true),
        (&["-y", "-w", "local"], WebBind::Local, true),
        (&["-y", "-w"], WebBind::Local, true),
    ];
    for (args, scope, yolo) in combos {
        let cli = parse(args).unwrap();
        assert_eq!(cli.web_scope(), Some(scope), "{args:?}");
        assert_eq!(cli.yolo, yolo, "{args:?}");
        assert_eq!(cli.web_options().yolo, yolo);
    }
}

#[test]
fn a_bad_scope_is_refused_and_plain_y_still_works() {
    assert!(parse(&["-w", "everywhere"]).is_err());
    let cli = parse(&["-y"]).unwrap();
    assert!(cli.yolo && cli.web_scope().is_none());
}

#[test]
fn the_web_subcommand_is_the_same_as_w() {
    assert_eq!(parse(&["web"]).unwrap().web_scope(), Some(WebBind::Local));
    assert_eq!(
        parse(&["web", "all"]).unwrap().web_scope(),
        Some(WebBind::All)
    );
    let cli = parse(&["web", "all", "--tls-cert", "c.pem", "--port", "9"]).unwrap();
    assert_eq!(cli.web_options().cert, Some(PathBuf::from("c.pem")));
    assert_eq!(cli.web_options().port, Some(9));
}

#[test]
fn web_options_without_w_are_noticed() {
    let cli = parse(&["--tls-cert", "x.pem"]).unwrap();
    assert!(cli.web_scope().is_none() && cli.web_args.any());
    let cli = parse(&["--web-cert", "x.pem", "-w", "all"]).unwrap();
    assert!(
        cli.web_args.any(),
        "the --web-cert alias reaches the same field"
    );
    assert!(!parse(&[]).unwrap().web_args.any());
}

#[test]
fn help_lists_the_web_flags() {
    let help = Cli::try_parse_from(["squad", "--help"])
        .unwrap_err()
        .to_string();
    for needle in [
        "-w, --web",
        "--tls-cert",
        "--tls-key",
        "--public-origin",
        "--web-token-file",
        "--no-open",
    ] {
        assert!(help.contains(needle), "--help lacks {needle}");
    }
}

// ---- -w all validation ----

struct Files {
    dir: tempfile::TempDir,
}
impl Files {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }
    fn p(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
    fn cert_and_key(&self) -> (PathBuf, PathBuf) {
        let rcgen::CertifiedKey { cert, key_pair } =
            rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
        std::fs::write(self.p("cert.pem"), cert.pem()).unwrap();
        std::fs::write(self.p("key.pem"), key_pair.serialize_pem()).unwrap();
        (self.p("cert.pem"), self.p("key.pem"))
    }
    fn token(&self, text: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = self.p("token");
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        path
    }
}

fn all(files: &Files) -> WebOptions {
    let (cert, key) = files.cert_and_key();
    WebOptions {
        bind: WebBind::All,
        cert: Some(cert),
        key: Some(key),
        origin: Some("https://squad.example.com".into()),
        token_file: Some(files.token(&"a".repeat(32))),
        ..WebOptions::default()
    }
}

fn problems(opts: &WebOptions) -> Vec<String> {
    validate_options(opts, &BTreeMap::new()).unwrap_err()
}

#[test]
fn all_four_present_is_accepted_with_the_default_port() {
    let files = Files::new();
    let ok = validate_options(&all(&files), &BTreeMap::new()).unwrap();
    assert_eq!(ok.port, 8443);
    assert!(ok.tls.is_some() && ok.token.is_some());
    let local = validate_options(&WebOptions::default(), &BTreeMap::new()).unwrap();
    assert_eq!(local.port, 8787);
    assert!(local.tls.is_none());
}

#[test]
fn missing_everything_names_all_four_in_one_refusal() {
    let list = problems(&WebOptions {
        bind: WebBind::All,
        ..WebOptions::default()
    });
    assert_eq!(list.len(), 4, "{list:?}");
    let text = list.join("\n");
    for needle in ["--tls-cert", "--tls-key", "--public-origin", "token"] {
        assert!(text.contains(needle), "{needle} not named in:\n{text}");
    }
}

#[test]
fn each_item_missing_alone_is_named_alone() {
    let files = Files::new();
    type Strip = fn(&mut WebOptions);
    let cases: [(&str, Strip); 4] = [
        ("--tls-cert", |o| o.cert = None),
        ("--tls-key", |o| o.key = None),
        ("--public-origin", |o| o.origin = None),
        ("missing the token", |o| o.token_file = None),
    ];
    for (needle, strip) in cases {
        let mut opts = all(&files);
        strip(&mut opts);
        let list = problems(&opts);
        assert_eq!(list.len(), 1, "{needle}: {list:?}");
        assert!(list[0].contains(needle), "{needle}: {list:?}");
    }
}

#[test]
fn a_31_character_token_is_refused_and_32_is_accepted() {
    let files = Files::new();
    let mut opts = all(&files);
    opts.token_file = Some(files.token(&"b".repeat(31)));
    let list = problems(&opts);
    assert_eq!(list.len(), 1);
    assert!(list[0].contains("32"), "{list:?}");
    opts.token_file = Some(files.token(&"b".repeat(32)));
    assert!(validate_options(&opts, &BTreeMap::new()).is_ok());
}

#[test]
fn the_token_may_come_from_the_environment_but_must_be_long_enough() {
    let files = Files::new();
    let mut opts = all(&files);
    opts.token_file = None;
    let mut env = BTreeMap::new();
    env.insert("SQUAD_WEB_TOKEN".to_owned(), "c".repeat(31));
    let list = validate_options(&opts, &env).unwrap_err();
    assert!(list[0].contains("SQUAD_WEB_TOKEN"), "{list:?}");
    env.insert("SQUAD_WEB_TOKEN".to_owned(), "c".repeat(32));
    assert!(validate_options(&opts, &env).is_ok());
}

#[test]
fn a_plain_http_origin_and_other_bad_origins_are_refused() {
    let files = Files::new();
    for bad in [
        "http://squad.example.com",
        "https://squad.example.com/app",
        "https://squad.example.com/?q=1",
        "https://squad.example.com/#x",
        "https://user:pw@squad.example.com",
        "not a url",
    ] {
        let mut opts = all(&files);
        opts.origin = Some(bad.into());
        let list = problems(&opts);
        assert_eq!(list.len(), 1, "{bad}: {list:?}");
        assert!(list[0].contains("--public-origin"), "{bad}: {list:?}");
    }
    let mut opts = all(&files);
    opts.origin = Some("https://squad.example.com:9443".into());
    assert!(validate_options(&opts, &BTreeMap::new()).is_ok());
}

#[test]
fn a_symlinked_or_loose_token_file_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let files = Files::new();
    let mut opts = all(&files);
    let real = files.token(&"d".repeat(40));
    let link = files.p("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    opts.token_file = Some(link);
    assert!(problems(&opts)[0].contains("symbolic link"));
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o644)).unwrap();
    opts.token_file = Some(real);
    assert!(problems(&opts)[0].contains("chmod 600"));
}

#[test]
fn unreadable_or_non_pem_tls_files_are_named() {
    let files = Files::new();
    let mut opts = all(&files);
    opts.cert = Some(files.p("nope.pem"));
    assert!(problems(&opts)[0].contains("cannot read"));
    std::fs::write(files.p("junk.pem"), "hello").unwrap();
    opts.cert = Some(files.p("junk.pem"));
    assert!(problems(&opts)[0].contains("not a PEM certificate"));
}

#[test]
fn every_tls_fault_is_in_the_same_refusal() {
    let files = Files::new();
    let block = |kind: &str| format!("-----BEGIN {kind}-----\n@@@@\n-----END {kind}-----\n");
    let mut opts = all(&files);
    std::fs::write(files.p("bad.pem"), block("CERTIFICATE")).unwrap();
    std::fs::write(files.p("bad.key"), block("PRIVATE KEY")).unwrap();
    opts.cert = Some(files.p("bad.pem"));
    opts.key = Some(files.p("bad.key"));
    let list = problems(&opts);
    assert_eq!(list.len(), 2, "{list:?}");
    // A missing certificate does not hide a broken key.
    opts.cert = None;
    let list = problems(&opts);
    assert!(list.len() == 2 && list[1].contains("--tls-key"), "{list:?}");
    // Two good files that do not belong together, and another fault beside them.
    let mut opts = all(&files);
    let other = Files::new();
    opts.key = Some(other.cert_and_key().1);
    opts.origin = None;
    let list = problems(&opts).join("\n");
    assert!(list.contains("do not work together"), "{list}");
    assert!(list.contains("--public-origin"), "{list}");
}

#[test]
fn tls_options_with_local_are_refused() {
    let list = problems(&WebOptions {
        bind: WebBind::Local,
        cert: Some("x".into()),
        origin: Some("https://x.example.com".into()),
        ..WebOptions::default()
    });
    assert!(list[0].contains("only work with -w all"), "{list:?}");
}

#[test]
fn the_port_comes_from_the_flag_then_the_environment() {
    let mut env = BTreeMap::new();
    env.insert("SQUAD_WEB_PORT".to_owned(), "9001".to_owned());
    let ok = validate_options(&WebOptions::default(), &env).unwrap();
    assert_eq!(ok.port, 9001);
    let ok = validate_options(
        &WebOptions {
            port: Some(0),
            ..WebOptions::default()
        },
        &env,
    )
    .unwrap();
    assert_eq!(ok.port, 0);
    env.insert("SQUAD_WEB_PORT".to_owned(), "nope".to_owned());
    assert!(validate_options(&WebOptions::default(), &env).is_err());
}

// ---- the compiled binary, one test per row of the flag table ----

struct Squad {
    child: Child,
    lines: Receiver<String>,
    _home: tempfile::TempDir,
    cwd: tempfile::TempDir,
}
impl Drop for Squad {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const SQUAD: &str = env!("CARGO_BIN_EXE_squad");

fn spawn(args: &[&str], extra_env: &[(&str, &str)]) -> Squad {
    spawn_in(SQUAD, args, extra_env, Stdio::null())
}

/// `program` is squad, or a wrapper that starts it.
fn spawn_in(program: &str, args: &[&str], extra_env: &[(&str, &str)], stdin: Stdio) -> Squad {
    let home = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd.path())
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("SQUAD_DATA_DIR", home.path().join("data"))
        .env("OPENROUTER_API_KEY", "sk-or-test-key-123456")
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:9/api/v1/")
        .env("SQUAD_DAILY_MAX_USD", "5")
        .stdin(stdin)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    for (k, v) in extra_env {
        command.env(k, v);
    }
    let mut child = command.spawn().unwrap();
    let stderr = child.stderr.take().unwrap();
    let (tx, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    Squad {
        child,
        lines,
        _home: home,
        cwd,
    }
}

impl Squad {
    /// Everything the process says until it stops or `want` matches (or 20 s pass).
    fn until(&self, want: impl Fn(&str) -> bool) -> Vec<String> {
        let mut seen = Vec::new();
        while let Ok(line) = self.lines.recv_timeout(Duration::from_secs(20)) {
            let hit = want(&line);
            seen.push(line);
            if hit {
                break;
            }
        }
        seen
    }
    fn exit(&mut self) -> Option<i32> {
        for _ in 0..200 {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        None
    }
}

fn free_port() -> u16 {
    // Free on both families: `-w all` opens the port on IPv6 and IPv4.
    std::net::TcpListener::bind("[::]:0")
        .or_else(|_| std::net::TcpListener::bind("0.0.0.0:0"))
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn client(cert: Option<&Path>) -> reqwest::Client {
    let mut builder = reqwest::Client::builder().timeout(Duration::from_secs(5));
    if let Some(cert) = cert {
        let pem = std::fs::read(cert).unwrap();
        builder = builder.add_root_certificate(reqwest::Certificate::from_pem(&pem).unwrap());
    }
    builder.build().unwrap()
}

#[test]
fn binary_w_all_without_anything_exits_2_naming_all_four() {
    let mut squad = spawn(&["-w", "all"], &[]);
    let said = squad.until(|_| false).join("\n");
    assert_eq!(squad.exit(), Some(2), "{said}");
    for needle in [
        "-w all",
        "--tls-cert",
        "--tls-key",
        "--public-origin",
        "token",
    ] {
        assert!(said.contains(needle), "{needle} missing from:\n{said}");
    }
}

#[test]
fn binary_yolo_with_w_all_still_refuses_and_names_every_item() {
    let mut squad = spawn(&["-y", "-w", "all"], &[]);
    let said = squad.until(|_| false).join("\n");
    assert_eq!(squad.exit(), Some(2), "{said}");
    assert_eq!(said.matches("  - ").count(), 4, "{said}");
}

#[test]
fn binary_refuses_a_short_token_and_an_http_origin_together() {
    let files = Files::new();
    let (cert, key) = files.cert_and_key();
    let token = files.token(&"x".repeat(31));
    let mut squad = spawn(
        &[
            "-w",
            "all",
            "--tls-cert",
            cert.to_str().unwrap(),
            "--tls-key",
            key.to_str().unwrap(),
            "--public-origin",
            "http://squad.example.com",
            "--web-token-file",
            token.to_str().unwrap(),
        ],
        &[],
    );
    let said = squad.until(|_| false).join("\n");
    assert_eq!(squad.exit(), Some(2));
    assert_eq!(said.matches("  - ").count(), 2, "{said}");
    assert!(
        said.contains("--public-origin") && said.contains("--web-token-file"),
        "{said}"
    );
}

#[test]
fn binary_web_options_without_w_exit_2() {
    let mut squad = spawn(&["--tls-cert", "x.pem"], &[]);
    let said = squad.until(|_| false).join("\n");
    assert_eq!(squad.exit(), Some(2), "{said}");
    assert!(said.contains("only work with -w"), "{said}");
}

#[test]
fn binary_w_with_another_command_exits_2() {
    let mut squad = spawn(&["-w", "local", "doctor"], &[]);
    let said = squad.until(|_| false).join("\n");
    assert_eq!(squad.exit(), Some(2), "{said}");
    assert!(said.contains("cannot be combined"), "{said}");
}

/// A local start prints the link, binds loopback only and signs in once.
async fn check_local(args: &[&str], yolo: bool) {
    let squad = spawn(args, &[]);
    let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
    let url = said
        .lines()
        .find_map(|l| l.strip_prefix("Squad web: "))
        .unwrap_or_else(|| panic!("no URL in:\n{said}"))
        .to_owned();
    assert!(url.starts_with("http://127.0.0.1:"), "{url}");
    let (base, token) = url.split_once("/#token=").expect("a token fragment");
    assert_eq!(token.len(), 64);
    assert!(
        said.contains(if yolo {
            "YOLO mode: ON"
        } else {
            "YOLO mode: off"
        }),
        "{said}"
    );
    assert!(said.contains("within 10 minutes"), "{said}");
    assert!(!said.contains("Press Enter"), "stdin is /dev/null:\n{said}");
    let http = client(None);
    let health = http.get(format!("{base}/healthz")).send().await.unwrap();
    assert_eq!(health.status(), 200);
    // Without a session the API says 401.
    assert_eq!(
        http.get(format!("{base}/api/state"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    // The bootstrap token trades for a session, once.
    let body = serde_json::json!({ "token": token });
    let first = http
        .post(format!("{base}/api/session"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(first.status(), 200);
    assert!(!first.headers().contains_key("set-cookie"));
    let first: serde_json::Value = first.json().await.unwrap();
    let session = first["session"].as_str().unwrap().to_owned();
    let again = http
        .post(format!("{base}/api/session"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(again.status(), 401, "the bootstrap token works once");
    let state: serde_json::Value = http
        .get(format!("{base}/api/state"))
        .header("x-squad-session", &session)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(state["yolo"]["on"], yolo);
    // The .env file was not created or changed by -y.
    assert!(!squad.cwd.path().join(".env").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_w_alone_is_local_on_loopback_with_a_token_url() {
    check_local(&["-w", "--port", "0", "--no-open"], false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_w_local_is_the_same() {
    check_local(&["-w", "local", "--port", "0", "--no-open"], false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_yolo_with_w_local_starts_in_yolo() {
    check_local(&["-y", "-w", "local", "--port", "0", "--no-open"], true).await;
    check_local(&["--web=local", "--yolo", "--port", "0", "--no-open"], true).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_w_local_listens_on_loopback_only() {
    let squad = spawn(&["-w", "--port", "0", "--no-open"], &[]);
    let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
    let url = said
        .lines()
        .find_map(|l| l.strip_prefix("Squad web: "))
        .unwrap();
    let port: u16 = url
        .split(':')
        .nth(2)
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_ok());
    // Not on another address of this machine: the wildcard is not bound.
    let out = Command::new("sh")
        .arg("-c")
        .arg(format!(
            "(ss -ltn 2>/dev/null || netstat -an) | grep ':{port} ' || true"
        ))
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&out.stdout);
    if !listing.trim().is_empty() {
        assert!(listing.contains(&format!("127.0.0.1:{port}")), "{listing}");
        assert!(
            !listing.contains(&format!("0.0.0.0:{port}"))
                && !listing.contains(&format!("*:{port}")),
            "{listing}"
        );
    }
}

async fn check_all(extra: &[&str], yolo: bool) {
    let files = Files::new();
    let (cert, key) = files.cert_and_key();
    let token_text = "tok".repeat(14);
    let token = files.token(&token_text);
    let port = free_port();
    let origin = format!("https://localhost:{port}");
    let port_text = port.to_string();
    let mut args = vec![
        "-w",
        "all",
        "--port",
        &port_text,
        "--tls-cert",
        cert.to_str().unwrap(),
        "--tls-key",
        key.to_str().unwrap(),
        "--public-origin",
        &origin,
        "--web-token-file",
        token.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    let squad = spawn(&args, &[]);
    let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
    assert!(said.contains(&format!("Squad web: {origin}/")), "{said}");
    assert!(
        !said.contains(&token_text),
        "the token must never be printed:\n{said}"
    );
    assert!(
        said.contains(if yolo {
            "YOLO mode: ON"
        } else {
            "YOLO mode: off"
        }),
        "{said}"
    );
    let https = client(Some(&cert));
    let health = https.get(format!("{origin}/healthz")).send().await.unwrap();
    assert_eq!(health.status(), 200);
    // Plain http to the TLS port gets nothing.
    assert!(
        client(None)
            .get(format!("http://localhost:{port}/healthz"))
            .send()
            .await
            .is_err()
    );
    // Reachable on a non-loopback style address too (the wildcard is bound): the Host check refuses a foreign Host.
    let foreign = https
        .get(format!("https://127.0.0.1:{port}/healthz"))
        .header("host", "evil.example.com")
        .send()
        .await;
    if let Ok(response) = foreign {
        assert_eq!(response.status(), 403);
    }
    // The login token works over TLS, repeatedly, and sets no cookie.
    let login = https
        .post(format!("{origin}/api/session"))
        .header("origin", &origin)
        .json(&serde_json::json!({ "token": token_text }))
        .send()
        .await
        .unwrap();
    assert_eq!(login.status(), 200);
    assert!(!login.headers().contains_key("set-cookie"));
    let login: serde_json::Value = login.json().await.unwrap();
    let session = login["session"].as_str().unwrap().to_owned();
    let hsts = https.get(format!("{origin}/healthz")).send().await.unwrap();
    assert_eq!(hsts.headers()["strict-transport-security"], "max-age=86400");
    let state: serde_json::Value = https
        .get(format!("{origin}/api/state"))
        .header("x-squad-session", &session)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(state["yolo"]["on"], yolo);
    let bearer = https
        .get(format!("{origin}/api/state"))
        .bearer_auth(&token_text)
        .send()
        .await
        .unwrap();
    assert_eq!(bearer.status(), 200);
    assert!(!squad.cwd.path().join(".env").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_w_all_with_everything_serves_https_and_hides_the_token() {
    check_all(&[], false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn binary_yolo_with_w_all_serves_https_in_yolo() {
    check_all(&["-y", "--no-open"], true).await;
}

#[test]
fn binary_reads_squad_web_lines_from_the_env_file_and_the_process_env_wins() {
    let dir = tempfile::tempdir().unwrap();
    let file_port = free_port();
    let env_file = dir.path().join("web.env");
    std::fs::write(&env_file, format!("SQUAD_WEB_PORT={file_port}\n")).unwrap();
    let from_file = spawn(
        &[
            "-w",
            "local",
            "--no-open",
            "--env-file",
            env_file.to_str().unwrap(),
        ],
        &[],
    );
    let said = from_file.until(|l| l.contains("YOLO mode")).join("\n");
    assert!(
        said.contains(&format!("http://127.0.0.1:{file_port}/")),
        "the env file's port was ignored:\n{said}"
    );
    drop(from_file);
    let env_port = free_port();
    let process = spawn(
        &[
            "-w",
            "local",
            "--no-open",
            "--env-file",
            env_file.to_str().unwrap(),
        ],
        &[("SQUAD_WEB_PORT", &env_port.to_string())],
    );
    let said = process.until(|l| l.contains("YOLO mode")).join("\n");
    assert!(
        said.contains(&format!("http://127.0.0.1:{env_port}/")),
        "the process environment must win:\n{said}"
    );
}

// ---- which env file may set SQUAD_WEB_* ----

fn env_options(work: &Path, explicit: Option<PathBuf>) -> LoadOptions {
    LoadOptions {
        env_file: explicit,
        working_dir: work.to_owned(),
    }
}

#[test]
fn squad_web_token_is_never_read_from_any_env_file() {
    let dir = tempfile::tempdir().unwrap();
    let explicit = dir.path().join("web.env");
    std::fs::write(
        &explicit,
        format!("SQUAD_WEB_TOKEN={}\nSQUAD_WEB_PORT=9123\n", "t".repeat(40)),
    )
    .unwrap();
    let merged = web_env(&env_options(dir.path(), Some(explicit)), &BTreeMap::new());
    assert!(!merged.contains_key("SQUAD_WEB_TOKEN"));
    assert_eq!(merged["SQUAD_WEB_PORT"], "9123");
    // The process environment still supplies it.
    let mut env = BTreeMap::new();
    env.insert("SQUAD_WEB_TOKEN".to_owned(), "p".repeat(40));
    let merged = web_env(&env_options(dir.path(), None), &env);
    assert_eq!(merged["SQUAD_WEB_TOKEN"], "p".repeat(40));
}

#[test]
fn a_dot_env_in_the_working_folder_never_sets_web_options() {
    let work = tempfile::tempdir().unwrap();
    std::fs::write(
        work.path().join(".env"),
        format!("SQUAD_WEB_TOKEN={}\nSQUAD_WEB_PORT=9124\n", "t".repeat(40)),
    )
    .unwrap();
    let merged = web_env(&env_options(work.path(), None), &BTreeMap::new());
    assert!(!merged.contains_key("SQUAD_WEB_TOKEN"));
    assert!(!merged.contains_key("SQUAD_WEB_PORT"));
    // Named with --env-file, the same file is trusted for the options (not the token).
    let merged = web_env(
        &env_options(work.path(), Some(PathBuf::from(".env"))),
        &BTreeMap::new(),
    );
    assert_eq!(merged["SQUAD_WEB_PORT"], "9124");
    assert!(!merged.contains_key("SQUAD_WEB_TOKEN"));
}

#[test]
fn the_config_folder_env_file_sets_web_options_when_dot_env_is_ignored() {
    let work = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    std::fs::write(work.path().join(".env"), "SQUAD_WEB_PORT=1111\n").unwrap();
    let mut env = BTreeMap::new();
    env.insert("HOME".to_owned(), home.path().display().to_string());
    env.insert(
        "XDG_CONFIG_HOME".to_owned(),
        home.path().join("cfg").display().to_string(),
    );
    let cfg = squad::config::default_env_file(&env).unwrap();
    std::fs::create_dir_all(cfg.parent().unwrap()).unwrap();
    std::fs::write(&cfg, "SQUAD_WEB_PORT=2222\n").unwrap();
    let merged = web_env(&env_options(work.path(), None), &env);
    assert_eq!(merged["SQUAD_WEB_PORT"], "2222");
}

// ---- Enter for a new link ----

#[tokio::test(flavor = "multi_thread")]
async fn a_piped_stdin_never_prints_a_link() {
    let mut squad = spawn_in(
        SQUAD,
        &["-w", "--port", "0", "--no-open"],
        &[],
        Stdio::piped(),
    );
    let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
    assert!(!said.contains("Press Enter"), "{said}");
    let mut stdin = squad.child.stdin.take().unwrap();
    std::io::Write::write_all(&mut stdin, b"\n\n\n").unwrap();
    drop(stdin);
    let more = squad.lines.recv_timeout(Duration::from_secs(2));
    assert!(more.is_err(), "{more:?}");
}

/// A real terminal, made the way a shell would: `setsid -c` is Linux's.
#[cfg(target_os = "linux")]
mod terminal {
    use super::*;
    use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
    use std::{fs::File, io::Write, os::unix::ffi::OsStrExt, time::Instant};

    const LOCAL: [&str; 4] = ["-w", "--port", "0", "--no-open"];

    /// The keyboard's end and the program's end of a new terminal.
    fn terminal() -> (File, Stdio) {
        let keys = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&keys).unwrap();
        unlockpt(&keys).unwrap();
        let name = ptsname(&keys, Vec::new()).unwrap();
        let screen = File::options()
            .read(true)
            .write(true)
            .open(std::ffi::OsStr::from_bytes(name.as_bytes()))
            .unwrap();
        (File::from(keys), screen.into())
    }

    fn in_terminal(args: &[&str]) -> (Squad, File) {
        let (keys, screen) = terminal();
        let args: Vec<&str> = ["-c", SQUAD].into_iter().chain(args.to_vec()).collect();
        (spawn_in("setsid", &args, &[], screen), keys)
    }

    /// The base address and token of the next link printed.
    fn link(squad: &Squad) -> (String, String) {
        let said = squad.until(|l| l.starts_with("Squad web: http"));
        let url = said.last().and_then(|l| l.strip_prefix("Squad web: "));
        let (base, token) = url
            .and_then(|u| u.split_once("/#token="))
            .unwrap_or_else(|| panic!("no link in {said:?}"));
        (base.to_owned(), token.to_owned())
    }

    async fn sign_in(base: &str, token: &str) -> (u16, String) {
        let response = client(None)
            .post(format!("{base}/api/session"))
            .json(&serde_json::json!({ "token": token }))
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        let body: serde_json::Value = response.json().await.unwrap();
        (
            status,
            body["session"].as_str().unwrap_or_default().to_owned(),
        )
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn enter_prints_a_new_link_and_keeps_signed_in_browsers() {
        let (mut squad, mut keys) = in_terminal(&LOCAL);
        let (base, first) = link(&squad);
        let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
        assert!(said.contains("Press Enter here for a new link."), "{said}");
        let (status, session) = sign_in(&base, &first).await;
        assert_eq!(status, 200);
        keys.write_all(b"\n").unwrap();
        let (_, unused) = link(&squad);
        keys.write_all(b"\n").unwrap();
        let (_, newest) = link(&squad);
        assert!(first != unused && unused != newest);
        assert_eq!(sign_in(&base, &unused).await.0, 401, "replaced");
        assert_eq!(sign_in(&base, &newest).await.0, 200);
        let still = client(None)
            .get(format!("{base}/api/state"))
            .header("x-squad-session", session)
            .send()
            .await
            .unwrap();
        assert_eq!(still.status(), 200);
        // Ctrl+C is not held up by the thread that reads the terminal.
        let pressed = Instant::now();
        keys.write_all(b"\x03").unwrap();
        assert_eq!(squad.exit(), Some(0));
        assert!(pressed.elapsed() < Duration::from_secs(5));
    }

    /// `squad -w &`: reading the terminal from the background would stop the whole process.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_background_job_keeps_serving_when_enter_is_pressed() {
        let (mut keys, screen) = terminal();
        let script = r#"set -m; "$0" "$@" & echo "pid=$!" >&2; wait"#;
        let args: Vec<&str> = ["-c", "bash", "-c", script, SQUAD]
            .into_iter()
            .chain(LOCAL)
            .collect();
        let squad = spawn_in("setsid", &args, &[], screen);
        let said = squad.until(|l| l.contains("YOLO mode"));
        let pid = said
            .iter()
            .find_map(|l| l.strip_prefix("pid="))
            .and_then(|p| rustix::process::Pid::from_raw(p.parse().unwrap()))
            .unwrap_or_else(|| panic!("no pid in {said:?}"));
        let base = said
            .iter()
            .find_map(|l| l.strip_prefix("Squad web: "))
            .and_then(|u| u.split_once("/#token="))
            .map(|(base, _)| base.to_owned())
            .unwrap_or_else(|| panic!("no link in {said:?}"));
        keys.write_all(b"\n").unwrap();
        tokio::time::sleep(Duration::from_secs(2)).await;
        let health = client(None).get(format!("{base}/healthz")).send().await;
        let more = squad.lines.try_recv();
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
        assert!(health.is_ok(), "the server stopped: {health:?}");
        assert!(more.is_err(), "{more:?}");
    }

    /// Ctrl+Z then `bg`, with input already waiting: the read that follows must not stop the server.
    #[tokio::test(flavor = "multi_thread")]
    async fn enter_after_ctrl_z_and_bg_leaves_the_server_running_and_fg_brings_it_back() {
        let (mut keys, screen) = terminal();
        // Bash only moves the terminal between jobs when its stderr is that terminal.
        let script = r#"exec 3>&2 2>&0; set -m; "$0" "$@" 2>&3; echo "pid=$(jobs -p)" >&3
            sleep 1; bg >&3; echo in-background >&3; sleep 4; fg >&3"#;
        let args: Vec<&str> = ["-c", "bash", "-c", script, SQUAD]
            .into_iter()
            .chain(LOCAL)
            .collect();
        let squad = spawn_in("setsid", &args, &[], screen);
        let (base, _) = link(&squad);
        squad.until(|l| l.contains("YOLO mode"));
        tokio::time::sleep(Duration::from_secs(1)).await; // the terminal is being watched
        keys.write_all(b"\x1a").unwrap(); // Ctrl+Z
        let said = squad.until(|l| l.starts_with("pid="));
        let pid = said
            .last()
            .and_then(|l| l.strip_prefix("pid="))
            .and_then(|p| rustix::process::Pid::from_raw(p.parse().ok()?))
            .unwrap_or_else(|| panic!("no pid in {said:?}"));
        // Kills squad however the test ends.
        let _guard = Kill(pid);
        keys.write_all(b"\n").unwrap();
        squad.until(|l| l == "in-background");
        tokio::time::sleep(Duration::from_secs(1)).await;
        let health = client(None).get(format!("{base}/healthz")).send();
        let health = tokio::time::timeout(Duration::from_millis(1500), health).await;
        assert!(
            matches!(health, Ok(Ok(_))),
            "the server stopped: {health:?}"
        );
        // After `fg` the waiting Enter is read, and so is the next one.
        let (_, waiting) = link(&squad);
        keys.write_all(b"\n").unwrap();
        let (_, next) = link(&squad);
        assert_ne!(waiting, next);
    }

    struct Kill(rustix::process::Pid);

    impl Drop for Kill {
        fn drop(&mut self) {
            let _ = rustix::process::kill_process(self.0, rustix::process::Signal::KILL);
        }
    }

    async fn links_on_enter(base: &str) -> bool {
        let asked = client(None).get(format!("{base}/api/session")).send().await;
        let body: serde_json::Value = asked.unwrap().json().await.unwrap();
        body["links_on_enter"].as_bool().unwrap()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn enter_is_offered_only_while_the_terminal_is_watched() {
        let (mut squad, mut keys) = in_terminal(&LOCAL);
        let (base, first) = link(&squad);
        squad.until(|l| l.contains("YOLO mode"));
        assert!(links_on_enter(&base).await);
        assert_eq!(sign_in(&base, &first).await.0, 200);
        keys.write_all(b"\x04").unwrap(); // Ctrl+D: the watch ends for good
        for _ in 0..50 {
            if !links_on_enter(&base).await {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(!links_on_enter(&base).await);
        let used = client(None)
            .post(format!("{base}/api/session"))
            .body(format!(r#"{{"token":"{first}"}}"#))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(used.contains("Restart Squad for a new link."), "{used}");
        keys.write_all(b"\x03").unwrap();
        squad.exit();
    }

    #[test]
    fn w_all_offers_no_link_on_enter() {
        let files = Files::new();
        let (cert, key) = files.cert_and_key();
        let token = files.token(&"x".repeat(40));
        let port = free_port().to_string();
        let (squad, mut keys) = in_terminal(&[
            "-w",
            "all",
            "--port",
            &port,
            "--tls-cert",
            cert.to_str().unwrap(),
            "--tls-key",
            key.to_str().unwrap(),
            "--public-origin",
            "https://localhost",
            "--web-token-file",
            token.to_str().unwrap(),
        ]);
        let said = squad.until(|l| l.contains("YOLO mode")).join("\n");
        assert!(!said.contains("Press Enter"), "{said}");
        keys.write_all(b"\n").unwrap();
        let more = squad.lines.recv_timeout(Duration::from_secs(2));
        assert!(more.is_err(), "{more:?}");
    }
}
