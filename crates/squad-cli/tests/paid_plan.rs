//! Cost review is enforced before a loopback generation request or work allocation.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use std::{
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

// Explicit synthetic catalogue: enough context for the full projected source,
// rather than accepting the engine's cheaper partial-source alternative.
struct CatalogProxy {
    base: String,
    task: tokio::task::JoinHandle<()>,
    quote_log: std::sync::Arc<std::sync::Mutex<Option<std::path::PathBuf>>>,
    quote_seen_before_dispatch: std::sync::Arc<std::sync::Mutex<Vec<bool>>>,
    reject_tournament_judging: Arc<AtomicBool>,
    /// Reject this many tournament judging requests, then answer normally.
    reject_judging_budget: Arc<AtomicUsize>,
    reject_first_entrant: Arc<AtomicBool>,
    proxy_rejected_posts: Arc<AtomicUsize>,
    hold_first_entrant: Arc<AtomicBool>,
    held_entrant_posts: Arc<AtomicUsize>,
    add_unrelated_model: Arc<AtomicBool>,
    /// Catalog context windows that replace the roomy default, by model id.
    context_overrides: Arc<std::sync::Mutex<Vec<(String, u64)>>>,
    /// Answer member1's structured-output calls with OpenRouter's 404 routing refusal.
    routing_refusal_member1: Arc<AtomicBool>,
    routing_refusals: Arc<AtomicUsize>,
}
impl Drop for CatalogProxy {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn full_catalog(server: &offline::OfflineServer, free: bool) -> CatalogProxy {
    use axum::{
        Router,
        body::{Body, to_bytes},
        extract::Request,
        response::Response,
        routing::any,
    };
    let base = server.base_url.clone();
    let client = reqwest::Client::new();
    let quote_log = std::sync::Arc::new(std::sync::Mutex::new(None::<std::path::PathBuf>));
    let quote_seen_before_dispatch = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let reject_tournament_judging = Arc::new(AtomicBool::new(false));
    let proxy_rejected_posts = Arc::new(AtomicUsize::new(0));
    let reject = reject_tournament_judging.clone();
    let reject_budget = Arc::new(AtomicUsize::new(0));
    let budget = reject_budget.clone();
    let reject_first_entrant = Arc::new(AtomicBool::new(false));
    let reject_draft = reject_first_entrant.clone();
    let rejected = proxy_rejected_posts.clone();
    let hold_first_entrant = Arc::new(AtomicBool::new(false));
    let held_entrant_posts = Arc::new(AtomicUsize::new(0));
    let hold_entrant = hold_first_entrant.clone();
    let entrant_posts = held_entrant_posts.clone();
    let add_unrelated_model = Arc::new(AtomicBool::new(false));
    let add_model = add_unrelated_model.clone();
    let context_overrides = Arc::new(std::sync::Mutex::new(Vec::<(String, u64)>::new()));
    let overrides = context_overrides.clone();
    let routing_refusal_member1 = Arc::new(AtomicBool::new(false));
    let routing_refusals = Arc::new(AtomicUsize::new(0));
    let refuse_routing = routing_refusal_member1.clone();
    let refused_routing = routing_refusals.clone();
    let observed_log = quote_log.clone();
    let observations = quote_seen_before_dispatch.clone();
    let app = Router::new().fallback(any(move |request: Request| {
        let base = base.clone();
        let client = client.clone();
        let quote_log = observed_log.clone();
        let observations = observations.clone();
        let reject = reject.clone();
        let budget = budget.clone();
        let reject_draft = reject_draft.clone();
        let hold_entrant = hold_entrant.clone();
        let add_model = add_model.clone();
        let overrides = overrides.clone();
        let entrant_posts = entrant_posts.clone();
        let rejected = rejected.clone();
        let refuse_routing = refuse_routing.clone();
        let refused_routing = refused_routing.clone();
        async move {
            let (parts, body) = request.into_parts();
            let path = parts.uri.path_and_query().unwrap().as_str();
            let url = format!(
                "{}{}",
                base.trim_end_matches('/'),
                path.strip_prefix("/api/v1").unwrap_or(path)
            );
            let body = to_bytes(body, usize::MAX).await.unwrap();
            if path.ends_with("/chat/completions")
                && let Some(log) = quote_log.lock().unwrap().as_ref()
            {
                let printed = std::fs::read_to_string(log).unwrap_or_default();
                let quoted = printed
                    .lines()
                    .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                    .any(|record| {
                        record["type"] == "cost.quote"
                            && record["worstCaseUsd"].as_f64().is_some_and(|usd| usd > 0.0)
                    });
                observations.lock().unwrap().push(quoted);
            }

            let judging =
                String::from_utf8_lossy(&body).contains("Tournament prompt and anonymized answers");
            let judge_refusal = judging
                && (reject.load(Ordering::SeqCst)
                    || budget
                        .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
                        .is_ok());
            if path.ends_with("/chat/completions")
                && refuse_routing.load(Ordering::SeqCst)
                && serde_json::from_slice::<serde_json::Value>(&body).is_ok_and(|body| {
                    body["model"] == "fixture/member1" && !body["response_format"].is_null()
                })
            {
                refused_routing.fetch_add(1, Ordering::SeqCst);
                return Response::builder()
                    .status(404)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"error":{"message":"No endpoints found that can handle the requested parameters.","code":404}}"#,
                    ))
                    .unwrap();
            }
            let first_entrant = || {
                String::from_utf8_lossy(&body).contains("Tournament entry task: round 1.")
                    && serde_json::from_slice::<serde_json::Value>(&body)
                        .is_ok_and(|body| body["model"] == "fixture/member0")
            };
            if path.ends_with("/chat/completions")
                && hold_entrant.load(Ordering::SeqCst)
                && first_entrant()
            {
                entrant_posts.fetch_add(1, Ordering::SeqCst);
                return std::future::pending().await;
            }
            let entrant_refusal = reject_draft.load(Ordering::SeqCst) && first_entrant();
            if path.ends_with("/chat/completions") && (judge_refusal || entrant_refusal) {
                rejected.fetch_add(1, Ordering::SeqCst);
                return Response::builder()
                    .status(502)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"error":{"message":"test gateway failure"}}"#,
                    ))
                    .unwrap();
            }

            let response = client
                .request(parts.method, url)
                .headers(parts.headers)
                .body(body)
                .send()
                .await
                .unwrap();
            let status = response.status();
            let headers = response.headers().clone();
            let mut text = response.text().await.unwrap();
            if path.ends_with("/models") {
                let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
                for model in v["data"].as_array_mut().unwrap() {
                    model["context_length"] = serde_json::json!(1000000000);
                    for (id, window) in overrides.lock().unwrap().iter() {
                        if model["id"] == id.as_str() {
                            model["context_length"] = serde_json::json!(window);
                        }
                    }
                    if free {
                        for value in model["pricing"].as_object_mut().unwrap().values_mut() {
                            *value = serde_json::json!("0");
                        }
                    }
                }
                if add_model.load(Ordering::SeqCst) {
                    // A catalog refresh that adds a model this room never calls.
                    let mut extra = v["data"][0].clone();
                    extra["id"] = serde_json::json!("fixture/unrelated-added-later");
                    v["data"].as_array_mut().unwrap().push(extra);
                }
                text = v.to_string();
            }
            if path.ends_with("/key") {
                let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
                v["data"]["is_free_tier"] = serde_json::json!(false);
                v["data"]["limit_remaining"] = serde_json::json!(100.0);
                text = v.to_string();
            }
            if free {
                if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(data) = v["data"].as_object_mut() {
                        data.insert("total_cost".into(), serde_json::json!(0.0));
                    }
                    text = v.to_string();
                } else {
                    text = text
                        .lines()
                        .map(|line| {
                            if let Some(data) = line.strip_prefix("data: ")
                                && let Ok(mut v) = serde_json::from_str::<serde_json::Value>(data)
                            {
                                if let Some(usage) = v["usage"].as_object_mut() {
                                    usage.insert("cost".into(), serde_json::json!(0.0));
                                }
                                format!("data: {v}")
                            } else {
                                line.to_owned()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    text.push('\n');
                }
            }
            let mut response = Response::new(Body::from(text));
            *response.status_mut() = status;
            for name in ["content-type", "cache-control"] {
                if let Some(v) = headers.get(name) {
                    response.headers_mut().insert(name, v.clone());
                }
            }
            response
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    CatalogProxy {
        base,
        task,
        quote_log,
        quote_seen_before_dispatch,
        reject_tournament_judging,
        reject_judging_budget: reject_budget,
        reject_first_entrant,
        proxy_rejected_posts,
        hold_first_entrant,
        held_entrant_posts,
        add_unrelated_model,
        context_overrides,
        routing_refusal_member1,
        routing_refusals,
    }
}
fn command(root: &std::path::Path, server: &offline::OfflineServer) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"));
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root)
        .env("TERM", "dumb")
        .env("NO_COLOR", "1")
        .env("OPENROUTER_API_KEY", "fixture-key")
        .env("OPENROUTER_BASE_URL", &server.base_url)
        .env("SQUAD_CATALOG", "off")
        .env("SQUAD_PING", "off")
        .env("SQUAD_ROUNDS", "1")
        .env("SQUAD_PRD_HUMAN_REVIEW", "0")
        .env("SQUAD_DAILY_MAX_USD", "200")
        .env("SQUAD_DEBATE_CONFIRM_USD", "0")
        .env("SQUAD_JUDGE_MODEL", "fixture/judge")
        .current_dir(root)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"));
    for n in 0..6 {
        cmd.env(
            format!("SQUAD_MODEL_MEMBER{n}"),
            format!("fixture/member{n}"),
        );
    }
    cmd
}
fn work_count(root: &std::path::Path) -> i64 {
    let paths = std::fs::read_dir(root.join("data/sessions"))
        .unwrap()
        .map(|e| e.unwrap().path().join("squad.db"))
        .filter(|p| p.is_file())
        .collect::<Vec<_>>();
    paths
        .iter()
        .map(|p| {
            rusqlite::Connection::open(p)
                .unwrap()
                .query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))
                .unwrap()
        })
        .sum()
}
#[tokio::test]
async fn paid_plan_without_terminal_requires_explicit_consent_and_forms_no_work() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let result = command(root.path(), &server)
        .args(["run", "plan", "Build a durable queue service", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(8),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        text.contains("--max-usd") && text.contains("--yes"),
        "{text}"
    );
    assert_eq!(
        work_count(root.path()),
        0,
        "a refused quote must not allocate work"
    );
    assert!(
        server.chat_bodies().is_empty(),
        "a refused quote must not form a provider request"
    );
}

