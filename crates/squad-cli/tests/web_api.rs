//! The web front end end to end against the offline OpenRouter: auth, CSRF, path confinement,
//! the quote key, every plan and debate flow, YOLO, the daily cap, the event stream and TLS.
//! No live model is ever called.
mod support;
use serde_json::{Value, json};
use squad::{
    config::{self, Config},
    debate::rules::{JUDGE_MARK, SUMMARY_MARK},
    engine,
    money::{Ledger, SharedLedger},
    prompts,
    web::{self, ValidatedWeb},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;

const MODELS: [(&str, &str); 6] = [
    ("gemini", "~google/gemini-neon-latest"),
    ("opus", "~anthropic/claude-opus-latest"),
    ("gpt", "~openai/gpt-sol-latest"),
    ("grok", "~x-ai/grok-latest"),
    ("deepseek", "~deepseek/deepseek-flash-latest"),
    ("kimi", "~moonshotai/kimi-pro-latest"),
];
const LEADER: &str = "~anthropic/claude-fable-latest";
const FORMAT: &str = "~deepseek/deepseek-flash-latest";
const VERDICT: &str = "WINNER: B\nROUND 1: A=6 B=7\nROUND 2: A=5 B=8\nROUND 3: A=6 B=7\nSTRONGEST_A: Tabs let each reader pick a width.\nSTRONGEST_B: Spaces render the same everywhere.\nWOULD_CHANGE: Evidence.\nREASON: B answered every point.";

fn ids() -> Vec<&'static str> {
    MODELS.iter().map(|m| m.1).chain([LEADER]).collect()
}

fn config(server: &OfflineServer, extra: &[(&str, &str)]) -> Config {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert("OPENROUTER_API_KEY".into(), "sk-or-test-key-123456".into());
    env.insert("OPENROUTER_BASE_URL".into(), server.base_url.clone());
    env.insert("HOME".into(), "/tmp/squad-test-home".into());
    env.insert("SQUAD_DATA_DIR".into(), "/tmp/squad-test-data".into());
    env.insert("SQUAD_JUDGE_MODEL".into(), LEADER.into());
    env.insert("SQUAD_FORMAT_MODEL".into(), FORMAT.into());
    env.insert("SQUAD_FALLBACK_MODELS".into(), String::new());
    for (k, v) in extra {
        env.insert((*k).into(), (*v).into());
    }
    let file: Vec<(String, String)> = MODELS
        .iter()
        .map(|(nick, model)| {
            (
                format!("SQUAD_MODEL_{}", nick.to_uppercase()),
                (*model).to_owned(),
            )
        })
        .collect();
    config::from_entries(&file, &env, None).expect("config")
}

fn priced_listing(server: &OfflineServer) {
    let data: Vec<Value> = ids()
        .iter()
        .map(|id| {
            let mut entry = price_entry(id, "0.000001", "0.000004");
            entry["pricing"]["input_cache_read"] = json!("0.0000001");
            entry["pricing"]["input_cache_write"] = json!("0.00000125");
            entry["architecture"] = json!({"input_modalities": ["text", "image"]});
            entry
        })
        .collect();
    server.set_listing(json!({ "data": data }));
}

fn combined(prd: &str) -> String {
    format!("# Analysis\nread them all\n# Master PRD\n{prd}\n# Audit\nPASS")
}

fn ruling() -> String {
    let rows: String = "ABCDEF"
        .chars()
        .flat_map(|l| [format!("{l}-D1"), format!("{l}-D4")])
        .map(|id| format!("| {id} | ACCEPT | real |\n"))
        .collect();
    format!(
        "# Rulings\n| ID | Verdict | Reason |\n|---|---|---|\n{rows}\n# Changed sections\n## 3. Scope\n\nPatched scope section. {}\n",
        "fresh ".repeat(120)
    )
}

fn plan_server(server: &OfflineServer) {
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(full_prd(nick, 260)), 0, Some(0.01));
    }
    server.behave(
        LEADER,
        Reply::Text(combined(&full_prd("Ultimate", 260))),
        0,
        Some(0.05),
    );
    server.answer_when(
        None,
        "Below is a PRD written for this idea.",
        Reply::Text("### D1. Vague\n- Type: CLARIFY\n- Section: 5\n- Quote: \"Ultimate section 5 body\"\n- Problem: vague\n- Fix: be exact\n".into()),
        Some(0.01),
    );
    server.answer_when(
        None,
        "followed by the findings that independent reviewers made",
        Reply::Text(ruling()),
        Some(0.05),
    );
}

fn review_prd(tag: &str) -> String {
    let mut text = format!("# {tag}\n\n");
    for (i, (name, _)) in prompts::REVIEW_SECTIONS.iter().enumerate() {
        text.push_str(&format!("## {}. {name}\n\n{tag} body {}. ", i + 1, i + 1));
        text.push_str(&"word ".repeat(200));
        text.push_str("\n\n");
    }
    text
}

fn code_server(server: &OfflineServer) {
    for (nick, model) in MODELS {
        server.behave(model, Reply::Text(review_prd(nick)), 0, Some(0.01));
    }
    server.answer_when(
        None,
        "ONE complete ultimate code review",
        Reply::Text(combined(&review_prd("Ultimate"))),
        Some(0.05),
    );
}

fn debate_server(server: &OfflineServer) {
    server.answer_when(None, JUDGE_MARK, Reply::Text(VERDICT.into()), Some(0.02));
    server.answer_when(
        None,
        SUMMARY_MARK,
        Reply::Text("# Summary\nSpaces win.".into()),
        Some(0.02),
    );
}

// ---- the rig ----

struct Web {
    running: Option<web::Running>,
    server: OfflineServer,
    cwd: tempfile::TempDir,
    ledger: SharedLedger,
    base: String,
    port: u16,
    token: String,
    http: reqwest::Client,
    session: String,
}

async fn boot_with(extra: &[(&str, &str)], yolo: bool, allow: Vec<PathBuf>) -> Web {
    let mut web = start_web(extra, yolo, allow).await;
    web.sign_in().await;
    web
}

/// A running server whose one-use link nobody has opened yet.
async fn start_web(extra: &[(&str, &str)], yolo: bool, allow: Vec<PathBuf>) -> Web {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server);
    plan_server(&server);
    debate_server(&server);
    let cwd = tempfile::tempdir().unwrap();
    let ledger: SharedLedger = Arc::new(Mutex::new(Ledger::in_memory()));
    let mut validated = ValidatedWeb::local(0);
    validated.allow_paths = allow;
    validated.yolo = yolo;
    let running = web::start(web::Params {
        config: config(&server, extra),
        cwd: cwd.path().to_path_buf(),
        ledger: ledger.clone(),
        tuning: engine::Tuning {
            retry_wait: Duration::from_millis(10),
        },
        web: validated,
        yolo_on: yolo,
        yolo_file: None,
        max_connections: TEST_CAP,
    })
    .await
    .unwrap();
    let port = running.addrs[0].port();
    let token = running.bootstrap_token.clone().unwrap();
    Web {
        running: Some(running),
        server,
        cwd,
        ledger,
        base: format!("http://127.0.0.1:{port}"),
        port,
        token,
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap(),
        session: String::new(),
    }
}

async fn boot() -> Web {
    boot_with(&[], false, Vec::new()).await
}

