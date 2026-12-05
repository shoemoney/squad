use clap::CommandFactory;
use std::process::Command;

fn paths(mut command: clap::Command, path: Vec<String>, result: &mut Vec<Vec<String>>) {
    command.build();
    result.push(path.clone());
    for child in command.get_subcommands() {
        let mut next = path.clone();
        next.push(child.get_name().into());
        if child.get_name() == "help" {
            result.push(next);
        } else {
            paths(child.clone(), next, result);
        }
    }
}

#[test]
fn every_help_output_is_snapshotted() {
    let mut all = Vec::new();
    paths(squad_cli::args::Cli::command(), Vec::new(), &mut all);
    let home = tempfile::tempdir().unwrap();
    for path in all {
        let output = Command::new(env!("CARGO_BIN_EXE_squad"))
            .env_clear()
            .env("HOME", home.path())
            .env("TERM", "dumb")
            .current_dir(home.path())
            .args(&path)
            .arg("--help")
            .output()
            .unwrap();
        assert!(output.status.success(), "{path:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{path:?}: {output:?}");
        let name = if path.is_empty() {
            "root".into()
        } else {
            path.join("__")
        };
        let text = String::from_utf8(output.stdout).unwrap();
        // Snapshot the help text independently of terminal whitespace and line endings.
        let text = text
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        insta::assert_snapshot!(name, text);
    }
}

#[test]
fn generated_reference_is_current() {
    let output = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/generate-cli-reference.py"
        ))
        .args(["--check", "--binary", env!("CARGO_BIN_EXE_squad")])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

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
fn version_includes_build_identity_and_usage_errors_keep_suggestions() {
    let output = Command::new(env!("CARGO_BIN_EXE_squad"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    for expected in [env!("CARGO_PKG_VERSION"), "commit ", "built ", "target "] {
        assert!(text.contains(expected), "{text}");
    }
    for args in [
        vec!["sesions"],
        vec!["doctor", "--onlin"],
        vec!["--json", "sesions"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_squad"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            text.contains("not recognized") && text.contains("Recommended"),
            "{text}"
        );
        assert!(text.contains("--help"), "{text}");
    }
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
fn generated_assets_honor_global_output_flags() {
    for args in [vec!["man"], vec!["completions", "bash"]] {
        let quiet = Command::new(env!("CARGO_BIN_EXE_squad"))
            .args(&args)
            .arg("--quiet")
            .env_clear()
            .output()
            .unwrap();
        assert!(quiet.status.success());
        assert!(quiet.stdout.is_empty());
        let json = Command::new(env!("CARGO_BIN_EXE_squad"))
            .args(&args)
            .args(["--quiet", "--json"])
            .env_clear()
            .output()
            .unwrap();
        assert!(json.status.success());
        let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["command"], args[0]);
        assert!(!value["text"].as_str().unwrap().is_empty());
    }
}

#[test]
fn distant_unknown_choices_still_have_a_suggestion_and_specific_help() {
    use clap::Parser;
    for (args, help) in [
        (vec!["squad", "frobnicate"], "Fix: run squad --help."),
        (
            vec!["squad", "doctor", "--frobnicate"],
            "Fix: run squad doctor --help.",
        ),
        (
            vec!["squad", "export", "frobnicate"],
            "Fix: run squad export --help.",
        ),
        (
            vec!["squad", "completions", "frobnicate"],
            "Fix: run squad completions --help.",
        ),
    ] {
        let error = squad_cli::args::Cli::try_parse_from(&args).unwrap_err();
        let text = squad_cli::args::argument_error(
            &error,
            &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        );
        assert!(text.to_lowercase().contains("did you mean"), "{text}");
        assert!(text.contains(help), "{text}");
        assert!(!text.contains("frobnicate"), "{text}");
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
