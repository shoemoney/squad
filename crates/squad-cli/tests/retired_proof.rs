use squad_protocol::config::{LoadOptions, SquadConfig};
use std::collections::BTreeMap;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn explicit_proof_retirement_precedes_any_generations() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":[
            {"id":"openrouter/free","context_length":200000,"pricing":{"prompt":"0","completion":"0"}}
        ]}))).mount(&server).await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    let mut config = SquadConfig::load_with_env(
        &LoadOptions {
            env_file: None,
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        },
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
    )
    .unwrap();
    config.openrouter_base_url = format!("{}/", server.uri());
    let error = squad_cli::catalog::prove_with_progress(
        &config,
        false,
        false,
        &["openrouter/free".into()],
        None,
        false,
    )
    .await
    .unwrap_err();
    for expected in [
        "MODEL_RETIRED",
        "retired from the built-in list",
        "no provider endpoints",
        "Pick a replacement (recommended",
        "Keep using it for this run",
        "Cancel",
    ] {
        assert!(error.contains(expected), "missing {expected}: {error}");
    }

    let run = |server: &MockServer| {
        std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
            .env_clear()
            .env("HOME", root.path())
            .env("OPENROUTER_API_KEY", "fixture-key")
            .env("OPENROUTER_BASE_URL", format!("{}/", server.uri()))
            .current_dir(root.path())
            .args([
                "--env-file",
                "/dev/null",
                "--json",
                "catalog",
                "prove",
                "openrouter/free",
            ])
            .output()
            .unwrap()
    };
    let output = tokio::task::block_in_place(|| run(&server));
    assert_eq!(output.status.code(), Some(5), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let row: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(row["error"]["code"], "UNAVAILABLE");
    assert_eq!(row["error"]["cause"], "unavailable");
    assert_eq!(row["error"]["reason"], "model_retired");
    let message = row["error"]["message"].as_str().unwrap();
    assert!(message.contains("Pick a replacement (recommended") && message.contains("Cancel"));

    let failed_catalog = MockServer::start().await;
    let canary = "private-catalog-provider-response-canary";
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(502).set_body_string(canary))
        .mount(&failed_catalog)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&failed_catalog)
        .await;
    let failed = tokio::task::block_in_place(|| run(&failed_catalog));
    assert!(!failed.status.success());
    assert!(!String::from_utf8_lossy(&failed.stdout).contains(canary));
    assert!(!String::from_utf8_lossy(&failed.stderr).contains(canary));
}
