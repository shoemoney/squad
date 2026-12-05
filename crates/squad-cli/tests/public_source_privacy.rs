//! Source-level privacy regressions: synthetic fixtures only.
use std::{
    path::Path,
    process::{Command, Output, Stdio},
};
fn run(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root)
        .env("OPENROUTER_API_KEY", "fixture-key")
        .env("SQUAD_PING", "off")
        .env("SQUAD_CATALOG", "off")
        .env("SQUAD_LOG_LEVEL", "trace")
        .envs(env.iter().copied())
        .current_dir(root)
        .stdin(Stdio::null())
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .args(args)
        .output()
        .unwrap()
}
fn assert_absent(root: &Path, output: &Output, canary: &str) {
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains(canary),
        "stdout leaked: {output:?}"
    );
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains(canary),
        "stderr leaked: {output:?}"
    );
    fn logs(path: &Path, canary: &str) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() {
                logs(&entry.unwrap().path(), canary);
            }
        } else if path
            .extension()
            .is_some_and(|ext| ext == "jsonl" || ext == "log")
        {
            assert!(
                !String::from_utf8_lossy(&std::fs::read(path).unwrap()).contains(canary),
                "log leaked: {}",
                path.display()
            );
        }
    }
    logs(root, canary);
}
#[test]
fn invalid_numeric_arguments_never_echo_credential_or_header_material() {
    for value in [
        "sk-x9",
        "CREDENTIAL_CANARY_8c4",
        "Authorization: Basic Q0FOX0JB",
        "Bearer:HEADER_CANARY_6d3",
    ] {
        for json in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut args = vec!["catalog", "prove", "--free", "--max-usd", value];
            if json {
                args.push("--json");
            }
            let output = run(root.path(), &args, &[]);
            assert_eq!(output.status.code(), Some(2));
            assert_absent(root.path(), &output, value);
            assert!(
                String::from_utf8_lossy(if json { &output.stdout } else { &output.stderr })
                    .contains("finite nonnegative")
            );
            if json {
                assert!(output.stderr.is_empty());
            }
        }
    }
}
#[test]
fn doctor_rejected_template_source_is_private_in_all_channels() {
    for json in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let prompts = root.path().join("prompts");
        std::fs::create_dir(&prompts).unwrap();
        let pack = squad_core::prompts::PromptPack::embedded().unwrap();
        let file = &pack.manifest().templates[0].file;
        std::fs::write(prompts.join(file), "{{REJECTED_TEMPLATE_CANARY_728").unwrap();
        let args = if json {
            vec!["doctor", "--json"]
        } else {
            vec!["doctor"]
        };
        let output = run(
            root.path(),
            &args,
            &[("SQUAD_PROMPTS_DIR", prompts.to_str().unwrap())],
        );
        assert_eq!(output.status.code(), Some(1));
        assert_absent(root.path(), &output, "REJECTED_TEMPLATE_CANARY_728");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("unclosed placeholder"),
            "{output:?}"
        );
    }
}

