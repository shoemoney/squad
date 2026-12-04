use squad_protocol::config::{LoadOptions, SquadConfig};
use std::collections::BTreeMap;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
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
}

#[tokio::test]
async fn invalid_catalog_proof_maximum_retains_typed_public_cause_before_http() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let mut config = SquadConfig::load_with_env(
        &LoadOptions {
            env_file: Some("/dev/null".into()),
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        },
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
    )
    .unwrap();
    config.openrouter_base_url = format!("{}/", server.uri());
    for ceiling in [f64::NAN, f64::INFINITY, -1.] {
        let error = squad_cli::catalog::prove_with_progress(
            &config,
            false,
            false,
            &["fixture/model".into()],
            Some(ceiling),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(
            error,
            squad_cli::catalog::ProofError::InvalidMaximum
        ));
        assert!(error.message().contains("finite nonnegative"));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