#[tokio::test]
async fn paid_plan_below_threshold_still_requires_both_flags() {
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    for flags in [vec![], vec!["--yes"], vec!["--max-usd", "50000"]] {
        let root = tempfile::tempdir().unwrap();
        let result = command(root.path(), &server)
            .env("SQUAD_DEBATE_CONFIRM_USD", "50000")
            .args(["run", "plan", "Design a durable queue", "--json"])
            .args(flags)
            .output()
            .await
            .unwrap();
        assert_eq!(result.status.code(), Some(8), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stdout).contains("stage worst case $"));
        assert!(server.chat_bodies().is_empty());
        assert_eq!(work_count(root.path()), 0);
    }
}

/// Run a plan whose first tournament judging request is refused by the gateway.
async fn plan_with_refused_judge(free: bool) -> (std::process::Output, usize) {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, free).await;
    proxy.reject_judging_budget.store(1, Ordering::SeqCst);
    let mut cmd = command(root.path(), &server);
    cmd.env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args(["run", "plan", "--json", "Design a durable queue"]);
    if !free {
        cmd.args(["--yes", "--max-usd", "50000"]);
    }
    let out = cmd.output().await.unwrap();
    (out, proxy.proxy_rejected_posts.load(Ordering::SeqCst))
}
#[tokio::test]
async fn free_judge_gateway_failure_never_demands_cost_approval() {
    let (out, rejected) = plan_with_refused_judge(true).await;
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(rejected, 1, "the judging request must have been refused");
    assert!(!text.contains("COST_EXCEEDED_APPROVAL"), "{text}");
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("plan.saved"), "{text}");
}
#[tokio::test]
async fn priced_judge_gateway_failure_still_stops_with_unknown_charge() {
    let (out, rejected) = plan_with_refused_judge(false).await;
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(rejected, 1);
    assert_eq!(out.status.code(), Some(8), "{text}");
    assert!(text.contains("Possible charge up to $"), "{text}");
}
#[tokio::test]
async fn unknown_tournament_resume_stops_under_every_consent_mode() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    proxy
        .reject_tournament_judging
        .store(true, Ordering::SeqCst);
    let run = |args: &[&str]| {
        let mut cmd = command(root.path(), &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args(["run", "plan", "--json"])
            .args(args);
        cmd
    };
    let original = ["Design a durable queue", "--yes", "--max-usd", "50000"];
    let failed = run(&original).output().await.unwrap();
    assert_eq!(failed.status.code(), Some(8), "{failed:?}");
    let posted = proxy.proxy_rejected_posts.load(Ordering::SeqCst);
    assert!(posted > 0, "a judging request must reach the gateway");
    let count = server.chat_bodies().len();
    assert!(count > 0, "the original field must have run");
    let path = saved_plan_path(root.path());
    let cursor = std::fs::read(&path).unwrap();

    fn assert_stopped(output: std::process::Output, path: &std::path::Path, cursor: &[u8]) {
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(8), "{text}");
        for expected in [
            "outcome unknown",
            "Possible charge up to $",
            "squad run plan --start-over",
            "squad -r send '@all $tournament",
        ] {
            assert!(text.contains(expected), "{text}");
        }
        assert_eq!(std::fs::read(path).unwrap(), cursor);
    }

    for flags in [
        original.as_slice(),
        &[],
        &["--yes"],
        &["--max-usd", "50000"],
        &["--yes", "--max-usd", "0"],
        &["--yes-paid", "--max-usd", "50000"],
        &["--yes", "--max-usd", "50001"],
    ] {
        assert_stopped(run(flags).output().await.unwrap(), &path, &cursor);
        assert_eq!(server.chat_bodies().len(), count);
        assert_eq!(proxy.proxy_rejected_posts.load(Ordering::SeqCst), posted);
    }

    // Older cursors could allocate a fresh ID before approval. That
    // provisional entry must never hide the uncertain predecessor.
    let mut old_cursor: serde_json::Value = serde_json::from_slice(&cursor).unwrap();
    old_cursor["steps"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "stage": 0, "id": squad_protocol::EventId::new(), "authorized": null,
        }));
    let old_cursor = serde_json::to_vec(&old_cursor).unwrap();
    std::fs::write(&path, &old_cursor).unwrap();
    assert_stopped(run(&original).output().await.unwrap(), &path, &old_cursor);
    assert_eq!(server.chat_bodies().len(), count);
    assert_eq!(proxy.proxy_rejected_posts.load(Ordering::SeqCst), posted);
    std::fs::write(&path, &cursor).unwrap();

    #[cfg(unix)]
    {
        // Interrupt before state inspection and again when the stdout pipe
        // blocks delivery of the refusal. Neither boundary can arm a retry.
        let configured = run(&original);
        let script = r#"
import os, signal, subprocess, sys, time
command = sys.argv[2:]
if sys.argv[1] == 'startup':
    p = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    p.send_signal(signal.SIGKILL)
    assert p.wait(timeout=10) == -signal.SIGKILL
else:
    reader, writer = os.pipe()
    os.set_blocking(writer, False)
    try:
        while True:
            os.write(writer, b'x' * 4096)
    except BlockingIOError:
        pass
    os.set_blocking(writer, True)
    p = subprocess.Popen(command, stdout=writer, stderr=subprocess.DEVNULL)
    os.close(writer)
    try:
        time.sleep(1)
        assert p.poll() is None
        p.send_signal(signal.SIGKILL)
        assert p.wait(timeout=10) == -signal.SIGKILL
    finally:
        os.close(reader)
        if p.poll() is None:
            p.kill()
            p.wait()
"#;
        for milestone in ["startup", "report"] {
            let killed = tokio::process::Command::new("python3")
                .env_clear()
                .envs(
                    configured
                        .as_std()
                        .get_envs()
                        .filter_map(|(key, value)| value.map(|v| (key, v))),
                )
                .current_dir(root.path())
                .args(["-c", script, milestone, env!("CARGO_BIN_EXE_squad")])
                .args(configured.as_std().get_args())
                .output()
                .await
                .unwrap();
            assert!(killed.status.success(), "{killed:?}");
            assert_stopped(run(&original).output().await.unwrap(), &path, &cursor);
            assert_eq!(server.chat_bodies().len(), count);
            assert_eq!(proxy.proxy_rejected_posts.load(Ordering::SeqCst), posted);
        }
    }
}

#[tokio::test]
async fn completed_tournament_discloses_unsettled_entrant_in_the_same_invocation() {
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let run = |root: &std::path::Path, cap: &str, json: bool| {
        let mut cmd = command(root, &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args([
                "run",
                "plan",
                "Design a durable queue",
                "--yes",
                "--max-usd",
                cap,
            ]);
        if json {
            cmd.arg("--json");
        }
        cmd
    };

    let probe = tempfile::tempdir().unwrap();
    let seed = run(probe.path(), "0", true).output().await.unwrap();
    assert_eq!(seed.status.code(), Some(6), "{seed:?}");
    let quote = serde_json::Deserializer::from_slice(&seed.stdout)
        .into_iter::<serde_json::Value>()
        .map(Result::unwrap)
        .find(|record| record["type"] == "cost.quote")
        .unwrap();
    let cap = (quote["worstCaseUsd"].as_f64().unwrap() + 0.10).to_string();
    proxy.reject_first_entrant.store(true, Ordering::SeqCst);

    for json in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let before = proxy.proxy_rejected_posts.load(Ordering::SeqCst);
        let output = run(root.path(), &cap, json).output().await.unwrap();
        assert_eq!(output.status.code(), Some(6), "{output:?}");
        assert!(proxy.proxy_rejected_posts.load(Ordering::SeqCst) > before);
        if json {
            let records = serde_json::Deserializer::from_slice(&output.stdout)
                .into_iter::<serde_json::Value>()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            let notice = records
                .iter()
                .position(|record| record["type"] == "plan.possible_charge")
                .unwrap();
            let attack = records
                .iter()
                .position(|record| record["type"] == "plan.stage" && record["stage"] == "attack")
                .unwrap();
            assert!(notice < attack);
            assert_eq!(records[notice]["stage"], "tournament");
            assert!(
                records[notice]["possibleChargeUsd"]
                    .as_f64()
                    .is_some_and(|amount| amount > 0.0)
            );
        } else {
            let text = String::from_utf8_lossy(&output.stderr);
            assert!(
                text.contains("Possible charge up to $")
                    && text.contains("The completed Tournament stage was retained."),
                "{text}"
            );
        }
        let db =
            rusqlite::Connection::open(saved_plan_path(root.path()).with_file_name("squad.db"))
                .unwrap();
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM events WHERE kind='tournament.champion'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM contests WHERE kind='blow_it_up'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
    }
}

