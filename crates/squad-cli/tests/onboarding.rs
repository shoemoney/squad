use squad_cli::args::Cli;
use std::{
    path::Path,
    process::{Command, Output},
};

fn invoke(root: &Path, args: &[&str], key: bool) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_squad"));
    cmd.env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .current_dir(root)
        .args(args);
    if key {
        cmd.env("OPENROUTER_API_KEY", "offline-fixture-key")
            .env("OPENROUTER_BASE_URL", "http://127.0.0.1:1/api/v1/");
    }
    cmd.output().unwrap()
}

#[test]
fn missing_key_launch_and_doctor_share_safe_setup() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("config with 'quote").join("custom");
    let args = ["--env-file", path.to_str().unwrap()];
    let _os_config = if cfg!(target_os = "macos") {
        root.path().join("Library/Application Support/squad/.env")
    } else {
        root.path().join(".config/squad/.env")
    };
    // Missing explicit files still show a recipe on doctor.
    for command in [vec![], vec!["doctor"]] {
        let output = invoke(root.path(), &command, false);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success());
        if command.is_empty() {
            assert_eq!(output.status.code(), Some(2));
            assert!(text.contains("needs an interactive terminal"));
            assert!(text.contains("squad run plan"));
            continue;
        }
        for expected in [
            "No OpenRouter key is configured",
            "https://openrouter.ai/keys",
            "squad setup",
            "squad doctor",
        ] {
            assert!(text.contains(expected), "{text}");
        }
    }
    let output = invoke(root.path(), &["doctor", args[0], args[1]], false);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Environment file not found. Choose a readable --env-file"));
    // Execute the actual printed recipe twice: prove private creation and no overwrite.
    let options = squad_protocol::config::LoadOptions {
        env_file: Some(path.clone()),
        working_dir: root.path().into(),
        config_dir: None,
        data_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let setup = squad_cli::onboarding::setup(&options);
    let recipe = setup
        .split("KEY='your-key-here'")
        .nth(1)
        .unwrap()
        .split("Process environment")
        .next()
        .unwrap();
    for _ in 0..2 {
        let status = Command::new("sh")
            .arg("-c")
            .arg(format!("KEY='fixture'\n{recipe}"))
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "OPENROUTER_API_KEY=fixture\n"
        );
        std::fs::write(&path, "OPENROUTER_API_KEY=fixture\n").unwrap();
    }
    std::fs::write(&path, "preserve me").unwrap();
    assert!(
        Command::new("sh")
            .arg("-c")
            .arg(format!("KEY='changed'\n{recipe}"))
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "preserve me");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[tokio::test]
async fn online_doctor_failures_each_have_a_fix() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
    for response in [
        ResponseTemplate::new(401),
        ResponseTemplate::new(503),
        ResponseTemplate::new(200).set_body_json(serde_json::json!({"unexpected": true})),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(response)
            .mount(&server)
            .await;
        let root = tempfile::tempdir().unwrap();
        let url = format!("{}/api/v1/", server.uri());
        let output = tokio::task::spawn_blocking(move || {
            Command::new(env!("CARGO_BIN_EXE_squad"))
                .env_clear()
                .envs(squad_test_support::isolated_process_environment())
                .env("SQUAD_PING", "off")
                .env("HOME", root.path())
                .env("OPENROUTER_API_KEY", "offline-fixture-key")
                .env("OPENROUTER_BASE_URL", url)
                .current_dir(root.path())
                .args(["doctor", "--online"])
                .output()
                .unwrap()
        })
        .await
        .unwrap();
        assert!(!output.status.success());
        let text = String::from_utf8_lossy(&output.stdout);
        for label in [
            "OpenRouter reachability: FAIL",
            "OpenRouter key validity: FAIL",
        ] {
            assert!(text.contains(label), "{text}");
        }
        assert!(!text.contains("offline-fixture-key"));
    }
}

#[cfg(unix)]
#[test]
fn root_env_file_reports_recovery_without_panicking() {
    let root = tempfile::tempdir().unwrap();
    let output = invoke(root.path(), &["doctor", "--env-file", "/"], false);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Fix:"), "{text}");
    assert!(
        text.contains("Cannot read environment file. Choose a readable --env-file."),
        "{text}"
    );
}

#[test]
fn plain_guidance_is_copyable_offline_and_never_misdiagnoses_the_terminal() {
    for (args, term, plain_env) in [
        (vec!["--plain"], "xterm-256color", "0"),
        (vec![], "dumb", "0"),
        (vec![], "xterm-256color", "1"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_squad"))
            .env_clear()
            .envs(squad_test_support::isolated_process_environment())
            .env("HOME", root.path())
            .env("TERM", term)
            .env("SQUAD_PLAIN", plain_env)
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert_eq!(text.trim(), squad_cli::onboarding::PLAIN_HELP);
        assert!(!text.contains("open a terminal") && !text.contains("needs an interactive"));
        assert!(text.lines().all(|line| line.len() <= 80));
        assert!(!text.contains('\x1b'));
        assert!(output.stderr.is_empty());
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        for command in text
            .lines()
            .filter_map(|line| line.strip_prefix("  squad "))
        {
            // These examples use simple single quotes, so preserve each quoted word group.
            let mut words = vec!["squad".to_owned()];
            let mut quoted = false;
            let mut word = String::new();
            for c in command.chars().chain(std::iter::once(' ')) {
                if c == '\'' {
                    quoted = !quoted;
                } else if c == ' ' && !quoted {
                    if !word.is_empty() {
                        words.push(std::mem::take(&mut word));
                    }
                } else {
                    word.push(c);
                }
            }
            let result = <Cli as clap::Parser>::try_parse_from(words);
            assert!(
                result.is_ok() || result.unwrap_err().kind() == clap::error::ErrorKind::DisplayHelp,
                "{command}"
            );
        }
        let modes = invoke(root.path(), &["modes"], false);
        assert!(modes.status.success());
        let modes = String::from_utf8(modes.stdout).unwrap();
        assert!(modes.contains("tournament") && modes.contains("prd"));
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }
}

#[test]
fn release_notice_uses_current_version_and_old_notice_does_not_suppress_it() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("notice-v0.6.0-perplexity"),
        "old notice already shown",
    )
    .unwrap();
    let notice = squad_cli::onboarding::perplexity_upgrade_notice(root.path(), true)
        .unwrap()
        .expect("a prior release's notice must not suppress the current release");
    assert!(
        notice.contains(&format!("Squad {}", env!("CARGO_PKG_VERSION"))),
        "{notice}"
    );
    assert!(!notice.contains("Squad 0.6.0"), "{notice}");
    for disclosure in [
        "@perplexity",
        "up to $0.02 per request",
        "$3.00/M",
        "$15.00/M",
        "@all",
        "remove",
    ] {
        assert!(
            notice.contains(disclosure),
            "current notice must retain {disclosure}: {notice}"
        );
    }
    assert!(
        squad_cli::onboarding::perplexity_upgrade_notice(root.path(), true)
            .unwrap()
            .is_none()
    );
}
