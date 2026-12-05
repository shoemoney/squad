use clap::CommandFactory;
use squad_cli::{args::Cli, sessions};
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
    let os_config = if cfg!(target_os = "macos") {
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
        for label in ["OS config file", "Setup file"] {
            assert!(
                text.contains(&format!("{label}: {}", os_config.display())),
                "{text}"
            );
        }
        for expected in [
            "https://openrouter.ai/keys",
            "OS config file:",
            "set -C",
            "umask 077",
            "squad doctor",
        ] {
            assert!(text.contains(expected), "{text}");
        }
    }
    let output = invoke(root.path(), &["doctor", args[0], args[1]], false);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains(&format!("--env-file: {}", path.display())));
    assert!(text.contains("'\\''"));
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

#[test]
fn doctor_failures_have_adjacent_fixes() {
    let root = tempfile::tempdir().unwrap();
    let blocked = root.path().join("blocked");
    std::fs::write(&blocked, "block").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root.path())
        .env("SQUAD_ROUNDS", "0")
        .current_dir(root.path())
        .args(["doctor", "--data-dir", blocked.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<_> = text.lines().collect();
    let mut checks = 0;
    for (i, line) in lines.iter().enumerate() {
        if line.contains(": FAIL -") {
            checks += 1;
            assert!(
                lines[i + 1..]
                    .iter()
                    .take_while(|line| !line.contains(": FAIL"))
                    .any(|line| line.starts_with("Fix:")),
                "{text}"
            );
        }
    }
    assert!(checks >= 3, "{text}");
    assert!(text.contains("unset SQUAD_ROUNDS"));
}

#[test]
fn resume_errors_offer_commands_or_create_session() {
    let root = tempfile::tempdir().unwrap();
    for args in [vec!["export", "room"], vec!["-r"]] {
        let output = invoke(root.path(), &args, true);
        let text = String::from_utf8_lossy(&output.stderr);
        if args == vec!["-r"] {
            assert_eq!(output.status.code(), Some(2));
            assert!(text.contains("needs an interactive terminal"));
            assert!(text.contains("squad send"));
            continue;
        }
        assert!(text.contains("No sessions yet"), "{text}");
        assert!(text.contains("run squad in an interactive terminal"));
        assert!(!text.contains("Recent sessions:"));
    }
    let session = sessions::select(root.path(), None, true).unwrap();
    let mut db = squad_store::open(session.data_dir.join("squad.db")).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    let error = sessions::select(root.path(), Some("ffffffff"), false).unwrap_err();
    assert!(
        error
            .message
            .contains(&format!("squad -r {}  # ", session.id)),
        "{}",
        error.message
    );
    assert!(error.message.contains("(no prompt)"), "{}", error.message);
}

#[test]
fn noninteractive_launch_names_supported_commands() {
    let root = tempfile::tempdir().unwrap();
    let output = invoke(root.path(), &[], true);
    let text = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "needs an interactive terminal",
        "squad send",
        "squad export",
        "squad doctor",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn every_command_has_descriptions_and_examples() {
    fn check(mut command: clap::Command) {
        let help = command.render_long_help().to_string();
        assert!(help.contains("Examples:"), "{help}");
        for arg in command.get_arguments() {
            assert!(
                arg.get_help().is_some(),
                "missing help for {}",
                arg.get_id()
            );
        }
        for sub in command.get_subcommands() {
            assert!(sub.get_about().is_some());
            // clap supplies its own help-dispatch command.
            if sub.get_name() != "help" {
                check(sub.clone());
            }
        }
    }
    check(Cli::command());
}

#[test]
fn lock_holder_process() {
    let Some(path) = std::env::var_os("SQUAD_TEST_LOCK_PATH") else {
        return;
    };
    let _lock = squad_store::room_lock::RoomLock::acquire(Path::new(&path)).unwrap();
    use std::io::Write;
    println!("LOCK_READY");
    std::io::stdout().flush().unwrap();
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
}

#[test]
fn locked_room_names_real_owner_and_recovery() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    let root = tempfile::tempdir().unwrap();
    let session = sessions::select(root.path(), None, true).unwrap();
    let mut owner = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "lock_holder_process", "--nocapture"])
        .env("SQUAD_TEST_LOCK_PATH", session.data_dir.join("main.lock"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut reader = BufReader::new(owner.stdout.take().unwrap());
    loop {
        let mut line = String::new();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line.contains("LOCK_READY") {
            break;
        }
    }
    let output = invoke(
        root.path(),
        &[
            "--data-dir",
            root.path().to_str().unwrap(),
            "send",
            "@all hi",
        ],
        true,
    );
    writeln!(owner.stdin.take().unwrap(), "exit").unwrap();
    assert!(owner.wait().unwrap().success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    for expected in [
        format!("pid {}", owner.id()),
        "Close the other Squad process".into(),
        "Start another session: squad".into(),
    ] {
        assert!(text.contains(&expected), "{text}");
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
        let lines: Vec<_> = text.lines().collect();
        for label in [
            "OpenRouter reachability: FAIL",
            "OpenRouter key validity: FAIL",
        ] {
            let i = lines
                .iter()
                .position(|line| line.starts_with(label))
                .expect(&text);
            assert!(
                lines[i + 1..]
                    .iter()
                    .take_while(|line| !line.contains(": FAIL"))
                    .any(|line| line.starts_with("Fix:")),
                "{text}"
            );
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
    assert!(text.contains("--env-file: /"), "{text}");
    assert!(text.contains("mkdir -p '/'"), "{text}");
}

#[test]
fn default_roster_upgrade_notice_is_visible_once_and_explicit_rosters_are_untouched() {
    let root = tempfile::tempdir().unwrap();
    assert!(
        squad_cli::onboarding::perplexity_upgrade_notice(root.path(), false)
            .unwrap()
            .is_none()
    );
    let notice = squad_cli::onboarding::perplexity_upgrade_notice(root.path(), true)
        .unwrap()
        .expect("default roster upgrade must be announced");
    for word in [
        "@perplexity",
        "up to $0.02 per request",
        "$3.00/M",
        "$15.00/M",
        "@all",
        "remove",
        "SQUAD_MODEL_CLAUDE",
    ] {
        assert!(notice.contains(word), "{word}: {notice}");
    }
    assert!(
        squad_cli::onboarding::perplexity_upgrade_notice(root.path(), true)
            .unwrap()
            .is_none()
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
