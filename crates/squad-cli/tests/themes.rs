use std::process::Command;
fn squad(home: &std::path::Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"));
    command
}
#[test]
fn theme_commands_work_without_credentials_and_never_replace_user_files() {
    let temp = tempfile::tempdir().unwrap();
    let list = squad(temp.path()).args(["theme", "list"]).output().unwrap();
    assert!(
        list.status.success(),
        "{}",
        String::from_utf8_lossy(&list.stderr)
    );
    let text = String::from_utf8(list.stdout).unwrap();
    for (name, _, _) in squad_tui::theme::data::BUILTINS {
        assert!(text.lines().any(|line| line == *name));
    }
    let created = squad(temp.path())
        .args(["theme", "new", "mine", "--from", "dark"])
        .output()
        .unwrap();
    assert!(
        created.status.success(),
        "{}",
        String::from_utf8_lossy(&created.stderr)
    );
    let path = temp.path().join("config/squad/themes/mine.toml");
    let before = std::fs::read(&path).unwrap();
    assert!(squad_tui::theme::data::load("mine", &temp.path().join("config/squad")).is_ok());
    let again = squad(temp.path())
        .args(["theme", "new", "mine", "--from", "nord"])
        .output()
        .unwrap();
    assert!(!again.status.success());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(
        squad(temp.path())
            .args(["--theme", "nord", "theme", "list"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn filesystem_failure_is_storage_not_usage_in_text_and_json() {
    let temp = tempfile::tempdir().unwrap();
    let blocked = temp.path().join("blocked-config");
    std::fs::write(&blocked, "keep").unwrap();
    for json_output in [false, true] {
        let mut command = squad(temp.path());
        command.env("XDG_CONFIG_HOME", &blocked).args([
            "theme",
            "new",
            "valid-name",
            "--from",
            "dracula",
        ]);
        if json_output {
            command.arg("--json");
        }
        let out = command.output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(4),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        if json_output {
            assert!(out.stderr.is_empty());
            let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(value["error"]["code"], "DATA_DIR_NOT_WRITABLE");
            assert!(
                value["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("XDG_CONFIG_HOME")
            );
        } else {
            let error = String::from_utf8_lossy(&out.stderr);
            assert!(error.contains(blocked.to_str().unwrap()) && error.contains("XDG_CONFIG_HOME"));
        }
        assert_eq!(std::fs::read_to_string(&blocked).unwrap(), "keep");
    }
}
