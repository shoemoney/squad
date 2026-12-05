use clap::Parser;
use squad_cli::{args::Cli, sessions};
use std::{
    path::Path,
    process::{Command, Output},
};

fn invoke(root: &Path, args: &[&str], key: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("OPENROUTER_API_KEY", key)
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/")
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .args(args)
        .output()
        .unwrap()
}
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
#[test]
fn newer_root_store_refusal_names_the_store_and_compatible_recovery_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("data");
    std::fs::create_dir(&root).unwrap();
    let path = root.join("squad.db");
    let version = squad_store::schema::CURRENT_VERSION;
    let recovery = root.join(format!(
        "squad.db.recovery-v{version}-before-v{}.db",
        version + 1
    ));
    for (path, version) in [(&path, version + 1), (&recovery, version)] {
        let db = rusqlite::Connection::open(path).unwrap();
        db.pragma_update(None, "user_version", version).unwrap();
    }
    let original = std::fs::read(&path).unwrap();
    let copy = std::fs::read(&recovery).unwrap();

    let out = invoke(
        tmp.path(),
        &["send", "@all hello", "--json"],
        "offline-fixture-key",
    );
    assert!(!out.status.success());
    let diagnostic = text(&out);
    assert!(diagnostic.contains(path.to_str().unwrap()), "{diagnostic}");
    assert!(
        diagnostic.contains(recovery.to_str().unwrap()),
        "{diagnostic}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(std::fs::read(&recovery).unwrap(), copy);
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 2);
}

#[test]
fn failed_terminal_start_leaves_no_session() {
    let tmp = tempfile::tempdir().unwrap();
    let out = invoke(tmp.path(), &[], "offline-fixture-key");
    assert!(text(&out).contains("terminal"));
    assert!(!tmp.path().join("data/sessions").exists());
}
#[test]
fn data_path_error_precedes_session_storage_error() {
    for obstacle in [
        "root-file",
        "sessions-file",
        "index-directory",
        "store-directory",
        "session-file",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("data");
        match obstacle {
            "root-file" => std::fs::write(&root, "file").unwrap(),
            "sessions-file" => {
                std::fs::create_dir(&root).unwrap();
                std::fs::write(root.join("sessions"), "file").unwrap();
            }
            "index-directory" => {
                std::fs::create_dir_all(root.join("sessions.db")).unwrap();
            }
            _ => {
                let session = sessions::select(&root, None, true).unwrap();
                if obstacle == "store-directory" {
                    let db = session.data_dir.join("squad.db");
                    std::fs::remove_file(&db).unwrap();
                    std::fs::create_dir(&db).unwrap();
                } else {
                    std::fs::remove_dir_all(&session.data_dir).unwrap();
                    std::fs::write(&session.data_dir, "file").unwrap();
                }
            }
        }
        let out = invoke(
            tmp.path(),
            &["send", "@all hello", "--json"],
            "offline-fixture-key",
        );
        let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            record["error"]["code"], "DATA_DIR_NOT_WRITABLE",
            "{obstacle}: {record}"
        );
        assert_eq!(out.status.code(), Some(4));
    }
}

