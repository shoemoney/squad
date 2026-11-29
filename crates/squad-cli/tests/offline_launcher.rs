#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};
fn executable(path: &Path, source: &str) {
    fs::write(path, source).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}
#[test]
fn launcher_clears_environment_and_cleans_up_provider_and_home() {
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.path().join("scripts")).unwrap();
    fs::create_dir_all(repo.path().join("target/debug/examples")).unwrap();
    let script = repo.path().join("scripts/offline-room.sh");
    fs::write(&script, include_str!("../../../scripts/offline-room.sh")).unwrap();
    executable(
        &repo.path().join("target/debug/examples/mock_openrouter"),
        r#"#!/usr/bin/env bash
printf '%s\n' 'export OPENROUTER_BASE_URL=http://127.0.0.1:9/api/v1/' 'export OPENROUTER_API_KEY=fixture-key'
for i in {0..5}; do echo "export SQUAD_MODEL_MEMBER$i=fixture/member$i"; done
printf '%s\n' 'export SQUAD_JUDGE_MODEL=fixture/judge' 'export SQUAD_ROUNDS=1' 'export SQUAD_FX=off' 'export SQUAD_DAILY_MAX_USD=200'
echo "export FIXTURE_PID=$$"
echo "export SQUAD_DEBATE_CONFIRM_USD=100"
exec sleep 3600
"#,
    );
    executable(
        &repo.path().join("target/debug/squad"),
        r#"#!/usr/bin/env bash
printf '%s\n' "$HOME" "$OPENROUTER_API_KEY" "$OPENROUTER_BASE_URL" "${UNRELATED_SECRET-unset}" "$FIXTURE_PID" "$@"
"#,
    );
    let output = Command::new("bash")
        // macOS ships Bash 3.2, which has no mapfile/readarray builtin.
        .args(["--noprofile", "--norc", "-c"])
        .arg("enable -n mapfile readarray 2>/dev/null || true; source \"$1\" --run")
        .arg("offline-launcher-test")
        .arg(&script)
        .env("OPENROUTER_API_KEY", "poison-key")
        .env("OPENROUTER_BASE_URL", "https://invalid.example/")
        .env("UNRELATED_SECRET", "must-not-inherit")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert!(
        !Path::new(lines[0]).exists(),
        "temporary HOME must be removed"
    );
    assert_eq!(
        &lines[1..4],
        &["fixture-key", "http://127.0.0.1:9/api/v1/", "unset"]
    );
    assert!(
        !Command::new("kill")
            .args(["-0", lines[4]])
            .output()
            .unwrap()
            .status
            .success(),
        "provider must be stopped"
    );
    assert_eq!(&lines[5..8], &["--env-file", "/dev/null", "--data-dir"]);
    assert!(
        !Path::new(lines[8]).exists(),
        "temporary data must be removed"
    );
}

#[test]
fn launcher_passes_detached_tmux_geometry() {
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.path().join("scripts")).unwrap();
    let script = repo.path().join("scripts/offline-room.sh");
    fs::write(&script, include_str!("../../../scripts/offline-room.sh")).unwrap();
    executable(
        &repo.path().join("tmux"),
        "#!/bin/bash\nprintf '%s\\n' \"$@\"\n",
    );
    let path = format!("{}:/usr/bin:/bin", repo.path().display());
    let result = Command::new("bash")
        .arg(script)
        .args(["--run", "--scenario", "slow", "--tmux", "80x24"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.starts_with("new-session\n-d\n-s\nsquad-offline-"));
    assert!(output.contains("\n-x\n80\n-y\n24\n"));
    assert!(output.contains("--run --scenario slow"));
    assert!(output.contains("tmux attach -t squad-offline-"));
}