impl Web {
    async fn sign_in(&mut self) {
        let response = self
            .http
            .post(format!("{}/api/session", self.base))
            .json(&json!({ "token": self.token }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert!(!response.headers().contains_key("set-cookie"));
        self.session = response.json::<Value>().await.unwrap()["session"]
            .as_str()
            .unwrap()
            .to_owned();
    }

    fn get(&self, path: &str) -> reqwest::RequestBuilder {
        self.http
            .get(format!("{}{path}", self.base))
            .header("x-squad-session", &self.session)
    }

    async fn state(&self) -> Value {
        self.get("/api/state")
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    }

    async fn post(&self, action: Value) -> (u16, Value) {
        let response = self
            .http
            .post(format!("{}/api/cmd", self.base))
            .header("x-squad-session", &self.session)
            .json(&json!({ "action": action }))
            .send()
            .await
            .unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or(Value::Null))
    }

    async fn ok(&self, action: Value) -> Value {
        let (status, body) = self.post(action).await;
        assert_eq!(status, 200, "{body}");
        body
    }

    async fn wait(&self, what: &str, done: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..1200 {
            let state = self.state().await;
            if done(&state) {
                return state;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("timed out waiting for {what}: {}", self.state().await);
    }

    async fn quote_key(&self) -> Value {
        let state = self.wait("a price", |s| !s["quote"].is_null()).await;
        state["quote"]["key"].clone()
    }

    fn chats(&self) -> usize {
        self.server.chat_bodies().len()
    }

    async fn approve(&self) {
        let key = self.quote_key().await;
        self.ok(json!({"type": "approve", "key": key})).await;
    }

    /// Plan My Idea through the writers, with an approval on the price screen.
    async fn run_writers(&self, idea: &str) {
        self.ok(json!({"type": "submit", "idea": idea})).await;
        self.approve().await;
        self.wait("every writer done", |s| {
            s["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|m| m["writer"]["status"] == "done")
        })
        .await;
    }

    async fn stop(mut self) {
        if let Some(running) = self.running.take() {
            running.shutdown().await;
        }
    }
}

fn raw_status(
    web: &Web,
    builder: reqwest::RequestBuilder,
) -> impl std::future::Future<Output = u16> + use<> {
    let _ = web;
    async move { builder.send().await.unwrap().status().as_u16() }
}

// ---- auth, CSRF, hosts ----

/// The servers here cap connections low: macOS gives a test process only 256 open files.
const TEST_CAP: usize = 32;

#[tokio::test(flavor = "multi_thread")]
async fn unauthenticated_requests_get_401_and_the_shell_is_public() {
    let web = boot().await;
    let plain = reqwest::Client::new();
    for path in [
        "/api/state",
        "/api/events",
        "/api/saved",
        "/api/themes",
        "/api/doc?path=x",
    ] {
        let status = plain
            .get(format!("{}{path}", web.base))
            .send()
            .await
            .unwrap()
            .status();
        assert_eq!(status, 401, "{path}");
    }
    let post = plain
        .post(format!("{}/api/cmd", web.base))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(post.status(), 401);
    let shell = plain.get(format!("{}/", web.base)).send().await.unwrap();
    assert_eq!(shell.status(), 200);
    let headers = shell.headers().clone();
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(
        headers["cache-control"], "no-cache",
        "the shell revalidates"
    );
    let script = plain
        .get(format!("{}/assets/app.js", web.base))
        .send()
        .await
        .unwrap();
    assert_eq!(
        script.headers()["cache-control"],
        "no-cache",
        "assets revalidate"
    );
    let api = plain
        .get(format!("{}/api/state", web.base))
        .send()
        .await
        .unwrap();
    assert_eq!(
        api.headers()["cache-control"],
        "no-store",
        "the API is never cached"
    );
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("default-src 'self'")
    );
    assert_eq!(
        plain
            .get(format!("{}/healthz", web.base))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(
        plain
            .get(format!("{}/assets/app.js", web.base))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(
        plain
            .get(format!("{}/assets/nope.js", web.base))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_host_or_origin_is_403_and_no_session_is_401() {
    let web = boot().await;
    let action = json!({"action": {"type": "submit", "idea": "bees"}});
    let post = |host: Option<&str>, origin: Option<&str>, session: Option<&str>| {
        let mut r = web.http.post(format!("{}/api/cmd", web.base)).json(&action);
        if let Some(h) = host {
            r = r.header("host", h);
        }
        if let Some(o) = origin {
            r = r.header("origin", o);
        }
        if let Some(c) = session {
            r = r.header("x-squad-session", c);
        }
        r
    };
    // Rebinding: a hostile name pointing at 127.0.0.1.
    assert_eq!(
        raw_status(
            &web,
            post(Some("evil.example.com"), None, Some(&web.session))
        )
        .await,
        403
    );
    assert_eq!(
        raw_status(
            &web,
            post(None, Some("https://evil.example.com"), Some(&web.session))
        )
        .await,
        403
    );
    assert_eq!(raw_status(&web, post(None, None, None)).await, 401);
    assert_eq!(raw_status(&web, post(None, None, Some("wrong"))).await, 401);
    // The real Origin passes the check (and the idea starts).
    let good = format!("http://127.0.0.1:{}", web.port);
    assert_eq!(
        raw_status(&web, post(None, Some(&good), Some(&web.session))).await,
        200
    );
    // Host check also applies to the public shell.
    let bad_shell = web
        .http
        .get(format!("{}/", web.base))
        .header("host", "evil.example.com")
        .send()
        .await
        .unwrap();
    assert_eq!(bad_shell.status(), 403);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_local_bootstrap_token_works_once_and_logout_ends_the_session() {
    let web = boot().await;
    let again = web
        .http
        .post(format!("{}/api/session", web.base))
        .json(&json!({ "token": web.token }))
        .send()
        .await
        .unwrap();
    assert_eq!(again.status(), 401, "the token was already used");
    let why = again.json::<Value>().await.unwrap();
    assert_eq!(
        why["error"],
        "This link has expired or was already used. Press Enter in the terminal that runs Squad for a new link (recommended). No terminal, Enter does nothing, or Squad is not running? Start it again. Or close this tab."
    );
    // A second browser with no session is still locked out.
    let other = reqwest::Client::new()
        .get(format!("{}/api/state", web.base))
        .send()
        .await
        .unwrap();
    assert_eq!(other.status(), 401);
    assert_eq!(web.get("/api/state").send().await.unwrap().status(), 200);
    let out = web
        .http
        .post(format!("{}/api/logout", web.base))
        .header("x-squad-session", &web.session)
        .send()
        .await
        .unwrap();
    assert_eq!(out.status(), 200);
    assert_eq!(web.get("/api/state").send().await.unwrap().status(), 401);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn wrong_tokens_never_lock_the_owner_out_in_local_mode() {
    let mut web = start_web(&[], false, Vec::new()).await;
    for _ in 0..30 {
        let wrong = web
            .http
            .post(format!("{}/api/session", web.base))
            .json(&json!({ "token": "z".repeat(40) }));
        assert_eq!(raw_status(&web, wrong).await, 401);
    }
    web.sign_in().await;
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_page_learns_it_has_no_token_to_type() {
    let web = boot().await;
    let response = reqwest::get(format!("{}/api/session", web.base))
        .await
        .unwrap();
    assert_eq!(response.status(), 401);
    assert_eq!(response.json::<Value>().await.unwrap()["mode"], "local");
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn login_headers_never_use_up_the_sign_in_tries_in_local_mode() {
    let web = boot().await;
    for _ in 0..25 {
        let status = raw_status(
            &web,
            web.http
                .get(format!("{}/api/state", web.base))
                .header("authorization", "Basic c29tZW9uZTplbHNl"),
        )
        .await;
        assert_eq!(status, 401);
    }
    let sign_in = web
        .http
        .post(format!("{}/api/session", web.base))
        .json(&json!({ "token": "z".repeat(40) }));
    assert_eq!(raw_status(&web, sign_in).await, 401, "not locked out");
    web.stop().await;
}

// ---- path confinement ----

#[tokio::test(flavor = "multi_thread")]
async fn paths_outside_the_allowed_folders_are_403() {
    let outside = tempfile::tempdir().unwrap();
    let web = boot().await;
    std::fs::create_dir_all(web.cwd.path().join("squad-prds/a")).unwrap();
    std::fs::write(web.cwd.path().join("secret.txt"), "s").unwrap();
    std::os::unix::fs::symlink(outside.path(), web.cwd.path().join("escape")).unwrap();
    std::os::unix::fs::symlink(
        web.cwd.path().join("secret.txt"),
        web.cwd.path().join("squad-prds/a/s.md"),
    )
    .unwrap();
    for path in ["../", "/", "escape", outside.path().to_str().unwrap()] {
        let (status, _) = web
            .post(json!({"type": "submit_code", "mode": "review", "repo": path}))
            .await;
        assert_eq!(status, 403, "submit_code {path}");
        let scan = web
            .get(&format!("/api/repo/scan?path={}", urlenc(path)))
            .send()
            .await
            .unwrap();
        assert_eq!(scan.status(), 403, "scan {path}");
    }
    for path in [
        "../secret.txt",
        "secret.txt",
        "squad-prds/../secret.txt",
        "squad-prds/a/s.md",
        "/etc/passwd",
    ] {
        let doc = web
            .get(&format!("/api/doc?path={}", urlenc(path)))
            .send()
            .await
            .unwrap();
        assert_eq!(doc.status(), 403, "doc {path}");
    }
    let (status, _) = web.post(json!({"type": "open", "folder": "../"})).await;
    assert_eq!(status, 403);
    assert_eq!(web.chats(), 0);
    web.stop().await;
}

fn urlenc(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_linked_artifact_folder_is_neither_listed_nor_opened() {
    let web = boot().await;
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir(outside.path().join("run")).unwrap();
    std::fs::write(outside.path().join("run/run-ultimate.prd.md"), "secret").unwrap();
    std::os::unix::fs::symlink(outside.path(), web.cwd.path().join("squad-prds")).unwrap();
    let saved = web.get("/api/saved").send().await.unwrap();
    assert_eq!(saved.json::<Value>().await.unwrap()["runs"], json!([]));
    for route in ["doc", "handoff"] {
        let path = format!("/api/{route}?path=squad-prds/run/run-ultimate.prd.md");
        assert_eq!(
            web.get(&path).send().await.unwrap().status(),
            403,
            "{route}"
        );
    }
    let open = web
        .http
        .post(format!("{}/api/open-folder", web.base))
        .header("x-squad-session", &web.session)
        .json(&json!({"path": "squad-prds/run"}))
        .send()
        .await
        .unwrap();
    assert_eq!(open.status(), 403);
    // Opening a saved run is the fourth way in.
    let (status, why) = web
        .post(json!({"type": "open", "folder": "squad-prds/run"}))
        .await;
    assert_eq!(status, 403, "{why}");
    web.stop().await;
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn completion_offers_an_allowed_folder_listed_after_many_refused_ones() {
    // 45 folders the browser may not open sort before the one it may.
    let parent = tempfile::tempdir().unwrap();
    for i in 0..45 {
        std::fs::create_dir(parent.path().join(format!("a{i:02}"))).unwrap();
    }
    let allowed = parent.path().join("zed");
    std::fs::create_dir(&allowed).unwrap();
    let web = boot_with(&[], false, vec![allowed]).await;
    let typed = format!("{}/", parent.path().display());
    let asked = format!("/api/repo/complete?q={}", urlenc(&typed));
    let found = web.get(&asked).send().await.unwrap();
    let found = found.json::<Value>().await.unwrap();
    assert_eq!(found["items"], json!([format!("{typed}zed/")]));
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_extra_allowed_path_is_honoured() {
    let extra = tempfile::tempdir().unwrap();
    let repo = repo_in(extra.path(), "demo");
    let web = boot_with(&[], false, vec![extra.path().to_path_buf()]).await;
    let scan = web
        .get(&format!(
            "/api/repo/scan?path={}",
            urlenc(repo.to_str().unwrap())
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(scan.status(), 200);
    let body: Value = scan.json().await.unwrap();
    assert!(body["files"].as_u64().unwrap() >= 3);
    let complete = web
        .get(&format!(
            "/api/repo/complete?q={}",
            urlenc(&format!("{}/", extra.path().display()))
        ))
        .send()
        .await
        .unwrap();
    let items: Value = complete.json().await.unwrap();
    assert!(
        items["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i.as_str().unwrap().contains("demo")),
        "{items}"
    );
    // Outside every allowed folder nothing is offered.
    let none: Value = web
        .get("/api/repo/complete?q=%2Fetc%2F")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(none["items"].as_array().unwrap().is_empty());
    web.stop().await;
}

fn repo_in(root: &Path, name: &str) -> PathBuf {
    let root = root.join(name);
    let write = |path: &str, text: &str| {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    write("README.md", "# Demo\nA demo repository.\n");
    write("Cargo.toml", "[package]\nname = \"demo\"\n");
    write("src/lib.rs", "pub fn run() {}\n");
    write("tests/it.rs", "#[test]\nfn works() {}\n");
    root
}

// ---- the quote key ----

#[tokio::test(flavor = "multi_thread")]
async fn stale_and_duplicate_approvals_are_409_with_no_extra_calls() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let key = web.quote_key().await;
    assert_eq!(web.chats(), 0, "a price is free");
    // A key from some other price screen.
    let mut stale = key.clone();
    stale["seq"] = json!(stale["seq"].as_u64().unwrap() + 7);
    let (status, _) = web.post(json!({"type": "approve", "key": stale})).await;
    assert_eq!(status, 409);
    let mut old_run = key.clone();
    old_run["generation"] = json!(0);
    assert_eq!(
        web.post(json!({"type": "approve", "key": old_run})).await.0,
        409
    );
    assert_eq!(web.chats(), 0);
    web.ok(json!({"type": "approve", "key": key})).await;
    // A double click, or a second tab, sends the same key again.
    assert_eq!(
        web.post(json!({"type": "approve", "key": key})).await.0,
        409
    );
    assert_eq!(
        web.post(json!({"type": "decline", "key": key})).await.0,
        409
    );
    web.wait("writers", |s| {
        s["members"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["writer"]["status"] == "done")
    })
    .await;
    assert_eq!(
        web.chats(),
        6,
        "six writers, one call each, nothing doubled"
    );
    // The old price cannot approve the combine either.
    web.ok(json!({"type": "prepare_combine"})).await;
    let combine_key = web.quote_key().await;
    assert_ne!(combine_key, key);
    assert_eq!(
        web.post(json!({"type": "approve", "key": key})).await.0,
        409
    );
    assert_eq!(web.chats(), 6);
    web.ok(json!({"type": "approve", "key": combine_key})).await;
    web.wait("combine", |s| s["combine"]["status"] == "done")
        .await;
    assert!(web.chats() >= 7);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_id_makes_a_repeat_harmless() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let key = web.quote_key().await;
    let send = |id: &str| {
        web.http
            .post(format!("{}/api/cmd", web.base))
            .header("x-squad-session", &web.session)
            .json(&json!({"request_id": id, "action": {"type": "approve", "key": key}}))
            .send()
    };
    assert_eq!(send("r1").await.unwrap().status(), 200);
    assert_eq!(
        send("r1").await.unwrap().status(),
        200,
        "the same request id replays the answer"
    );
    web.wait("writers", |s| {
        s["members"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["writer"]["status"] == "done")
    })
    .await;
    assert_eq!(web.chats(), 6);
    assert_eq!(
        send("r2").await.unwrap().status(),
        409,
        "a new id with the old key is refused"
    );
    // A stale expected_revision is refused too.
    let stale = web
        .http
        .post(format!("{}/api/cmd", web.base))
        .header("x-squad-session", &web.session)
        .json(&json!({"expected_revision": 1, "action": {"type": "prepare_combine"}}))
        .send()
        .await
        .unwrap();
    assert_eq!(stale.status(), 409);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn declining_the_price_sends_nothing() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let key = web.quote_key().await;
    web.ok(json!({"type": "decline", "key": key})).await;
    let state = web.state().await;
    assert!(state["quote"].is_null());
    assert_eq!(state["screen"], "idea");
    assert_eq!(state["notice"], "Cancelled. Nothing was sent.");
    assert_eq!(web.chats(), 0);
    web.stop().await;
}

// ---- Plan My Idea and Blow it up ----

#[tokio::test(flavor = "multi_thread")]
async fn plan_my_idea_runs_through_combine_and_blow_it_up_and_writes_run_json() {
    let web = boot().await;
    web.run_writers("bees on mars").await;
    web.ok(json!({"type": "prepare_combine"})).await;
    web.approve().await;
    web.wait("combine", |s| s["combine"]["status"] == "done")
        .await;
    web.ok(json!({"type": "prepare_blow"})).await;
    web.approve().await;
    let state = web
        .wait("blow", |s| s["blow"]["rule"]["status"] == "done")
        .await;
    assert!(state["blow"]["v2"].is_string(), "{}", state["blow"]);
    assert_eq!(state["blow"]["tally"]["accepted"], 12);
    assert!(
        state["combine"]["text"]
            .as_str()
            .unwrap()
            .contains("Ultimate")
    );
    assert!(state["members"][0]["attack"]["status"] == "done");

    // The same folder and files the terminal app writes.
    let folder = PathBuf::from(state["folder"].as_str().unwrap());
    assert!(
        folder.starts_with(web.cwd.path().canonicalize().unwrap().join("squad-prds"))
            || folder.starts_with(web.cwd.path().join("squad-prds"))
    );
    let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
    for nick in ["gemini", "opus", "gpt", "grok", "deepseek", "kimi"] {
        assert!(
            folder.join(format!("{name}-{nick}.prd.md")).is_file(),
            "{nick}"
        );
    }
    assert!(folder.join(format!("{name}-ultimate.prd.md")).is_file());
    let run: Value =
        serde_json::from_str(&std::fs::read_to_string(folder.join("run.json")).unwrap()).unwrap();
    let stages: Vec<&str> = run["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["stage"].as_str().unwrap())
        .collect();
    for expected in [
        "writer:gemini",
        "writer:kimi",
        "attack:opus",
        "combine",
        "blow",
    ] {
        assert!(stages.contains(&expected), "{expected} in {stages:?}");
    }
    let sum: u64 = run["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["micros"].as_u64().unwrap())
        .sum();
    assert_eq!(run["total_micros"].as_u64().unwrap(), sum);
    assert_eq!(run["blow"]["accepted"], 12);
    // spend.json's ledger saw exactly that money.
    assert_eq!(web.ledger.lock().unwrap().spent(), sum);
    // The run is listed, and it reopens from disk.
    let saved: Value = web
        .get("/api/saved")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(saved["runs"][0]["name"], name);
    assert_eq!(saved["runs"][0]["v2"], true);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_plan_reopens_with_no_model_call() {
    let web = boot().await;
    web.run_writers("bees on mars").await;
    web.ok(json!({"type": "prepare_combine"})).await;
    web.approve().await;
    let done = web
        .wait("combine", |s| s["combine"]["status"] == "done")
        .await;
    let folder = done["folder"].as_str().unwrap().to_owned();
    let calls = web.chats();
    web.ok(json!({"type": "reset"})).await;
    assert_eq!(web.state().await["screen"], "menu");
    let rel = Path::new(&folder)
        .strip_prefix(web.cwd.path().canonicalize().unwrap())
        .map_or(folder.clone(), |p| p.display().to_string());
    web.ok(json!({"type": "open", "folder": rel})).await;
    let state = web.state().await;
    assert_eq!(state["from_disk"], true);
    assert_eq!(state["combine"]["status"], "done");
    assert!(state["earlier_micros"].as_u64().unwrap() > 0);
    assert_eq!(web.chats(), calls, "opening is free");
    web.stop().await;
}

// ---- Code Review ----

#[tokio::test(flavor = "multi_thread")]
async fn code_review_reads_a_repo_inside_the_allowed_folder() {
    let web = boot().await;
    code_server(&web.server);
    let repo = repo_in(web.cwd.path(), "demo");
    let scan: Value = web
        .get(&format!(
            "/api/repo/scan?path={}",
            urlenc(repo.to_str().unwrap())
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        scan["files"].as_u64().unwrap() >= 3 && scan["name"] == "demo",
        "{scan}"
    );
    let files: Value = web
        .get(&format!(
            "/api/repo/files?path={}",
            urlenc(repo.to_str().unwrap())
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        files["kept"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["path"] == "src/lib.rs")
    );
    web.ok(json!({"type": "submit_code", "mode": "review", "repo": "demo"}))
        .await;
    web.approve().await;
    let state = web
        .wait("writers", |s| {
            s["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|m| m["writer"]["status"] == "done")
        })
        .await;
    assert_eq!(state["pack"]["name"], "demo");
    assert_eq!(state["mode"], "review");
    let folder = PathBuf::from(state["folder"].as_str().unwrap());
    let run: Value =
        serde_json::from_str(&std::fs::read_to_string(folder.join("run.json")).unwrap()).unwrap();
    assert_eq!(run["code"]["mode"], "review");
    assert_eq!(run["code"]["name"], "demo");
    assert!(run["code"]["pack_sha256"].as_str().unwrap().len() == 64);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn plan_a_new_feature_needs_the_feature_text() {
    let web = boot().await;
    repo_in(web.cwd.path(), "demo");
    let (status, _) = web
        .post(json!({"type": "submit_code", "mode": "feature", "repo": "demo", "feature": "  "}))
        .await;
    assert_eq!(status, 400);
    let (status, _) = web
        .post(json!({"type": "submit_code", "mode": "bogus", "repo": "demo"}))
        .await;
    assert_eq!(status, 400);
    assert_eq!(web.chats(), 0);
    web.stop().await;
}

// ---- YOLO and the daily cap ----

#[tokio::test(flavor = "multi_thread")]
async fn yolo_skips_every_price_screen_and_rolls_to_the_finale() {
    let web = boot_with(&[], true, Vec::new()).await;
    assert_eq!(web.state().await["yolo"]["on"], true);
    web.ok(json!({"type": "submit", "idea": "bees on mars"}))
        .await;
    let state = web.wait("the finale", |s| s["finished"] == true).await;
    assert!(state["quote"].is_null(), "no price screen in YOLO");
    assert_eq!(state["blow"]["rule"]["status"], "done");
    assert_eq!(state["yolo"]["run"], false);
    // Six writers, the combine, six attackers and the ruling: every call was approved by YOLO alone.
    assert!(web.chats() >= 14, "{}", web.chats());
    // -y never touches .env.
    assert!(!web.cwd.path().join(".env").exists());
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn yolo_is_per_run_and_turning_it_on_mid_run_does_not_approve_anything() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let key = web.quote_key().await;
    web.ok(json!({"type": "yolo", "on": true})).await;
    // The run started with YOLO off, so its price still waits for a person.
    assert!(!web.state().await["quote"].is_null());
    assert_eq!(web.chats(), 0);
    web.ok(json!({"type": "approve", "key": key})).await;
    web.wait("writers", |s| {
        s["members"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["writer"]["status"] == "done")
    })
    .await;
    // The combine price is not skipped either.
    web.ok(json!({"type": "prepare_combine"})).await;
    web.quote_key().await;
    assert_eq!(web.chats(), 6);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn yolo_off_revokes_auto_approval_and_pause_stops_the_roll() {
    let web = boot_with(&[], true, Vec::new()).await;
    // Slow writers, so there is time to pause while they work.
    for (nick, model) in MODELS {
        web.server
            .behave(model, Reply::Text(full_prd(nick, 260)), 700, Some(0.01));
    }
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    // YOLO approves the writers' price by itself; pause once they are under way.
    web.wait("writers started", |s| {
        s["members"][0]["writer"]["status"] != "idle"
    })
    .await;
    web.ok(json!({"type": "yolo_pause"})).await;
    let state = web
        .wait("writers", |s| {
            s["members"]
                .as_array()
                .unwrap()
                .iter()
                .all(|m| m["writer"]["status"] == "done")
        })
        .await;
    assert_eq!(state["yolo"]["paused"], true);
    tokio::time::sleep(Duration::from_millis(300)).await;
    // Paused: the combine was never started on its own.
    assert_eq!(web.state().await["combine"]["status"], "idle");
    assert_eq!(web.chats(), 6);
    web.ok(json!({"type": "yolo", "on": false})).await;
    let state = web.state().await;
    assert_eq!(state["yolo"]["on"], false);
    assert_eq!(state["yolo"]["run"], false);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_daily_cap_refuses_even_in_yolo_and_sends_nothing() {
    let web = boot_with(&[("SQUAD_DAILY_MAX_USD", "0.0001")], true, Vec::new()).await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let state = web
        .wait("a refusal", |s| {
            s["notice"]
                .as_str()
                .is_some_and(|n| n.contains("YOLO stopped"))
        })
        .await;
    assert!(
        state["notice"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("daily"),
        "{}",
        state["notice"]
    );
    assert_eq!(state["yolo"]["run"], false);
    assert_eq!(web.chats(), 0, "not one model was called");
    assert_eq!(state["daily"]["cap_usd"], 0.0001);
    web.stop().await;
}

// ---- Model Debate ----

#[tokio::test(flavor = "multi_thread")]
async fn a_debate_runs_judges_summarizes_and_saves() {
    let web = boot().await;
    web.ok(json!({"type": "debate_catalog"})).await;
    let state = web
        .wait("the model list", |s| {
            !s["debate"]["catalog"].as_array().unwrap().is_empty()
        })
        .await;
    assert!(state["debate"]["catalog"].as_array().unwrap().len() >= 6);
    // Same model twice is refused before any price.
    let (status, _) = web
        .post(json!({"type": "debate_prepare", "prompt": "Tabs or spaces?", "a": MODELS[0].1, "b": MODELS[0].1, "judge": LEADER, "rounds": 2}))
        .await;
    assert_eq!(status, 400);
    web.ok(json!({"type": "debate_prepare", "prompt": "Tabs or spaces?", "a": MODELS[0].1, "b": MODELS[1].1, "judge": LEADER, "rounds": 2})).await;
    let state = web.wait("a debate price", |s| !s["quote"].is_null()).await;
    assert_eq!(state["quote"]["scope"], "debate");
    assert_eq!(web.chats(), 0);
    let key = state["quote"]["key"].clone();
    // A plan approval cannot approve a debate price.
    assert_eq!(
        web.post(json!({"type": "approve", "key": key})).await.0,
        409
    );
    assert_eq!(web.chats(), 0);
    web.ok(json!({"type": "debate_approve", "key": key})).await;
    assert_eq!(
        web.post(json!({"type": "debate_approve", "key": key}))
            .await
            .0,
        409
    );
    let state = web
        .wait("the judge", |s| s["debate"]["judge"]["status"] == "done")
        .await;
    assert_eq!(state["debate"]["turns"].as_array().unwrap().len(), 4);
    assert!(
        state["debate"]["turns"][0]["status"] == "done"
            && state["debate"]["turns"][1]["side"] == "B"
    );
    web.wait("finished", |s| s["debate"]["status"] == "finished")
        .await;
    // Summarize: priced first, approved, then saved with the log.
    web.ok(json!({"type": "debate_summary"})).await;
    let state = web.wait("a summary price", |s| !s["quote"].is_null()).await;
    assert_eq!(state["quote"]["summary"], true);
    let key = state["quote"]["key"].clone();
    web.ok(json!({"type": "debate_approve", "key": key})).await;
    web.wait("the summary", |s| {
        s["debate"]["summary"]["status"] == "done"
    })
    .await;
    let saved = web.ok(json!({"type": "debate_save"})).await;
    let paths: Vec<String> = saved["saved"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(paths.len(), 2);
    let log = std::fs::read_to_string(&paths[0]).unwrap();
    assert!(
        log.contains("Model Debate") && log.contains("Round 1"),
        "{log}"
    );
    assert!(
        std::fs::read_to_string(&paths[1])
            .unwrap()
            .contains("Spaces win.")
    );
    let list: Value = web
        .get("/api/saved")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        list["runs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["debate"] == true && r["summary"] == true)
    );
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_debate_in_yolo_skips_its_price_screen() {
    let web = boot_with(&[], true, Vec::new()).await;
    web.ok(json!({"type": "debate_prepare", "prompt": "Tabs or spaces?", "a": MODELS[0].1, "b": MODELS[1].1, "judge": LEADER, "rounds": 1})).await;
    let state = web
        .wait("the verdict", |s| s["debate"]["judge"]["status"] == "done")
        .await;
    assert!(state["quote"].is_null());
    assert!(web.chats() >= 3);
    web.stop().await;
}

// ---- the event stream ----

async fn read_events(
    response: reqwest::Response,
    want: usize,
    until: impl Fn(&str, &Value) -> bool,
) -> Vec<(u64, String, Value)> {
    use futures_util::StreamExt;
    let mut stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut out = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    while out.len() < want && tokio::time::Instant::now() < deadline {
        let Ok(Some(Ok(chunk))) = tokio::time::timeout(Duration::from_secs(5), stream.next()).await
        else {
            break;
        };
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        while let Some(end) = buffer.find("\n\n") {
            let block: String = buffer.drain(..end + 2).collect();
            let (mut id, mut name, mut data) = (0u64, String::new(), String::new());
            for line in block.lines() {
                if let Some(v) = line.strip_prefix("id:") {
                    id = v.trim().parse().unwrap_or(0);
                } else if let Some(v) = line.strip_prefix("event:") {
                    name = v.trim().to_owned();
                } else if let Some(v) = line.strip_prefix("data:") {
                    data.push_str(v.trim_start());
                }
            }
            if name.is_empty() {
                continue; // a heartbeat comment
            }
            let value: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
            let stop = until(&name, &value);
            out.push((id, name, value));
            if stop {
                return out;
            }
        }
    }
    out
}

fn events_request(web: &Web, last: Option<u64>) -> reqwest::RequestBuilder {
    let mut request = web
        .http
        .get(format!("{}/api/events", web.base))
        .header("x-squad-session", &web.session)
        .timeout(Duration::from_secs(40));
    if let Some(last) = last {
        request = request.header("last-event-id", last.to_string());
    }
    request
}

#[tokio::test(flavor = "multi_thread")]
async fn the_event_stream_starts_with_a_snapshot_and_carries_a_whole_run() {
    let web = boot().await;
    let response = events_request(&web, None).send().await.unwrap();
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    assert_eq!(response.headers()["x-accel-buffering"], "no");
    let reader = tokio::spawn(read_events(response, 10_000, |_, _| false));
    web.run_writers("bees").await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    web.stop().await;
    let events = reader.await.unwrap();
    assert_eq!(events[0].1, "snapshot");
    let names: Vec<&str> = events.iter().map(|e| e.1.as_str()).collect();
    for expected in [
        "state", "pricing", "quote", "approved", "started", "stage", "delta",
    ] {
        assert!(names.contains(&expected), "{expected} in {names:?}");
    }
    // Ids only go up, and the text arrived as deltas that add up to the PRD.
    let ids: Vec<u64> = events.iter().skip(1).map(|e| e.0).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "{ids:?}");
    let streamed: String = events
        .iter()
        .filter(|e| e.1 == "delta" && e.2["target"] == "member:0" && e.2["field"] == "text")
        .map(|e| e.2["text"].as_str().unwrap())
        .collect();
    assert!(
        streamed.contains("gemini section 1 body"),
        "{streamed:.100}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_out_closes_the_open_event_stream() {
    use futures_util::StreamExt;
    let web = boot().await;
    let mut stream = events_request(&web, None)
        .send()
        .await
        .unwrap()
        .bytes_stream();
    stream.next().await.expect("the snapshot").unwrap();
    let out = web
        .http
        .post(format!("{}/api/logout", web.base))
        .header("x-squad-session", &web.session);
    assert_eq!(raw_status(&web, out).await, 200);
    let closed = tokio::time::timeout(Duration::from_secs(5), async {
        while stream.next().await.is_some() {}
    });
    assert!(
        closed.await.is_ok(),
        "the stream stayed open after sign-out"
    );
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn last_event_id_replays_what_was_missed() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    web.quote_key().await;
    let first = events_request(&web, None).send().await.unwrap();
    let seen = read_events(first, 1, |_, _| true).await;
    let cursor = seen[0].0;
    // Things happen while the browser is away.
    web.approve().await;
    web.wait("writers", |s| {
        s["members"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["writer"]["status"] == "done")
    })
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let back = events_request(&web, Some(cursor)).send().await.unwrap();
    let replay = read_events(back, 10_000, |_, _| false).await;
    assert!(!replay.is_empty());
    assert!(
        replay.iter().all(|e| e.1 != "snapshot" && e.1 != "resync"),
        "a replay is not a resync"
    );
    assert!(replay.iter().all(|e| e.0 > cursor), "only newer events");
    assert!(replay.iter().any(|e| e.1 == "approved"));
    assert!(replay.iter().any(|e| e.1 == "stage"));
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cursor_older_than_the_ring_gets_a_fresh_snapshot() {
    let web = boot().await;
    let hub = web.running.as_ref().unwrap().hub.clone();
    // Every toggle is one event with a whole snapshot in it: enough to push the first ones out.
    for i in 0..2300 {
        let request = web::state::ActionRequest {
            request_id: None,
            expected_revision: None,
            action: web::state::WebAction::Yolo { on: i % 2 == 0 },
        };
        hub.dispatch(request).unwrap();
    }
    let response = events_request(&web, Some(1)).send().await.unwrap();
    let events = read_events(response, 1, |_, _| true).await;
    assert_eq!(events[0].1, "resync");
    assert!(events[0].0 >= 2300);
    assert!(events[0].2["yolo"].is_object());
    // A cursor from the future (a restarted server) also gets a snapshot, never an empty stream.
    let response = events_request(&web, Some(9_999_999)).send().await.unwrap();
    assert_eq!(read_events(response, 1, |_, _| true).await[0].1, "resync");
    web.stop().await;
}

// ---- documents, hand-off, themes ----

#[tokio::test(flavor = "multi_thread")]
async fn markdown_is_rendered_on_the_server_with_script_shown_as_text() {
    let web = boot().await;
    let dir = web.cwd.path().join("squad-prds/x");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("x-ultimate.prd.md"),
        "# Title\n\n<script>alert(1)</script>\n\n<img src=x onerror=alert(2)>\n\n[click](javascript:alert(3))\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    )
    .unwrap();
    let doc: Value = web
        .get("/api/doc?path=squad-prds/x/x-ultimate.prd.md")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let html = doc["html"].as_str().unwrap();
    assert!(html.contains("<h1>Title</h1>"), "{html}");
    assert!(
        html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{html}"
    );
    assert!(
        !html.contains("<script") && !html.contains("<img"),
        "{html}"
    );
    assert!(!html.contains("javascript:"), "{html}");
    assert!(html.contains("<table>"), "{html}");
    assert!(
        doc["markdown"].as_str().unwrap().contains("<script>"),
        "the raw text is still there"
    );
    // Missing inside the plans folder says so; anything outside is refused, there or not.
    for (path, status) in [("squad-prds/x/none.md", 404), ("none.md", 403)] {
        let asked = web.get(&format!("/api/doc?path={path}")).send().await;
        assert_eq!(asked.unwrap().status(), status, "{path}");
    }
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn handoff_and_themes_are_served() {
    let web = boot().await;
    let dir = web.cwd.path().join("squad-prds/x");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("x-ultimate.prd.md"), "# P").unwrap();
    let hand: Value = web
        .get("/api/handoff?path=squad-prds/x/x-ultimate.prd.md")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        hand["prompt"]
            .as_str()
            .unwrap()
            .contains("x-ultimate.prd.md"),
        "{hand}"
    );
    assert_eq!(hand["slug"], "x");
    let themes: Value = web
        .get("/api/themes")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let list = themes["themes"].as_array().unwrap();
    assert_eq!(list.len(), 16);
    assert!(list.iter().any(
        |t| t["name"] == "dracula" && t["css"].as_str().unwrap().contains("--squad-bg:#282a36")
    ));
    // Opening a folder is a local-only convenience; here we are local and the path is inside.
    let ok = web
        .http
        .post(format!("{}/api/open-folder", web.base))
        .header("x-squad-session", &web.session)
        .json(&json!({"path": "../"}))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), 403);
    web.stop().await;
}

// ---- TLS on `all` ----

#[tokio::test(flavor = "multi_thread")]
async fn all_mode_serves_tls_and_refuses_plain_http_and_foreign_hosts() {
    let server = OfflineServer::start(&ids()).await;
    priced_listing(&server);
    let cwd = tempfile::tempdir().unwrap();
    let certs = tempfile::tempdir().unwrap();
    let rcgen::CertifiedKey { cert, key_pair } =
        rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    std::fs::write(certs.path().join("c.pem"), cert.pem()).unwrap();
    std::fs::write(certs.path().join("k.pem"), key_pair.serialize_pem()).unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let secret = "s3cret".repeat(6);
    let origin = format!("https://localhost:{port}");
    let mut validated = ValidatedWeb::local(port);
    validated.bind = web::WebBind::All;
    validated.tls = Some(web::opts::TlsFiles {
        cert: certs.path().join("c.pem"),
        key: certs.path().join("k.pem"),
    });
    validated.origin = Some(reqwest::Url::parse(&origin).unwrap());
    validated.token = Some(secret.clone().into_bytes());
    let running = web::start(web::Params {
        config: config(&server, &[]),
        cwd: cwd.path().to_path_buf(),
        ledger: Arc::new(Mutex::new(Ledger::in_memory())),
        tuning: engine::Tuning::default(),
        web: validated,
        yolo_on: false,
        yolo_file: None,
        max_connections: TEST_CAP,
    })
    .await
    .unwrap();
    assert!(running.bootstrap_token.is_none() && running.url() == format!("{origin}/"));
    let https = reqwest::Client::builder()
        .add_root_certificate(reqwest::Certificate::from_pem(cert.pem().as_bytes()).unwrap())
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    assert_eq!(
        https
            .get(format!("{origin}/healthz"))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert!(
        reqwest::Client::new()
            .get(format!("http://localhost:{port}/healthz"))
            .send()
            .await
            .is_err()
    );
    // The certificate is checked: a client that does not trust it cannot connect.
    assert!(
        reqwest::Client::new()
            .get(format!("{origin}/healthz"))
            .send()
            .await
            .is_err()
    );
    let foreign = https
        .get(format!("https://127.0.0.1:{port}/healthz"))
        .header("host", "evil.example.com")
        .send()
        .await;
    if let Ok(response) = foreign {
        assert_eq!(response.status(), 403);
    }
    assert_eq!(
        https
            .get(format!("{origin}/api/state"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    assert_eq!(
        https
            .get(format!("{origin}/api/state"))
            .bearer_auth("nope".repeat(10))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    assert_eq!(
        https
            .get(format!("{origin}/api/state"))
            .bearer_auth(&secret)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // A stranger is told nothing about the server beyond "sign in".
    let stranger = https
        .get(format!("{origin}/api/session"))
        .send()
        .await
        .unwrap();
    assert_eq!(stranger.status(), 401);
    let body: Value = stranger.json().await.unwrap();
    assert_eq!(body, json!({"error": "Sign in first."}));
    // A proxy's own password is not a try at Squad's token.
    for _ in 0..25 {
        let r = https
            .get(format!("{origin}/api/state"))
            .header("authorization", "Basic cHJveHk6c2VjcmV0")
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 401);
    }
    // Bad token: 401; right token twice: both fine (remote tokens are not single-use).
    for expected in [401u16, 200, 200] {
        let token = if expected == 401 {
            "q".repeat(40)
        } else {
            secret.clone()
        };
        let r = https
            .post(format!("{origin}/api/session"))
            .json(&json!({"token": token}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status().as_u16(), expected);
    }
    // Bad login headers lock the address out, but never a session that is already signed in.
    let session = https
        .post(format!("{origin}/api/session"))
        .json(&json!({"token": secret}))
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap()["session"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut last = 0;
    for _ in 0..25 {
        last = https
            .get(format!("{origin}/api/state"))
            .bearer_auth("nope".repeat(10))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16();
    }
    assert_eq!(last, 429);
    let owner = https
        .get(format!("{origin}/api/state"))
        .header("x-squad-session", session)
        .send()
        .await
        .unwrap();
    assert_eq!(owner.status(), 200);
    let locked = https
        .post(format!("{origin}/api/session"))
        .json(&json!({"token": secret}))
        .send()
        .await
        .unwrap();
    assert_eq!(locked.status(), 429, "sign-in is locked too");
    running.shutdown().await;
}

// ---- web review fixes ----

/// Read until the server closes the connection; false if it is still open at the limit.
async fn closed_within(stream: &mut tokio::net::TcpStream, limit: Duration) -> bool {
    use tokio::io::AsyncReadExt;
    let mut buf = [0u8; 512];
    tokio::time::timeout(limit, async {
        loop {
            match stream.read(&mut buf).await {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
        }
    })
    .await
    .is_ok()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_connection_that_sends_nothing_is_closed_after_the_header_timeout() {
    let web = boot().await;
    let mut idle = tokio::net::TcpStream::connect(("127.0.0.1", web.port))
        .await
        .unwrap();
    assert!(
        !closed_within(&mut idle, Duration::from_secs(3)).await,
        "not closed at once"
    );
    assert!(
        closed_within(&mut idle, Duration::from_secs(25)).await,
        "a silent connection must be closed by the header timeout"
    );
    web.stop().await;
}

/// Every slot one address may hold is taken by a request whose body never comes.
#[tokio::test(flavor = "multi_thread")]
async fn a_body_that_never_arrives_is_answered_408_and_frees_its_slot() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let web = boot().await;
    let mut stalled = Vec::new();
    for i in 0..TEST_CAP {
        let path = ["/api/session", "/api/cmd", "/api/open-folder"][i % 3];
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", web.port))
            .await
            .unwrap();
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nX-Squad-Session: {}\r\nContent-Length: 10\r\n\r\n",
            web.port, web.session
        );
        // Some slots are still held by the rig's own client; those connections are dropped.
        if stream.write_all(head.as_bytes()).await.is_ok() {
            stalled.push((path, stream));
        }
    }
    let answers = stalled.into_iter().map(|(path, mut stream)| async move {
        let mut answer = String::new();
        let closed =
            tokio::time::timeout(Duration::from_secs(25), stream.read_to_string(&mut answer));
        assert!(closed.await.is_ok(), "{path} is still open");
        (path, answer)
    });
    let answers = futures_util::future::join_all(answers).await;
    for path in ["/api/session", "/api/cmd", "/api/open-folder"] {
        assert!(
            answers
                .iter()
                .any(|(p, a)| *p == path && a.starts_with("HTTP/1.1 408")),
            "{path}: {answers:?}"
        );
    }
    let health = reqwest::Client::new()
        .get(format!("{}/healthz", web.base))
        .send()
        .await
        .unwrap();
    assert_eq!(health.status(), 200);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn connections_past_the_cap_are_dropped_at_once() {
    let web = boot().await;
    let mut held = Vec::new();
    for _ in 0..TEST_CAP {
        held.push(
            tokio::net::TcpStream::connect(("127.0.0.1", web.port))
                .await
                .unwrap(),
        );
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    let mut extra = tokio::net::TcpStream::connect(("127.0.0.1", web.port))
        .await
        .unwrap();
    assert!(
        closed_within(&mut extra, Duration::from_secs(3)).await,
        "the connection past the cap is dropped"
    );
    drop(held);
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(web.get("/api/state").send().await.unwrap().status(), 200);
    web.stop().await;
}

/// A browser sends a cookie to every port on a host, so the session must never be one.
#[tokio::test(flavor = "multi_thread")]
async fn signing_in_sets_no_cookie_and_the_session_only_works_in_its_header() {
    let web = boot().await;
    let fresh = reqwest::Client::new();
    let url = format!("{}/api/state", web.base);
    for name in [
        format!("squad_session_{}", web.port),
        "x-squad-session".to_owned(),
    ] {
        let status = fresh
            .get(&url)
            .header("cookie", format!("{name}={}", web.session))
            .send()
            .await
            .unwrap()
            .status();
        assert_eq!(status, 401, "{name}");
    }
    for response in [
        web.get("/api/session").send().await.unwrap(),
        web.get("/api/state").send().await.unwrap(),
        web.http
            .post(format!("{}/api/logout", web.base))
            .header("x-squad-session", &web.session)
            .send()
            .await
            .unwrap(),
    ] {
        assert_eq!(response.status(), 200);
        assert!(!response.headers().contains_key("set-cookie"));
    }
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn yolo_resume_does_nothing_for_a_run_that_was_not_paused() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    web.quote_key().await;
    web.ok(json!({"type": "yolo", "on": true})).await;
    web.ok(json!({"type": "yolo_resume"})).await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    let state = web.state().await;
    assert!(
        !state["quote"].is_null(),
        "the price still waits for a person"
    );
    assert_eq!(state["yolo"]["run"], false);
    assert_eq!(web.chats(), 0);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repo_inside_an_allowed_subfolder_never_lists_files_above_it() {
    let mono = tempfile::tempdir().unwrap();
    let sub = repo_in(mono.path(), "sub");
    std::fs::create_dir_all(mono.path().join("other")).unwrap();
    std::fs::write(mono.path().join("other/secret_plan.rs"), "fn secret() {}\n").unwrap();
    std::fs::write(mono.path().join("top_level_secret.md"), "# no\n").unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "x",
        ],
    ] {
        let status = std::process::Command::new("git")
            .args(&args)
            .current_dir(mono.path())
            .status()
            .unwrap();
        assert!(status.success());
    }
    let web = boot_with(&[], false, vec![sub.clone()]).await;
    let query = format!("path={}", urlenc(sub.to_str().unwrap()));
    let files = web
        .get(&format!("/api/repo/files?{query}"))
        .send()
        .await
        .unwrap();
    assert_eq!(files.status(), 200);
    let text = files.text().await.unwrap();
    assert!(text.contains("lib.rs"), "{text}");
    assert!(
        !text.contains("secret"),
        "files above the allowed folder leaked: {text}"
    );
    let scan: Value = web
        .get(&format!("/api/repo/scan?{query}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(scan["files"], 4, "{scan}");
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn local_plain_http_sends_no_hsts() {
    // HSTS is only for TLS mode; local plain HTTP must not send it.
    let web = boot().await;
    let response = web.get("/api/state").send().await.unwrap();
    assert!(
        response
            .headers()
            .get("strict-transport-security")
            .is_none()
    );
    web.stop().await;
}

// ---- Phase 3: what the browser page itself needs ----

#[tokio::test(flavor = "multi_thread")]
async fn every_page_file_is_served_with_its_type_and_the_page_knows_where_it_runs() {
    let web = boot().await;
    let plain = reqwest::Client::new();
    for (name, kind) in [
        ("app.js", "text/javascript"),
        ("core.js", "text/javascript"),
        ("ui.js", "text/javascript"),
        ("icons.js", "text/javascript"),
        ("views.js", "text/javascript"),
        ("run.js", "text/javascript"),
        ("debate.js", "text/javascript"),
        ("fx.js", "text/javascript"),
        ("gpu.js", "text/javascript"),
        ("styles.css", "text/css"),
    ] {
        let response = plain
            .get(format!("{}/assets/{name}", web.base))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{name}");
        assert!(
            response.headers()["content-type"]
                .to_str()
                .unwrap()
                .starts_with(kind),
            "{name}"
        );
        assert!(!response.text().await.unwrap().is_empty(), "{name}");
    }
    // No script or style on the page may come from anywhere else, and none may be inline.
    let page = plain
        .get(format!("{}/", web.base))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    for external in ["src=\"http", "href=\"http", "@import"] {
        assert!(!page.contains(external), "{external} in {page}");
    }
    assert!(
        !page.contains("<style") && !page.contains(" style="),
        "{page}"
    );
    assert_eq!(page.matches("<script").count(), 1);
    let info: Value = web
        .get("/api/info")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(info["local"], true);
    assert!(info["version"].as_str().is_some_and(|v| !v.is_empty()));
    assert!(
        info["base"]
            .as_str()
            .unwrap()
            .contains(web.cwd.path().file_name().unwrap().to_str().unwrap())
    );
    assert_eq!(
        plain
            .get(format!("{}/api/info", web.base))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    let themes: Value = web
        .get("/api/themes")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(themes["signatures"].as_array().unwrap().len(), 7);
    // The browser and the terminal read one table.
    assert_eq!(
        themes["themes"].as_array().unwrap().len(),
        squad_ui::theme::data::BUILTINS.len()
    );
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_price_screen_has_a_typical_cost_apart_from_its_notes() {
    let web = boot().await;
    web.ok(json!({"type": "submit", "idea": "bees"})).await;
    let state = web.wait("a price", |s| !s["quote"].is_null()).await;
    let quote = &state["quote"];
    assert!(
        quote["typical"]
            .as_str()
            .is_some_and(|t| t.starts_with('$')),
        "{quote}"
    );
    assert!(
        quote["notes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| !n.as_str().unwrap().starts_with("Typical cost")),
        "{quote}"
    );
    assert!(state["debate_defaults"]["rounds"].as_u64().unwrap() >= 1);
    assert_eq!(state["quote"]["kind"], "members");
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_judge_is_read_on_the_server_and_a_design_review_checks_its_address_first() {
    let web = boot_with(&[], true, Vec::new()).await;
    web.ok(json!({"type": "debate_prepare", "prompt": "Tabs or spaces?", "a": MODELS[0].1, "b": MODELS[1].1, "judge": LEADER, "rounds": 3})).await;
    let state = web
        .wait("the verdict", |s| !s["debate"]["verdict"].is_null())
        .await;
    let v = &state["debate"]["verdict"];
    assert_eq!(v["winner"], "B", "{v}");
    assert_eq!(v["scores"].as_array().unwrap().len(), 3);
    assert_eq!(v["total_a"], 17);
    assert_eq!(v["total_b"], 22);
    assert!(
        v["reason"]
            .as_str()
            .unwrap()
            .contains("answered every point")
    );
    assert!(state["debate"]["setup"]["positions"]["a"].is_string());
    web.wait("finished", |s| s["debate"]["status"] == "finished")
        .await;
    // Design Review: a bad address is a plain 400 before anything runs or is priced.
    let (status, body) = web
        .post(json!({"type": "submit_code", "mode": "design", "feature": "not a page address"}))
        .await;
    assert_eq!(status, 400, "{body}");
    let (status, _) = web
        .post(json!({"type": "submit_code", "mode": "design", "feature": ""}))
        .await;
    assert_eq!(status, 400);
    // The cloud-metadata and link-local hosts are refused for the web too, not just for MCP.
    for bad in [
        "http://169.254.169.254/latest/meta-data",
        "https://metadata.google.internal/",
    ] {
        let (status, body) = web
            .post(json!({"type": "submit_code", "mode": "design", "feature": bad}))
            .await;
        assert_eq!(status, 400, "{bad}: {body}");
    }
    let (status, _) = web
        .post(json!({"type": "submit_code", "mode": "nonsense", "repo": "x"}))
        .await;
    assert_eq!(status, 400);
    assert_eq!(web.state().await["screen"], "debate");
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_folders_box_lists_paths_with_their_sizes() {
    let web = boot().await;
    std::fs::create_dir(web.cwd.path().join("src")).unwrap();
    std::fs::write(web.cwd.path().join("src/lib.rs"), "pub fn run() {}\n").unwrap();
    let asked = format!(
        "/api/repo/paths?path={}&typed=src/l",
        urlenc(&web.cwd.path().display().to_string())
    );
    let found = web.get(&asked).send().await.unwrap();
    let found = found.json::<Value>().await.unwrap();
    assert_eq!(found["rows"][0]["path"], "src/lib.rs", "{found}");
    assert_eq!(found["rows"][0]["size"], "16 B");
    // The next letter is answered from the list just read, not by reading again.
    std::fs::write(web.cwd.path().join("src/later.rs"), "").unwrap();
    let again = web.get(&asked).send().await.unwrap();
    let again = again.json::<Value>().await.unwrap();
    assert_eq!(again["rows"], found["rows"], "{again}");
    let outside = web
        .get("/api/repo/paths?path=/&typed=")
        .send()
        .await
        .unwrap();
    assert_eq!(outside.status(), 403);
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_scan_says_whether_the_folder_is_a_git_repository() {
    let web = boot().await;
    let repo = repo_in(web.cwd.path(), "plain");
    let scan: Value = web
        .get(&format!(
            "/api/repo/scan?path={}",
            urlenc(repo.to_str().unwrap())
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(scan["git"], false, "{scan}");
    web.stop().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn milestones_carry_the_words_the_page_shows() {
    let web = boot().await;
    let response = events_request(&web, None).send().await.unwrap();
    let reader = tokio::spawn(read_events(response, 10_000, |_, _| false));
    web.run_writers("bees").await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    web.stop().await;
    let events = reader.await.unwrap();
    let banners: Vec<&Value> = events
        .iter()
        .filter(|e| e.1 == "milestone")
        .map(|e| &e.2)
        .collect();
    assert!(!banners.is_empty(), "a milestone fires when writers land");
    assert!(banners.iter().any(|m| m["banner"] == "A writer finished"));
    assert!(
        banners
            .iter()
            .all(|m| m["ms"].as_u64().unwrap() > 0 && m["short"].is_string())
    );
}

// ---- ask me first ----

#[tokio::test(flavor = "multi_thread")]
async fn the_question_actions_refuse_what_is_not_waiting_or_not_a_listed_answer() {
    use squad::{
        ask::{AskOption, CUSTOM_CHARS, Question},
        engine::{AskEv, Ev},
    };
    let web = boot().await;
    let none = json!({"generation": 0, "seq": 0});
    let decide_for =
        |key: &Value, answers: Value| json!({"type": "decide", "key": key, "answers": answers});
    assert_eq!(web.post(decide_for(&none, json!([]))).await.0, 409);
    let cancel = json!({"type": "cancel_combine", "key": none});
    assert_eq!(web.post(cancel.clone()).await.0, 409);
    assert_eq!(
        web.post(json!({"type": "prepare_combine_asking"})).await.0,
        400
    );
    let odd = decide_for(&none, json!([{"pick": "maybe"}]));
    assert_eq!(web.post(odd).await.0, 400);
    assert!(web.state().await["ask"].is_null());

    let question = Question {
        question: "Who is it for?".into(),
        options: ["Kids", "Adults"]
            .map(|label| AskOption {
                label: label.into(),
                means: String::new(),
                votes: 1,
            })
            .into(),
        why_first: String::new(),
    };
    web.running
        .as_ref()
        .unwrap()
        .hub
        .apply(Ev::Ask(AskEv::Questions {
            questions: vec![question],
            cost: Default::default(),
        }));
    let state = web.state().await;
    assert_eq!(state["ask"]["status"], "waiting");
    let key = state["ask"]["key"].clone();
    let decide = |answers: Value| decide_for(&key, answers);
    // A tab still on an earlier round.
    assert_eq!(web.post(decide_for(&none, json!([]))).await.0, 409);
    assert_eq!(web.post(cancel).await.0, 409);
    for bad in [
        json!([{"pick": "leader"}, {"pick": "leader"}]),
        json!([{"pick": "option", "index": 2}]),
        json!([{"pick": "custom", "text": ""}]),
        json!([{"pick": "custom", "text": "x".repeat(CUSTOM_CHARS + 1)}]),
    ] {
        assert_eq!(web.post(decide(bad)).await.0, 400);
    }
    // Two tabs answer: only the first is taken.
    web.ok(decide(json!([{"pick": "option", "index": 1}])))
        .await;
    assert_eq!(web.post(decide(json!([]))).await.0, 409);
    let state = web.state().await;
    assert_eq!(state["ask"]["status"], "decided");
    assert_eq!(
        state["ask"]["answers"],
        json!([{"pick": "option", "index": 1}])
    );
    assert_eq!(web.chats(), 0);
    web.stop().await;
}