#[tokio::test]
async fn doctor_http_status_is_public_but_provider_body_is_private_in_every_sink() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    let canary = "PROVIDER_BODY_CANARY_938";
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_string(canary))
        .mount(&server)
        .await;
    for json in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let base = format!("{}/", server.uri());
        let args = if json {
            vec!["doctor", "--online", "--json"]
        } else {
            vec!["doctor", "--online"]
        };
        let root_path = root.path().to_owned();
        let output = tokio::task::spawn_blocking(move || {
            run(
                &root_path,
                &args,
                &[("OPENROUTER_BASE_URL", &base), ("SQUAD_CATALOG", "on")],
            )
        })
        .await
        .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert_absent(root.path(), &output, canary);
        assert!(root.path().join("data/logs/squad.jsonl").is_file());
        assert!(String::from_utf8_lossy(&output.stdout).contains("HTTP 401"));
        if json {
            assert!(output.stderr.is_empty());
        }
    }
}
#[test]
fn fixed_local_refusals_retain_the_specific_repair() {
    for (args, expected) in [
        (vec!["--json", "setup"], "--json is for headless commands"),
        (
            vec!["run", "plan", "--start-over", "--json"],
            "Start over needs a goal",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let output = run(root.path(), &args, &[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stderr.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(expected),
            "{output:?}"
        );
    }
}
#[test]
fn invalid_worker_override_retains_numeric_value_and_repair() {
    let root = tempfile::tempdir().unwrap();
    let output = run(
        root.path(),
        &["catalog", "--json"],
        &[("TOKIO_WORKER_THREADS", "0")],
    );
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stderr.is_empty());
    let text = String::from_utf8_lossy(&output.stdout);
    for phrase in [
        "TOKIO_WORKER_THREADS",
        "supplied value: 0",
        "positive integer",
        "unset TOKIO_WORKER_THREADS",
    ] {
        assert!(text.contains(phrase), "{text}");
    }
}

#[test]
fn session_codes_never_promote_private_diagnostics() {
    for code in [
        squad_protocol::ErrorCode::SESSION_NOT_FOUND,
        squad_protocol::ErrorCode::INVALID_COMMAND,
    ] {
        let error = squad_cli::sessions::RoomError::new(code, "SQLITE_PRIVATE_CAUSE_CANARY_291");
        assert!(error.public_cause.is_none());
        for json in [false, true] {
            let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
            squad_cli::output::Output {
                quiet: false,
                json,
                stdout: &mut stdout,
                stderr: &mut stderr,
            }
            .failure_cause(
                None,
                error.code,
                &error.message,
                false,
                None,
                error.public_cause.as_ref(),
            )
            .unwrap();
            assert!(!String::from_utf8_lossy(&stdout).contains("SQLITE_PRIVATE_CAUSE_CANARY_291"));
            assert!(!String::from_utf8_lossy(&stderr).contains("SQLITE_PRIVATE_CAUSE_CANARY_291"));
        }
    }
}
#[test]
fn theme_storage_does_not_authorize_derived_paths_or_os_display() {
    let error = squad_cli::themes::CreationError::Storage {
        path: "/outside/DERIVED_THEME_PATH_CANARY_328".into(),
        source: std::io::Error::other("OS_THEME_CAUSE_CANARY_816"),
    };
    let text = error.public_cause().report();
    assert!(text.contains("not writable"));
    for private in ["DERIVED_THEME_PATH_CANARY_328", "OS_THEME_CAUSE_CANARY_816"] {
        assert!(!text.contains(private));
    }
}
#[test]
fn inaccessible_session_lock_does_not_claim_another_room_owns_it() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let session = squad_cli::sessions::select(&data, None, true).unwrap();
    std::fs::create_dir(session.data_dir.join("main.lock")).unwrap();
    let output = run(
        root.path(),
        &["sessions", "delete", &session.id, "--yes", "--json"],
        &[],
    );
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stderr.is_empty());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("not writable"), "{text}");
    assert!(!text.contains("open in another room"));
}

#[test]
fn retired_session_refusal_preserves_existing_ledger_bytes() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let session = squad_cli::sessions::select(&data, None, true).unwrap();
    let archive = data.join("deleted-sessions").join(&session.id);
    std::fs::create_dir_all(&archive).unwrap();
    let ledger = archive.join("ledger.db");
    std::fs::write(&ledger, b"KEEP-EXISTING-LEDGER").unwrap();
    std::fs::write(archive.join("cleanup.complete"), b"keep-files\n").unwrap();
    let output = run(
        root.path(),
        &["sessions", "delete", &session.id, "--yes", "--json"],
        &[],
    );
    assert_eq!(output.status.code(), Some(4));
    assert!(output.stderr.is_empty());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("SESSION_NOT_FOUND"), "{text}");
    assert_eq!(std::fs::read(&ledger).unwrap(), b"KEEP-EXISTING-LEDGER");
}

