#![cfg(unix)]
#[path = "support/fakecli.rs"]
mod fakecli;
#[test]
fn fake_cli_writes_assert_json() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let script = fakecli::write(dir.path(), "success");
    let env = fakecli::env(dir.path());
    let mut child = std::process::Command::new(fakecli::interpreter())
        .arg(script)
        .args(["exec", "--json", "-"])
        .current_dir(dir.path())
        .env_clear()
        .envs(env)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"<<<SQUAD_ANSWER:0123456789abcdef>>>")
        .unwrap();
    assert!(child.wait().unwrap().success());
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("assert.json")).unwrap()).unwrap();
    assert_eq!(record["argv"], serde_json::json!(["exec", "--json", "-"]));
    assert_eq!(record["stdin_bytes"], 35);
    assert_eq!(
        std::fs::canonicalize(record["cwd"].as_str().unwrap()).unwrap(),
        std::fs::canonicalize(dir.path()).unwrap()
    );
    assert!(record["env"]["OPENROUTER_API_KEY"].is_null());
}