#[test]
fn invalid_resume_words_are_values() {
    for id in ["abc", "not-a-session", "@bad", "/bad", "id with space"] {
        assert_eq!(
            Cli::try_parse_from(["squad", "-r", id])
                .unwrap()
                .resume
                .as_deref(),
            Some(id)
        );
    }
}
#[test]
fn bad_keys_fail_offline_without_echoing_them() {
    let tmp = tempfile::tempdir().unwrap();
    for key in [
        "your-key-here",
        "sk-or-invalid space",
        "sk-or-invalid\tcontrol",
    ] {
        let out = invoke(tmp.path(), &["doctor"], key);
        assert!(!out.status.success(), "{}", text(&out));
        assert!(text(&out).contains("placeholder or contains whitespace/control"));
        assert!(!text(&out).contains(key));
    }
}
#[test]
fn offline_doctor_does_not_claim_key_works() {
    let tmp = tempfile::tempdir().unwrap();
    let out = invoke(tmp.path(), &["doctor"], "offline-fixture-key");
    let text = text(&out);
    assert!(!text.contains("You're ready"));
    assert!(text.contains("squad doctor --online"));
    assert!(text.contains("sk-or-"));
}
#[test]
fn damaged_sessions_remain_discoverable_and_actionable() {
    let tmp = tempfile::tempdir().unwrap();
    let session = sessions::select(tmp.path(), None, true).unwrap();
    std::fs::write(session.data_dir.join("squad.db"), "not sqlite").unwrap();
    let error = sessions::select(tmp.path(), Some(&session.id), true).unwrap_err();
    assert!(error.message.contains("damaged"), "{}", error.message);
    assert!(error.message.contains(&session.id));
    assert!(error.message.contains("squad.db"));
    assert!(error.message.contains("restore"));
    std::fs::remove_file(tmp.path().join("sessions.db")).unwrap();
    let rows = sessions::list(tmp.path()).unwrap();
    let row = serde_json::to_value(&rows[0]).unwrap();
    assert_eq!(row["id"], session.id);
    assert_eq!(row["damaged"], true);
}
#[test]
fn catalog_auth_refusal_has_key_fix() {
    for status in [401, 403] {
        let text = squad_cli::explain::human(
            squad_protocol::ErrorCode::MODEL_CATALOG_UNAVAILABLE,
            &format!("MODEL_RESOLUTION_FAILED catalog: OpenRouter transport: Http({status})"),
            "squad",
        );
        assert!(text.contains("key was refused"), "{text}");
        assert!(!text.contains("usually temporary"));
    }
}
#[test]
fn base_url_directory_is_normalized() {
    let tmp = tempfile::tempdir().unwrap();
    let env = std::collections::BTreeMap::from([
        ("HOME".into(), tmp.path().to_string_lossy().into_owned()),
        ("OPENROUTER_API_KEY".into(), "offline-fixture-key".into()),
        (
            "OPENROUTER_BASE_URL".into(),
            "http://127.0.0.1:1/api/v1".into(),
        ),
    ]);
    let options = squad_protocol::config::LoadOptions::from_environment(tmp.path().into(), &env);
    let cfg = squad_protocol::config::EffectiveEnvironment::load(&options, &env)
        .validate(&options)
        .unwrap();
    assert!(cfg.openrouter_base_url.ends_with('/'));
}
#[test]
fn fresh_send_allocates_a_session_before_provider_resolution() {
    let tmp = tempfile::tempdir().unwrap();
    let out = invoke(
        tmp.path(),
        &["send", "@all hello", "--json"],
        "offline-fixture-key",
    );
    assert!(!text(&out).contains("SESSION_NOT_FOUND"), "{}", text(&out));
    assert_eq!(sessions::list(&tmp.path().join("data")).unwrap().len(), 1);
}
#[tokio::test]
async fn mcp_config_errors_keep_the_next_step() {
    let backend = squad_cli::mcp::backend::Backend::new(
        Err("SQUAD_ROUNDS must be an integer from 1 to 20.".into()),
        false,
    );
    let error = backend.roster().await.unwrap_err();
    assert!(error.message.contains("SQUAD_ROUNDS"), "{}", error.message);
    assert!(error.message.contains("Fix:"));
}
#[test]
fn mcp_startup_errors_have_specific_remedies() {
    for (message, expected) in [
        ("MCP public URL must use HTTPS", "--public-url"),
        ("MCP public URL must include a hostname", "--public-url"),
        ("MCP OAuth issuer must be an HTTPS URL", "--oauth-issuer"),
        ("could not fetch MCP OAuth provider metadata", "issuer"),
        ("could not fetch MCP OAuth signing keys", "issuer"),
        ("MCP shutdown timed out", "restart"),
    ] {
        let text =
            squad_cli::explain::human(squad_protocol::ErrorCode::UNAVAILABLE, message, "squad mcp");
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("close any other Squad"));
    }
}
#[test]
fn cwd_dotenv_failure_explains_override() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join(".env"), "invalid syntax").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", tmp.path())
        .current_dir(tmp.path())
        .arg("doctor")
        .output()
        .unwrap();
    let text = text(&out);
    assert!(
        text.contains("Working-directory environment file:"),
        "{text}"
    );
    assert!(text.contains("--env-file overrides"));
}
#[test]
fn json_records_publish_schema_version() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let mut output = squad_cli::output::Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    };
    output
        .record(serde_json::json!({"type":"command.result","result":{"answer":42}}))
        .unwrap();
    output
        .error(
            None,
            squad_protocol::ErrorCode::INVALID_COMMAND,
            "fixture failure",
            false,
        )
        .unwrap();
    let records: Vec<serde_json::Value> = String::from_utf8(stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records.len(), 2);
    for record in &records {
        assert_eq!(record["schemaVersion"], 1, "{record}");
    }
    assert_eq!(records[0]["result"]["answer"], 42);
    assert_eq!(records[1]["error"]["code"], "INVALID_COMMAND");
    assert!(stderr.is_empty());
}

