//! Every CLI failure explains itself: one sentence, a `Fix:` line, no debug text.
use std::{
    path::Path,
    process::{Command, Output, Stdio},
};

const BAD: [&str; 6] = ["Some(", "Err(", "Ok(", "os error", "Error {", "{:?}"];

fn squad(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_squad"));
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .current_dir(root)
        .stdin(Stdio::null())
        .args(args);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn assert_explained(output: &Output, what: &str) {
    assert!(!output.status.success(), "{what}: {output:?}");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.lines().any(|l| l.trim_start().starts_with("Fix:")),
        "{what}: no Fix line\n{text}"
    );
    for bad in BAD {
        assert!(!text.contains(bad), "{what}: contains {bad}\n{text}");
    }
    assert!(text.lines().count() >= 2, "{what}: no sentence\n{text}");
}

#[test]
fn catalog_down_explains_cause_retry_cache_and_doctor() {
    let root = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let output = runtime.block_on(async {
        use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503).set_body_string("upstream unavailable"))
            .mount(&server)
            .await;
        let base = format!("{}/api/v1/", server.uri());
        let root = root.path().to_owned();
        let data = root.join("data").to_str().unwrap().to_owned();
        let output = tokio::task::spawn_blocking(move || {
            squad(
                &root,
                &["send", "@all hi", "--data-dir", &data],
                &[
                    ("OPENROUTER_API_KEY", "fixture"),
                    ("OPENROUTER_BASE_URL", &base),
                    ("SQUAD_MODEL_A", "fixture/a"),
                    ("SQUAD_MODEL_B", "fixture/b"),
                    ("SQUAD_JUDGE_MODEL", "fixture/a"),
                ],
            )
        })
        .await
        .unwrap();
        let requests = server.received_requests().await.unwrap();
        assert!(
            requests
                .iter()
                .any(|request| request.url.path().ends_with("/models"))
        );
        assert!(
            requests
                .iter()
                .all(|request| request.method.as_str() == "GET")
        );
        output
    });
    assert_explained(&output, "catalog down");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("OpenRouter's model list service is temporarily unavailable."),
        "{text}"
    );
    assert!(text.contains("Recommended"), "{text}");
    assert!(!text.contains("upstream unavailable"), "{text}");
    assert!(!text.contains("@all hi"), "{text}");
    assert!(text.contains("squad doctor --online"), "{text}");
    assert!(!text.contains("MODEL_RESOLUTION_FAILED"), "{text}");
}

#[test]
fn session_prefixes_keep_unicode_boundaries_for_damaged_identifiers() {
    for id in [
        "".to_owned(),
        "short".to_owned(),
        "aaaaaaaébbbb".to_owned(),
        "😀".repeat(9),
    ] {
        let prefix = squad_cli::sessions::short_id(&id, std::slice::from_ref(&id));
        assert!(id.starts_with(&prefix));
        assert_eq!(prefix.chars().count(), id.chars().count().min(8));
    }
    let ids = vec![format!("{}a", "é".repeat(8)), format!("{}b", "é".repeat(8))];
    for id in &ids {
        assert_eq!(squad_cli::sessions::short_id(id, &ids), *id);
    }
}
