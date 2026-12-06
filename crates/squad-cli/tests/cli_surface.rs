use std::process::Command;

#[test]
fn completions_parse_in_installed_shells_and_manual_is_roff() {
    let root = tempfile::tempdir().unwrap();
    for shell in ["bash", "zsh", "fish"] {
        let output = Command::new(env!("CARGO_BIN_EXE_squad"))
            .args(["completions", shell])
            .current_dir(root.path())
            .env_clear()
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(!output.stdout.is_empty());
        let script = root.path().join(format!("squad.{shell}"));
        std::fs::write(&script, output.stdout).unwrap();
        match Command::new(shell).arg("-n").arg(script).output() {
            Ok(parsed) => assert!(
                parsed.status.success(),
                "{shell}: {}",
                String::from_utf8_lossy(&parsed.stderr)
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("{shell}: {error}"),
        }
    }
    let output = Command::new(env!("CARGO_BIN_EXE_squad"))
        .arg("man")
        .env_clear()
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains(".TH squad 1"), "{text}");
    assert!(text.contains("completions"));
}

#[test]
fn invalid_proof_selection_and_budgets_are_usage_errors() {
    use clap::Parser;
    for args in [
        vec!["squad", "catalog", "prove"],
        vec!["squad", "catalog", "prove", "--free", "--cheap"],
        vec!["squad", "catalog", "prove", "--free", "--max-usd", "NaN"],
        vec!["squad", "catalog", "prove", "--free", "--max-usd=-1"],
    ] {
        assert_eq!(
            squad_cli::args::Cli::try_parse_from(args)
                .unwrap_err()
                .exit_code(),
            2
        );
    }
    for args in [
        vec!["squad", "export", "room", "--output", "transcript.md"],
        vec!["squad", "export", "room", "-o", "transcript.md"],
    ] {
        let cli = squad_cli::args::Cli::try_parse_from(args).unwrap();
        assert!(
            matches!(cli.command, Some(squad_cli::args::Command::Export(export)) if export.output.as_deref() == Some(std::path::Path::new("transcript.md")))
        );
    }
}

#[test]
fn json_argument_errors_never_echo_arbitrary_values_before_configuration_load() {
    let home = tempfile::tempdir().unwrap();
    let planted = "sk-or-v1-synthetic-credential-must-not-be-reflected";
    let output = Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .args(["catalog", "prove", "--free", "--max-usd", planted, "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stdout.contains(planted), "{stdout}");
    assert!(!stderr.contains(planted), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(value.to_string().contains("INVALID_COMMAND"), "{value}");
    assert!(stdout.contains("squad catalog prove --help"), "{stdout}");
    assert!(stdout.contains("finite nonnegative"), "{stdout}");
}
