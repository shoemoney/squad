//! Real-binary pipe contracts. These deliberately do not allocate a PTY.
#![allow(clippy::duplicate_mod)]
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;

use fake_openrouter::{FakeOpenRouter, MODEL};
use serde_json::Value;
use std::{
    io::Read,
    path::Path,
    process::{Command, Output, Stdio},
    time::{Duration, Instant},
};

fn read_pipe(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).unwrap();
        bytes
    })
}

fn invoke(root: &Path, base: &str, plain: bool, args: &[&str], no_color: bool) -> Output {
    invoke_environment(root, base, plain, args, no_color, "xterm-256color", true)
}

fn invoke_environment(
    root: &Path,
    base: &str,
    plain: bool,
    args: &[&str],
    no_color: bool,
    term: &str,
    key: bool,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root)
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", term)
        .env("LANG", "C.UTF-8")
        .env("OPENROUTER_API_KEY", "fake-room-key")
        .env("OPENROUTER_BASE_URL", base)
        .env("SQUAD_CATALOG", "off")
        .env("SQUAD_PING", "off")
        .env("SQUAD_MODEL_A", MODEL)
        .env("SQUAD_MODEL_B", MODEL)
        .env("SQUAD_JUDGE_MODEL", MODEL)
        .env("SQUAD_DAILY_MAX_USD", "10")
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // env_clear also removes SQUAD_PLAIN, NO_COLOR, COLORTERM, SQUAD_THEME,
    // COLORFGBG, proxy settings and inherited credentials. Only this targeted
    // case restores NO_COLOR; absence of color must not select plain menus.
    if !key {
        command.env_remove("OPENROUTER_API_KEY");
    }
    if no_color {
        command.env("NO_COLOR", "1");
    }
    if plain {
        command.arg("--plain");
    }
    let mut child = command.args(args).spawn().unwrap();
    let stdout = read_pipe(child.stdout.take().unwrap());
    let stderr = read_pipe(child.stderr.take().unwrap());
    // EOF is the normal headless input. Never inherit the test runner's stdin.
    drop(child.stdin.take());
    let deadline = Instant::now() + Duration::from_secs(45);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!(
                "piped command hung: plain={plain}, args={args:?}\nstdout={}\nstderr={}",
                String::from_utf8_lossy(&stdout.join().unwrap()),
                String::from_utf8_lossy(&stderr.join().unwrap())
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let output = Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    };
    for (name, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
        let text = std::str::from_utf8(bytes).expect("UTF-8 command output");
        assert!(
            text.chars().all(|ch| !ch.is_control() || ch == '\n'),
            "terminal control in {name}: {output:?}"
        );
    }
    output
}

fn same_output(left: &Output, right: &Output) {
    assert_eq!(
        left.status.code(),
        right.status.code(),
        "{left:?}\n{right:?}"
    );
    assert_eq!(left.stdout, right.stdout);
    assert_eq!(left.stderr, right.stderr);
}

