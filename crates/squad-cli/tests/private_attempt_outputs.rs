//! Rejected model output is private work metadata, never a public diagnostic.
mod support;
use rusqlite::params;
use std::{
    path::Path,
    process::{Command, Output, Stdio},
};

const CANARY: &str = "REJECTED-OUTPUT-PRIVATE-CANARY-7a9c3d";
const FIELD: &str = "privateAttemptResults";
const PUBLIC: &str = "PUBLIC-SAVED-ANSWER-52b78e";

fn run(root: &Path, session: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root)
        .env("OPENROUTER_API_KEY", "fixture-offline-key")
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:9/api/v1/")
        .env("SQUAD_PING", "off")
        .env("SQUAD_CATALOG", "off")
        .env("NO_COLOR", "1")
        .current_dir(root)
        .stdin(Stdio::null())
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .args(["--resume", session])
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn doctor_and_markdown_export_never_expose_private_attempt_results() {
    let root = tempfile::tempdir().unwrap();
    let session = squad_cli::sessions::select(&root.path().join("data"), None, true).unwrap();
    let db = support::database(&session.data_dir, vec![support::reply(2, PUBLIC)]);
    let (seq, event): (i64, String) = db
        .query_row(
            "SELECT seq,id FROM events WHERE kind='message.final'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    // Deliberately hand-seeded JSON: no dependency on the upcoming core proof type.
    let private = format!(
        r#"{{"privateAttemptResults":{{"attempt1":{{"rejectedOutput":"{CANARY}","facts":{{"validated":false,"attempt":1}}}}}}}}"#
    );
    db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch,attempt,scheduling_meta)
        VALUES (?1,'reply','alpha','alpha',?2,?3,?1,?1,'failed',1,1,?4)",
        params![support::ID, seq, event, private]).unwrap();
    db.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,response_model,day,started_at,outcome,estimated_cost_usd,unresolved)
        VALUES (?1,1,1,'alpha','alpha','fixture/selected','MODEL_IDENTITY_PRIVATE_CANARY_824',date('now'),'2026-11-24T00:00:00Z','failed',0.5,1)", [support::ID]).unwrap();
    let seeded: String = db.query_row("SELECT json_extract(scheduling_meta,'$.privateAttemptResults.attempt1.rejectedOutput') FROM work WHERE work_id=?1", [support::ID], |row|row.get(0)).unwrap();
    assert_eq!(seeded, CANARY, "canary must really be in a work row");
    drop(db);

    for args in [
        vec!["doctor"],
        vec!["doctor", "--json"],
        vec!["export", "room"],
    ] {
        let output = run(root.path(), &session.id, &args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        for bytes in [&output.stdout, &output.stderr] {
            let text = String::from_utf8_lossy(bytes);
            assert!(
                !text.contains(CANARY),
                "{args:?} leaked rejected output: {text}"
            );
            assert!(
                !text.contains(FIELD),
                "{args:?} exposed private metadata: {text}"
            );
        }
        let stdout = String::from_utf8(output.stdout).unwrap();
        if args[0] == "doctor" {
            // Prove the real saved store and identity diagnostics were read.
            let rendered = if args.contains(&"--json") {
                assert!(output.stderr.is_empty());
                serde_json::from_str::<serde_json::Value>(&stdout)
                    .unwrap()
                    .to_string()
            } else {
                stdout
            };
            assert!(rendered.contains("Store integrity: ok"), "{rendered}");
            assert!(
                rendered.contains("response differs from selected model"),
                "{rendered}"
            );
            assert!(
                !rendered.contains("MODEL_IDENTITY_PRIVATE_CANARY_824"),
                "{rendered}"
            );
            assert!(rendered.contains("Daily accounting:"), "{rendered}");
        } else {
            assert!(
                stdout.contains(PUBLIC),
                "export must retain actual public content: {stdout}"
            );
        }
    }
    fn check_logs(path: &Path) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() {
                check_logs(&entry.unwrap().path());
            }
        } else if path.extension().is_some_and(|v| v == "jsonl" || v == "log") {
            let text = std::fs::read_to_string(path).unwrap();
            for private in [CANARY, FIELD, "MODEL_IDENTITY_PRIVATE_CANARY_824"] {
                assert!(!text.contains(private), "log leaked at {}", path.display());
            }
        }
    }
    check_logs(root.path());
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    let retained: String = db
        .query_row(
            "SELECT scheduling_meta FROM work WHERE work_id=?1",
            [support::ID],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        retained.contains(CANARY) && retained.contains(FIELD),
        "read-only commands must not erase the private proof to hide a leak"
    );
}