#[tokio::test]
async fn zero_ceiling_refuses_paid_send_and_whole_chain_without_requests() {
    for args in [
        vec![
            "send",
            "@member0 Quote and price this reply",
            "--max-usd",
            "0",
            "--json",
        ],
        vec![
            "send",
            "@all $tournament Design a queue",
            "--max-usd",
            "0",
            "--json",
        ],
        vec!["run", "plan", "Design a queue", "--max-usd", "0", "--json"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let expected = if args[0] == "send" { 8 } else { 6 };
        let result = command(root.path(), &server)
            .env("SQUAD_PING", "on")
            .args(args)
            .output()
            .await
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(result.stderr.is_empty());
        assert!(
            server.chat_bodies().is_empty(),
            "ceiling refusal formed a provider request"
        );
        assert_eq!(work_count(root.path()), 0);
    }
}
#[tokio::test]
async fn positive_ceiling_admits_native_paid_tournament() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let result = command(root.path(), &server)
        .args([
            "send",
            "@all $tournament Design a durable queue",
            "--max-usd",
            "200",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(result.stderr.is_empty());
    assert!(!server.chat_bodies().is_empty());
    assert!(String::from_utf8_lossy(&result.stdout).contains("cost.quote"));
}
fn saved_plan_path(root: &std::path::Path) -> std::path::PathBuf {
    std::fs::read_dir(root.join("data/sessions"))
        .unwrap()
        .map(|entry| entry.unwrap().path().join("cli-plan.json"))
        .find(|path| path.is_file())
        .expect("saved plan cursor")
}

#[tokio::test]
async fn unreadable_plan_journal_exits_with_storage_failure_without_dispatch() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let probe = command(root.path(), &server)
        .args(["run", "plan", "Design a durable queue", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(probe.status.code(), Some(8), "{probe:?}");
    let path = saved_plan_path(root.path());
    let original = std::fs::read(&path).unwrap();
    let mut invalid: serde_json::Value = serde_json::from_slice(&original).unwrap();
    invalid["steps"][0]["stage"] = serde_json::json!(99);
    let run = || {
        let mut cmd = command(root.path(), &server);
        cmd.args(["run", "plan", "--yes", "--max-usd", "50000", "--json"]);
        cmd
    };

    for bytes in [
        b"{ invalid JSON".to_vec(),
        serde_json::to_vec(&invalid).unwrap(),
    ] {
        std::fs::write(&path, &bytes).unwrap();
        let failed = run().output().await.unwrap();
        assert_eq!(failed.status.code(), Some(4), "{failed:?}");
        assert!(String::from_utf8_lossy(&failed.stdout).contains("DATA_DIR_NOT_WRITABLE"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(server.chat_bodies().is_empty());
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let failed = run().output().await.unwrap();
    assert_eq!(failed.status.code(), Some(4), "{failed:?}");
    assert!(String::from_utf8_lossy(&failed.stdout).contains("DATA_DIR_NOT_WRITABLE"));
    assert!(path.is_dir());
    assert!(server.chat_bodies().is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn tournament_crash_resumes_only_unsent_entrants_under_the_original_reservation() {
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let run = |root: &std::path::Path, options: &[&str]| {
        let mut cmd = command(root, &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args(["run", "plan", "--json"])
            .args(options);
        cmd
    };
    let records = |bytes: &[u8]| {
        serde_json::Deserializer::from_slice(bytes)
            .into_iter::<serde_json::Value>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
    };
    let probe = tempfile::tempdir().unwrap();
    let quote = run(probe.path(), &["Design a durable queue"])
        .output()
        .await
        .unwrap();
    assert_eq!(quote.status.code(), Some(8), "{quote:?}");
    let upper = records(&quote.stdout)
        .into_iter()
        .find(|value| value["type"] == "cost.quote")
        .unwrap()["worstCaseUsd"]
        .as_f64()
        .unwrap();
    let cap = (upper + 0.05).to_string();

    // The cap permits precisely the Tournament. Record its unbroken request
    // inventory against the same loopback catalog and prompts.
    let baseline = tempfile::tempdir().unwrap();
    let complete = run(
        baseline.path(),
        &["Design a durable queue", "--yes", "--max-usd", &cap],
    )
    .output()
    .await
    .unwrap();
    // Settled stages release their ceilings, so the chain may run past the Tournament.
    assert!(
        matches!(complete.status.code(), Some(0 | 6)),
        "{complete:?}"
    );
    let original_count = server.chat_bodies().len();
    assert!(original_count > 6);
    let first_entrant_posts = |since: usize| {
        server
            .chat_bodies()
            .iter()
            .skip(since)
            .filter(|body| {
                body["model"] == "fixture/member0"
                    && body["messages"]
                        .to_string()
                        .contains("Tournament entry task: round 1.")
            })
            .count()
    };
    assert_eq!(first_entrant_posts(0), 1);

    for unknown in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let before = server.chat_bodies().len();
        let opened = run(root.path(), &[]).output().await.unwrap();
        assert_eq!(opened.status.code(), Some(2), "{opened:?}");
        let database = std::fs::read_dir(root.path().join("data/sessions"))
            .unwrap()
            .map(|entry| entry.unwrap().path().join("squad.db"))
            .find(|path| path.is_file())
            .expect("new plan room database");
        let path = database.with_file_name("cli-plan.json");
        assert!(!path.exists());
        let db = rusqlite::Connection::open(database).unwrap();
        db.busy_timeout(std::time::Duration::from_secs(1)).unwrap();
        // Fence fixture scheduling without touching approval, billing or
        // attempt state. The first entrant is the only runnable draft.
        db.execute_batch(
            "CREATE TABLE test_plan_allocations(reservation_id TEXT);
             CREATE TRIGGER test_track_plan_allocation AFTER INSERT ON reservations
             WHEN NEW.reservation_id LIKE 'plan:%'
             BEGIN INSERT INTO test_plan_allocations VALUES (NEW.reservation_id); END;
             CREATE TRIGGER test_hold_sibling_drafts AFTER INSERT ON work
             WHEN NEW.kind='reply' AND NEW.round=1 AND NEW.target<>'member0'
             BEGIN UPDATE work SET runnable=0 WHERE work_id=NEW.work_id; END;",
        )
        .unwrap();
        proxy.hold_first_entrant.store(unknown, Ordering::SeqCst);
        let approvals = ["--yes", "--max-usd", cap.as_str()];
        let stdout = root.path().join("crash-child.jsonl");
        let stderr = root.path().join("crash-child.stderr");
        let mut child = run(
            root.path(),
            &["Design a durable queue", "--yes", "--max-usd", &cap],
        )
        .stdout(std::fs::File::create(&stdout).unwrap())
        .stderr(std::fs::File::create(&stderr).unwrap())
        .spawn()
        .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                assert!(child.try_wait().unwrap().is_none(), "the stage exited before the crash: {} {}",
                    std::fs::read_to_string(&stdout).unwrap(), std::fs::read_to_string(&stderr).unwrap());

                let ready = if unknown {
                    proxy.held_entrant_posts.load(Ordering::SeqCst) == 1
                } else {
                    db.query_row(
                        "SELECT EXISTS(SELECT 1 FROM work w JOIN attempts a ON a.work_id=w.work_id
                         WHERE w.target='member0' AND w.round=1 AND w.status='completed'
                           AND a.outcome='completed' AND a.unresolved=0 AND a.reported_cost_micros IS NOT NULL)",
                        [], |row| row.get::<_, bool>(0),
                    ).unwrap()
                };
                if ready {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        }).await.expect("first POST reached the requested crash point");
        child.kill().await.unwrap();
        assert!(!child.wait().await.unwrap().success());
        let posts_at_crash = server.chat_bodies().len();
        assert_eq!(posts_at_crash - before, usize::from(!unknown));
        assert_eq!(db.query_row(
            "SELECT COUNT(*) FROM work WHERE kind='reply' AND round=1 AND status='queued' AND runnable=0",
            [], |row| row.get::<_, i64>(0),
        ).unwrap(), 5);
        let reservation: (String, i64) = db.query_row(
            "SELECT reservation_id,amount_micros FROM reservations WHERE reservation_id LIKE 'plan:%'",
            [], |row| Ok((row.get(0)?,row.get(1)?)),
        ).unwrap();
        assert!(reservation.1 > 0);
        let original_journal = std::fs::read(&path).unwrap();
        let approved_ceiling = || {
            db.query_row(
                "SELECT json_extract(plan_json,'$.base.settings.remainingBudgetCapMicros')
             FROM contests WHERE kind='tournament'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
        };
        let ceiling_at_crash = approved_ceiling();
        db.execute_batch(
            "DROP TRIGGER test_hold_sibling_drafts;
             CREATE TABLE test_resumed_pool(reservation_id TEXT, amount_micros INTEGER);
             CREATE TRIGGER test_snapshot_original_pool BEFORE UPDATE OF status ON work
             WHEN OLD.status='queued' AND NEW.status='running' AND NEW.round=1
                  AND NOT EXISTS(SELECT 1 FROM test_resumed_pool)
             BEGIN
                 INSERT INTO test_resumed_pool SELECT reservation_id,amount_micros
                 FROM reservations WHERE reservation_id LIKE 'plan:%';
             END;
             UPDATE work SET runnable=1 WHERE kind='reply' AND round=1 AND status='queued';",
        )
        .unwrap();

        if unknown {
            let refused = run(root.path(), &approvals).output().await.unwrap();
            assert_eq!(refused.status.code(), Some(8), "{refused:?}");
            let text = String::from_utf8_lossy(&refused.stdout);
            assert!(
                text.contains("outcome unknown") && text.contains("Possible charge up to $"),
                "{text}"
            );
            assert_eq!(server.chat_bodies().len(), posts_at_crash);
            assert_eq!(proxy.held_entrant_posts.load(Ordering::SeqCst), 1);
            assert_eq!(std::fs::read(path).unwrap(), original_journal);
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM test_resumed_pool", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                0
            );
        } else {
            let too_low = (upper / 2.0).to_string();
            for (flags, code) in [
                ([].as_slice(), 8),
                (["--yes"].as_slice(), 8),
                (["--max-usd", &cap].as_slice(), 8),
                (["--yes", "--max-usd", &too_low].as_slice(), 6),
            ] {
                let refused = run(root.path(), flags).output().await.unwrap();
                assert_eq!(refused.status.code(), Some(code), "{flags:?}: {refused:?}");
                assert_eq!(server.chat_bodies().len(), posts_at_crash);
                assert_eq!(std::fs::read(&path).unwrap(), original_journal);
                assert_eq!(
                    db.query_row("SELECT COUNT(*) FROM test_resumed_pool", [], |row| row
                        .get::<_, i64>(0))
                        .unwrap(),
                    0
                );
            }
            let resumed = tokio::time::timeout(
                std::time::Duration::from_secs(90),
                run(root.path(), &approvals).output(),
            )
            .await
            .expect("the reopened Tournament must advance")
            .unwrap();
            assert!(matches!(resumed.status.code(), Some(0 | 6)), "{resumed:?}");
            assert!(
                records(&resumed.stdout)
                    .iter()
                    .any(|value| { value["type"] == "plan.stage" && value["stage"] == "attack" }),
                "{resumed:?}"
            );
            assert_eq!(server.chat_bodies().len() - before, original_count);
            assert_eq!(first_entrant_posts(before), 1);
            assert_eq!(
                db.query_row(
                    "SELECT reservation_id,amount_micros FROM test_resumed_pool",
                    [],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
                )
                .unwrap(),
                reservation
            );
        }
        assert_eq!(approved_ceiling(), ceiling_at_crash);
        assert_eq!(
            // Later stages allocate their own plan reservations now that the
            // settled Tournament no longer stops the chain; it allocates only once.
            db.query_row(
                "SELECT COUNT(*) FROM test_plan_allocations WHERE reservation_id=?",
                [&reservation.0],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
    }
}

#[tokio::test]
async fn tournament_cap_between_rolling_reserve_and_full_ceiling_leaves_no_approval() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let run = |cap: &str| {
        let mut cmd = command(root.path(), &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args([
                "run",
                "plan",
                "Design a durable queue",
                "--json",
                "--yes",
                "--max-usd",
                cap,
            ]);
        cmd
    };
    let seed = run("0").output().await.unwrap();
    assert_eq!(seed.status.code(), Some(6), "{seed:?}");
    let path = saved_plan_path(root.path());
    let db = rusqlite::Connection::open(path.with_file_name("squad.db")).unwrap();
    let raw: String = db.query_row(
        "SELECT payload FROM events WHERE kind='tournament.preflight' ORDER BY seq DESC LIMIT 1",
        [], |row| row.get(0),
    ).unwrap();
    let quote: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let quote = quote.get("base").unwrap_or(&quote);
    let reserved = quote["estimate"]["reservedUsd"].as_f64().unwrap();
    let ceiling = quote["settings"]["worstCaseUsd"].as_f64().unwrap();
    let cap = (reserved + ceiling) / 2.0;
    assert!(reserved < cap && cap < ceiling, "{quote}");

    // A cap is retained and can only be lowered on an ordinary resume.
    // Use the probe solely to measure, then test a fresh job at the midpoint.
    let tested = tempfile::tempdir().unwrap();
    let outcome = command(tested.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--json",
            "--yes",
            "--max-usd",
            &cap.to_string(),
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(outcome.status.code(), Some(6), "{outcome:?}");
    let db = rusqlite::Connection::open(saved_plan_path(tested.path()).with_file_name("squad.db"))
        .unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM admission_approvals", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(work_count(tested.path()), 0);
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test]
async fn completed_plan_resumes_without_repeating_any_provider_request() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(result.stderr.is_empty());
    let count = server.chat_bodies().len();
    assert!(count > 6);
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args(["run", "plan", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("plan.saved"));
    assert_eq!(
        server.chat_bodies().len(),
        count,
        "completed chain reran a stage"
    );
    // A later catalog refresh adds a model this room never calls. A finished
    // plan still reports itself complete (exit 0), not CONFIG_INVALID (exit 3).
    proxy.add_unrelated_model.store(true, Ordering::SeqCst);
    let refreshed = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args(["run", "plan", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        refreshed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&refreshed.stdout)
    );
    assert!(String::from_utf8_lossy(&refreshed.stdout).contains("plan.saved"));
    assert_eq!(server.chat_bodies().len(), count);
    proxy.add_unrelated_model.store(false, Ordering::SeqCst);
    let path = saved_plan_path(root.path());
    let original = std::fs::read(&path).unwrap();
    let job: serde_json::Value = serde_json::from_slice(&original).unwrap();
    let resume = |flags: &[&str]| {
        let mut cmd = command(root.path(), &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args(["run", "plan"])
            .args(flags);
        cmd
    };

    let database = path.with_file_name("squad.db");
    let checkpoint = root.path().join("completed.sqlite");
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute("VACUUM INTO ?1", [checkpoint.to_str().unwrap()])
        .unwrap();
    let restore = || {
        // Each case changes the cursor and can leave a live, unapproved
        // preflight. Restore both parts of the completed session.
        rusqlite::Connection::open(&database)
            .unwrap()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
            .unwrap();
        std::fs::copy(&checkpoint, &database).unwrap();
    };

    // Each resumed stage is independently gated. Retaining a cap in the
    // journal cannot supply a missing --max-usd flag.
    for (stage, title) in ["Blow it up", "Patch", "Negative Nancy", "PRD"]
        .into_iter()
        .enumerate()
    {
        let mut cursor = job.clone();
        cursor["steps"].as_array_mut().unwrap().truncate(stage + 1);
        for flags in [
            ["--json", "--max-usd", "50000"].as_slice(),
            ["--json", "--yes"].as_slice(),
        ] {
            restore();
            std::fs::write(&path, serde_json::to_vec(&cursor).unwrap()).unwrap();
            let refused = resume(flags).output().await.unwrap();
            assert_eq!(refused.status.code(), Some(8), "{title}: {refused:?}");
            let text = String::from_utf8_lossy(&refused.stdout);
            assert!(
                text.contains(&format!("Planning stopped during {title}")),
                "{text}"
            );
            assert_eq!(
                server.chat_bodies().len(),
                count,
                "{title} sent a new request"
            );
        }
    }
    restore();
    std::fs::write(&path, &original).unwrap();

    let db = rusqlite::Connection::open(path.with_file_name("squad.db")).unwrap();
    assert_eq!(
        db.execute(
            "INSERT INTO admission_starts(start_id,run_id,job_id,scope,fingerprint,amount_micros,
                    day,state,prepared_at,sent_at,generation_work_id,generation_attempt)
         SELECT 'test-unknown','test-run','test-job','test-scope','test-fp',123456,
                '2026-12-05','unknown','2026-12-05T00:00:00Z','2026-12-05T00:00:00Z',work_id,42
         FROM work WHERE contest_id IN (SELECT contest_id FROM contests WHERE kind='tournament')
         LIMIT 1",
            [],
        )
        .unwrap(),
        1
    );
    let resumed = resume(&["--json"]).output().await.unwrap();
    assert_eq!(resumed.status.code(), Some(0), "{resumed:?}");
    let notices = serde_json::Deserializer::from_slice(&resumed.stdout)
        .into_iter::<serde_json::Value>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(
        notices
            .iter()
            .any(|record| record["type"] == "plan.possible_charge"
                && record["stage"] == "tournament"
                && record["possibleChargeUsd"] == 0.123456)
    );
    let human = resume(&[]).output().await.unwrap();
    assert_eq!(human.status.code(), Some(0), "{human:?}");
    assert!(String::from_utf8_lossy(&human.stderr).contains("Possible charge up to $0.123456"));
    assert_eq!(server.chat_bodies().len(), count);
    db.execute(
        "DELETE FROM admission_starts WHERE start_id='test-unknown'",
        [],
    )
    .unwrap();

    // Restore the first four committed stages and put a pending Question
    // receipt at the PRD cursor, as on a resume at the review boundary.
    use squad_protocol::{
        AdmissionPriceClass, AdmissionQuoteView, EventId, QuestionPreflight, QuestionReviewReason,
    };
    let run_id = EventId::new();
    let expires_at = chrono::Utc::now() + chrono::Duration::minutes(5);
    let review = QuestionPreflight {
        run_id,
        receipt_id: "test-prd-review".into(),
        quote: AdmissionQuoteView {
            fingerprint: "test-prd-ceiling".into(),
            upper_bound_micros: 60_000_000_000,
            price_class: AdmissionPriceClass::Paid,
        },
        work_ids: vec![],
        expires_at,
        reason: QuestionReviewReason::AboveThreshold,
    };
    let mut cursor = job;
    cursor["steps"][4] = serde_json::json!({"stage":4,"id":run_id,"authorized":null});
    std::fs::write(&path, serde_json::to_vec(&cursor).unwrap()).unwrap();
    db.execute(
        "INSERT INTO admission_runs(run_id,ceiling_micros) VALUES (?1,60000000000)",
        [run_id.to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO admission_approvals(approval_id,run_id,job_id,fingerprint,quote_micros,price_class)
         VALUES ('test-prd-review',?1,?1,'test-prd-ceiling',60000000000,'paid')",
        [run_id.to_string()],
    ).unwrap();
    db.execute(
        "INSERT INTO room_questions(run_id,request_json,participants_json,estimated_usd,worst_case_usd,status,expires_at)
         VALUES (?1,?2,'[]',1,60000,'pending_confirmation',?3)",
        rusqlite::params![run_id.to_string(),serde_json::json!({"budgetRunId":run_id,"review":review}).to_string(),expires_at.to_rfc3339()],
    ).unwrap();
    let refused = resume(&["--json", "--yes", "--max-usd", "50000"])
        .output()
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&refused.stdout);
    assert_eq!(refused.status.code(), Some(6), "{text}");
    assert!(
        text.contains("question.preflight") && text.contains("Planning stopped during PRD"),
        "{text}"
    );
    assert_eq!(server.chat_bodies().len(), count);

    assert_eq!(
        db.query_row(
            "SELECT accepted+consumed FROM admission_approvals WHERE approval_id='test-prd-review'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap(),
        0
    );

    // An unreadable event feed is a storage failure, even with every retry flag.
    db.execute(
        "UPDATE events SET sender='invalid actor' WHERE seq=(SELECT MIN(seq) FROM events)",
        [],
    )
    .unwrap();
    let before = std::fs::read(&path).unwrap();
    let unreadable = resume(&["--json", "--yes", "--max-usd", "50000"])
        .output()
        .await
        .unwrap();
    assert_eq!(unreadable.status.code(), Some(4), "{unreadable:?}");
    assert_eq!(server.chat_bodies().len(), count);
    assert_eq!(std::fs::read(path).unwrap(), before);
}

#[cfg(unix)]
#[tokio::test]
async fn interrupted_plan_resumes_next_stage_and_retains_ceiling() {
    assert_interrupted_plan_resumes(false).await;
}

#[cfg(unix)]
#[tokio::test]
async fn interrupted_plan_resumes_after_a_completed_tournament_with_an_unsettled_entrant() {
    assert_interrupted_plan_resumes(true).await;
}

#[cfg(unix)]
async fn assert_interrupted_plan_resumes(unsettled_entrant: bool) {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    proxy
        .reject_first_entrant
        .store(unsettled_entrant, Ordering::SeqCst);
    pause_before_attack(root.path(), &server, &proxy, true).await;
    let rejected = proxy.proxy_rejected_posts.load(Ordering::SeqCst);
    assert_eq!(rejected, usize::from(unsettled_entrant));
    let journal = std::fs::read_dir(root.path().join("data/sessions"))
        .unwrap()
        .map(|entry| entry.unwrap().path().join("cli-plan.json"))
        .find(|path| path.is_file())
        .expect("plan journal after SIGINT");
    let before: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&journal).unwrap()).unwrap();
    let tournament = before["steps"][0]["id"].clone();
    let count_tournament = || {
        server
            .chat_bodies()
            .iter()
            .filter(|v| {
                v.to_string()
                    .contains("Tournament prompt and anonymized answers")
                    || v.to_string().contains("Tournament entry task: round ")
            })
            .count()
    };
    let before_calls = count_tournament();
    let attack_calls = || {
        let posted = server.chat_bodies();
        [
            "Attack the supplied target",
            "Challenge every supplied anonymous vector",
            "Write a blind evidence-based ruling",
        ]
        .map(|prompt| {
            posted
                .iter()
                .filter(|body| body.to_string().contains(prompt))
                .count()
        })
    };
    assert_eq!(
        attack_calls(),
        [0, 0, 0],
        "Attack was held when SIGINT arrived"
    );
    assert!(before_calls > 0, "fixture must observe tournament entries");
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args(["run", "plan", "--yes", "--max-usd", "50000", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(result.stderr.is_empty());
    assert_eq!(proxy.proxy_rejected_posts.load(Ordering::SeqCst), rejected);
    let after: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&journal).unwrap()).unwrap();
    assert_eq!(after["steps"][0]["id"], tournament);
    assert_eq!(after["max_usd"], 50000.0);
    assert_eq!(
        count_tournament(),
        before_calls,
        "completed tournament was dispatched again"
    );
    assert_eq!(
        attack_calls(),
        [6, 6, 1],
        "one Attack with six attacks, six challenges, and one ruling"
    );
    let records = serde_json::Deserializer::from_slice(&result.stdout)
        .into_iter::<serde_json::Value>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let attack = records
        .iter()
        .position(|record| {
            record["type"] == "plan.stage"
                && record["stage"] == "attack"
                && record["resuming"] == true
        })
        .expect("resumed Attack");
    assert_eq!(
        records[..attack]
            .iter()
            .any(|record| record["type"] == "plan.possible_charge"
                && record["stage"] == "tournament"
                && record["possibleChargeUsd"]
                    .as_f64()
                    .is_some_and(|amount| amount > 0.0)),
        unsettled_entrant
    );
    assert!(records.iter().any(|record| record["type"] == "plan.saved"));
}

#[tokio::test]
async fn all_free_chain_with_zero_ceiling_needs_no_paid_approval() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, true).await;
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--max-usd",
            "0",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(result.stderr.is_empty());
    assert!(!server.chat_bodies().is_empty());
    assert!(String::from_utf8_lossy(&result.stdout).contains("plan.saved"));
}

#[cfg(unix)]
async fn pause_before_attack(
    root: &std::path::Path,
    server: &offline::OfflineServer,
    proxy: &CatalogProxy,
    interrupt: bool,
) -> f64 {
    let configured = command(root, server);
    let mut cmd = tokio::process::Command::new("python3");
    cmd.env_clear()
        .current_dir(root)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    for (key, value) in configured.as_std().get_envs() {
        if let Some(value) = value {
            cmd.env(key, value);
        }
    }
    cmd.env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000");
    let script = r#"
import os,pty,selectors,signal,subprocess,sys,time,json
master,slave=pty.openpty()
p=subprocess.Popen([sys.argv[1],'--env-file','/dev/null','--data-dir',sys.argv[2],'run','plan','Design a durable queue','--max-usd','50000'],stdin=slave,stderr=slave,stdout=subprocess.PIPE,env=dict(os.environ),start_new_session=True)
os.close(slave)
selector=selectors.DefaultSelector();selector.register(master,selectors.EVENT_READ)
def review():
    out=bytearray();deadline=time.monotonic()+60
    while b'[y/N] ' not in out:
        assert time.monotonic()<deadline, ('missing review',out)
        assert p.poll() is None, ('exited before review',out)
        if selector.select(.1):out.extend(os.read(master,65536))
    return out.decode()
try:
    first=review()
    assert 'Stage worst case: $' in first and '(Tournament)' in first, first
    os.write(master,b'y\n')
    second=review()
    assert 'Stage worst case: $' in second and '(Blow it up)' in second, second
    if sys.argv[3]=='interrupt':
        p.send_signal(signal.SIGINT)
    else:
        os.write(master,b'\n')
    # Read the pty master and stdout while the child is still alive. macOS drops
    # unread pty output once the last slave fd closes and reports EOF as b''
    # (Linux raises EIO), so draining after exit loses 'Plan paused.' or spins.
    selector.register(p.stdout,selectors.EVENT_READ)
    stopped=bytearray();stdout=bytearray();deadline=time.monotonic()+30
    while selector.get_map():
        assert time.monotonic()<deadline, ('no exit after SIGINT',second,stopped)
        for key,_ in selector.select(.1):
            try: chunk=os.read(key.fd,65536)
            except OSError: chunk=b''
            if not chunk:selector.unregister(key.fileobj)
            elif key.fd==master:stopped.extend(chunk)
            else:stdout.extend(chunk)
    p.wait(timeout=30)
    assert p.returncode==130, (p.returncode,first,second,stdout)
    if sys.argv[3]=='interrupt':
        assert b'Plan paused.' in stopped,(second,stopped)
    print(json.dumps({'first':first,'second':second}))
finally:
    selector.close();os.close(master)
    if p.poll() is None:p.kill();p.wait()
"#;
    let result = cmd
        .args(["-c", script, env!("CARGO_BIN_EXE_squad")])
        .arg(root.join("data"))
        .arg(if interrupt { "interrupt" } else { "decline" })
        .output()
        .await
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let transcript: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let review = transcript["second"].as_str().unwrap();
    review
        .split_once("Stage worst case: $")
        .unwrap()
        .1
        .split_ascii_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

#[cfg(unix)]
#[tokio::test]
async fn terminal_reviews_each_paid_stage_before_dispatch() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    pause_before_attack(root.path(), &server, &proxy, false).await;
    assert!(!server.chat_bodies().is_empty());
    assert!(
        server
            .chat_bodies()
            .iter()
            .all(|body| !body.to_string().contains("Attack the supplied target")),
        "a later paid stage ran without its next approval"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_resumed_chain_releases_a_settled_stage_allowance_to_its_known_charges() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let attack = pause_before_attack(root.path(), &server, &proxy, true).await;
    let (session, job) = std::fs::read_dir(root.path().join("data/sessions"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find_map(|path| {
            let bytes = std::fs::read(path.join("cli-plan.json")).ok()?;
            let job: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            Some((path, job))
        })
        .expect("saved plan after interrupting the attack review");
    let db = rusqlite::Connection::open(session.join("squad.db")).unwrap();
    let spent: i64 = db
        .query_row("SELECT SUM(spent_micros) FROM spend_daily", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!((1..1_000_000).contains(&spent), "settled micros: {spent}");
    let first = job["steps"][0]["authorized"].as_f64().unwrap();
    assert!(first > 1.0, "positive admitted allowance is required");
    assert!(attack > 0.0);
    // Leave enough for Attack plus the fixture's settled receipts, but less
    // than the Tournament's committed allowance plus the exact Attack quote.
    let revised = attack + 1.0;
    let before = server.chat_bodies().len();
    assert!(before > 0);
    assert!(
        server
            .chat_bodies()
            .iter()
            .all(|body| !body.to_string().contains("Attack the supplied target"))
    );
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args([
            "run",
            "plan",
            "--yes",
            "--max-usd",
            &revised.to_string(),
            "--json",
        ])
        .output()
        .await
        .unwrap();
    // The settled Tournament commits only its known charges, so the Attack
    // stage that fits the remaining cap runs. Later stages are checked again.
    assert!(
        server.chat_bodies().len() > before,
        "a settled stage kept its whole ceiling committed: {}",
        String::from_utf8_lossy(&result.stdout)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn json_plan_and_budgeted_send_stay_clean_with_a_terminal() {
    for args in [
        vec!["run", "plan", "Design a durable queue"],
        vec!["send", "@member0 Explain this queue"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let configured = command(root.path(), &server);
        let mut cmd = tokio::process::Command::new("python3");
        cmd.env_clear()
            .current_dir(root.path())
            .stdin(Stdio::null())
            .kill_on_drop(true);
        for (key, value) in configured.as_std().get_envs() {
            if let Some(value) = value {
                cmd.env(key, value);
            }
        }
        let script = r#"
import errno,json,os,pty,selectors,subprocess,sys,time
master,slave=pty.openpty()
assert os.isatty(slave)
p=subprocess.Popen([sys.argv[1],'--env-file','/dev/null','--data-dir',sys.argv[2],*json.loads(sys.argv[3]),'--max-usd','0','--json'],stdin=slave,stderr=slave,stdout=subprocess.PIPE,env=dict(os.environ),start_new_session=True)
os.close(slave)
selector=selectors.DefaultSelector();selector.register(master,selectors.EVENT_READ);selector.register(p.stdout,selectors.EVENT_READ)
try:
    # Read while the slave is open: macOS can discard its queued output on close.
    stdout=bytearray();stderr=bytearray();deadline=time.monotonic()+30
    while selector.get_map():
        assert time.monotonic()<deadline, ('terminal JSON command stalled',stdout,stderr)
        for key,_ in selector.select(.05):
            try:
                chunk=os.read(key.fd,65536)
            except OSError as e:
                if key.fileobj==master and e.errno==errno.EIO:chunk=b''
                else:raise
            if not chunk:selector.unregister(key.fileobj)
            elif key.fileobj==master:stderr.extend(chunk)
            else:stdout.extend(chunk)
    p.wait(timeout=1)
    expected=8 if json.loads(sys.argv[3])[0]=="send" else 6
    assert p.returncode==expected,(p.returncode,stdout,stderr)
    assert not stderr, ('machine stderr was not clean',stderr)
    records=[json.loads(line) for line in stdout.splitlines()]
    assert records and all(r.get('schemaVersion')==1 for r in records),records
finally:
    selector.close();os.close(master)
    if p.poll() is None:p.kill();p.wait()
"#;
        let result = cmd
            .args(["-c", script, env!("CARGO_BIN_EXE_squad")])
            .arg(root.path().join("data"))
            .arg(serde_json::to_string(&args).unwrap())
            .output()
            .await
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(server.chat_bodies().is_empty());
    }
}

// Ordinary Question approval and explicit paid chain approval both respect
// the independently configured daily and run ceilings.
// No authority means above-threshold work must stop before allocating provider work.
#[tokio::test]
async fn unapproved_above_threshold_prints_quote_and_continuation_without_work() {
    for args in [
        vec!["send", "@member0 Design a durable queue", "--json"],
        vec!["send", "@all $tournament Design a durable queue", "--json"],
        vec![
            "send",
            "@member0 @member1 $debate Which queue design?",
            "--json",
        ],
        vec!["send", "@member0 @member1 @member2 $grill", "--json"],
        vec!["run", "plan", "Design a durable queue", "--json"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = full_catalog(&server, false).await;
        let (starting_posts, starting_work) = if args[1].ends_with("$grill") {
            let seed = command(root.path(), &server)
                .env("OPENROUTER_BASE_URL", &proxy.base)
                .args([
                    "send",
                    "@member0 Draft a durable queue plan",
                    "--yes",
                    "--json",
                ])
                .output()
                .await
                .unwrap();
            assert!(seed.status.success(), "{seed:?}");
            assert_eq!(server.chat_bodies().len(), 1);
            assert_eq!(work_count(root.path()), 1);
            (1, 1)
        } else {
            (0, 0)
        };
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(60),
            command(root.path(), &server)
                .env("OPENROUTER_BASE_URL", &proxy.base)
                .env("SQUAD_CONFIRM_USD", "0")
                .env("SQUAD_DEBATE_CONFIRM_USD", "0")
                .env("SQUAD_DAILY_MAX_USD", "50000")
                .args(&args)
                .output(),
        )
        .await
        .expect("refusal must terminate")
        .unwrap();
        assert!(
            server.chat_bodies().len() == starting_posts,
            "unapproved {args:?} formed {} provider requests; exit {:?}",
            server.chat_bodies().len(),
            result.status.code()
        );
        assert!(
            !result.status.success(),
            "unapproved work admitted {args:?}"
        );
        assert!(
            ![2, 3, 4, 5, 6, 7, 130].contains(&result.status.code().unwrap()),
            "approval-required exit for {args:?} must be distinct from usage/config/storage/provider/budget/quota/interrupt: {:?}; stdout: {}",
            result.status,
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(
            result.stderr.is_empty(),
            "machine output leaked: {:?}",
            result.stderr
        );
        let records = serde_json::Deserializer::from_slice(&result.stdout)
            .into_iter::<serde_json::Value>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(
            records.iter().any(|record| {
                if record["type"] == "cost.quote" {
                    return record["worstCaseUsd"].as_f64().is_some_and(|usd| usd > 0.0);
                }
                if matches!(
                    record["type"].as_str(),
                    Some("debate.preflight" | "grill.preflight")
                ) {
                    let forecast = record["estimate"]["estimatedUsd"].as_f64().unwrap();
                    let ceiling = record["estimate"]["reservedUsd"].as_f64().unwrap();
                    return ceiling > 0.0 && ceiling >= forecast;
                }
                false
            }),
            "above-threshold refusal must disclose its complete quote: {records:?}"
        );
        let text = String::from_utf8_lossy(&result.stdout);
        assert!(
            text.contains("--confirm-question")
                || (text.contains("--max-usd") && text.contains("--yes"))
                || records.iter().any(|record| {
                    record["type"] == "contest.draft.saved"
                        && record["resumeCommand"].as_str().is_some_and(|command| {
                            command.contains("--max-usd") && command.contains(" --yes ")
                        })
                }),
            "{args:?}: {text}"
        );
        assert!(
            server.chat_bodies().len() == starting_posts,
            "{args:?} formed a provider request"
        );
        assert_eq!(
            work_count(root.path()),
            starting_work,
            "{args:?} allocated work"
        );
    }
}

#[tokio::test]
async fn yes_with_complete_ceiling_runs_paid_send_and_plan_inside_daily_limit() {
    for args in [
        vec![
            "send",
            "@all $tournament Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ],
        vec![
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = full_catalog(&server, false).await;
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(120),
            command(root.path(), &server)
                .env("OPENROUTER_BASE_URL", &proxy.base)
                .env("SQUAD_DAILY_MAX_USD", "50000")
                .args(&args)
                .output(),
        )
        .await
        .expect("bounded job terminates")
        .unwrap();
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(result.stderr.is_empty());
        assert!(!server.chat_bodies().is_empty(), "{args:?} did not execute");
        let text = String::from_utf8_lossy(&result.stdout);
        assert!(
            text.contains(if args[0] == "run" {
                "plan.saved"
            } else {
                "usage.total"
            }),
            "{text}"
        );
    }
}

#[tokio::test]
async fn yes_alone_runs_free_send_and_plan_without_any_budget() {
    for args in [
        vec![
            "send",
            "@all $tournament Design a durable queue",
            "--yes",
            "--json",
        ],
        vec!["run", "plan", "Design a durable queue", "--yes", "--json"],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = full_catalog(&server, true).await;
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(120),
            command(root.path(), &server)
                .env("OPENROUTER_BASE_URL", &proxy.base)
                .env("SQUAD_DAILY_MAX_USD", "0")
                .args(&args)
                .output(),
        )
        .await
        .expect("free job terminates")
        .unwrap();
        assert!(
            result.status.success(),
            "{args:?}: {} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stderr.is_empty());
        assert!(!server.chat_bodies().is_empty());
        assert!(
            String::from_utf8_lossy(&result.stdout).contains(if args[0] == "run" {
                "plan.saved"
            } else {
                "usage.total"
            })
        );
    }
}

#[tokio::test]
async fn approved_work_prints_its_quote_before_the_first_charge() {
    for args in [
        vec!["send", "@member0 Design a durable queue", "--yes", "--json"],
        vec![
            "send",
            "@all $tournament Design a durable queue",
            "--yes",
            "--json",
        ],
        vec![
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ],
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = full_catalog(&server, false).await;
        let stdout = root.path().join("printed-quote.jsonl");
        *proxy.quote_log.lock().unwrap() = Some(stdout.clone());
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(120),
            command(root.path(), &server)
                .env("OPENROUTER_BASE_URL", &proxy.base)
                .args(&args)
                .stdout(Stdio::from(std::fs::File::create(&stdout).unwrap()))
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
                .wait_with_output(),
        )
        .await
        .expect("approved job terminates")
        .unwrap();
        assert!(
            result.status.success(),
            "{args:?}: {} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stderr.is_empty());
        assert!(
            !server.chat_bodies().is_empty(),
            "approval never dispatched work"
        );
        let records = serde_json::Deserializer::from_slice(&std::fs::read(&stdout).unwrap())
            .into_iter::<serde_json::Value>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let quote = records
            .iter()
            .position(|record| {
                record["type"] == "cost.quote"
                    && record["worstCaseUsd"].as_f64().is_some_and(|usd| usd > 0.0)
            })
            .unwrap_or_else(|| panic!("{args:?} must disclose the priced worst case: {records:?}"));
        let charged = records
            .iter()
            .rposition(|record| {
                record["type"] == "usage.total"
                    && record["knownCostUsd"].as_f64().is_some_and(|usd| usd > 0.0)
            })
            .unwrap_or_else(|| {
                panic!("{args:?} must disclose a positive receipt after completion: {records:?}")
            });
        assert!(quote < charged, "quote must precede the charge summary");
        let observed = proxy.quote_seen_before_dispatch.lock().unwrap();
        assert!(
            !observed.is_empty() && observed.iter().all(|seen| *seen),
            "the quote must be flushed to stdout before any provider request: {observed:?}"
        );
    }
}

#[tokio::test]
async fn yes_never_overrides_zero_run_ceiling_or_daily_limit() {
    for (verb, bound, expected) in [
        ("send", "run", 8),
        ("send", "day", 6),
        ("plan", "run", 6),
        ("plan", "day", 6),
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = full_catalog(&server, false).await;
        let mut cmd = command(root.path(), &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base);
        if verb == "send" {
            cmd.args(["send", "@all $tournament Design a durable queue"]);
        } else {
            cmd.args(["run", "plan", "Design a durable queue"]);
        }
        cmd.args(["--yes", "--json"]);
        if bound == "run" {
            cmd.args(["--max-usd", "0"]);
        } else {
            cmd.env("SQUAD_DAILY_MAX_USD", "0");
            if verb == "plan" {
                cmd.args(["--max-usd", "50000"]);
            }
        }
        let result = tokio::time::timeout(std::time::Duration::from_secs(60), cmd.output())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(expected),
            "{verb}/{bound}: {}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(result.stderr.is_empty());
        assert!(
            server.chat_bodies().is_empty(),
            "{verb}/{bound}: --yes escaped a hard limit"
        );
        assert_eq!(work_count(root.path()), 0);
    }
}

/// Forwards everything to the offline server but publishes the real
/// `perplexity/sonar-pro-search` output limit (8,000 completion tokens), which
/// cannot fund the default high reasoning allowance (8,192) on its own.
async fn small_output_perplexity(server: &offline::OfflineServer, limit: u64) -> CatalogProxy {
    use axum::{
        Router,
        body::{Body, to_bytes},
        extract::Request,
        response::Response,
        routing::any,
    };
    let base = server.base_url.clone();
    let client = reqwest::Client::new();
    let app = Router::new().fallback(any(move |request: Request| {
        let (base, client) = (base.clone(), client.clone());
        async move {
            let (parts, body) = request.into_parts();
            let path = parts.uri.path_and_query().unwrap().as_str();
            let url = format!(
                "{}{}",
                base.trim_end_matches('/'),
                path.strip_prefix("/api/v1").unwrap_or(path)
            );
            let body = to_bytes(body, usize::MAX).await.unwrap();
            let response = client
                .request(parts.method, url)
                .headers(parts.headers)
                .body(body)
                .send()
                .await
                .unwrap();
            let (status, content_type) = (
                response.status(),
                response.headers().get("content-type").cloned(),
            );
            let mut text = response.text().await.unwrap();
            if path.ends_with("/models") {
                let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
                for model in v["data"].as_array_mut().unwrap() {
                    if model["id"] == "perplexity/sonar-pro-search" {
                        model["top_provider"]["max_completion_tokens"] = serde_json::json!(limit);
                    }
                }
                text = v.to_string();
            }
            let mut out = Response::new(Body::from(text));
            *out.status_mut() = status;
            if let Some(v) = content_type {
                out.headers_mut().insert("content-type", v);
            }
            out
        }
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    CatalogProxy {
        base,
        task,
        quote_log: Default::default(),
        quote_seen_before_dispatch: Default::default(),
        reject_tournament_judging: Default::default(),
        reject_judging_budget: Default::default(),
        reject_first_entrant: Default::default(),
        proxy_rejected_posts: Default::default(),
        hold_first_entrant: Default::default(),
        held_entrant_posts: Default::default(),
        add_unrelated_model: Default::default(),
        context_overrides: Default::default(),
        routing_refusal_member1: Default::default(),
        routing_refusals: Default::default(),
    }
}

#[tokio::test]
async fn default_roster_member_with_small_output_limit_still_reaches_the_plan_quote() {
    for (flags, code) in [(vec![], 8), (vec!["--max-usd", "0", "--yes"], 6)] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let proxy = small_output_perplexity(&server, 8000).await;
        let result = command(root.path(), &server)
            .env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_MODEL_PERPLEXITY", "perplexity/sonar-pro-search")
            .args(["run", "plan", "Build a tool"])
            .args(&flags)
            .output()
            .await
            .unwrap();
        let (out, err) = (
            String::from_utf8_lossy(&result.stdout).to_string(),
            String::from_utf8_lossy(&result.stderr).to_string(),
        );
        assert_eq!(result.status.code(), Some(code), "{flags:?}\n{out}\n{err}");
        assert!(
            !(out.contains("MODEL_PARAMETER_UNSUPPORTED")
                || err.contains("MODEL_PARAMETER_UNSUPPORTED")),
            "{out}\n{err}"
        );
        assert!(
            format!("{out}{err}")
                .to_lowercase()
                .contains("stage worst case $"),
            "{out}\n{err}"
        );
        let all = format!("{out}{err}");
        assert!(all.contains("perplexity"), "member stays in: {all}");
        assert!(
            all.contains("thinks at low effort instead of high") && all.contains("8000 tokens"),
            "disclosure missing: {all}"
        );
        assert!(server.chat_bodies().is_empty(), "quote stage sends nothing");
        assert_eq!(work_count(root.path()), 0);
    }
}

#[tokio::test]
async fn refusal_before_dispatch_is_adopted_by_the_replay_not_contest_busy() {
    // Exit 8 (no consent) and exit 6 (cap below the ceiling) both stop after
    // the Tournament preflight exists but before any dispatch.
    for (refusal, expected) in [(vec![], 8), (vec!["--yes", "--max-usd", "1"], 6)] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
            .await
            .unwrap();
        let refused = command(root.path(), &server)
            .args(["run", "plan", "Plan a tiny pomodoro timer CLI.", "--json"])
            .args(&refusal)
            .output()
            .await
            .unwrap();
        assert_eq!(refused.status.code(), Some(expected), "{refused:?}");
        assert!(
            server.chat_bodies().is_empty(),
            "a refusal must not dispatch"
        );
        let replay = command(root.path(), &server)
            .args(["-r", "run", "plan", "--json", "--yes", "--max-usd", "50000"])
            .output()
            .await
            .unwrap();
        let text = String::from_utf8_lossy(&replay.stdout);
        assert!(
            !text.contains("CONTEST_BUSY") && !text.contains("already running"),
            "replay after a refusal must adopt the pending Tournament: {text}"
        );
        assert_eq!(replay.status.code(), Some(0), "{text}");
        assert!(!server.chat_bodies().is_empty());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn sigterm_mid_stage_pauses_like_sigint_and_resume_discloses_the_possible_charge() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    proxy.hold_first_entrant.store(true, Ordering::SeqCst);
    let run = || {
        let mut cmd = command(root.path(), &server);
        cmd.env("OPENROUTER_BASE_URL", &proxy.base)
            .env("SQUAD_DAILY_MAX_USD", "50000")
            .args([
                "run",
                "plan",
                "Design a durable queue",
                "--yes",
                "--max-usd",
                "50000",
                "--json",
            ]);
        cmd
    };
    let mut child = run().spawn().unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        while proxy.held_entrant_posts.load(Ordering::SeqCst) == 0 {
            assert!(
                child.try_wait().unwrap().is_none(),
                "exited before the call"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the first entrant call is in flight");
    let pid = child.id().unwrap().to_string();
    assert!(
        std::process::Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success()
    );
    let paused = tokio::time::timeout(std::time::Duration::from_secs(30), child.wait())
        .await
        .expect("SIGTERM stops the run")
        .unwrap();
    assert_eq!(
        paused.code(),
        Some(130),
        "SIGTERM must pause, not die: {paused:?}"
    );
    let posts = server.chat_bodies().len();
    proxy.hold_first_entrant.store(false, Ordering::SeqCst);
    let resumed = run().output().await.unwrap();
    let text = String::from_utf8_lossy(&resumed.stdout);
    assert_eq!(resumed.status.code(), Some(8), "{text}");
    assert!(
        text.contains("outcome unknown") && text.contains("Possible charge up to $"),
        "{text}"
    );
    assert_eq!(server.chat_bodies().len(), posts, "nothing was resent");
}

#[tokio::test]
async fn replay_after_the_quote_expired_requotes_instead_of_adopting_the_stale_tournament() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let refused = command(root.path(), &server)
        .args(["run", "plan", "Plan a tiny pomodoro timer CLI.", "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(refused.status.code(), Some(8), "{refused:?}");
    // Age the pending Tournament past its ten minute quote, in the column the
    // expiry sweeps read and in the stored plan the confirmation checks.
    let db = rusqlite::Connection::open(saved_plan_path(root.path()).with_file_name("squad.db"))
        .unwrap();
    let past = "2020-01-01T00:00:00+00:00";
    let (plan_json, plan_id): (String, String) = db
        .query_row(
            "SELECT plan_json, plan_id FROM contests WHERE active=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let mut plan: serde_json::Value = serde_json::from_str(&plan_json).unwrap();
    fn age(value: &mut serde_json::Value, past: &str) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map.iter_mut() {
                    if key == "expiresAt" || key == "expires_at" {
                        *inner = serde_json::json!(past);
                    } else {
                        age(inner, past);
                    }
                }
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(|i| age(i, past)),
            _ => {}
        }
    }
    age(&mut plan, past);
    db.execute(
        "UPDATE contests SET plan_json=?, expires_at=? WHERE plan_id=?",
        rusqlite::params![plan.to_string(), past, plan_id],
    )
    .unwrap();
    db.execute(
        "UPDATE events SET payload=json_set(payload,'$.base.expiresAt',?) WHERE kind='tournament.preflight'",
        [past],
    )
    .unwrap();
    drop(db);
    let replay = command(root.path(), &server)
        .args(["-r", "run", "plan", "--json", "--yes", "--max-usd", "50000"])
        .output()
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&replay.stdout);
    let err = String::from_utf8_lossy(&replay.stderr);
    assert!(
        !text.contains("nknown charge")
            && !text.contains("possible")
            && !err.contains("nknown charge"),
        "a stale quote must not strand the stage as an unknown charge: {text}\n{err}"
    );
    assert!(
        text.contains("cost.quote"),
        "a fresh quote must be shown: {text}"
    );
    assert_eq!(replay.status.code(), Some(0), "{text}\n{err}");
    assert!(!server.chat_bodies().is_empty());
}

fn quotes(stdout: &[u8]) -> Vec<f64> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| record["type"] == "cost.quote")
        .filter_map(|record| record["worstCaseUsd"].as_f64())
        .collect()
}

/// Completed stages whose every charge is final stop holding their whole approved
/// ceilings against the chain cap, on a fresh run and again on a resumed one.
#[tokio::test]
async fn settled_stages_release_their_ceilings_to_known_charges() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let probe = tempfile::tempdir().unwrap();
    let measured = command(probe.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        measured.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&measured.stdout)
    );
    let ceilings = quotes(&measured.stdout);
    assert_eq!(ceilings.len(), 5, "{ceilings:?}");
    let sum: f64 = ceilings.iter().sum();
    let largest = ceilings.iter().copied().fold(0.0, f64::max);
    // Each stage fits alone, but the five approved ceilings together do not.
    let cap = (largest * 1.5).max(ceilings[4] + 0.000001);
    assert!(
        sum > cap,
        "fixture ceilings {ceilings:?} cannot show the release"
    );
    let cap = format!("{cap:.6}");

    let fresh = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            &cap,
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        fresh.status.code(),
        Some(0),
        "settled stages must release their ceilings: {}",
        String::from_utf8_lossy(&fresh.stdout)
    );

    // Resume with the PRD stage not yet started: the four settled stages again
    // count only their known charges.
    let path = saved_plan_path(root.path());
    let mut job: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    job["steps"].as_array_mut().unwrap().truncate(4);
    std::fs::write(&path, serde_json::to_vec(&job).unwrap()).unwrap();
    let resumed = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args(["-r", "run", "plan", "--yes", "--max-usd", &cap, "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        resumed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&resumed.stdout)
    );
    assert!(String::from_utf8_lossy(&resumed.stdout).contains("plan.saved"));
}

/// A completed Tournament..Negative Nancy session whose PRD stage has not started,
/// with the catalog windows of `small` models cut after the fact. The saved plan's
/// fingerprint is rewritten to the same windows so the plan still resumes.
async fn session_before_prd(
    root: &std::path::Path,
    server: &offline::OfflineServer,
    proxy: &CatalogProxy,
    small: &[&str],
) {
    let first = command(root, server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    let path = saved_plan_path(root);
    let mut job: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    job["steps"].as_array_mut().unwrap().truncate(4);
    for model in small {
        let entry = job["signature"]["models"][*model].as_object_mut().unwrap();
        entry.insert("context_length".into(), serde_json::json!(TINY_WINDOW));
        entry.insert("output_limit".into(), serde_json::json!(TINY_WINDOW));
    }
    std::fs::write(&path, serde_json::to_vec(&job).unwrap()).unwrap();
    *proxy.context_overrides.lock().unwrap() = small
        .iter()
        .map(|model| ((*model).to_owned(), TINY_WINDOW))
        .collect();
}

const TINY_WINDOW: u64 = 25_000;

fn records(stdout: &[u8]) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// A PRD writer whose context window cannot hold the saved plan is seated out;
/// the others still write the PRD from the whole material.
#[tokio::test]
async fn prd_stage_seats_out_a_writer_that_cannot_hold_the_material() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    session_before_prd(root.path(), &server, &proxy, &["fixture/member0"]).await;
    let resumed = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args(["-r", "run", "plan", "--yes", "--max-usd", "50000", "--json"])
        .output()
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&resumed.stdout);
    assert_eq!(resumed.status.code(), Some(0), "{text}");
    let notes = records(&resumed.stdout);
    let note = notes
        .iter()
        .find(|record| record["type"] == "plan.prd_fit")
        .unwrap_or_else(|| panic!("the seat-out must be announced: {text}"));
    let note = note["note"].as_str().unwrap();
    assert!(
        note.contains("member0") && note.contains("fixture/member0"),
        "{note}"
    );
    assert!(text.contains("plan.saved"), "{text}");
}

/// When no roster, summary or staged PRD fits, the stage stops before any request
/// and names the model, the size and the limit with a mid-chain next step.
#[tokio::test]
async fn prd_stage_that_fits_nowhere_names_the_model_size_and_limit() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let everyone = [
        "fixture/member0",
        "fixture/member1",
        "fixture/member2",
        "fixture/member3",
        "fixture/member4",
        "fixture/member5",
        "fixture/judge",
    ];
    session_before_prd(root.path(), &server, &proxy, &everyone).await;
    let before = server.chat_bodies().len();
    let resumed = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args(["-r", "run", "plan", "--yes", "--max-usd", "50000", "--json"])
        .output()
        .await
        .unwrap();
    let text = String::from_utf8_lossy(&resumed.stdout);
    assert_ne!(resumed.status.code(), Some(0), "{text}");
    let error = records(&resumed.stdout)
        .into_iter()
        .find(|record| record["type"] == "error")
        .unwrap_or_else(|| panic!("{text}"));
    let message = error["error"]["message"].as_str().unwrap();
    assert!(message.contains("fixture/"), "{message}");
    assert!(message.contains("25000"), "{message}");
    assert!(message.contains("needs up to"), "{message}");
    assert!(message.contains("squad -r"), "{message}");
    assert!(!message.contains("Shorten the material"), "{message}");
    assert_eq!(server.chat_bodies().len(), before, "nothing may be sent");
}
#[tokio::test]
async fn a_routing_404_on_one_members_structured_calls_costs_nothing_and_never_stops_the_plan() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    proxy.routing_refusal_member1.store(true, Ordering::SeqCst);
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--yes",
            "--max-usd",
            "50000",
            "--json",
        ])
        .output()
        .await
        .unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        proxy.routing_refusals.load(Ordering::SeqCst) > 0,
        "the fixture never refused a structured call: {stdout}"
    );
    assert_eq!(result.status.code(), Some(0), "{stdout}");
    let total = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .rfind(|record| record["type"] == "usage.total")
        .expect("a usage.total record");
    assert_eq!(total["chargesFinal"], true, "{total}");
    assert_eq!(total["unknownCostCalls"], 0, "{total}");
}
