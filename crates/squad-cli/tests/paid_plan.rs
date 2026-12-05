//! Cost review is enforced before a loopback generation request or work allocation.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use std::process::Stdio;

// Explicit synthetic catalogue: enough context for the full projected source,
// rather than accepting the engine's cheaper partial-source alternative.
struct CatalogProxy {
    base: String,
    task: tokio::task::JoinHandle<()>,
    quote_log: std::sync::Arc<std::sync::Mutex<Option<std::path::PathBuf>>>,
    quote_seen_before_dispatch: std::sync::Arc<std::sync::Mutex<Vec<bool>>>,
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
    let observed_log = quote_log.clone();
    let observations = quote_seen_before_dispatch.clone();
    let app = Router::new().fallback(any(move |request: Request| {
        let base = base.clone();
        let client = client.clone();
        let quote_log = observed_log.clone();
        let observations = observations.clone();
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
                    if free {
                        for value in model["pricing"].as_object_mut().unwrap().values_mut() {
                            *value = serde_json::json!("0");
                        }
                    }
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
        Some(2),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        text.contains("--max-usd") && text.contains("--yes-paid"),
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
}

#[cfg(unix)]
#[tokio::test]
async fn interrupted_plan_resumes_next_stage_and_retains_ceiling() {
    use std::time::Duration;
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let mut cmd = command(root.path(), &server);
    cmd.env("OPENROUTER_BASE_URL", &proxy.base);
    cmd.env("SQUAD_DAILY_MAX_USD", "50000")
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--max-usd",
            "50000",
            "--json",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let journal = tokio::time::timeout(Duration::from_secs(90), async {
        'found: loop {
            assert!(
                child.try_wait().unwrap().is_none(),
                "plan exited before first stage finished"
            );
            let sessions = root.path().join("data/sessions");
            if let Ok(entries) = std::fs::read_dir(&sessions) {
                for entry in entries.flatten() {
                    let path = entry.path().join("cli-plan.json");
                    if let Ok(bytes) = std::fs::read(&path)
                        && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes)
                        && v["steps"]
                            .as_array()
                            .is_some_and(|s| s.iter().any(|s| s["stage"].as_u64() == Some(1)))
                    {
                        break 'found path;
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await;

    let journal = journal.expect("first stage did not finish");
    assert!(
        std::process::Command::new("kill")
            .args(["-INT", &child.id().unwrap().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let result = tokio::time::timeout(Duration::from_secs(20), child.wait_with_output())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(130),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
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
            })
            .count()
    };
    let before_calls = count_tournament();
    assert!(before_calls > 0, "fixture must observe tournament entries");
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
    assert!(result.stderr.is_empty());
    let after: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&journal).unwrap()).unwrap();
    assert_eq!(after["steps"][0]["id"], tournament);
    assert_eq!(after["max_usd"], 50000.0);
    assert_eq!(
        count_tournament(),
        before_calls,
        "completed tournament was dispatched again"
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("resuming"));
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
#[tokio::test]
async fn terminal_reviews_whole_chain_then_asks_again_before_paid_attack() {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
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
    cmd.env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000");
    let script = r#"
import os,pty,selectors,subprocess,sys,time,json
master,slave=pty.openpty()
p=subprocess.Popen([sys.argv[1],'--env-file','/dev/null','--data-dir',sys.argv[2],'run','plan','Design a durable queue','--max-usd','50000'],stdin=slave,stderr=slave,stdout=subprocess.PIPE,env=dict(os.environ),start_new_session=True)
os.close(slave)
selector=selectors.DefaultSelector();selector.register(master,selectors.EVENT_READ)
def review():
    out=bytearray();deadline=time.monotonic()+60
    while b'Choice: ' not in out:
        assert time.monotonic()<deadline, ('missing review',out)
        assert p.poll() is None, ('exited before review',out)
        if selector.select(.1):out.extend(os.read(master,65536))
    return out.decode()
try:
    first=review()
    assert 'Whole planning chain' in first and 'Run it: type run.' in first, first
    assert 'Run with a ceiling' in first and 'Use free models' in first and 'Cancel (recommended)' in first, first
    os.write(master,b'run\n')
    second=review()
    assert 'attack' in second and 'Cancel (recommended)' in second, second
    os.write(master,b'cancel\n')
    stdout,_=p.communicate(timeout=30)
    assert p.returncode==0, (p.returncode,first,second,stdout)
    print(json.dumps({'first':first,'second':second}))
finally:
    selector.close();os.close(master)
    if p.poll() is None:p.kill();p.wait()
"#;
    let result = cmd
        .args(["-c", script, env!("CARGO_BIN_EXE_squad")])
        .arg(root.path().join("data"))
        .output()
        .await
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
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
async fn a_resumed_chain_does_not_replenish_an_admitted_stage_allowance() {
    use std::time::Duration;
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start_sized("happy", 0, 0, 6)
        .await
        .unwrap();
    let proxy = full_catalog(&server, false).await;
    let mut cmd = command(root.path(), &server);
    cmd.env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args([
            "run",
            "plan",
            "Design a durable queue",
            "--max-usd",
            "50000",
            "--json",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let journal = tokio::time::timeout(Duration::from_secs(90), async {
        'found: loop {
            assert!(
                child.try_wait().unwrap().is_none(),
                "plan exited before the admitted tournament finished"
            );
            if let Ok(entries) = std::fs::read_dir(root.path().join("data/sessions")) {
                for entry in entries.flatten() {
                    let path = entry.path().join("cli-plan.json");
                    if let Ok(bytes) = std::fs::read(&path)
                        && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes)
                        && v["steps"]
                            .as_array()
                            .is_some_and(|s| s.iter().any(|s| s["stage"] == 1))
                    {
                        break 'found path;
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert!(
        std::process::Command::new("kill")
            .args(["-INT", &child.id().unwrap().to_string()])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(
        child.wait_with_output().await.unwrap().status.code(),
        Some(130)
    );
    let job: serde_json::Value = serde_json::from_slice(&std::fs::read(&journal).unwrap()).unwrap();
    let first = job["steps"][0]["authorized"].as_f64().unwrap();
    let future = job["forecast"].as_array().unwrap()[1..]
        .iter()
        .map(|n| n.as_f64().unwrap())
        .sum::<f64>();
    let revised = future + 1.0;
    assert!(first > 1.0, "positive admitted allowance is required");
    let before = server.chat_bodies().len();
    let result = command(root.path(), &server)
        .env("OPENROUTER_BASE_URL", &proxy.base)
        .env("SQUAD_DAILY_MAX_USD", "50000")
        .args(["run", "plan", "--max-usd", &revised.to_string(), "--json"])
        .output()
        .await
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(6),
        "an admitted allowance was replenished from settled cost: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert_eq!(
        server.chat_bodies().len(),
        before,
        "a consumed stage allowance funded additional requests"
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
                || (text.contains("--max-usd") && text.contains("--yes-paid"))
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
async fn yes_approves_paid_quote_without_a_ceiling_and_prints_quote_before_charge() {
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
            "--yes-paid",
            "--yes",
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
