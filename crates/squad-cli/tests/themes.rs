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