#[test]
fn doctor_does_not_disclose_opaque_models_or_derived_environment_locations() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("DERIVED_ENV_LOCATION_CANARY_438");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(home.join(".env"), "SQUAD_ROUNDS=1\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", &home)
        .env("OPENROUTER_API_KEY", "fixture-key")
        .env("SQUAD_MODEL_A", "OPAQUE_MODEL_ARGUMENT_CANARY_613")
        .env("SQUAD_PING", "off")
        .env("SQUAD_CATALOG", "off")
        .current_dir(&home)
        .stdin(Stdio::null())
        .arg("--data-dir")
        .arg(home.join("data"))
        .args(["doctor", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    for canary in [
        "DERIVED_ENV_LOCATION_CANARY_438",
        "OPAQUE_MODEL_ARGUMENT_CANARY_613",
    ] {
        assert_absent(root.path(), &output, canary);
    }
    assert!(String::from_utf8_lossy(&output.stdout).contains("rounds: 1"));
}

#[tokio::test]
async fn rejected_model_reply_never_reaches_process_output_or_logs() {
    use wiremock::{Mock, MockServer, Request, ResponseTemplate, matchers::method};
    let server = MockServer::start().await;
    let models = ["fixture/member0", "fixture/member1", "fixture/member2"];
    let rows = models.map(|model| {
        serde_json::json!({
            "id": model,
            "context_length": 1000000,
            "pricing": {"prompt":"0", "completion":"0"},
            "top_provider":{"max_completion_tokens":65536},
        "supported_parameters":["response_format", "structured_outputs"],
            "architecture":{"input_modalities":["text"],"output_modalities":["text"]}
        })
    });
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":rows})))
        .mount(&server)
        .await;
    let canary = "REJECTED_MODEL_REPLY_CANARY_416";
    Mock::given(method("POST")).respond_with(move |request:&Request| {
        let body:serde_json::Value=serde_json::from_slice(&request.body).unwrap();
        let response=serde_json::json!({"id":"gen-fixture-private-proof","model":body["model"],"choices":[{"index":0,"delta":{"role":"assistant","content":canary},"finish_reason":null}]});
        let end=serde_json::json!({"id":"gen-fixture-private-proof","model":body["model"],"choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":1,"completion_tokens":1,"cost":0.0}});
        ResponseTemplate::new(200).insert_header("content-type","text/event-stream").set_body_string(format!("data: {response}\n\ndata: {end}\n\ndata: [DONE]\n\n"))
    }).mount(&server).await;
    for json in [false, true] {
        let previously_seen = server.received_requests().await.unwrap().len();
        let root = tempfile::tempdir().unwrap();
        let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"));
        child
            .kill_on_drop(true)
            .env_clear()
            .envs(squad_test_support::isolated_process_environment())
            .env("HOME", root.path())
            .env("OPENROUTER_API_KEY", "fixture-key")
            .env("OPENROUTER_BASE_URL", format!("{}/api/v1/", server.uri()))
            .env("SQUAD_MODEL_MEMBER0", models[0])
            .env("SQUAD_MODEL_MEMBER1", models[1])
            .env("SQUAD_MODEL_MEMBER2", models[2])
            .env("SQUAD_JUDGE_MODEL", models[0])
            .env("SQUAD_PING", "off")
            .env("SQUAD_CATALOG", "off")
            .env("SQUAD_LOG_LEVEL", "trace")
            .current_dir(root.path())
            .stdin(Stdio::null())
            .args(["--env-file", "/dev/null", "--data-dir"])
            .arg(root.path().join("data"))
            .args(["send", "@all $rank prioritize by impact\n--\nRepair data loss\nImprove search\nRefresh icons", "--yes"]);
        if json {
            child.arg("--json");
        }
        let output = tokio::time::timeout(std::time::Duration::from_secs(30), child.output())
            .await
            .expect("local invalid reply must terminate")
            .unwrap();
        assert!(
            !output.status.success(),
            "a rejected model reply must fail: {output:?}"
        );
        assert_absent(root.path(), &output, canary);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            text.contains("MODE_INVALID_OUTPUT") || text.contains("required format"),
            "{text}"
        );
        if json {
            assert!(output.stderr.is_empty());
        }
        assert!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .skip(previously_seen)
                .any(|request| request.method.as_str() == "POST"),
            "prove rejected provider work actually ran"
        );
    }
}

#[test]
fn arbitrary_rejected_tokens_are_private_in_both_modes() {
    for args in [
        vec!["lowercase-private-canary"],
        vec!["--lowercase-private-canary"],
        vec!["completions", "lowercase-private-canary"],
    ] {
        for json in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut args = args.clone();
            if json {
                args.push("--json");
            }
            let output = run(root.path(), &args, &[]);
            assert_eq!(output.status.code(), Some(2));
            assert_absent(root.path(), &output, "lowercase-private-canary");
            if json {
                assert!(output.stderr.is_empty());
                let error: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(error["error"]["cause"], "usage");
            }
        }
    }
}

#[test]
fn invalid_credentials_share_the_json_exit_category() {
    for args in [vec!["doctor"], vec!["catalog", "prove", "--free"]] {
        let root = tempfile::tempdir().unwrap();
        let mut args = args;
        args.push("--json");
        let output = run(
            root.path(),
            &args,
            &[("OPENROUTER_API_KEY", "invalid credential")],
        );
        assert_eq!(output.status.code(), Some(3), "{output:?}");
        assert!(output.stderr.is_empty());
        assert_absent(root.path(), &output, "invalid credential");
        let lines = String::from_utf8(output.stdout).unwrap();
        let error: serde_json::Value = serde_json::from_str(lines.lines().last().unwrap()).unwrap();
        assert_eq!(error["error"]["cause"], "configuration");
    }
}
