#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};
/// A launcher invocation whose presentation environment is fixed by the test,
/// never inherited from whoever runs it.
fn bash() -> Command {
    let mut command = Command::new("bash");
    for name in ["NO_COLOR", "COLORTERM", "SQUAD_THEME", "COLORFGBG"] {
        command.env_remove(name);
    }
    command.env("TERM", "xterm-256color");
    command
}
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
    let output = bash()
        .arg(&script)
        .arg("--run")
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
    let result = bash()
        .arg(script)
        .args(["--run", "--scenario", "slow", "--tmux", "80x24"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.contains("new-session\n-d\n-s\nsquad-offline-"));
    assert!(output.starts_with("-L\nsquad-fixture-"));
    assert!(output.contains("\n-x\n80\n-y\n24\n"));
    assert!(output.contains("--run --scenario slow"));
    assert!(output.contains(" attach -t squad-offline-"));
}

fn launcher_repo(squad: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.path().join("scripts")).unwrap();
    fs::create_dir_all(repo.path().join("target/debug/examples")).unwrap();
    let script = repo.path().join("scripts/offline-room.sh");
    fs::write(&script, include_str!("../../../scripts/offline-room.sh")).unwrap();
    executable(
        &repo.path().join("target/debug/examples/mock_openrouter"),
        "#!/usr/bin/env bash\nprintf '%s\\n' 'export SQUAD_DEBATE_CONFIRM_USD=100'\nexec sleep 3600\n",
    );
    executable(&repo.path().join("target/debug/squad"), squad);
    (repo, script)
}

#[test]
fn launcher_passes_only_the_presentation_variables_through() {
    let (_repo, script) = launcher_repo(
        "#!/usr/bin/env bash\nprintf '%s\\n' \"${NO_COLOR-unset}\" \"${COLORTERM-unset}\" \"${SQUAD_THEME-unset}\" \"${COLORFGBG-unset}\" \"${SQUAD_FX-unset}\"\n",
    );
    let run = |envs: &[(&str, &str)]| {
        let mut command = bash();
        command.arg(&script).arg("--run");
        for (key, value) in envs {
            command.env(key, value);
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "synthetic presentation case {envs:?}: status {}; stderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        run(&[
            ("NO_COLOR", "1"),
            ("COLORTERM", "truecolor"),
            ("SQUAD_THEME", "light"),
            ("COLORFGBG", "0;15"),
            ("SQUAD_FX", "full"),
        ]),
        ["1", "truecolor", "light", "unset", "unset"],
        "three presentation variables cross; the rest stay sanitised"
    );
    assert_eq!(
        run(&[]),
        ["unset", "unset", "unset", "unset", "unset"],
        "unset stays unset"
    );
    assert_eq!(
        run(&[("NO_COLOR", "")])[0],
        "",
        "an empty value is still passed, not invented"
    );
}

#[test]
fn launcher_hands_presentation_variables_to_the_tmux_session_by_name() {
    let repo = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.path().join("scripts")).unwrap();
    let script = repo.path().join("scripts/offline-room.sh");
    fs::write(&script, include_str!("../../../scripts/offline-room.sh")).unwrap();
    executable(
        &repo.path().join("tmux"),
        "#!/bin/bash\nprintf '%s\\n' \"$@\"\n",
    );
    let path = format!("{}:/usr/bin:/bin", repo.path().display());
    let output = bash()
        .arg(script)
        .args(["--run", "--tmux", "80x24"])
        .env("PATH", path)
        .env("SQUAD_THEME", "light")
        .env("COLORTERM", "24bit")
        .env("UNRELATED_SECRET", "must-not-forward")
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("\n-e\nSQUAD_THEME=light\n"), "{text}");
    assert!(text.contains("\n-e\nCOLORTERM=24bit\n"), "{text}");
    assert!(
        !text.contains("NO_COLOR") && !text.contains("UNRELATED_SECRET"),
        "{text}"
    );
    let flags_end = text.find("--run").unwrap();
    assert!(
        text.find("-e\nSQUAD_THEME").unwrap() < flags_end,
        "flags precede the command"
    );
}

#[test]
fn persistent_fixture_state_survives_exit_resumes_and_refuses_unrelated_directories() {
    let (repo, script) = launcher_repo("#!/usr/bin/env bash\nprintf '%s\\n' \"$HOME\" \"$@\"\n");
    let state = repo.path().join("owned state");
    let run = || {
        bash()
            .arg(&script)
            .args(["--run", "--state-dir"])
            .arg(&state)
            .output()
            .unwrap()
    };
    let first = run();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(state.join(".squad-fixture").is_file() && state.join("environment").is_file());
    assert!(
        !String::from_utf8_lossy(&first.stdout)
            .lines()
            .any(|line| line == "-r")
    );
    fs::create_dir_all(state.join("data/sessions/retained")).unwrap();
    fs::write(
        state.join("data/sessions/retained/squad.db"),
        "fixture stub",
    )
    .unwrap();
    fs::write(state.join("data/sentinel"), "keep me").unwrap();
    let second = run();
    assert!(second.status.success());
    assert!(
        String::from_utf8_lossy(&second.stdout)
            .lines()
            .any(|line| line == "-r")
    );
    assert_eq!(
        fs::read_to_string(state.join("data/sentinel")).unwrap(),
        "keep me"
    );
    let unrelated = repo.path().join("unrelated");
    fs::create_dir(&unrelated).unwrap();
    fs::write(unrelated.join("sentinel"), "untouched").unwrap();
    let refused = bash()
        .arg(script)
        .args(["--run", "--state-dir"])
        .arg(&unrelated)
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert_eq!(
        fs::read_to_string(unrelated.join("sentinel")).unwrap(),
        "untouched"
    );
}
