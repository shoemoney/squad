//! Every CLI failure explains itself: one sentence, a `Fix:` line, no debug text.
use rusqlite::params;
use std::{
    path::Path,
    process::{Command, Output, Stdio},
};

const BAD: [&str; 6] = ["Some(", "Err(", "Ok(", "os error", "Error {", "{:?}"];

fn squad(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .current_dir(root)
        .stdin(Stdio::null())
        .args(args);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn assert_explained(output: &Output, what: &str) {
    assert!(!output.status.success(), "{what}: {output:?}");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.lines().any(|l| l.trim_start().starts_with("Fix:")),
        "{what}: no Fix line\n{text}"
    );
    for bad in BAD {
        assert!(!text.contains(bad), "{what}: contains {bad}\n{text}");
    }
    assert!(text.lines().count() >= 2, "{what}: no sentence\n{text}");
}

fn seed(root: &Path, prompts: &[(&str, u32)]) -> Vec<String> {
    let data = root.join("data");
    let mut ids = Vec::new();
    for (prompt, replies) in prompts {
        let session = squad_cli::sessions::select(&data, None, true).unwrap();
        let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
        squad_store::schema::migrate(&mut db).unwrap();
        let mut seq = 0;
        let mut insert = |kind: &str, payload: String| {
            seq += 1;
            db.execute("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(?1,?2,'main',1,1,?3,'request','me','[\"me\"]',?4,'2026-11-25T00:00:00Z','2026-11-25T00:00:00Z',?1,0,1)",
                params![seq, format!("event-{seq}"), kind, payload]).unwrap();
        };
        insert("user.message", format!("{{\"text\":\"{prompt}\"}}"));
        for _ in 0..*replies {
            insert("message.final", "{}".into());
        }
        ids.push(session.id);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    ids
}

#[test]
fn every_failing_exit_has_a_sentence_a_fix_and_no_debug_text() {
    let root = tempfile::tempdir().unwrap();
    let key = [
        ("OPENROUTER_API_KEY", "offline-fixture-key"),
        ("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/"),
    ];
    type Case<'a> = (&'a str, Vec<&'a str>, Vec<(&'a str, &'a str)>);
    let table: Vec<Case> = vec![
        ("send, no sessions", vec!["send", "@all hi"], key.to_vec()),
        ("export, no sessions", vec!["export", "room"], key.to_vec()),
        ("send, no key", vec!["send", "@all hi"], vec![]),
        (
            "models, bad setting",
            vec!["models"],
            vec![("SQUAD_ROUNDS", "0")],
        ),
        ("doctor, bad flag", vec!["doctor", "--nope"], vec![]),
        ("export, missing id", vec!["export", "debate"], key.to_vec()),
        (
            "mcp, token without http",
            vec!["mcp", "--token-file", "x"],
            key.to_vec(),
        ),
        ("unknown command", vec!["frobnicate"], vec![]),
        (
            "mcp, missing bearer file over http",
            vec![
                "mcp",
                "--http",
                "127.0.0.1:0",
                "--token-file",
                "missing-token",
            ],
            key.to_vec(),
        ),
    ];
    for (what, args, env) in table {
        let case_root = tempfile::tempdir().unwrap();
        assert_explained(&squad(case_root.path(), &args, &env), what);
    }
    seed(root.path(), &[("hello", 1)]);
    for (what, args) in [
        (
            "resume unknown id",
            vec!["-r", "ffffffff", "send", "@all hi"],
        ),
        (
            "export bad contest",
            vec!["export", "debate", "01900000-0000-7000-8000-000000000001"],
        ),
        (
            "export unwritable file",
            vec!["export", "room", "-o", "/nonexistent-dir/out.md"],
        ),
    ] {
        assert_explained(&squad(root.path(), &args, &key), what);
    }
}

#[test]
fn catalog_down_explains_cause_retry_cache_and_doctor() {
    let root = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let output = runtime.block_on(async {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503).set_body_string("upstream unavailable"))
            .mount(&server)
            .await;
        let base = format!("{}/api/v1/", server.uri());
        let root = root.path().to_owned();
        let data = root.join("data").to_str().unwrap().to_owned();
        let output = tokio::task::spawn_blocking(move || {
            squad(
                &root,
                &["send", "@all hi", "--data-dir", &data],
                &[
                    ("OPENROUTER_API_KEY", "fixture"),
                    ("OPENROUTER_BASE_URL", &base),
                    ("SQUAD_MODEL_A", "fixture/a"),
                    ("SQUAD_MODEL_B", "fixture/b"),
                    ("SQUAD_JUDGE_MODEL", "fixture/a"),
                ],
            )
        })
        .await
        .unwrap();
        let requests = server.received_requests().await.unwrap();
        assert!(
            requests
                .iter()
                .any(|request| request.url.path().ends_with("/models"))
        );
        assert!(
            requests
                .iter()
                .all(|request| request.method.as_str() == "GET")
        );
        output
    });
    assert_explained(&output, "catalog down");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("OpenRouter's model list service is temporarily unavailable."),
        "{text}"
    );
    assert!(text.contains("Recommended"), "{text}");
    assert!(!text.contains("upstream unavailable"), "{text}");
    assert!(!text.contains("@all hi"), "{text}");
    assert!(text.contains("squad doctor --online"), "{text}");
    assert!(!text.contains("MODEL_RESOLUTION_FAILED"), "{text}");
}