#[test]
fn json_usage_errors_are_records() {
    let tmp = tempfile::tempdir().unwrap();
    for args in [
        &["send", "--json"][..],
        &["sessions", "--json", "--bad"][..],
        &[
            "send",
            "@all hi",
            "--json",
            "--quote",
            "1,2,3,4,5,6,7,8,9,10,11,12,13",
        ][..],
    ] {
        let out = invoke(tmp.path(), args, "offline-fixture-key");
        let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(value["type"], "error");
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(out.status.code(), Some(2));
    }
}

#[test]
fn help_and_env_reference_cover_operational_choices() {
    use clap::CommandFactory;
    let mut cmd = Cli::command();
    assert!(cmd.render_long_help().to_string().contains("Exit codes:"));
    let mcp = cmd
        .find_subcommand_mut("mcp")
        .unwrap()
        .render_long_help()
        .to_string();
    assert!(mcp.contains("https://squad.example/mcp"));
    let docs = include_str!("../src/env-help.md");
    for setting in [
        "SQUAD_CENSUS_PASSES",
        "SQUAD_ALIAS_CACHE_TTL_SECONDS",
        "SQUAD_THEME",
        "SQUAD_MOUSE",
    ] {
        assert!(docs.contains(setting), "{setting}");
    }
}
#[test]
fn export_keeps_domain_error_remedy() {
    let temp = tempfile::tempdir().unwrap();
    sessions::select(&temp.path().join("data"), None, true).unwrap();
    let out = invoke(
        temp.path(),
        &[
            "export",
            "tournament",
            "01900000-0000-7000-8000-000000000001",
        ],
        "offline-fixture-key",
    );
    let text = text(&out);
    assert!(!out.status.success());
    assert!(!text.contains("rerun the command"), "{text}");
}
#[test]
fn mcp_describes_automatic_paid_work_and_budget_defaults() {
    for text in [
        include_str!("../src/mcp/mod.rs"),
        include_str!("../../../docs/mcp.md"),
    ] {
        for term in [
            "SQUAD_DEBATE_CONFIRM_USD",
            "$2",
            "SQUAD_DAILY_MAX_USD",
            "$150",
            "automatically",
            "estimatedUsd",
        ] {
            assert!(text.contains(term), "missing {term}");
        }
    }
}

mod support;
#[tokio::test]
async fn json_failure_has_an_error_record() {
    let room = support::FakeRoom::default();
    room.progress.set(squad_cli::room_api::Progress::Failed);
    let (code, output, _) =
        support::send(&room, &support::args("@all hello", true, false), None).await;
    assert_eq!(code, 5);
    assert!(
        output
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .any(|v| v["type"] == "error"),
        "{output}"
    );
}
#[tokio::test]
async fn json_never_calls_confirmation_callback() {
    use squad_protocol::*;
    let room = support::FakeRoom::default();
    room.results
        .borrow_mut()
        .push_back(RequestResult::PendingConfirmation {
            request_id: support::ID.parse().unwrap(),
            preflight: support::preflight(ContestKind::Tournament),
            cursor: Cursor::new(1).unwrap(),
        });
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut output = squad_cli::output::Output {
        quiet: false,
        json: true,
        stdout: &mut stdout,
        stderr: &mut stderr,
    };
    squad_cli::send::run_until(
        &room,
        &support::args("@all hello", true, false),
        &mut output,
        || panic!("JSON must never prompt"),
        std::future::pending(),
    )
    .await
    .unwrap();
}

