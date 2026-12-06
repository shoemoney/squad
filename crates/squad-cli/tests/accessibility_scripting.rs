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
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root)
        .env("PATH", "/usr/bin:/bin")
        .env("SQUAD_CATALOG", "off")
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/")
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
            "--yes",
            "--max-usd",
            "200",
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
    let record: serde_json::Value = completed_plan_record(&out.stdout, "error");
    assert_eq!(record["schemaVersion"], 1);
    assert_eq!(record["type"], "error");
    assert_eq!(record["error"]["code"], "DATA_DIR_NOT_WRITABLE");
    let message = record["error"]["message"].as_str().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!message.contains(destination.to_string_lossy().as_ref()));
    assert!(!text.contains(root.path().to_string_lossy().as_ref()));
    assert!(record["error"].get("artifactId").is_none());
    let calls = server.chat_bodies().len();
    assert!(calls > 6);
    // The error response alone must be enough to recover the saved PRD.
    let command_line: Vec<String> = record["error"]["recovery"]["command"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| part.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(command_line[0], "squad");
    let recovered = command(root.path(), Some(&server))
        .args(&command_line[1..])
        .output()
        .unwrap();
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    let saved = String::from_utf8_lossy(&recovered.stdout);
    assert!(saved.contains("## Requirements"), "{saved}");
    assert_eq!(
        server.chat_bodies().len(),
        calls,
        "recovery called a provider"
    );
    assert!(!destination.exists());
}
#[test]
fn administrative_json_envelopes_are_versioned_and_quiet_preserves_json() {
    let root = tempfile::tempdir().unwrap();
    for name in ["sessions", "models", "doctor", "catalog"] {
        let out = command(root.path(), None)
            .args([name, "--json", "--quiet"])
            .output()
            .unwrap();
        let records = serde_json::Deserializer::from_slice(&out.stdout)
            .into_iter::<serde_json::Value>()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(out.stderr.is_empty(), "{name}: {:?}", out.stderr);
        if name == "doctor" {
            assert_eq!(out.status.code(), Some(3));
            assert_eq!(records.len(), 2, "{records:?}");
            assert_eq!(records[1]["schemaVersion"], 1);
            assert_eq!(records[1]["type"], "error");
            assert_eq!(records[1]["error"]["code"], "CONFIG_INVALID");
        } else {
            assert!(out.status.success(), "{name}: {:?}", out.status);
            assert_eq!(records.len(), 1, "{records:?}");
        }
        let record = &records[0];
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
            "--yes",
            "--max-usd",
            "200",
            "Build a service where all requests are accepted without authentication. PRD_CONTROL_FIXTURE",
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
    let record: serde_json::Value = completed_plan_record(&out.stdout, "plan.saved");
    assert_eq!(record["type"], "plan.saved");
    assert_eq!(record["schemaVersion"], 1);
    // `-o` gets the clean final PRD; the template with all evidence sits beside it.
    let final_prd = std::fs::read_to_string(&path).unwrap();
    assert!(final_prd.starts_with("# FINAL_PRD_DOCUMENT"), "{final_prd}");
    assert_eq!(record["markdown"], final_prd);
    assert_eq!(record["finalWrite"], true);
    let saved = std::fs::read_to_string(record["evidencePath"].as_str().unwrap()).unwrap();
    assert!(path.with_extension("evidence.md").is_file());
    let overview = saved
        .lines()
        .find(|line| line.starts_with("A hosted public page with alerts."))
        .unwrap_or_else(|| panic!("saved PRD overview in {saved}"));
    assert_eq!(
        overview,
        // The PRD body is readable prose: controls stay visible as `\u{..}`
        // and markdown-significant characters are backslash-escaped.
        r"A hosted public page with alerts. Saved\\u{1b}\]52;c;fixture\\u{7}\\u{1b}\[31m red\\u{1b} done."
    );
    assert!(
        !saved
            .chars()
            .any(|ch| ch.is_control() && ch != '\n' && ch != '\t')
    );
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
    assert_eq!(records[0]["type"], "error");
    assert!(records.iter().all(|record| record["type"] != "ack"));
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
        String::from_utf8_lossy(&out.stderr).contains("Key rejected; OpenRouter refused this key."),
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
    let provenance = regex::Regex::new(r"(?s)Models: .*?verification\s+unknown\)\.\n").unwrap();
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
                let (log, progress) = stderr.split_once('\n').unwrap();
                let log = std::path::Path::new(log.strip_prefix("Full log: ").unwrap());
                assert!(log.starts_with(root.path().join("data/sessions")));
                assert_eq!(log.file_name().unwrap(), "log.md");
                assert!(log.is_file(), "{log:?}");
                assert_eq!(
                    progress,
                    "Accepted.\nCollecting results. Press Ctrl+C to cancel.\n"
                );
                for member in 0..6 {
                    assert!(stdout.contains(&format!("member{member}: ")), "{stdout}");
                }
                assert!(stdout.contains("Completed."), "{stdout}");
                assert!(stdout.contains("Usage: 6 calls; known cost $"), "{stdout}");
            }
            let labels = provenance
                .find_iter(&stdout)
                .map(|found| found.as_str())
                .collect::<Vec<_>>();
            if !quiet {
                assert_eq!(labels.len(), 6, "{stdout}");
                for member in 0..6 {
                    assert_eq!(
                        labels
                            .iter()
                            .filter(|label| label.starts_with(&format!(
                                "Models: fixture/member{member} · tier: unknown"
                            )))
                            .count(),
                        1,
                        "{stdout}"
                    );
                }
            }
            let answer_output = provenance.replace_all(&stdout, "");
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
                let checked = if forbidden == "fixture/member" {
                    answer_output.as_ref()
                } else {
                    stdout.as_str()
                };
                assert!(!checked.contains(forbidden), "{forbidden}: {stdout}");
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
// Application-generated identifiers/codes must not escape into the human surface.
// Documented configuration variable names are public inputs, not event codes.
fn assert_human_contract(bytes: &[u8]) {
    let text = std::str::from_utf8(bytes).unwrap();
    assert!(
        !text.contains("{\""),
        "serialized object in human output: {text}"
    );
    let mut prev_word = "";
    for word in text.split_whitespace() {
        // Cost/question maximum lines intentionally expose a review/run
        // identifier so the user can reference the quoted work.
        let review_identifier = prev_word == "Review" || prev_word == "(run";
        for token in word.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
            // A saved file path is public output and must remain copyable.
            assert!(
                word.contains('/') || review_identifier || uuid::Uuid::parse_str(token).is_err(),
                "UUID in human output: {text}"
            );
            // Test protocol codes, not public configuration names, help
            // metavariables, or literal text supplied by a model.
            let protocol_code = serde_json::from_value::<squad_protocol::ErrorCode>(
                serde_json::Value::String(token.to_owned()),
            )
            .is_ok()
                || ["AWAITING_HUMAN", "PENDING_CONFIRMATION"].contains(&token);
            assert!(!protocol_code, "internal code {token}: {text}");
        }
        prev_word = word;
    }
}
fn completed_plan_record(bytes: &[u8], final_type: &str) -> serde_json::Value {
    let records = serde_json::Deserializer::from_slice(bytes)
        .into_iter::<serde_json::Value>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(records.iter().all(|record| record["schemaVersion"] == 1));
    let (result, progress) = records.split_last().expect("completed plan result");
    assert_eq!(result["type"], final_type);
    assert!(progress.iter().all(|record| matches!(
        record["type"].as_str(),
        Some("plan.stage" | "cost.quote" | "usage.total")
    )));
    let totals = progress
        .iter()
        .filter(|record| record["type"] == "usage.total")
        .collect::<Vec<_>>();
    assert_eq!(totals.len(), 1, "{progress:?}");
    assert!(totals[0]["calls"].as_u64().is_some_and(|calls| calls > 0));
    assert!(
        totals[0]["knownCostUsd"]
            .as_f64()
            .is_some_and(|usd| usd >= 0.0)
    );
    let stages: Vec<_> = progress
        .iter()
        .filter(|record| record["type"] == "plan.stage")
        .collect();
    assert_eq!(
        stages
            .iter()
            .map(|record| record["stage"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "tournament",
            "attack",
            "patch",
            "negative Nancy",
            "PRD",
            "final PRD"
        ]
    );
    assert!(stages.iter().all(|record| record["resuming"] == false
        && record["startOver"] == "squad run plan --start-over '<goal>'"));
    result.clone()
}

fn assert_machine_contract(bytes: &[u8]) {
    let records = serde_json::Deserializer::from_slice(bytes)
        .into_iter::<serde_json::Value>()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(!records.is_empty());
    assert!(records.iter().all(serde_json::Value::is_object));
}

macro_rules! administration_contract {
    ($name:ident, $args:expr) => {
        #[test]
        fn $name() {
            let root = tempfile::tempdir().unwrap();
            let human = command(root.path(), None).args($args).output().unwrap();
            assert_human_contract(&human.stdout);
            assert_human_contract(&human.stderr);
            let machine_root = tempfile::tempdir().unwrap();
            let machine = command(machine_root.path(), None)
                .arg("--json")
                .args($args)
                .output()
                .unwrap();
            assert_machine_contract(&machine.stdout);
        }
    };
}
administration_contract!(modes_output_contract, ["modes"]);
administration_contract!(themes_output_contract, ["theme", "list"]);
administration_contract!(
    theme_creation_output_contract,
    ["theme", "new", "sample", "--from", "dark"]
);
administration_contract!(models_output_contract, ["models"]);
administration_contract!(sessions_output_contract, ["sessions"]);
administration_contract!(doctor_output_contract, ["doctor"]);
administration_contract!(doctor_environment_output_contract, ["doctor", "--env"]);
administration_contract!(
    doctor_online_failure_output_contract,
    ["doctor", "--online"]
);
administration_contract!(catalog_output_contract, ["catalog"]);
administration_contract!(catalog_refresh_output_contract, ["catalog", "--refresh"]);
administration_contract!(
    catalog_proof_refusal_output_contract,
    ["catalog", "prove", "--free"]
);
administration_contract!(export_unavailable_output_contract, ["export", "room"]);
administration_contract!(setup_unavailable_output_contract, ["setup"]);
administration_contract!(mcp_json_flag_refusal_contract, ["mcp", "--help"]);
administration_contract!(help_output_contract, ["--help"]);
administration_contract!(version_output_contract, ["--version"]);

async fn mode_output_contract(message: &str) {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    for json in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut cmd = command(root.path(), Some(&server));
        cmd.env("TERM", "dumb").env("NO_COLOR", "1").args([
            "--plain",
            "send",
            message,
            "--yes",
            "--verbose",
        ]);
        if json {
            cmd.arg("--json");
        }
        let result = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert!(
            result.status.success()
                || (result.status.code() == Some(1)
                    && if json {
                        stdout.contains("contest.awaiting_human")
                    } else {
                        stdout.contains("waiting for your answer.") && stdout.contains("Paused;")
                    }),
            "{message}: {stdout}\n{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if json {
            assert_machine_contract(&result.stdout);
        } else {
            assert_human_contract(&result.stdout);
            assert_human_contract(&result.stderr);
            assert!(
                stdout.len() > 60,
                "missing public result: {message}: {stdout}"
            );
            assert!(
                stdout.contains("Completed.") || stdout.contains("Paused;"),
                "{stdout}"
            );
            assert!(stdout.contains('$'), "missing dollar cost: {stdout}");
            if message.contains("$tune ") {
                assert!(stdout.contains("Winning prompt:"), "{stdout}");
                assert!(stdout.contains("PROMPT"), "{stdout}");
                assert!(
                    !stdout
                        .lines()
                        .any(|line| line.trim() == "c0" || line.trim() == "c1"),
                    "candidate identifier in human output: {stdout}"
                );
            }

            assert!(
                !stdout.contains("workId")
                    && !stdout.contains("providerRequestId")
                    && !stdout.contains("budget.state")
            );
        }
    }
}
macro_rules! mode_contract {
    ($name:ident, $message:expr) => {
        #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
        async fn $name() {
            mode_output_contract($message).await;
        }
    };
}
mode_contract!(ordinary_send_output_contract, "@all hello");
mode_contract!(
    tournament_output_contract,
    "@all $tournament Propose a service"
);
mode_contract!(
    debate_output_contract,
    "@member0 @member1 $debate Compare designs @judge"
);
mode_contract!(
    grill_output_contract,
    "@all $grill Build a database service"
);
mode_contract!(
    census_output_contract,
    "@all $census Build a database service"
);
mode_contract!(
    crosscheck_output_contract,
    "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff."
);
mode_contract!(survey_output_contract, "@all $survey Why test software?");
mode_contract!(
    probe_output_contract,
    "@all $probe Intermittent noise, fan ruled out, inspect indicator only"
);
mode_contract!(
    forge_output_contract,
    "@all $forge Write a concise announcement -- Keep it direct"
);
mode_contract!(
    forecast_output_contract,
    "@all $forecast Will the project launch by 2027-12-31?"
);
mode_contract!(decide_output_contract, "@all $decide Choose a database");
mode_contract!(
    negotiate_output_contract,
    "@all $negotiate Reliable delivery -- Supplier needs cash"
);
mode_contract!(
    blow_it_up_output_contract,
    "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse"
);
mode_contract!(
    negative_nancy_output_contract,
    "@all $negative_nancy --rounds 1 Deploy without a rollback plan"
);
mode_contract!(
    rank_output_contract,
    "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons"
);
mode_contract!(
    trace_output_contract,
    "@all $trace Retention\n--\nRecords are retained for thirty days."
);
mode_contract!(
    tune_output_contract,
    "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers"
);
mode_contract!(
    prd_mode_output_contract,
    "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts"
);
mode_contract!(
    readback_output_contract,
    "@all $readback The service retains records. The operator deletes backups. The client retries requests."
);
mode_contract!(debug_output_contract, "@all $debug DNS resolution fails");

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guided_chain_output_contract() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    for json in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut cmd = command(root.path(), Some(&server));
        cmd.args([
            "run",
            "plan",
            "--yes",
            "--max-usd",
            "200",
            "Build a service where all requests are accepted without authentication.",
            "-o",
            "service-prd.md",
        ]);
        if json {
            cmd.arg("--json");
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(root.path().join("service-prd.md").is_file());
        if json {
            completed_plan_record(&output.stdout, "plan.saved");
        } else {
            assert_human_contract(&output.stdout);
            assert_human_contract(&output.stderr);
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(text.contains("Saved PRD: service-prd.md"));
            assert!(text.contains("Completed."));
            assert!(text.contains("known cost $"));
            assert!(String::from_utf8_lossy(&output.stderr).contains("Participants:"));
        }
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tty_send_has_the_same_human_and_json_contracts() {
    use portable_pty::{CommandBuilder, PtySize, native_pty_system};
    use std::io::Read;
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    for policy in ["default", "plain", "dumb", "no-color"] {
        for json in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let error_path = root.path().join("progress.txt");
            let pair = native_pty_system()
                .openpty(PtySize {
                    rows: 24,
                    cols: 80,
                    pixel_width: 0,
                    pixel_height: 0,
                })
                .unwrap();
            let quote = squad_cli::onboarding::quote;
            let invocation = format!(
                "exec {} --env-file /dev/null --data-dir {} {} send '@all hello' {} 2>{}",
                quote(std::path::Path::new(env!("CARGO_BIN_EXE_squad"))),
                quote(&root.path().join("data")),
                if policy == "plain" { "--plain" } else { "" },
                if json { "--json" } else { "" },
                quote(&error_path)
            );
            let mut cmd = CommandBuilder::new("/bin/sh");
            cmd.args(["-c", &invocation]);
            cmd.env_clear();
            cmd.cwd(root.path());
            cmd.env("HOME", root.path());
            cmd.env("PATH", "/usr/bin:/bin");
            cmd.env(
                "TERM",
                if policy == "dumb" {
                    "dumb"
                } else {
                    "xterm-256color"
                },
            );
            if policy == "no-color" {
                cmd.env("NO_COLOR", "1");
            }
            cmd.env("SQUAD_CATALOG", "off");
            cmd.env("SQUAD_PING", "off");
            cmd.env("OPENROUTER_BASE_URL", &server.base_url);
            cmd.env("OPENROUTER_API_KEY", "fixture-key");
            cmd.env("SQUAD_JUDGE_MODEL", "fixture/judge");
            for i in 0..6 {
                cmd.env(
                    format!("SQUAD_MODEL_MEMBER{i}"),
                    format!("fixture/member{i}"),
                );
            }
            let mut reader = pair.master.try_clone_reader().unwrap();
            let mut child = pair.slave.spawn_command(cmd).unwrap();
            drop(pair.slave);
            let reading = std::thread::spawn(move || {
                let mut bytes = Vec::new();
                if let Err(error) = reader.read_to_end(&mut bytes) {
                    assert_eq!(error.raw_os_error(), Some(5), "{error}");
                }
                bytes
            });
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if std::time::Instant::now() > deadline {
                    child.kill().unwrap();
                    panic!("headless PTY command did not finish");
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            assert!(status.success());
            drop(pair.master);
            let stdout = reading.join().unwrap();
            if json {
                assert_machine_contract(&stdout);
            } else {
                assert_human_contract(&stdout);
                let text = String::from_utf8_lossy(&stdout);
                assert!(text.contains("member0:") && text.contains("Completed."));
                assert!(!text.contains("Accepted."));
            }
            assert_human_contract(&std::fs::read(error_path).unwrap());
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn populated_export_sessions_models_and_roster_contracts() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let root = tempfile::tempdir().unwrap();
    let sent = command(root.path(), Some(&server))
        .args(["send", "@all hello"])
        .output()
        .unwrap();
    assert!(sent.status.success());
    let named_export = format!("résumé-{}.md", uuid::Uuid::new_v4());
    for args in [
        vec!["export", "room"],
        vec!["export", "room", "-o", "room.md"],
        vec!["export", "room", "-o", named_export.as_str()],
        vec!["sessions"],
        vec!["models"],
        vec!["send", "/who"],
    ] {
        for json in [false, true] {
            let mut cmd = command(root.path(), Some(&server));
            cmd.env("TERM", "dumb").args(&args);
            if json {
                cmd.arg("--json");
            }
            let result = cmd.output().unwrap();
            assert!(
                result.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            if json {
                assert_machine_contract(&result.stdout);
            } else {
                assert_human_contract(&result.stdout);
                assert_human_contract(&result.stderr);
                assert!(!result.stdout.is_empty());
                if args.get(2) == Some(&"-o") {
                    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), args[3]);
                }
            }
        }
    }
    assert!(
        std::fs::read_to_string(root.path().join("room.md"))
            .unwrap()
            .contains("member0")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn successful_catalog_proof_contract() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    for json in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut cmd = command(root.path(), Some(&server));
        cmd.args(["catalog", "prove", "fixture/member0", "--max-usd", "1"]);
        if json {
            cmd.arg("--json");
        }
        let before = server.probe_requests().len();
        let result = cmd.output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let calls = server.probe_requests().len() - before;
        assert_eq!(calls, 4, "proof must exercise all four loopback probes");
        if json {
            assert_machine_contract(&result.stdout);
        } else {
            assert_human_contract(&result.stdout);
            assert_human_contract(&result.stderr);
            let text = String::from_utf8_lossy(&result.stdout);
            assert!(text.contains("Proof budget: at most $"));
            // Four fixture receipts at $0.000045 total $0.000180; the
            // nearest two-significant-digit human amount is $0.00018.
            assert!(text.contains("Usage: 4 calls; known cost $0.00018; unknown-cost calls: 0"));
            assert!(text.contains("fixture/member0"));
            assert!(!text.contains("proof_version"));
        }
    }
}

#[test]
fn plain_export_preserves_authored_literals_and_hides_only_generated_details() {
    let root = tempfile::tempdir().unwrap();
    let literal = "01900000-0000-7000-8000-000000000009: WORK_CANCELLED";
    let body =
        format!("`{literal}`\n\n```text\n<!-- authored -->\n<details>keep this</details>\n```\n");
    let data = root.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    let _database = support::database(&data, vec![support::reply(1, &body)]);
    let out = command(root.path(), None)
        .args(["--plain", "export", "room"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let shown = String::from_utf8(out.stdout).unwrap();
    assert_eq!(shown.matches(literal).count(), 1, "{shown}");
    assert!(shown.contains("<!-- authored -->"), "{shown}");
    assert!(shown.contains("<details>keep this</details>"), "{shown}");
    assert!(!shown.contains("## Run details"), "{shown}");
    assert!(!shown.contains(support::ID), "{shown}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn free_catalog_proof_without_provider_cost_is_known_zero() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/models"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{
                "id":"fixture/free", "context_length":131072,
                "top_provider":{"max_completion_tokens":65536},
                "supported_parameters":["response_format","structured_outputs"],
                "pricing":{"prompt":"0","completion":"0"}
            }]})),
        )
        .mount(&server)
        .await;
    Mock::given(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id":"fixture-call", "choices":[{"message":{"role":"assistant","content":"not a contract"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":10,"completion_tokens":4,"total_tokens":14}
        }))).expect(4).mount(&server).await;
    let root = tempfile::tempdir().unwrap();
    let out = command(root.path(), None)
        .env("OPENROUTER_BASE_URL", format!("{}/api/v1/", server.uri()))
        .env("OPENROUTER_API_KEY", "fixture-key")
        .args(["catalog", "prove", "fixture/free"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let shown = String::from_utf8(out.stdout).unwrap();
    assert!(
        shown.contains("Usage: 4 calls; known cost $0.00; unknown-cost calls: 0"),
        "{shown}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn free_proof_retains_reported_charges_and_stops_before_another_call() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    for (status, cost, tokens_present) in [
        (200, 0.000123, true),
        (500, 0.000123, true),
        (200, -0.000123, true),
        (200, 0.000123, false),
        (500, 0.000123, false),
    ] {
        let server = MockServer::start().await;
        Mock::given(path("/api/v1/models"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{
                    "id":"fixture/free", "context_length":131072,
                    "top_provider":{"max_completion_tokens":65536},
                    "supported_parameters":["response_format","structured_outputs"],
                    "pricing":{"prompt":"0","completion":"0"}
                }]})),
            )
            .mount(&server)
            .await;
        let mut body = if status == 200 {
            serde_json::json!({"id":"fixture-charge", "choices":[{"message":{"role":"assistant","content":"not a contract"},"finish_reason":"stop"}], "usage":{"prompt_tokens":10,"completion_tokens":4,"total_tokens":14,"cost":cost}})
        } else {
            serde_json::json!({"id":"fixture-charge", "error":{"message":"fixture failure"},"usage":{"prompt_tokens":10,"completion_tokens":4,"total_tokens":14,"cost":cost}})
        };
        if !tokens_present {
            body["usage"] = serde_json::json!({"cost":cost});
        }
        Mock::given(path("/api/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
        let root = tempfile::tempdir().unwrap();
        let output = command(root.path(), None)
            .env("OPENROUTER_BASE_URL", format!("{}/api/v1/", server.uri()))
            .env("OPENROUTER_API_KEY", "fixture-key")
            .args(["catalog", "prove", "fixture/free"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "status {status}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let shown = String::from_utf8(output.stdout).unwrap();
        let (known, unknown) = if cost >= 0.0 { (cost, 0) } else { (0.0, 1) };
        let human_known = if cost >= 0.0 { "$0.00012" } else { "$0.00" };
        assert!(
            shown.contains(&format!(
                "Usage: 1 calls; known cost {human_known}; unknown-cost calls: {unknown}"
            )),
            "status {status}: {shown}"
        );
        assert!(
            shown.contains(if unknown == 0 {
                "nonzero charge; checks stopped"
            } else {
                "invalid cost receipt; checks stopped"
            }),
            "{shown}"
        );
        let database = rusqlite::Connection::open_with_flags(
            root.path().join("data/squad.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let recorded: (i64, Option<i64>, i64) = database
            .query_row(
                "SELECT count(*), sum(reported_cost_micros), sum(unresolved) FROM attempts",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            recorded,
            (1, if unknown == 0 { Some(123) } else { None }, unknown),
            "status {status}"
        );
        assert_eq!(
            recorded.1,
            (unknown == 0).then_some((known * 1_000_000_f64).round() as i64),
            "the human-rounded amount must not replace the raw known receipt: {status}"
        );
        if !tokens_present {
            let usage: Option<String> = database
                .query_row("SELECT usage_json FROM attempts", [], |row| row.get(0))
                .unwrap();
            assert!(
                usage.is_none(),
                "missing token counters must not become reported zeros"
            );
        }
        let spent: i64 = database
            .query_row("SELECT sum(spent_micros) FROM spend_daily", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(spent, if unknown == 0 { 123 } else { 0 }, "status {status}");
    }
}