#[test]
fn doctor_ends_with_the_next_step_or_ready() {
    let root = tempfile::tempdir().unwrap();
    let failing = squad(root.path(), &["doctor"], &[]);
    let text = String::from_utf8_lossy(&failing.stdout);
    let last = text.lines().last().unwrap();
    assert!(last.starts_with("Most important next step: "), "{text}");
    assert!(last.contains("squad setup"), "{last}");
    assert!(last.ends_with("rerun `squad doctor`."), "{last}");

    let passing = squad(
        root.path(),
        &["doctor"],
        &[("OPENROUTER_API_KEY", "offline-fixture-key")],
    );
    let text = String::from_utf8_lossy(&passing.stdout);
    assert!(passing.status.success(), "{text}");
    assert_eq!(
        text.lines().last(),
        Some(
            "Offline checks passed; online checks were not run. Run `squad doctor --online` to test your key before starting `squad`."
        ),
        "{text}"
    );
}

#[test]
fn sessions_lists_newest_first_with_resolvable_ids_and_json() {
    let root = tempfile::tempdir().unwrap();
    let ids = seed(
        root.path(),
        &[("first question", 2), ("second question", 0)],
    );
    let data = root.path().join("data");
    let data = data.to_str().unwrap();
    let output = squad(root.path(), &["sessions", "--data-dir", data], &[]);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let rows: Vec<&str> = text.lines().filter(|l| l.contains("question")).collect();
    assert_eq!(rows.len(), 2, "{text}");
    assert!(
        rows[0].ends_with("second question") && rows[0].contains(" 1 message  "),
        "{text}"
    );
    assert!(
        rows[1].ends_with("first question") && rows[1].contains(" 3 messages  "),
        "{text}"
    );
    for row in &rows {
        // First column is the short id, second the last-opened date.
        chrono::NaiveDate::parse_from_str(row.split_whitespace().nth(1).unwrap(), "%Y-%m-%d")
            .unwrap();
    }
    assert!(text.contains("squad sessions --json"), "{text}");
    assert!(text.contains("squad -r <id>"), "{text}");
    assert!(text.contains("A bare squad starts a new session"), "{text}");

    let json = squad(
        root.path(),
        &["sessions", "--json", "--data-dir", data],
        &[],
    );
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(value["schemaVersion"], 1);
    let list = value["sessions"].as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["id"], ids[1].as_str());
    assert_eq!(list[0]["messages"], 1);
    assert_eq!(list[0]["firstPrompt"], "second question");
    assert!(list[0]["lastOpened"].as_str().unwrap().ends_with('Z'));
    assert!(list[0]["shortId"].as_str().unwrap().len() >= 8);
    for (session, id) in list.iter().zip(ids.iter().rev()) {
        assert_eq!(session["id"], id.as_str());
        let short = session["shortId"].as_str().unwrap();
        assert!(short.len() >= 8 && id.starts_with(short), "{short} vs {id}");
        // The human list shows the same short id, and it resumes the session.
        let shown = rows
            .iter()
            .filter_map(|row| row.split_whitespace().next())
            .find(|first| *first == short)
            .unwrap_or_else(|| panic!("short id missing from the human list: {text}"));
        let resumed = squad(
            root.path(),
            &["-r", shown, "models", "--data-dir", data],
            &[],
        );
        assert!(resumed.status.success(), "{resumed:?}");
    }
}

#[test]
fn sessions_with_nothing_yet_is_friendly_and_creates_nothing() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("fresh");
    let flag = ["--data-dir", data.to_str().unwrap()];
    let output = squad(root.path(), &["sessions", flag[0], flag[1]], &[]);
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("No sessions yet"), "{text}");
    assert!(text.contains("Fix: run squad"), "{text}");
    assert!(!data.exists(), "listing must not create a data directory");
    let json = squad(root.path(), &["sessions", "--json", flag[0], flag[1]], &[]);
    let record: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(record["schemaVersion"], 1);
    assert_eq!(record["type"], "sessions");
    assert_eq!(record["sessions"], serde_json::json!([]));
}

#[test]
fn sessions_is_in_help_and_exit_hint_is_one_tidy_line() {
    use clap::CommandFactory;
    let help = squad_cli::args::Cli::command()
        .render_long_help()
        .to_string();
    assert!(help.contains("sessions"), "{help}");
    let hint = squad_cli::sessions::exit_hint("0193abcd");
    assert_eq!(
        hint,
        "Resume this session: squad -r 0193abcd · start a new session: squad."
    );
    assert!(!hint.contains('\n'));
    let ids = vec![
        "0193abcd-1111-7000-8000-000000000001".to_owned(),
        "0193abcd-2222-7000-8000-000000000002".to_owned(),
    ];
    assert_eq!(squad_cli::sessions::short_id(&ids[0], &ids), "0193abcd-1");
}

#[test]
fn session_prefixes_keep_unicode_boundaries_for_damaged_identifiers() {
    for id in [
        "".to_owned(),
        "short".to_owned(),
        "aaaaaaaébbbb".to_owned(),
        "😀".repeat(9),
    ] {
        let prefix = squad_cli::sessions::short_id(&id, std::slice::from_ref(&id));
        assert!(id.starts_with(&prefix));
        assert_eq!(prefix.chars().count(), id.chars().count().min(8));
    }
    let ids = vec![format!("{}a", "é".repeat(8)), format!("{}b", "é".repeat(8))];
    for id in &ids {
        assert_eq!(squad_cli::sessions::short_id(id, &ids), *id);
    }
}

#[test]
fn owner_handoff_argument_key_never_reflected() {
    use clap::Parser;
    let secret = "sk-or-v1-ARGUMENT-PRIVATE-1234567890";
    let args = [
        "squad",
        "send",
        "hello",
        "--tournament-entry-tokens",
        secret,
    ];
    let error = squad_cli::args::Cli::try_parse_from(args).unwrap_err();
    let text = squad_cli::args::argument_error(
        &error,
        &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
    );
    assert!(!text.contains(secret), "{text}");
    for marker in ["Recommended", "2.", "3.", "--help"] {
        assert!(text.contains(marker), "{text}");
    }
}