#[cfg(unix)]
#[test]
fn permission_failures_name_data_path_and_setting() {
    use std::os::unix::fs::PermissionsExt;
    if Command::new("id").arg("-u").output().unwrap().stdout == b"0\n" {
        return;
    }
    for target in [
        "root",
        "index-lock",
        "index-db",
        "store",
        "inaccessible-session",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("data");
        let session = sessions::select(&root, None, true).unwrap();
        let path = match target {
            "root" => root.clone(),
            "index-lock" => root.join("sessions.lock"),
            "index-db" => root.join("sessions.db"),
            "inaccessible-session" => session.data_dir.clone(),
            _ => session.data_dir.join("squad.db"),
        };
        std::fs::set_permissions(
            &path,
            std::fs::Permissions::from_mode(if target == "inaccessible-session" {
                0
            } else if path.is_dir() {
                0o500
            } else {
                0o400
            }),
        )
        .unwrap();
        let out = invoke(
            tmp.path(),
            &["send", "@all hello", "--json"],
            "offline-fixture-key",
        );
        std::fs::set_permissions(
            &path,
            std::fs::Permissions::from_mode(if path.is_dir() { 0o700 } else { 0o600 }),
        )
        .unwrap();
        let record: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            record["error"]["code"], "DATA_DIR_NOT_WRITABLE",
            "{target}: {record}"
        );
        assert!(
            record["error"]["message"]
                .as_str()
                .unwrap()
                .contains("--data-dir")
        );
    }
}
#[test]
fn missing_store_is_listed_with_id_path_and_recovery() {
    let tmp = tempfile::tempdir().unwrap();
    let session = sessions::select(&tmp.path().join("data"), None, true).unwrap();
    std::fs::remove_file(session.data_dir.join("squad.db")).unwrap();
    let out = invoke(tmp.path(), &["sessions", "--json"], "offline-fixture-key");
    assert!(out.status.success(), "{}", text(&out));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["schemaVersion"], 1);
    assert_eq!(value["sessions"][0]["id"], session.id);
    assert_eq!(value["sessions"][0]["damaged"], true);
    assert!(out.stderr.is_empty(), "{}", text(&out));
    let diagnostic = value["sessions"][0]["diagnostic"].as_str().unwrap();
    assert!(diagnostic.contains(&session.id));
    assert!(diagnostic.contains(session.data_dir.join("squad.db").to_str().unwrap()));
    assert!(diagnostic.contains("Restore (recommended):"));
    assert!(diagnostic.contains("Start fresh:"));
}
#[tokio::test]
async fn fresh_mcp_completes_handshake_without_provider_io() {
    use std::process::Stdio;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let tmp = tempfile::tempdir().unwrap();
    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", tmp.path())
        .env("OPENROUTER_API_KEY", "offline-fixture-key")
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/")
        .current_dir(tmp.path())
        .args(["--env-file", "/dev/null", "--data-dir", "data", "mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
    stdin.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\",\"capabilities\":{},\"clientInfo\":{\"name\":\"fixture\",\"version\":\"1\"}}}\n").await.unwrap();
    let line = squad_test_support::timeout(
        std::time::Duration::from_secs(10),
        "ux_r4_cli.rs::fresh_mcp_completes_handshake_without_provider_io initialize response",
        stdout.next_line(),
    )
    .await
    .unwrap()
    .unwrap()
    .expect("initialize response");
    let response: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(response["result"]["serverInfo"]["name"], "squad");
    drop(stdin);
    squad_test_support::timeout(
        std::time::Duration::from_secs(10),
        "ux_r4_cli.rs::fresh_mcp_completes_handshake_without_provider_io exit after stdin close",
        child.wait(),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(sessions::list(&tmp.path().join("data")).unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn provider_start_failure_in_real_terminal_leaves_no_session() {
    use portable_pty::{CommandBuilder, PtySize, native_pty_system};
    use std::{
        io::{Read, Write},
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
        time::Duration,
    };
    let tmp = tempfile::tempdir().unwrap();
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_squad"));
    command.env_clear();
    for (key, value) in squad_test_support::isolated_process_environment() {
        command.env(key, value);
    }
    command.env("SQUAD_PING", "off");
    // Exercise configured startup failure, rather than fresh-key model setup.
    for (nick, model) in squad_protocol::config::DEFAULT_MODELS {
        command.env(format!("SQUAD_MODEL_{nick}"), model);
    }
    command.cwd(tmp.path());
    command.env("HOME", tmp.path());
    command.env("TERM", "xterm-256color");
    command.env("OPENROUTER_API_KEY", "offline-fixture-key");
    command.env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/");
    command.args(["--env-file", "/dev/null", "--data-dir", "data"]);
    let mut child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().unwrap();
    let mut writer = pair.master.take_writer().unwrap();
    let notice_ready = Arc::new(AtomicBool::new(false));
    let observed_notice = notice_ready.clone();
    let draining = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut terminal = vt100::Parser::new(
            std::num::NonZeroU16::new(24).unwrap(),
            std::num::NonZeroU16::new(100).unwrap(),
            0,
        );
        let mut buffer = [0; 4096];
        while let Ok(count) = reader.read(&mut buffer) {
            if count == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..count]);
            terminal.process(&buffer[..count]);
            if terminal.screen().contents().contains("Enter to continue") {
                observed_notice.store(true, Ordering::Release);
            }
        }
        bytes
    });
    let deadline = squad_test_support::Deadline::new(
        Duration::from_secs(15),
        "ux_r4_cli.rs::provider_start_failure_in_real_terminal_leaves_no_session exit",
    );
    let mut acknowledged_notice = false;
    let status = loop {
        if !acknowledged_notice && notice_ready.load(Ordering::Acquire) {
            writer.write_all(b"\r").unwrap();
            writer.flush().unwrap();
            acknowledged_notice = true;
        }
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if deadline.expired() {
            child.kill().unwrap();
            child.wait().unwrap();
            deadline.check(format!(
                "failed startup did not exit; notice ready={}, acknowledged={acknowledged_notice}",
                notice_ready.load(Ordering::Acquire)
            ));
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    drop(writer);
    drop(pair.master);
    let bytes = draining.join().unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        acknowledged_notice,
        "default roster notice was not displayed: {text}"
    );
    assert!(!status.success(), "{text}");
    assert!(text.contains("model list"), "{text}");
    assert!(
        sessions::list(&tmp.path().join("data")).unwrap().is_empty(),
        "{text}"
    );
}
#[test]
fn doctor_summary_does_not_point_below_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let out = invoke(tmp.path(), &["doctor", "--online"], "");
    let text = text(&out);
    let last = text.lines().last().unwrap();
    assert!(!last.contains("below"), "{last}");
    assert!(text.contains("Online checks: SKIPPED"), "{text}");
}

