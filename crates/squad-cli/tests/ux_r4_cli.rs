use clap::Parser;
use squad_cli::{args::Cli, sessions};
use std::{
    path::Path,
    process::{Command, Output},
};

fn invoke(root: &Path, args: &[&str], key: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", root)
        .env("OPENROUTER_API_KEY", key)
        .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/")
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir"])
        .arg(root.join("data"))
        .args(args)
        .output()
        .unwrap()
}
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
#[test]
fn bad_keys_fail_offline_without_echoing_them() {
    let tmp = tempfile::tempdir().unwrap();
    for key in [
        "your-key-here",
        "sk-or-invalid space",
        "sk-or-invalid\tcontrol",
    ] {
        let out = invoke(tmp.path(), &["doctor"], key);
        assert!(!out.status.success(), "{}", text(&out));
        assert!(text(&out).contains("placeholder or contains whitespace/control"));
        assert!(!text(&out).contains(key));
    }
}
#[test]
fn offline_doctor_does_not_claim_key_works() {
    let tmp = tempfile::tempdir().unwrap();
    let out = invoke(tmp.path(), &["doctor"], "offline-fixture-key");
    let text = text(&out);
    assert!(!text.contains("You're ready"));
    assert!(text.contains("squad doctor --online"));
    assert!(text.contains("sk-or-"));
}
#[test]
fn catalog_auth_refusal_has_key_fix() {
    for status in [401, 403] {
        let text = squad_cli::explain::human(
            squad_protocol::ErrorCode::MODEL_CATALOG_UNAVAILABLE,
            &format!("MODEL_RESOLUTION_FAILED catalog: OpenRouter transport: Http({status})"),
            "squad",
        );
        assert!(text.contains("key was refused"), "{text}");
        assert!(!text.contains("usually temporary"));
    }
}
#[test]
fn base_url_directory_is_normalized() {
    let tmp = tempfile::tempdir().unwrap();
    let env = std::collections::BTreeMap::from([
        ("HOME".into(), tmp.path().to_string_lossy().into_owned()),
        ("OPENROUTER_API_KEY".into(), "offline-fixture-key".into()),
        (
            "OPENROUTER_BASE_URL".into(),
            "http://127.0.0.1:1/api/v1".into(),
        ),
    ]);
    let options = squad_protocol::config::LoadOptions::from_environment(tmp.path().into(), &env);
    let cfg = squad_protocol::config::EffectiveEnvironment::load(&options, &env)
        .validate(&options)
        .unwrap();
    assert!(cfg.openrouter_base_url.ends_with('/'));
}
#[test]
fn mcp_startup_errors_have_specific_remedies() {
    for (message, expected) in [
        ("MCP public URL must use HTTPS", "--public-url"),
        ("MCP public URL must include a hostname", "--public-url"),
        ("MCP OAuth issuer must be an HTTPS URL", "--oauth-issuer"),
        ("could not fetch MCP OAuth provider metadata", "issuer"),
        ("could not fetch MCP OAuth signing keys", "issuer"),
        ("MCP shutdown timed out", "restart"),
    ] {
        let text =
            squad_cli::explain::human(squad_protocol::ErrorCode::UNAVAILABLE, message, "squad mcp");
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("close any other Squad"));
    }
}
#[test]
fn cwd_dotenv_failure_explains_override() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join(".env"), "invalid syntax").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", tmp.path())
        .current_dir(tmp.path())
        .arg("doctor")
        .output()
        .unwrap();
    let text = text(&out);
    assert!(
        text.contains("Working-directory environment file:"),
        "{text}"
    );
    assert!(text.contains("--env-file overrides"));
}
#[test]
fn export_keeps_domain_error_remedy() {
    let temp = tempfile::tempdir().unwrap();
    sessions::select(&temp.path().join("data"), None, true).unwrap();
    let out = invoke(
        temp.path(),
        &[
            "export",
            "tournament",
            "01900000-0000-7000-8000-000000000001",
        ],
        "offline-fixture-key",
    );
    let text = text(&out);
    assert!(!out.status.success());
    assert!(!text.contains("rerun the command"), "{text}");
}
