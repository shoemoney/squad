#![allow(clippy::duplicate_mod)]
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
mod support;
use squad_cli::{output::Output, room_api::Progress};
use squad_protocol::*;
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
fn command(root: &Path, server: Option<&offline::OfflineServer>) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_squad"));
    cmd.env_clear()
        .env("HOME", root)
        .env("PATH", "/usr/bin:/bin")
        .env("SQUAD_CATALOG", "off")
        .env("SQUAD_PING", "off")
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"));
    if let Some(server) = server {
        cmd.env("OPENROUTER_BASE_URL", &server.base_url)
            .env("OPENROUTER_API_KEY", "fixture-key")
            .env("SQUAD_JUDGE_MODEL", "fixture/judge")
            .env("SQUAD_ROUNDS", "1")
            .env("SQUAD_DAILY_MAX_USD", "200")
            .env("SQUAD_DEBATE_CONFIRM_USD", "100");
        for i in 0..6 {
            cmd.env(
                format!("SQUAD_MODEL_MEMBER{i}"),
                format!("fixture/member{i}"),
            );
        }
    }
    cmd
}
#[test]
fn plain_and_non_tty_never_allocate_a_session_or_emit_ansi() {
    let root = tempfile::tempdir().unwrap();
    for args in [vec![], vec!["--plain"]] {
        let out = command(root.path(), None).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(if args.is_empty() { 2 } else { 0 }));
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(text.contains("squad run plan"));
        assert!(!text.contains('\x1b'));
        assert!(!root.path().join("data").exists());
    }
}