#[tokio::test]
async fn mcp_preserves_lock_owner_and_redacts_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let key = "sk-or-offline-redaction-value";
    let env = std::collections::BTreeMap::from([
        ("HOME".into(), tmp.path().to_string_lossy().into_owned()),
        ("OPENROUTER_API_KEY".into(), key.into()),
        (
            "OPENROUTER_BASE_URL".into(),
            "http://127.0.0.1:1/api/v1/".into(),
        ),
    ]);
    let mut options =
        squad_protocol::config::LoadOptions::from_environment(tmp.path().into(), &env);
    options.data_dir = Some(tmp.path().join("data"));
    let config = squad_protocol::config::EffectiveEnvironment::load(&options, &env)
        .validate(&options)
        .unwrap();
    std::fs::create_dir_all(&config.data_dir).unwrap();
    let _lock =
        squad_store::room_lock::RoomLock::acquire(&config.data_dir.join("main.lock")).unwrap();
    let backend = squad_cli::mcp::backend::Backend::new(Ok(config.clone()), false);
    let error = backend.roster().await.unwrap_err();
    assert!(
        error
            .message
            .contains(&format!("pid {}", std::process::id())),
        "{}",
        error.message
    );
    assert!(error.message.contains("Fix: close"), "{}", error.message);
    let mut config = config;
    config.data_dir = tmp.path().join(key);
    std::fs::write(&config.data_dir, "file").unwrap();
    let backend = squad_cli::mcp::backend::Backend::new(Ok(config), false);
    let error = backend.roster().await.unwrap_err();
    assert!(!error.message.contains(key));
    assert!(error.message.contains("[REDACTED]"), "{}", error.message);
}

