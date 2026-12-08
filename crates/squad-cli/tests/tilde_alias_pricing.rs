//! OpenRouter lists its "~" alias ids with prices. A member configured with one is priced
//! from that exact listing entry, sent as-is, and settled from the usage record, which
//! names the concrete served model. An id the listing lacks is still COST_UNKNOWN.
use serde_json::{Value, json};
use std::process::{Command, Output, Stdio};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

const ALIAS: &str = "~anthropic/claude-opus-latest";
const SERVED: &str = "anthropic/claude-opus-5.5";

fn listing_entry(id: &str, prompt: &str, completion: &str) -> Value {
    json!({
        "id": id, "name": id, "context_length": 200000,
        "pricing": {"prompt": prompt, "completion": completion},
        "top_provider": {"context_length": 200000, "max_completion_tokens": 32000},
        "supported_parameters": ["max_tokens", "reasoning"],
        "architecture": {"input_modalities": ["text"], "output_modalities": ["text"]}
    })
}

async fn provider() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [
            listing_entry("baidu/ernie-5.5-flash-preview:free", "0", "0"),
            listing_entry(ALIAS, "0.000004", "0.00002"),
            listing_entry(SERVED, "0.000004", "0.00002"),
        ]})))
        .mount(&server)
        .await;
    let chunk = |delta: Value, usage: Option<Value>| {
        let mut chunk = json!({"id": "gen-tilde-1", "model": SERVED,
            "choices": [{"index": 0, "delta": delta}]});
        if let Some(usage) = usage {
            chunk["usage"] = usage;
            chunk["choices"][0]["finish_reason"] = json!("stop");
        }
        format!("data: {chunk}\n\n")
    };
    let stream = format!(
        "{}{}data: [DONE]\n\n",
        chunk(json!({"role": "assistant", "content": "hello there"}), None),
        chunk(
            json!({}),
            Some(
                json!({"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15, "cost": 0.000123})
            )
        ),
    );
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(stream, "text/event-stream"))
        .mount(&server)
        .await;
    server
}

fn squad(server: &MockServer, a: &str, args: &[&str]) -> Output {
    let root = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_squad"))
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .env("OPENROUTER_API_KEY", "fixture")
        .env("OPENROUTER_BASE_URL", format!("{}/api/v1/", server.uri()))
        .env("SQUAD_PING", "off")
        .env("SQUAD_MODEL_A", a)
        .env("SQUAD_MODEL_B", SERVED)
        .env("SQUAD_MODEL_C", SERVED)
        .current_dir(root.path())
        .stdin(Stdio::null())
        .arg("--data-dir")
        .arg(root.path().join("data"))
        .args(args)
        .output()
        .unwrap()
}

fn lines(output: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

async fn chat_requests(server: &MockServer) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|request| request.method.as_str() == "POST")
        .map(|request| serde_json::from_slice(&request.body).unwrap())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_listed_tilde_member_quotes_a_real_worst_case_before_any_request() {
    let server = provider().await;
    let output = squad(&server, ALIAS, &["run", "plan", "Build a queue", "--json"]);
    let records = lines(&output);
    let quote = records
        .iter()
        .find(|record| record["type"] == "cost.quote")
        .unwrap_or_else(|| panic!("no quote: {records:?}"));
    assert!(quote["worstCaseUsd"].as_f64().unwrap() > 0.0, "{quote}");
    assert!(
        !records
            .iter()
            .any(|record| record["error"]["code"] == "COST_UNKNOWN"),
        "{records:?}"
    );
    assert!(chat_requests(&server).await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tilde_member_is_sent_as_listed_and_settles_from_the_usage_record() {
    let server = provider().await;
    let output = squad(
        &server,
        ALIAS,
        &[
            "send",
            "--yes-paid",
            "--max-usd",
            "1",
            "--json",
            "@a say hi",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let sent = chat_requests(&server).await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0]["model"], ALIAS);
    let records = lines(&output);
    let usage = records
        .iter()
        .find(|record| record["event"]["kind"] == "usage.record")
        .unwrap_or_else(|| panic!("no usage record: {records:?}"));
    assert_eq!(usage["event"]["payload"]["model"], ALIAS);
    assert_eq!(usage["event"]["payload"]["responseModel"], SERVED);
    assert_eq!(usage["event"]["payload"]["usage"]["costUsd"], 0.000123);
    let settled = records
        .iter()
        .rev()
        .find(|record| record["event"]["kind"] == "budget.state")
        .unwrap();
    assert_eq!(settled["event"]["payload"]["spentUsd"], 0.000123);
    assert_eq!(settled["event"]["payload"]["reservedUsd"], 0.0);
    assert_eq!(settled["event"]["payload"]["unknownCalls"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unlisted_tilde_member_is_cost_unknown_and_says_no_request_was_sent() {
    let server = provider().await;
    let output = squad(
        &server,
        "~anthropic/claude-unlisted-latest",
        &["run", "plan", "Build a queue", "--json"],
    );
    assert_eq!(output.status.code(), Some(6), "{output:?}");
    let records = lines(&output);
    let error = records
        .iter()
        .find(|record| record["type"] == "error")
        .unwrap();
    assert_eq!(error["error"]["code"], "COST_UNKNOWN");
    let message = error["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("No provider request was sent"),
        "{message}"
    );
    assert!(!message.contains("may remain billable"), "{message}");
    assert!(chat_requests(&server).await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fresh_data_dir_models_error_does_not_warn_about_started_calls() {
    let server = provider().await;
    let output = squad(&server, ALIAS, &["models", "--json"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("No cached model snapshot"), "{text}");
    assert!(
        text.contains("no new provider charge is possible"),
        "{text}"
    );
    assert!(!text.contains("may remain billable"), "{text}");
}