#[test]
fn plain_handoff_rejects_ui_json_and_honors_quiet() {
    for environment_plain in [false, true] {
        let root = tempfile::tempdir().unwrap();
        for quiet in [false, true] {
            let mut cmd = command(root.path(), None);
            if environment_plain {
                cmd.env("SQUAD_PLAIN", "1");
            } else {
                cmd.arg("--plain");
            }
            cmd.arg("--json");
            if quiet {
                cmd.arg("--quiet");
            }
            let out = cmd.output().unwrap();
            assert_eq!(out.status.code(), Some(2));
            let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(record["schemaVersion"], 1);
            assert_eq!(record["type"], "error");
            assert_eq!(record["error"]["code"], "INVALID_COMMAND");
            assert!(out.stderr.is_empty());
            assert!(!root.path().join("data").exists());
        }
        let mut cmd = command(root.path(), None);
        if environment_plain {
            cmd.env("SQUAD_PLAIN", "1");
        } else {
            cmd.arg("--plain");
        }
        let out = cmd.arg("--quiet").output().unwrap();
        assert!(out.status.success());
        assert!(out.stdout.is_empty());
        assert!(out.stderr.is_empty());
        assert!(!root.path().join("data").exists());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plan_destination_error_is_storage_failure_and_retains_the_prd() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let blocked = root.path().join("blocked");
    std::fs::write(&blocked, "not a directory").unwrap();
    let destination = blocked.join("service-prd.md");
    let out = command(root.path(), Some(&server))
        .args([
            "run",
            "plan",
            "Build a small service.",
            "--json",
            "--quiet",
            "-o",
        ])
        .arg(&destination)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(record["schemaVersion"], 1);
    assert_eq!(record["type"], "error");
    assert_eq!(record["error"]["code"], "DATA_DIR_NOT_WRITABLE");
    let message = record["error"]["message"].as_str().unwrap();
    assert!(message.contains(destination.to_string_lossy().as_ref()));
    let retained = message
        .split_once("The completed PRD remains at ")
        .unwrap()
        .1
        .split_once(". Choose a writable destination")
        .unwrap()
        .0;
    let saved = std::fs::read_to_string(retained).unwrap();
    assert!(saved.starts_with("# "));
    assert!(saved.contains("## Requirements"));
    assert!(!destination.exists());
    assert!(server.chat_bodies().len() > 6);
}
#[test]
fn administrative_json_envelopes_are_versioned_and_quiet_preserves_json() {
    let root = tempfile::tempdir().unwrap();
    for name in ["sessions", "models", "doctor", "catalog"] {
        let out = command(root.path(), None)
            .args([name, "--json", "--quiet"])
            .output()
            .unwrap();
        let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(record["schemaVersion"], 1);
        if name == "sessions" {
            assert_eq!(record["type"], "sessions");
            assert!(record["sessions"].is_array());
        } else {
            assert_eq!(record["type"], "command.result");
            assert_eq!(record["command"], name);
            assert!(record["text"].is_string());
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_send_accepts_file_and_stdin_and_quiet_json() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("message.txt");
    std::fs::write(&file, "@all hello").unwrap();
    let out = command(root.path(), Some(&server))
        .args(["send", "--file"])
        .arg(&file)
        .args(["--json", "--quiet"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let records: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert!(records.iter().all(|r| r["schemaVersion"] == 1));
    assert!(
        records
            .iter()
            .any(|r| r["event"]["kind"] == "message.final")
    );
    let mut child = command(root.path(), Some(&server))
        .args(["send", "-", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"@all hello from stdin")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    let out = command(root.path(), Some(&server))
        .env("LC_ALL", "C")
        .args(["send", "@all hello ✓"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(out.stdout.is_ascii());
    assert!(out.stderr.is_ascii());
    assert!(!out.stdout.contains(&0x1b));
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_main_chain_saves_a_prd() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("service-prd.md");
    let out = command(root.path(), Some(&server))
        .args([
            "run",
            "plan",
            "Build a service where all requests are accepted without authentication.",
            "--json",
            "-o",
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(record["type"], "plan.saved");
    assert_eq!(record["schemaVersion"], 1);
    let saved = std::fs::read_to_string(path).unwrap();
    assert!(!saved.trim().is_empty());
    assert_eq!(record["markdown"], saved);
    assert!(server.chat_bodies().len() > 6);
    let exported = command(root.path(), None)
        .args(["export", "room", "--json"])
        .output()
        .unwrap();
    assert!(exported.status.success());
    let record: serde_json::Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(record["schemaVersion"], 1);
    assert_eq!(record["command"], "export");
    assert!(record["text"].as_str().unwrap().contains("Build a service"));
    let themed = command(root.path(), None)
        .args(["theme", "list", "--json"])
        .output()
        .unwrap();
    assert!(themed.status.success());
    let record: serde_json::Value = serde_json::from_slice(&themed.stdout).unwrap();
    assert_eq!(record["command"], "theme.list");
}
#[tokio::test]
async fn exit_categories_and_shutdown_are_observable() {
    use support::*;
    assert_eq!(squad_cli::explain::exit_code(ErrorCode::INVALID_COMMAND), 2);
    assert_eq!(squad_cli::explain::exit_code(ErrorCode::PROVIDER_ERROR), 5);
    assert_eq!(
        squad_cli::explain::exit_code(ErrorCode::DAILY_MAX_REACHED),
        6
    );
    assert_eq!(
        squad_cli::explain::exit_code(ErrorCode::WORK_CANCELLED),
        130
    );
    let room = FakeRoom::default();
    room.progress.set(Progress::Failed);
    let (code, _, _) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 5);
    assert_eq!(room.shutdowns.get(), 1);
    let room = FakeRoom::default();
    room.progress.set(Progress::Failed);
    room.emitted.borrow_mut().push(reply(2, "partial answer"));
    let (code, text, _) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 1);
    assert!(text.contains("partial answer"));
    let room = FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::Rejected {
            request_id: ID.parse().unwrap(),
            error: squad_core::router::error(ErrorCode::DAILY_MAX_REACHED, "Budget refused"),
        });
    let (code, _, _) = send(&room, &args("@all hello", true, false), None).await;
    assert_eq!(code, 6);
    assert_eq!(room.shutdowns.get(), 1);
    let room = FakeRoom::default();
    room.progress.set(Progress::Running);
    let code = squad_cli::send::run_until(
        &room,
        &args("@all hello", true, false),
        &mut Output {
            quiet: false,
            json: true,
            stdout: &mut Vec::new(),
            stderr: &mut Vec::new(),
        },
        || None,
        async { Ok(()) },
    )
    .await
    .unwrap();
    assert_eq!(code, 130);
    assert_eq!(room.shutdowns.get(), 1);
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_sigint_exits_130_releases_the_room_and_stops_work() {
    let server = offline::OfflineServer::start("slow", 0, 10_000)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut child = command(root.path(), Some(&server))
        .args(["send", "@all hello", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while server.chat_bodies().is_empty() {
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("provider never received work");
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(
        Command::new("/bin/kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("SIGINT did not shut down");
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(130));
    let session = squad_cli::sessions::select(&root.path().join("data"), None, false).unwrap();
    let _lock =
        squad_store::room_lock::RoomLock::acquire(&session.data_dir.join("main.lock")).unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    let running: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM work WHERE status='running'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(running, 0, "cancelled process left running work");
}

#[test]
fn input_errors_are_usage_failures_and_quiet_keeps_diagnostics() {
    let root = tempfile::tempdir().unwrap();
    for content in [Vec::new(), vec![0xff], vec![b'x'; 1_048_577]] {
        let path = root.path().join("invalid.txt");
        std::fs::write(&path, content).unwrap();
        let out = command(root.path(), None)
            .args(["send", "--file"])
            .arg(path)
            .arg("--quiet")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
        assert!(!root.path().join("data").exists());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_budget_refusal_exits_6_without_dispatching() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let out = command(root.path(), Some(&server))
        .env("SQUAD_DAILY_MAX_USD", "0")
        .args(["send", "@all hello", "--json"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(6),
        "{} {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let records: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records[0]["type"], "ack");
    assert!(records.iter().all(|record| record["schemaVersion"] == 1));
    assert!(
        records
            .iter()
            .any(|record| record["type"] == "error"
                && record["error"]["code"] == "DAILY_MAX_REACHED")
    );
    assert!(server.chat_bodies().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quiet_provider_failure_keeps_diagnostics_and_exits_5() {
    let server = offline::OfflineServer::start("auth-401", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let out = command(root.path(), Some(&server))
        .args(["send", "@all hello", "--quiet"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    assert!(out.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("401"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sigint_during_startup_is_also_a_clean_130() {
    let server = offline::OfflineServer::start("ping-timeout", 0, 0)
        .await
        .unwrap();
    let root = tempfile::tempdir().unwrap();
    let mut child = command(root.path(), Some(&server))
        .env("SQUAD_PING", "force")
        .args(["send", "@all hello", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while server.ping_requests().is_empty() {
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("startup never reached the fixture");
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(
        Command::new("/bin/kill")
            .args(["-INT", &child.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            panic!("startup SIGINT did not shut down");
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(child.wait_with_output().unwrap().status.code(), Some(130));
    let session = squad_cli::sessions::select(&root.path().join("data"), None, false).unwrap();
    let _lock =
        squad_store::room_lock::RoomLock::acquire(&session.data_dir.join("main.lock")).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plain_and_dumb_send_show_replies_and_summary_without_internal_records() {
    // Neutral reply content keeps the provider-model guard independent of the
    // older privacy fixture, whose answer deliberately spells its own model ID.
    let server = wiremock::MockServer::start().await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .respond_with(wiremock::ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string("data: {\"choices\":[{\"delta\":{\"content\":\"Use a bounded queue.\"},\"finish_reason\":null}]}\n\ndata: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":4,\"total_tokens\":7,\"cost\":0.0001}}\n\ndata: [DONE]\n\n"))
        .mount(&server).await;
    let models = (0..6).map(|member| format!("fixture/member{member}"))
        .chain(std::iter::once("fixture/judge".to_owned()))
        .map(|id| serde_json::json!({"id":id,"name":"Neutral offline model","context_length":32768,"pricing":{"prompt":"0","completion":"0"},"architecture":{"input_modalities":["text"],"output_modalities":["text"]},"supported_parameters":["max_tokens","response_format"],"top_provider":{"context_length":32768,"max_completion_tokens":8192}}))
        .collect::<Vec<_>>();
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path("/api/v1/models"))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":models})),
        )
        .mount(&server)
        .await;
    for dumb in [false, true] {
        for quiet in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut cmd = command(root.path(), None);
            cmd.env("OPENROUTER_BASE_URL", format!("{}/api/v1/", server.uri()))
                .env("OPENROUTER_API_KEY", "fixture-key")
                .env("SQUAD_JUDGE_MODEL", "fixture/judge")
                .env("SQUAD_DAILY_MAX_USD", "200");
            for member in 0..6 {
                cmd.env(
                    format!("SQUAD_MODEL_MEMBER{member}"),
                    format!("fixture/member{member}"),
                );
            }
            if dumb {
                cmd.env("TERM", "dumb");
            } else {
                cmd.arg("--plain");
            }
            if quiet {
                cmd.arg("--quiet");
            }
            let out = cmd
                .args(["send", "@all Review a bounded queue 😀 漢字 مرحبا שלום"])
                .output()
                .unwrap();
            let stdout = String::from_utf8(out.stdout).unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
            if quiet {
                assert!(
                    stdout.is_empty(),
                    "--quiet must preserve its output suppression: {stdout}"
                );
                assert!(
                    stderr.is_empty(),
                    "--quiet must suppress progress: {stderr}"
                );
            } else {
                assert_eq!(stderr, "Collecting results. Press Ctrl+C to cancel.\n");
                for member in 0..6 {
                    assert!(stdout.contains(&format!("member{member}: ")), "{stdout}");
                }
                assert!(stdout.contains("Completed."), "{stdout}");
                assert!(stdout.contains("Usage: 6 calls; known cost $"), "{stdout}");
            }
            for forbidden in [
                "cursor",
                "workId",
                "messageId",
                "triggerEventId",
                "providerRequestId",
                "responseModel",
                "fixture/member",
                "[work.state]",
                "[budget.state]",
                "[usage.record]",
                "[system.notice]",
                "[user.message]",
                "\x1b",
            ] {
                assert!(!stdout.contains(forbidden), "{forbidden}: {stdout}");
                assert!(!stderr.contains(forbidden), "{forbidden}: {stderr}");
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn automatic_send_resume_preserves_the_saved_roster_like_explicit_resume() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    for explicit in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let session = squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
        let members: Vec<_> = (0..3).map(|i| serde_json::json!({
            "nick": format!("saved{i}"), "model": format!("fixture/member{i}"), "effort": null
        })).collect();
        std::fs::write(
            session.data_dir.join("session-roster.json"),
            serde_json::json!({
                "members": members, "judge": "fixture/judge", "judge_effort": "medium", "paid": true
            })
            .to_string(),
        )
        .unwrap();
        // Launch settings select six differently named members. Reusing a saved
        // session must restore its three bindings before admitting queued work.
        let mut cmd = command(root.path(), Some(&server));
        if explicit {
            cmd.args(["--resume", &session.id]);
        }
        let out = cmd
            .args(["send", "@all hello", "--no-wait", "--json"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{} {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
        let targets: Vec<String> = db
            .prepare("SELECT target FROM work ORDER BY target")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            targets,
            ["saved0", "saved1", "saved2"],
            "explicit={explicit}"
        );
    }
    assert!(
        server.chat_bodies().is_empty(),
        "no-wait must not generate replies"
    );
}