#[tokio::test]
async fn automatic_mcp_start_already_returns_cost_estimates() {
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    let provider = MockServer::start().await;
    let catalog: Vec<_> = ["fixture/model", "fixture/judge"]
        .into_iter()
        .map(|id| {
            json!({
                "id": id, "context_length": 2_000_000,
                "top_provider": {"max_completion_tokens": 100_000},
                "supported_parameters": ["reasoning", "response_format", "structured_outputs"],
                "pricing": {"prompt": "0.000000001", "completion": "0.000000002"}
            })
        })
        .collect();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":catalog})))
        .mount(&provider)
        .await;
    let tmp = tempfile::tempdir().unwrap();
    let env = std::collections::BTreeMap::from([
        ("HOME".into(), tmp.path().to_string_lossy().into_owned()),
        ("OPENROUTER_API_KEY".into(), "offline-fixture-key".into()),
        ("SQUAD_PING".into(), "off".into()),
        (
            "OPENROUTER_BASE_URL".into(),
            format!("{}/api/v1/", provider.uri()),
        ),
        ("SQUAD_MODEL_A".into(), "fixture/model".into()),
        ("SQUAD_MODEL_B".into(), "fixture/model".into()),
        ("SQUAD_MODEL_C".into(), "fixture/model".into()),
        ("SQUAD_JUDGE_MODEL".into(), "fixture/judge".into()),
    ]);
    let options = squad_protocol::config::LoadOptions::from_environment(tmp.path().into(), &env);
    let config = squad_protocol::config::EffectiveEnvironment::load(&options, &env)
        .validate(&options)
        .unwrap();
    assert_eq!(config.budget.debate_confirm_usd, 2.0);
    assert_eq!(config.budget.daily_max_usd, 150.0);
    let backend = squad_cli::mcp::backend::Backend::new(Ok(config), false);
    let result = backend
        .start_tournament(squad_cli::mcp::types::StartArgs {
            max_usd: None,
            entry_tokens: None,
            jury: None,
            prompt: "Propose a test plan".into(),
            participants: None,
            request_id: None,
            confirm: false,
        })
        .await
        .unwrap();
    assert_ne!(result["status"], "pending_confirmation", "{result}");
    assert!(result["estimatedUsd"].as_f64().unwrap() > 0.0, "{result}");
    assert!(result["reservedUsd"].as_f64().unwrap() > 0.0, "{result}");
    backend.shutdown().await.unwrap();
}

#[test]
fn failed_start_retains_probe_attempts_and_budget_records_without_events() {
    for ledger in ["spent", "reserved", "unknown", "attempt"] {
        let tmp = tempfile::tempdir().unwrap();
        let session = sessions::select(tmp.path(), None, true).unwrap();
        let path = session.data_dir.join("squad.db");
        let mut db = squad_store::open(&path).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let events: i64 = db
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(events, 0);
        if ledger == "attempt" {
            db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,outcome,unresolved) VALUES (?,1,1,'a','probe:a','fixture/model','2026-11-29','2026-11-29T00:00:00Z','unknown',1)", [support::ID]).unwrap();
        } else {
            db.execute(
                "INSERT INTO spend_daily VALUES ('2026-11-29',?,?,?)",
                rusqlite::params![
                    if ledger == "spent" { 1 } else { 0 },
                    if ledger == "reserved" { 1 } else { 0 },
                    if ledger == "unknown" { 1 } else { 0 },
                ],
            )
            .unwrap();
        }
        drop(db);
        drop(sessions::StartupAllocation::new(tmp.path(), &session));
        assert!(path.is_file(), "{ledger} accounting was deleted");
        let db = squad_cli::export::open_readonly(&session.data_dir).unwrap();
        let retained: i64 = db
            .query_row(
                if ledger == "attempt" {
                    "SELECT COUNT(*) FROM attempts"
                } else {
                    "SELECT spent_micros + reserved_micros + unknown_calls FROM spend_daily"
                },
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(retained, 1);
        assert_eq!(sessions::list(tmp.path()).unwrap().len(), 1);
    }
}

