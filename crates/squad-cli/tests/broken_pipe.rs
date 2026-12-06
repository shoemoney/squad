//! `squad ... | head` closes the pipe early. That is a normal way to stop: exit 0,
//! no panic text, no error on stderr.
use std::process::{Command, Stdio};

fn exit_through_closed_pipe(args: &[&str]) -> (Option<i32>, String) {
    let root = tempfile::tempdir().unwrap();
    // The reader closes its stdin at once and lingers, so the first write EPIPEs.
    let script = r#"exec 3>&2; "$0" "$@" 2>"$SQUAD_ERR" | { exec 0<&-; sleep 0.5; }; exit "${PIPESTATUS[0]}""#;
    let err = root.path().join("stderr.txt");
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg(env!("CARGO_BIN_EXE_squad"))
        .args(args)
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("SQUAD_ERR", &err)
        .env("SQUAD_PING", "off")
        .current_dir(root.path())
        .stdin(Stdio::null())
        .status()
        .unwrap();
    (
        status.code(),
        std::fs::read_to_string(&err).unwrap_or_default(),
    )
}

#[test]
fn closed_reader_is_a_quiet_success_for_text_and_json_output() {
    for args in [
        vec!["completions", "bash"],
        vec!["--json", "completions", "bash"],
        vec!["models"],
        vec!["--json", "sessions"],
        vec!["sessions"],
        vec!["export", "room"],
    ] {
        let (code, stderr) = exit_through_closed_pipe(&args);
        assert!(
            !stderr.contains("panicked") && !stderr.contains("Broken pipe"),
            "{args:?}: {stderr}"
        );
        assert_ne!(code, Some(101), "{args:?}: {stderr}");
        // `export room` / `sessions` with no saved room may fail for their own
        // reasons before writing anything; only the write path must not crash.
        if matches!(
            args[..],
            ["completions", "bash"] | ["--json", "completions", "bash"]
        ) {
            assert_eq!(code, Some(0), "{args:?}: {stderr}");
            assert!(stderr.is_empty(), "{args:?}: {stderr}");
        }
    }
}
