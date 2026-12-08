use std::{
    path::Path,
    process::{Command, Output, Stdio},
};
fn run(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root)
        // Keep accidental HTTPS fetches on loopback even if a switch regresses.
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .envs(env.iter().copied())
        .current_dir(root)
        .stdin(Stdio::null())
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn catalog_needs_no_key_or_session_and_all_three_switches_disable_updates() {
    for (args, env, file) in [
        (
            vec!["catalog", "--refresh", "--no-catalog-update"],
            vec![],
            "",
        ),
        (
            vec!["catalog", "--refresh"],
            vec![("SQUAD_CATALOG", "off")],
            "",
        ),
        (vec!["catalog", "--refresh"], vec![], "SQUAD_CATALOG=off\n"),
    ] {
        let root = tempfile::tempdir().unwrap();
        if !file.is_empty() {
            std::fs::write(root.path().join("catalog.env"), file).unwrap();
        }
        let mut args = args;
        if !file.is_empty() {
            args.extend(["--env-file", "catalog.env"]);
        }
        let out = run(root.path(), &args, &env);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("Model list updates are off. Using the list on this computer."));
        assert!(text.contains("FREE [judge]"));
        assert!(!text.contains("openrouter/free"));
        assert!(!root.path().join(".local/share/squad").exists());
    }
}
#[test]
fn config_switch_process_override_and_doctor_disclosure() {
    let root = tempfile::tempdir().unwrap();
    let options = squad_protocol::config::LoadOptions::from_environment(
        root.path().into(),
        &Default::default(),
    );
    std::fs::write(root.path().join(".env"), "SQUAD_CATALOG=off\n").unwrap();
    let config = squad_protocol::config::EffectiveEnvironment::load(&options, &Default::default());
    assert!(!config.catalog_enabled());
    let config = squad_protocol::config::EffectiveEnvironment::load(
        &options,
        &std::collections::BTreeMap::from([("SQUAD_CATALOG".into(), "on".into())]),
    );
    assert!(config.catalog_enabled());
    let out = run(root.path(), &["doctor", "--no-catalog-update"], &[]);
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("Model catalog:")
    );
}
#[test]
fn help_explains_refresh_and_privacy_without_prompting() {
    let root = tempfile::tempdir().unwrap();
    let out = run(root.path(), &["catalog", "--help"], &[]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    for term in [
        "--refresh",
        "--no-catalog-update",
        "SQUAD_CATALOG=off",
        "no user data",
    ] {
        assert!(text.contains(term), "{text}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn doctor_online_off_switch_makes_no_catalog_requests() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    let server = MockServer::start().await;
    Mock::given(path("/key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":{}})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[]})))
        .expect(0)
        .mount(&server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let url = format!("{}/", server.uri());
    let out = run(
        root.path(),
        &["doctor", "--online", "--no-catalog-update", "--no-ping"],
        &[
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("OPENROUTER_BASE_URL", &url),
        ],
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("Model list updates are off. Using the list on this computer."),
        "{text}"
    );
    assert!(text.contains("OpenRouter key validity: PASS"), "{text}");
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[test]
fn explicit_missing_config_uses_the_existing_configuration_exit_code() {
    let root = tempfile::tempdir().unwrap();
    let out = run(
        root.path(),
        &[
            "catalog",
            "--no-catalog-update",
            "--env-file",
            "missing.env",
        ],
        &[],
    );
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("Environment file not found. Choose a readable --env-file")
    );
}

#[tokio::test]
async fn keyless_catalog_uses_only_explicit_loopback_test_urls() {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };
    let server = MockServer::start().await;
    let root = tempfile::tempdir().unwrap();
    for (url, body) in [
        (
            "/models",
            include_str!("../../squad-agents/src/catalog/builtin-models.json"),
        ),
        (
            "/hints",
            include_str!("../../squad-agents/src/catalog/builtin-catalog.json"),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(url))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
            .mount(&server)
            .await;
    }
    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env(
            "SQUAD_TEST_CATALOG_MODELS_URL",
            format!("{}/models", server.uri()),
        )
        .env(
            "SQUAD_TEST_CATALOG_HINTS_URL",
            format!("{}/hints", server.uri()),
        )
        .current_dir(root.path())
        .arg("--data-dir")
        .arg(root.path().join("data"))
        .args(["catalog", "--refresh"])
        .output()
        .await
        .unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .any(|line| line == "Downloaded the latest model list and descriptions.")
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|r| !r.headers.contains_key("authorization"))
    );
    assert!(!root.path().join("data/sessions.db").exists());
    server.reset().await;
    let invalid = tokio::process::Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env(
            "SQUAD_TEST_CATALOG_MODELS_URL",
            format!("{}/models", server.uri()),
        )
        .current_dir(root.path())
        .arg("--data-dir")
        .arg(root.path().join("data"))
        .args(["catalog", "--refresh"])
        .output()
        .await
        .unwrap();
    assert!(invalid.status.success());
    assert!(
        String::from_utf8(invalid.stdout)
            .unwrap()
            .contains("Model list updates are off. Using the list on this computer.")
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_model_at_startup_is_a_nonzero_configuration_error() {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[{"id":"fixture/healthy","context_length":100000,"supported_parameters":[],"pricing":{"prompt":"0","completion":"0"}}]}))).mount(&server).await;
    let root = tempfile::tempdir().unwrap();
    let base = format!("{}/api/v1/", server.uri());
    for ping in ["on", "off"] {
        let out = run(
            root.path(),
            &["send", "--no-catalog-update", "@stale hello"],
            &[
                ("SQUAD_PING", ping),
                ("OPENROUTER_API_KEY", "fixture-key"),
                ("OPENROUTER_BASE_URL", &base),
                ("SQUAD_MODEL_STALE", "particle-ai/particle-1:free"),
                ("SQUAD_JUDGE_MODEL", "fixture/healthy"),
            ],
        );
        assert_eq!(out.status.code(), Some(3));
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(
            text.contains("This model name could not be resolved.")
                && text.contains("SQUAD_MODEL_STALE")
                && text.contains("squad catalog")
                && !text.contains("particle-ai/particle-1:free"),
            "{text}"
        );
    }
}