#[test]
fn failed_start_before_room_schema_creation_removes_allocation() {
    let tmp = tempfile::tempdir().unwrap();
    let session = sessions::select(tmp.path(), None, true).unwrap();
    let db = squad_cli::export::open_readonly(&session.data_dir).unwrap();
    let tables: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(tables, 1);
    let metadata: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name='session_meta'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(metadata, 1);
    drop(db);
    drop(sessions::StartupAllocation::new(tmp.path(), &session));
    assert!(!session.data_dir.exists());
    assert!(sessions::list(tmp.path()).unwrap().is_empty());
}

#[test]
fn resume_values_and_send_messages_remain_unambiguous() {
    let help = Cli::try_parse_from(["squad", "-r", "help"]).unwrap_err();
    assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
    for args in [
        vec!["squad", "export", "-r", "room"],
        vec!["squad", "export", "-o", "room", "-r", "room"],
    ] {
        let cli = Cli::try_parse_from(args).unwrap();
        assert_eq!(cli.resume.as_deref(), Some(""));
        assert!(
            matches!(cli.command, Some(squad_cli::args::Command::Export(export)) if export.scope == squad_protocol::ExportScope::Room)
        );
    }
    let cli = Cli::try_parse_from(["squad", "send", "@all hello", "-r", "doctor"]).unwrap();
    assert_eq!(cli.resume.as_deref(), Some("doctor"));
    for args in [
        vec!["squad", "send", "-r", "bad-id", "@all hello"],
        vec!["squad", "send", "@all hello", "-r", "bad-id"],
        vec![
            "squad",
            "--env-file",
            "send",
            "-r",
            "bad-id",
            "send",
            "@all hello",
        ],
    ] {
        let cli = Cli::try_parse_from(args).unwrap();
        assert_eq!(cli.resume.as_deref(), Some("bad-id"));
        assert!(
            matches!(cli.command, Some(squad_cli::args::Command::Send(send)) if send.message == "@all hello")
        );
    }
    for message in ["1234567", "hello", "@all hi", "/who"] {
        let cli = Cli::try_parse_from(["squad", "send", "--quote", "1", "-r", message]).unwrap();
        assert_eq!(cli.resume.as_deref(), Some(""));
        assert!(
            matches!(cli.command, Some(squad_cli::args::Command::Send(send)) if send.message == message)
        );
    }
}

#[test]
fn doctor_reports_a_damaged_newest_store() {
    let tmp = tempfile::tempdir().unwrap();
    let session = sessions::select(&tmp.path().join("data"), None, true).unwrap();
    let path = session.data_dir.join("squad.db");
    std::fs::write(&path, "not sqlite").unwrap();
    let out = invoke(tmp.path(), &["doctor"], "offline-fixture-key");
    let text = text(&out);
    assert!(!out.status.success(), "{text}");
    assert!(text.contains(&session.id), "{text}");
    assert!(text.contains(path.to_str().unwrap()), "{text}");
    assert!(text.contains("restore"), "{text}");
}

#[test]
fn newer_writer_notice_keeps_json_sessions_clean() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("data")).unwrap();
    let marker = temp.path().join("data/writer-version.json");
    std::fs::write(&marker, r#"{"version":"999.0.0"}"#).unwrap();
    let out = invoke(temp.path(), &["sessions", "--json"], "offline-fixture-key");
    assert!(out.status.success());
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["type"],
        "sessions"
    );
    let human = invoke(temp.path(), &["sessions"], "offline-fixture-key");
    assert!(String::from_utf8_lossy(&human.stderr).contains("999.0.0"));
    assert!(std::fs::read_to_string(marker).unwrap().contains("999.0.0"));
}