fn json_lines(output: &Output) -> Vec<Value> {
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| {
            let value: Value = serde_json::from_str(line).expect("one JSON record per line");
            assert_eq!(value["schemaVersion"], 1);
            value
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn piped_startup_modes_and_sessions_keep_their_headless_contracts() {
    let server = FakeOpenRouter::start().await;
    let base = server.base_url();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        for no_color in [false, true] {
            let normal = invoke(root.path(), &base, false, &[], no_color);
            assert_eq!(normal.status.code(), Some(2), "{normal:?}");
            assert!(normal.stdout.is_empty());
            assert!(String::from_utf8_lossy(&normal.stderr).contains("interactive terminal"));
            let plain = invoke(root.path(), &base, true, &[], no_color);
            assert!(plain.status.success(), "{plain:?}");
            let guidance = String::from_utf8_lossy(&plain.stdout);
            for command in [
                "squad send",
                "squad run plan",
                "squad modes",
                "squad --help",
            ] {
                assert!(guidance.contains(command), "{plain:?}");
            }
            assert!(plain.stderr.is_empty(), "{plain:?}");
            assert!(
                !root.path().join("data").exists(),
                "startup allocated a session"
            );
        }

        for args in [vec!["modes"], vec!["modes", "--json"]] {
            let normal = invoke(root.path(), &base, false, &args, false);
            let plain = invoke(root.path(), &base, true, &args, false);
            same_output(&normal, &plain);
            assert!(normal.status.success(), "{normal:?}");
            let text = String::from_utf8_lossy(&normal.stdout);
            for mode in ["tournament", "survey", "forecast"] {
                assert!(text.contains(mode), "{text}");
            }
            if args.contains(&"--json") {
                let records = json_lines(&normal);
                assert_eq!(records[0]["type"], "command.result");
                assert_eq!(records[0]["command"], "modes");
            }
        }

        // Empty listing and failed send must neither open setup nor create a room.
        for args in [
            vec!["sessions"],
            vec!["sessions", "--json"],
            vec!["-r", "missing-pipe-session", "send", "@a hi", "--json"],
        ] {
            let normal = invoke(root.path(), &base, false, &args, false);
            let plain = invoke(root.path(), &base, true, &args, false);
            same_output(&normal, &plain);
            if args.contains(&"send") {
                assert_eq!(normal.status.code(), Some(4), "{normal:?}");
                assert_eq!(json_lines(&normal)[0]["error"]["code"], "SESSION_NOT_FOUND");
            } else {
                assert!(normal.status.success(), "{normal:?}");
                if args.contains(&"--json") {
                    assert_eq!(json_lines(&normal)[0]["sessions"], serde_json::json!([]));
                } else {
                    assert!(String::from_utf8_lossy(&normal.stdout).contains("No sessions yet"));
                }
            }
            assert!(!root.path().join("data/sessions.db").exists());
        }

        let data = root.path().join("data");
        let session = squad_cli::sessions::select(&data, None, true).unwrap();
        squad_cli::sessions::rename(&data, &session.id, "Pipe parity fixture").unwrap();
        for args in [vec!["sessions"], vec!["sessions", "--json"]] {
            let normal = invoke(root.path(), &base, false, &args, false);
            let plain = invoke(root.path(), &base, true, &args, false);
            same_output(&normal, &plain);
            assert!(normal.status.success(), "{normal:?}");
            assert!(String::from_utf8_lossy(&normal.stdout).contains("Pipe parity fixture"));
            if args.contains(&"--json") {
                let records = json_lines(&normal);
                assert_eq!(records[0]["sessions"].as_array().unwrap().len(), 1);
                assert_eq!(records[0]["sessions"][0]["id"], session.id);
            }
        }
        // Piped lifecycle commands must refuse confirmation instead of waiting.
        let args = ["sessions", "delete", &session.id];
        let normal = invoke(root.path(), &base, false, &args, false);
        let plain = invoke(root.path(), &base, true, &args, false);
        same_output(&normal, &plain);
        assert_eq!(normal.status.code(), Some(2), "{normal:?}");
        assert!(String::from_utf8_lossy(&normal.stderr).contains("--yes"));
        assert!(session.data_dir.exists());
    })
    .await
    .unwrap();
    assert!(server.server.received_requests().await.unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn piped_send_waits_for_fixture_reply_with_or_without_plain() {
    const ANSWER: &str = "Offline pipe answer: bounded queues preserve work.";
    let server = FakeOpenRouter::start().await;
    server.catalog(fake_openrouter::catalog()).await;
    server
        .completions(
            (0..4)
                .map(|_| fake_openrouter::streaming(ANSWER, "stop"))
                .collect(),
        )
        .await;
    server
        .generation(
            fake_openrouter::GENERATION,
            serde_json::json!({"total_cost":0.000045}),
        )
        .await;
    let base = server.base_url();
    tokio::task::spawn_blocking(move || {
        for json in [false, true] {
            let mut answers = Vec::new();
            for plain in [false, true] {
                let root = tempfile::tempdir().unwrap();
                squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
                let mut args = vec!["send", "@a Explain bounded queues"];
                if json {
                    args.push("--json");
                }
                let output = invoke(root.path(), &base, plain, &args, false);
                assert!(output.status.success(), "{output:?}");
                assert!(
                    String::from_utf8_lossy(&output.stdout).contains(ANSWER),
                    "{output:?}"
                );
                assert!(!String::from_utf8_lossy(&output.stdout).contains("PRIVATE REASONING"));
                assert!(!String::from_utf8_lossy(&output.stdout).contains("PRIVATE DETAILS"));
                if json {
                    let records = json_lines(&output);
                    assert!(records.iter().any(|record| record["type"] == "ack"));
                    assert!(
                        records.iter().any(|record| record["type"] == "event"
                            && record.to_string().contains(ANSWER))
                    );
                    assert!(records.iter().all(|record| record["type"] != "error"));
                } else {
                    // Ignore IDs/timing in progress; compare the actual published reply.
                    answers.push(
                        String::from_utf8_lossy(&output.stdout)
                            .lines()
                            .find(|line| line.contains(ANSWER))
                            .unwrap()
                            .to_owned(),
                    );
                }
            }
            if !json {
                assert_eq!(answers[0], answers[1]);
            }
        }
    })
    .await
    .unwrap();
    let bodies = server.captured_bodies().await;
    assert_eq!(
        bodies.len(),
        4,
        "unexpected retries or startup probes: {bodies:?}"
    );
    for body in &bodies {
        assert_eq!(body["model"], MODEL);
        assert!(body["messages"].as_array().unwrap().iter().any(|message| {
            message["role"] == "user"
                && message["content"]
                    .as_str()
                    .is_some_and(|text| text.contains("Explain bounded queues"))
        }));
    }
}

// The independent review's four exact pipe pairs used TERM=dumb. Keep these
// distinct from the capable-terminal handoff checks above.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn piped_dumb_terminal_pairs_match_with_and_without_a_key() {
    let server = FakeOpenRouter::start().await;
    let base = server.base_url();
    tokio::task::spawn_blocking(move || {
        let root = tempfile::tempdir().unwrap();
        for (key, args) in [
            (false, vec![]),
            (true, vec![]),
            (true, vec!["modes"]),
            (true, vec!["sessions"]),
        ] {
            let normal = invoke_environment(root.path(), &base, false, &args, false, "dumb", key);
            let plain = invoke_environment(root.path(), &base, true, &args, false, "dumb", key);
            same_output(&normal, &plain);
            assert!(normal.status.success(), "{normal:?}");
            assert!(normal.stderr.is_empty(), "{normal:?}");
            assert!(!String::from_utf8_lossy(&normal.stdout).contains("Choice:"));
        }
        assert!(!root.path().join("data/sessions.db").exists());
    })
    .await
    .unwrap();
    assert!(server.server.received_requests().await.unwrap().is_empty());
}
