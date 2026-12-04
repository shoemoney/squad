// The launcher fixture and the wiremock fixture intentionally share wire helpers.
#![allow(clippy::duplicate_mod)]
use std::{path::Path, process::Stdio, time::Duration};

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdin, ChildStdout, Command},
    time::sleep,
};
use wiremock::{
    Mock, Request, ResponseTemplate,
    matchers::{method, path},
};

#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::{FakeOpenRouter, MODEL};

const PROTOCOL_VERSION: &str = "2025-11-25";
const JUDGE: &str = "fixture/judge";
const REPLY: &str = "Use Supabase with a reviewed migration and a rollback drill.";
const TOOLS: [&str; 14] = [
    "squad_ask",
    "squad_blow_it_up",
    "squad_contest_cancel",
    "squad_contest_confirm",
    "squad_contest_result",
    "squad_contest_status",
    "squad_contests_list",
    "squad_forge",
    "squad_grill",
    "squad_negative_nancy",
    "squad_result_read",
    "squad_roster",
    "squad_tournament",
    "squad_tournament_start",
];

// The standalone release gate can target any supplied release executable.
fn squad_binary() -> std::ffi::OsString {
    std::env::var_os("SQUAD_E2E_BINARY").unwrap_or_else(|| env!("CARGO_BIN_EXE_squad").into())
}

fn squad(root: &Path, provider: &FakeOpenRouter) -> Command {
    let mut command = Command::new(squad_binary());
    command
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("SQUAD_PING", "off")
        .env("HOME", root)
        .env("OPENROUTER_BASE_URL", provider.base_url())
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir", "room", "mcp"])
        .kill_on_drop(true);
    command
}

fn initialize_params() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {"name": "Squad MCP integration test", "version": "1"}
    })
}

fn request(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn initialized() -> Value {
    json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
}

fn feature_inventory() -> &'static str {
    static INVENTORY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    INVENTORY.get_or_init(|| {
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/e2e/features-mcp-data.md"),
        )
        .expect("MCP/data feature inventory must exist")
    })
}

fn assert_suggestions_need_fresh_authorization(value: &Value) {
    match value {
        Value::Object(object) => {
            if let Some(call) = object.get("call") {
                assert!(
                    call["arguments"].get("max_usd").is_none(),
                    "Suggestion reuses spend approval: {call}"
                );
                if call["name"].as_str().is_some_and(|name| {
                    [
                        "squad_negative_nancy",
                        "squad_grill",
                        "squad_blow_it_up",
                        "squad_forge",
                        "squad_tournament",
                    ]
                    .contains(&name)
                }) {
                    let description = object["description"]
                        .as_str()
                        .expect("spending suggestion needs description");
                    assert!(
                        description.to_lowercase().contains("costs up to"),
                        "{description}"
                    );
                    assert!(description.contains("needs max_usd"), "{description}");
                }
            }
            for child in object.values() {
                assert_suggestions_need_fresh_authorization(child);
            }
        }
        Value::Array(array) => {
            for child in array {
                assert_suggestions_need_fresh_authorization(child);
            }
        }
        _ => {}
    }
}

fn rpc_result(message: Value, id: u64) -> Value {
    assert_suggestions_need_fresh_authorization(&message);
    assert_eq!(message["jsonrpc"], "2.0", "{message}");
    assert_eq!(message["id"], id, "{message}");
    let result = message
        .get("result")
        .unwrap_or_else(|| panic!("RPC failed: {message}"))
        .clone();
    if let Some(task) = result
        .as_object()
        .filter(|object| object.contains_key("taskId"))
    {
        for key in task.keys() {
            let id = format!("mcp-output-task-{}", key.to_lowercase().replace('_', "-"));
            assert!(
                feature_inventory().contains(&format!("| `{id}` |")),
                "Unlisted task field: {id}"
            );
        }
    }
    result
}

fn check_initialize(result: &Value) -> &str {
    assert_eq!(result["serverInfo"]["name"], "squad", "{result}");
    assert!(result["capabilities"]["tools"].is_object(), "{result}");
    result["protocolVersion"].as_str().unwrap()
}

fn check_tools(list: &Value) {
    let inventory = feature_inventory();
    let tools = list["tools"].as_array().unwrap();
    let mut names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, TOOLS);
    for tool in tools {
        jsonschema::validator_for(&tool["inputSchema"]).expect("valid input schema");
        jsonschema::validator_for(&tool["outputSchema"]).expect("valid output schema");
        let args = match tool["name"].as_str().unwrap() {
            "squad_result_read" => "readresultargs",
            "squad_ask" => "askargs",
            "squad_tournament_start" => "startargs",
            "squad_contest_confirm" => "confirmargs",
            "squad_contest_cancel" | "squad_contest_status" | "squad_contest_result" => "runargs",
            "squad_roster" => "emptyargs",
            "squad_contests_list" => "listargs",
            _ => "modeargs",
        };
        for key in tool["inputSchema"]["properties"]
            .as_object()
            .into_iter()
            .flat_map(|properties| properties.keys())
        {
            let id = format!("mcp-input-{args}-{}", key.to_lowercase().replace('_', "-"));
            assert!(
                inventory.contains(&format!("| `{id}` |")),
                "Unlisted input field: {id}"
            );
        }
        fn output_fields(value: &Value, inventory: &str) {
            match value {
                Value::Object(object) => {
                    if let Some(properties) = object.get("properties").and_then(Value::as_object) {
                        for key in properties.keys() {
                            let id = format!("mcp-output-{}", key.to_lowercase().replace('_', "-"));
                            assert!(
                                inventory.contains(&format!("| `{id}` |")),
                                "Unlisted output field: {id}"
                            );
                        }
                    }
                    for child in object.values() {
                        output_fields(child, inventory);
                    }
                }
                Value::Array(array) => {
                    for child in array {
                        output_fields(child, inventory);
                    }
                }
                _ => {}
            }
        }
        output_fields(&tool["outputSchema"], inventory);
    }
    for (name, max) in [("squad_negative_nancy", 5.0), ("squad_grill", 10.0)] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        assert_eq!(
            tool["inputSchema"]["properties"]["rounds"]["maximum"].as_f64(),
            Some(max),
            "{tool}"
        );
    }
    // Discovery is the help surface for MCP callers. Keep every new direct
    // tool's pricing, cancellation and chaining instructions discoverable.
    for name in [
        "squad_negative_nancy",
        "squad_blow_it_up",
        "squad_tournament",
        "squad_grill",
        "squad_forge",
    ] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let description = tool["description"].as_str().unwrap();
        for instruction in ["max_usd", "daily cap", "cancellation", "report_path"] {
            assert!(
                description.contains(instruction),
                "{name}: missing {instruction}"
            );
        }
    }
    let start = tools
        .iter()
        .find(|tool| tool["name"] == "squad_tournament_start")
        .unwrap();
    let ask = tools
        .iter()
        .find(|tool| tool["name"] == "squad_ask")
        .unwrap();
    assert_eq!(ask["inputSchema"]["required"], json!(["prompt"]));
    assert_eq!(ask["inputSchema"]["additionalProperties"], false);
    assert_eq!(
        ask["inputSchema"]["properties"].as_object().unwrap().len(),
        5
    );
    assert_eq!(
        ask["inputSchema"]["properties"]["max_usd"]["minimum"].as_f64(),
        Some(0.0)
    );
    assert_eq!(
        ask["inputSchema"]["properties"]["max_usd"]["type"],
        json!(["number", "null"])
    );
    for tool in [ask, start] {
        let confirm = &tool["inputSchema"]["properties"]["confirm"];
        assert_eq!(confirm["type"], "boolean");
        assert_eq!(confirm["default"], false);
        assert!(confirm["description"].as_str().unwrap().contains("preview"));
    }
    assert_eq!(start["inputSchema"]["required"], json!(["prompt"]));
    for name in ["prompt", "participants", "request_id"] {
        assert_eq!(
            ask["inputSchema"]["properties"][name],
            start["inputSchema"]["properties"][name]
        );
        assert!(
            start["inputSchema"]["properties"][name].is_object(),
            "{start}"
        );
    }
}

struct StdioMcp {
    child: Child,
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    next_id: u64,
    progress: Vec<Value>,
}

impl StdioMcp {
    async fn start(command: &mut Command) -> Self {
        Self::start_params(command, initialize_params()).await
    }

    async fn start_params(command: &mut Command, params: Value) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut session = Self {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()).lines(),
            child,
            next_id: 0,
            progress: Vec::new(),
        };
        let result = session.call("initialize", params).await;
        check_initialize(&result);
        session.write(initialized()).await;
        session
    }

    async fn write(&mut self, message: Value) {
        let line = format!("{message}\n");
        squad_test_support::timeout(
            Duration::from_secs(5),
            "mcp.rs::write",
            self.input.write_all(line.as_bytes()),
        )
        .await
        .expect("timed out writing MCP request")
        .unwrap();
    }

    async fn call(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.write(request(id, method, params)).await;
        let response = async {
            loop {
                let line = self
                    .output
                    .next_line()
                    .await
                    .unwrap()
                    .unwrap_or_else(|| panic!("Squad closed stdout during {method}"));
                let message: Value = serde_json::from_str(&line)
                    .unwrap_or_else(|_| panic!("Expected JSON-RPC on stdout, got {line:?}"));
                if message.get("id").is_some() {
                    return rpc_result(message, id);
                }
                if message["method"] == "notifications/progress" {
                    self.progress.push(message.clone());
                }
                assert_eq!(message["jsonrpc"], "2.0", "{message}");
                assert!(
                    message["method"]
                        .as_str()
                        .unwrap()
                        .starts_with("notifications/"),
                    "{message}"
                );
            }
        };
        squad_test_support::timeout(Duration::from_secs(10), "mcp.rs::call", response)
            .await
            .unwrap_or_else(|timeout| panic!("{timeout}; RPC method: {method}"))
    }

    async fn tool_response(&mut self, name: &str, arguments: Value) -> Value {
        self.call("tools/call", json!({"name": name, "arguments": arguments}))
            .await
    }

    async fn tool(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.tool_response(name, arguments).await;
        assert_ne!(result["isError"], true, "{name}: {result}");
        result["structuredContent"]
            .as_object()
            .expect("tool result must contain structuredContent");
        result["structuredContent"].clone()
    }

    async fn tool_error(&mut self, name: &str, arguments: Value) -> Value {
        let result = self.tool_response(name, arguments).await;
        assert_eq!(result["isError"], true, "{name}: {result}");
        result["structuredContent"].clone()
    }

    async fn assert_tool_error(&mut self, name: &str, arguments: Value, code: &str) {
        let result = self.tool_response(name, arguments).await;
        assert_eq!(result["isError"], true, "{name}: {result}");
        assert_eq!(
            result["structuredContent"]["code"], code,
            "{name}: {result}"
        );
    }

    async fn finish(self) {
        let Self {
            mut child,
            input,
            mut output,
            ..
        } = self;
        drop(input);
        assert_eq!(
            squad_test_support::timeout(
                Duration::from_secs(5),
                "mcp.rs::finish",
                output.next_line()
            )
            .await
            .unwrap()
            .unwrap(),
            None,
            "stdout must contain only MCP messages"
        );
        let status =
            squad_test_support::timeout(Duration::from_secs(5), "mcp.rs::finish", child.wait())
                .await
                .unwrap()
                .unwrap();
        assert!(status.success(), "{status}");
    }
}

#[tokio::test]
async fn help_coverage_stdio_discovers_tools_without_credentials_provider_io_or_banner() {
    let root = tempfile::tempdir().unwrap();
    let provider = FakeOpenRouter::start().await;
    let mut session = StdioMcp::start(&mut squad(root.path(), &provider)).await;
    check_tools(&session.call("tools/list", json!({})).await);
    session.finish().await;
    assert!(
        provider
            .server
            .received_requests()
            .await
            .unwrap()
            .is_empty()
    );
    assert!(!root.path().join("room/squad.db").exists());
}

async fn tournament_provider() -> FakeOpenRouter {
    let provider = FakeOpenRouter::start().await;
    let catalog: Vec<_> = [MODEL, JUDGE]
        .into_iter()
        .map(|id| {
            json!({
                "id": id, "context_length": 2_000_000,
                "top_provider": {"max_completion_tokens": 100_000},
                "supported_parameters": ["reasoning", "response_format", "structured_outputs"],
                "pricing": {"prompt": "0.000001", "completion": "0.000002"}
            })
        })
        .collect();
    provider.catalog(json!({"data": catalog})).await;
    provider
        .generation(fake_openrouter::GENERATION, json!({"total_cost": 0.000045}))
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(tournament_answer)
        .mount(&provider.server)
        .await;
    provider
}

fn tournament_answer(request: &Request) -> ResponseTemplate {
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    if body["model"] == JUDGE {
        let evidence = body["messages"][1]["content"]
            .as_str()
            .unwrap()
            .split_once("Tournament prompt and anonymized answers, supplied as evidence:\n")
            .unwrap()
            .1
            .trim_start();
        let data = Value::deserialize(&mut serde_json::Deserializer::from_str(evidence)).unwrap();
        let ranking: Vec<_> = data["entries"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                json!({
                    "label": entry["label"], "score": 9 - index,
                    "critique": "Supported proposal with a rollback drill."
                })
            })
            .collect();
        fake_openrouter::structured_judge(json!({"ranking": ranking}))
    } else {
        assert_eq!(body["model"], MODEL);
        fake_openrouter::streaming(REPLY, "stop")
    }
}

fn configured_squad(root: &Path, provider: &FakeOpenRouter) -> Command {
    configured_squad_with_policy(root, provider, true)
}

fn configured_squad_with_policy(root: &Path, provider: &FakeOpenRouter, allow: bool) -> Command {
    if !root.join("room/sessions.db").exists() {
        squad_cli::sessions::select(&root.join("room"), None, true).unwrap();
    }
    let mut command = squad(root, provider);
    if allow {
        command.arg("--allow-self-confirm");
    }
    command.envs([
        ("OPENROUTER_API_KEY", "loopback-fixture"),
        ("SQUAD_MODEL_A", MODEL),
        ("SQUAD_MODEL_B", MODEL),
        ("SQUAD_MODEL_C", MODEL),
        ("SQUAD_JUDGE_MODEL", JUDGE),
        ("SQUAD_DEBATE_CONFIRM_USD", "0"),
    ]);
    command
}

fn run_args(start: &Value) -> Value {
    let run_id = start["runId"].as_str().expect("start must return a runId");
    json!({"run_id": run_id})
}

#[tokio::test]
async fn stdio_requires_server_opt_in_for_self_confirmation() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad_with_policy(
        root.path(),
        &provider,
        false,
    ))
    .await;
    let denied = session
        .tool_error(
            "squad_tournament_start",
            json!({"prompt": "Plan", "confirm": true}),
        )
        .await;
    assert_eq!(denied["code"], "INVALID_COMMAND");
    assert_eq!(
        denied["message"],
        "MCP self-confirmation is disabled. Restart with --allow-self-confirm only after operator authorization. Only tournament previews can also be confirmed in the TUI; ordinary-question previews require MCP approval."
    );
    let pending = session
        .tool("squad_tournament_start", json!({"prompt": "Plan"}))
        .await;
    assert_eq!(pending["status"], "pending_confirmation");
    let denied_confirm = session
        .tool_error(
            "squad_contest_confirm",
            json!({"run_id": pending["runId"], "confirm": true}),
        )
        .await;
    assert_eq!(denied_confirm, denied);
    let declined = session
        .tool(
            "squad_contest_confirm",
            json!({"run_id": pending["runId"], "confirm": false}),
        )
        .await;
    assert_eq!(declined["status"], "cancelled");
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;

    let root = tempfile::tempdir().unwrap();
    let mut command = configured_squad_with_policy(root.path(), &provider, false);
    command.env("SQUAD_DEBATE_CONFIRM_USD", "100000");
    let mut session = StdioMcp::start(&mut command).await;
    let start = session
        .tool("squad_tournament_start", json!({"prompt": "Plan"}))
        .await;
    assert_eq!(start["status"], "running", "{start}");
    session.tool("squad_contest_cancel", run_args(&start)).await;
    session.finish().await;
}

#[tokio::test]
async fn stdio_tournament_confirms_runs_and_retries_once_per_request() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let start_args = json!({
        "prompt": "Plan a Supabase migration with a rollback drill.",
        "participants": ["a", "b", "c"],
        "request_id": "019a0000-0000-7000-8000-000000000001"
    });
    let start = session
        .tool("squad_tournament_start", start_args.clone())
        .await;
    let run = run_args(&start);
    assert!(start["contestId"].is_string(), "{start}");
    assert_eq!(start["status"], "pending_confirmation", "{start}");
    assert!(start["estimatedUsd"].as_f64().unwrap() > 0.0, "{start}");
    assert!(start["reservedUsd"].as_f64().unwrap() > 0.0, "{start}");
    assert!(provider.captured_bodies().await.is_empty());

    let duplicate = session
        .tool("squad_tournament_start", start_args.clone())
        .await;
    assert_eq!(duplicate["runId"], start["runId"]);
    assert_eq!(duplicate["contestId"], start["contestId"]);
    assert!(provider.captured_bodies().await.is_empty());

    let mut conflict = start_args.clone();
    conflict["prompt"] = json!("This is a different brief.");
    session
        .assert_tool_error("squad_tournament_start", conflict, "IDEMPOTENCY_CONFLICT")
        .await;
    let mut preconfirmed = start_args.clone();
    preconfirmed["confirm"] = json!(true);
    session
        .assert_tool_error(
            "squad_tournament_start",
            preconfirmed.clone(),
            "IDEMPOTENCY_CONFLICT",
        )
        .await;
    let approval = json!({"run_id": run["run_id"], "confirm": true});
    session
        .tool("squad_contest_confirm", approval.clone())
        .await;
    let status = squad_test_support::timeout(
        Duration::from_secs(15),
        "mcp.rs::stdio_tournament_confirms_runs_and_retries_once_per_request",
        async {
            loop {
                let status = session.tool("squad_contest_status", run.clone()).await;
                if status["status"] == "complete" {
                    break status;
                }
                assert_eq!(status["status"], "running", "{status}");
                sleep(Duration::from_millis(25)).await;
            }
        },
    )
    .await
    .expect("tournament never completed");
    assert_eq!(status["contestId"], start["contestId"]);
    assert_eq!(status["usage"]["calls"], 7, "{status}");
    assert_eq!(status["usage"]["unknownCalls"], 0, "{status}");
    let retry = session
        .tool("squad_contest_confirm", approval.clone())
        .await;
    assert_eq!(retry, status);
    let cancelled = session.tool("squad_contest_cancel", run.clone()).await;
    assert_eq!(cancelled, status);
    let result = session.tool("squad_contest_result", run.clone()).await;
    assert_eq!(result["winnerPlan"], REPLY, "{result}");
    assert!(
        matches!(result["champion"].as_str(), Some("a" | "b" | "c")),
        "{result}"
    );
    assert_eq!(
        result["placements"].as_array().unwrap().len(),
        3,
        "{result}"
    );
    assert!(
        !result.to_string().contains("PRIVATE REASONING"),
        "{result}"
    );

    let duplicate = session
        .tool("squad_tournament_start", start_args.clone())
        .await;
    assert_eq!(duplicate["runId"], start["runId"]);
    assert_eq!(duplicate["contestId"], start["contestId"]);
    let listed = session.tool("squad_contests_list", json!({})).await;
    let runs = listed["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1, "{listed}");
    assert_eq!(runs[0]["runId"], start["runId"]);
    assert_eq!(runs[0]["status"], "complete");

    session.finish().await;
    let mut reopened = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let duplicate = reopened.tool("squad_tournament_start", start_args).await;
    assert_eq!(duplicate, status);
    reopened
        .assert_tool_error(
            "squad_tournament_start",
            preconfirmed,
            "IDEMPOTENCY_CONFLICT",
        )
        .await;
    let retry = reopened.tool("squad_contest_confirm", approval).await;
    assert_eq!(retry, status);
    reopened
        .assert_tool_error(
            "squad_contest_confirm",
            json!({"run_id": run["run_id"], "confirm": false}),
            "IDEMPOTENCY_CONFLICT",
        )
        .await;
    reopened.finish().await;

    assert_eq!(provider.captured_bodies().await.len(), 7);
    let db = rusqlite::Connection::open_with_flags(
        squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
            .unwrap()
            .data_dir
            .join("squad.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let attempts: i64 = db
        .query_row("SELECT count(*) FROM attempts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(attempts, 7);
    let ledger: (i64, i64, i64) = db
        .query_row(
            "SELECT SUM(spent_micros), SUM(reserved_micros), SUM(unknown_calls) FROM spend_daily",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(ledger, (315, 0, 0));
    let champions: i64 = db
        .query_row(
            "SELECT count(*) FROM events WHERE kind = 'tournament.champion'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(champions, 1);
}

#[tokio::test]
async fn stdio_cancels_pending_tournament_without_provider_calls() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let start = session
        .tool(
            "squad_tournament_start",
            json!({
                "prompt": "Cancel this plan before any model is called.",
                "participants": ["a", "b", "c"]
            }),
        )
        .await;
    assert_eq!(start["status"], "pending_confirmation", "{start}");
    let run = run_args(&start);
    session.tool("squad_contest_cancel", run.clone()).await;
    let status = session.tool("squad_contest_status", run.clone()).await;
    assert_eq!(status["status"], "cancelled", "{status}");
    session.finish().await;

    let mut reopened = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let retry = reopened
        .tool(
            "squad_contest_confirm",
            json!({"run_id": run["run_id"], "confirm": false}),
        )
        .await;
    assert_eq!(retry, status);
    reopened
        .assert_tool_error(
            "squad_contest_confirm",
            json!({"run_id": run["run_id"], "confirm": true}),
            "IDEMPOTENCY_CONFLICT",
        )
        .await;
    reopened.finish().await;
    assert!(provider.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn stdio_read_tools_preserve_expired_preflight_until_next_start() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let start_args = json!({
        "prompt": "This approval window will expire.",
        "request_id": "019a0000-0000-7000-8000-000000000002"
    });
    let start = session
        .tool("squad_tournament_start", start_args.clone())
        .await;
    assert_eq!(start["status"], "pending_confirmation", "{start}");
    let contest_id = start["contestId"].as_str().unwrap();
    let run = run_args(&start);

    // Backdate the estimate in both persisted copies to exercise the real
    // deadline without waiting for the production approval window.
    let mut db = rusqlite::Connection::open(
        squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
            .unwrap()
            .data_dir
            .join("squad.db"),
    )
    .unwrap();
    db.busy_timeout(Duration::from_secs(2)).unwrap();
    let tx = db.transaction().unwrap();
    let deadline = "2000-01-01T00:00:00Z";
    assert_eq!(
        tx.execute(
            "UPDATE contests SET expires_at=?1,plan_json=json_set(plan_json,'$.base.expiresAt',?1) WHERE contest_id=?2",
            [deadline, contest_id],
        )
        .unwrap(),
        1
    );
    assert_eq!(
        tx.execute(
            "UPDATE events SET payload=json_set(payload,'$.base.expiresAt',?1) WHERE kind='tournament.preflight' AND json_extract(payload,'$.base.contestId')=?2",
            [deadline, contest_id],
        )
        .unwrap(),
        1
    );
    tx.commit().unwrap();

    let events_before: i64 = db
        .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
        .unwrap();
    let status = session.tool("squad_contest_status", run.clone()).await;
    assert_eq!(status["status"], "pending_confirmation");
    session
        .assert_tool_error("squad_contest_result", run.clone(), "NOT_READY")
        .await;
    session.tool("squad_contests_list", json!({})).await;
    let events_after: i64 = db
        .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
        .unwrap();
    assert_eq!(
        events_after, events_before,
        "read-only tools must not expire preflights"
    );
    let active: bool = db
        .query_row(
            "SELECT active FROM contests WHERE contest_id=?",
            [contest_id],
            |row| row.get(0),
        )
        .unwrap();
    assert!(active);

    let fresh = session
        .tool(
            "squad_tournament_start",
            json!({"prompt": "Estimate a fresh plan."}),
        )
        .await;
    assert_eq!(fresh["status"], "pending_confirmation", "{fresh}");
    assert_ne!(fresh["runId"], start["runId"], "{fresh}");
    let expired = session.tool("squad_tournament_start", start_args).await;
    assert_eq!(expired["status"], "expired", "{expired}");
    assert_eq!(expired["contestId"], contest_id, "{expired}");
    session
        .assert_tool_error(
            "squad_contest_confirm",
            json!({"run_id": run["run_id"], "confirm": true}),
            "CONTEST_PLAN_EXPIRED",
        )
        .await;
    let durable_state: (bool, String) = db
        .query_row(
            "SELECT active,json_extract(state_json,'$.terminalReason') FROM contests WHERE contest_id=?",
            [contest_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(durable_state, (false, "expired".into()));
    let expiry_events: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM events WHERE kind='contest.preflight.result' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.status')='expired'",
            [contest_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(expiry_events, 1);
    session.finish().await;
    assert!(provider.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn stdio_preconfirmation_still_obeys_the_daily_cap() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_DAILY_MAX_USD", "0.000001");
    let mut session = StdioMcp::start(&mut command).await;
    let args = json!({
        "prompt": "Plan a Supabase migration.",
        "confirm": true,
        "request_id": "019a0000-0000-7000-8000-000000000003"
    });
    session
        .assert_tool_error(
            "squad_ask",
            json!({"prompt":"Plan","confirm":true}),
            "DAILY_MAX_REACHED",
        )
        .await;
    let refusal = session
        .tool_error("squad_tournament_start", args.clone())
        .await;
    assert_eq!(refusal["code"], "DAILY_MAX_REACHED");
    let message = refusal["message"].as_str().unwrap();
    for word in [
        "Expected cost",
        "reservation",
        "daily limit",
        "fewer",
        "SQUAD_DAILY_MAX_USD",
    ] {
        assert!(message.contains(word), "{refusal}");
    }
    session
        .assert_tool_error("squad_tournament_start", args.clone(), "DAILY_MAX_REACHED")
        .await;
    session
        .assert_tool_error("squad_tournament_start", args.clone(), "DAILY_MAX_REACHED")
        .await;
    let mut changed = args;
    changed["confirm"] = json!(false);
    // A cap refusal rolls back and never claims the request id, so even a
    // changed retry is judged on the cap, not as an idempotency conflict.
    session
        .assert_tool_error("squad_tournament_start", changed, "DAILY_MAX_REACHED")
        .await;
    session.finish().await;
    assert!(provider.captured_bodies().await.is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn streamable_http_requires_bearer_for_discovery_and_calls() {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};

    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let token = "squad-mcp-test-token-0123456789abcdef";
    let token_file = root.path().join("mcp-token");
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&token_file)
        .unwrap();
    writeln!(file, "{token}").unwrap();
    drop(file);

    let mut child = configured_squad(root.path(), &provider)
        .args(["--http", "127.0.0.1:0", "--token-file"])
        .arg(token_file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let initialize = request(1, "initialize", initialize_params());
    let (endpoint, denied) = squad_test_support::timeout(
        Duration::from_secs(10),
        "mcp.rs::streamable_http_requires_bearer_for_discovery_and_calls",
        async {
            // Own the ephemeral listener continuously, and retain the original
            // total startup + first-response cap across both synchronization steps.
            let endpoint = loop {
                let line = lines.next_line().await.unwrap().expect("server startup");
                if let Some(address) = line.strip_prefix("Squad MCP HTTP listening on ") {
                    break format!("http://{address}");
                }
            };
            let denied = http_send(
                client
                    .post(&endpoint)
                    .header("Accept", "application/json, text/event-stream")
                    .json(&initialize),
            )
            .await
            .unwrap();
            (endpoint, denied)
        },
    )
    .await
    .expect("Squad never started listening");
    let post = || {
        client
            .post(&endpoint)
            .header("Accept", "application/json, text/event-stream")
    };
    assert_eq!(denied.status(), reqwest::StatusCode::UNAUTHORIZED);
    assert_eq!(denied.headers()["WWW-Authenticate"], "Bearer");

    let response = http_send(post().bearer_auth(token).json(&initialize))
        .await
        .unwrap();
    let session_id = response.headers().get("Mcp-Session-Id").unwrap().clone();
    let result = rpc_result(http_message(response).await, 1);
    let version = check_initialize(&result);
    let session_post = || {
        post()
            .header("Mcp-Session-Id", session_id.clone())
            .header("MCP-Protocol-Version", version)
    };
    let notification = http_send(session_post().bearer_auth(token).json(&initialized()))
        .await
        .unwrap();
    assert_eq!(notification.status(), reqwest::StatusCode::ACCEPTED);
    let list = request(2, "tools/list", json!({}));
    let denied = http_send(session_post().bearer_auth("incorrect-token").json(&list))
        .await
        .unwrap();
    assert_eq!(denied.status(), reqwest::StatusCode::UNAUTHORIZED);
    let response = http_send(session_post().bearer_auth(token).json(&list))
        .await
        .unwrap();
    check_tools(&rpc_result(http_message(response).await, 2));
    assert!(
        provider
            .server
            .received_requests()
            .await
            .unwrap()
            .is_empty()
    );

    let call = request(
        3,
        "tools/call",
        json!({
            "name": "squad_contests_list", "arguments": {}
        }),
    );
    let response = http_send(session_post().bearer_auth(token).json(&call))
        .await
        .unwrap();
    let result = rpc_result(http_message(response).await, 3);
    assert_ne!(result["isError"], true, "{result}");
    assert_eq!(result["structuredContent"]["runs"], json!([]), "{result}");
    child.kill().await.unwrap();
    assert!(provider.captured_bodies().await.is_empty());
}

#[cfg(unix)]
async fn http_send(request: reqwest::RequestBuilder) -> reqwest::Result<reqwest::Response> {
    squad_test_support::timeout(
        Duration::from_secs(5),
        "MCP HTTP response headers",
        request.send(),
    )
    .await
    .unwrap()
}

#[cfg(unix)]
async fn http_message(response: reqwest::Response) -> Value {
    squad_test_support::timeout(Duration::from_secs(5), "MCP HTTP response body", async {
        let mut response = response.error_for_status().unwrap();
        let content_type = response.headers()["Content-Type"].to_str().unwrap();
        if content_type.starts_with("application/json") {
            return response.json().await.unwrap();
        }
        assert!(
            content_type.starts_with("text/event-stream"),
            "{content_type}"
        );
        let mut pending = Vec::new();
        while let Some(chunk) = response.chunk().await.unwrap() {
            pending.extend_from_slice(&chunk);
            while let Some(newline) = pending.iter().position(|byte| *byte == b'\n') {
                let line: Vec<_> = pending.drain(..=newline).collect();
                let line = std::str::from_utf8(&line).unwrap();
                if let Some(data) = line.strip_prefix("data:") {
                    let data = data.trim();
                    if data.is_empty() {
                        continue;
                    }
                    let message: Value = serde_json::from_str(data).unwrap();
                    if message.get("id").is_some() {
                        return message;
                    }
                }
            }
        }
        panic!("MCP HTTP stream ended without a response");
    })
    .await
    .unwrap()
}

#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;

#[tokio::test]
async fn offline_empty_directory_tournament_estimates_and_resumed_details() {
    use squad_tui::{
        composed::Composed,
        fx::{ColorTier, Palette},
        session::{RoomSnapshot, Session},
    };
    for count in [4, 7] {
        let root = tempfile::tempdir().unwrap();
        let provider =
            offline::OfflineServer::start_sized("happy", 0, 0, if count == 4 { 4 } else { 6 })
                .await
                .unwrap();
        let mut command = Command::new(squad_binary());
        command
            .env_clear()
            .envs(squad_test_support::isolated_process_environment())
            .env("HOME", root.path())
            .current_dir(root.path())
            .args([
                "--env-file",
                "/dev/null",
                "--data-dir",
                "room",
                "mcp",
                "--allow-self-confirm",
            ])
            .kill_on_drop(true);
        for line in provider.environment().lines() {
            let (name, value) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            command.env(name, value.trim_matches('\''));
        }
        // Full-size entries plus retained replay answers raise the seven-entrant
        // forecast. Keep forecast < cap < worst case; all money assertions stay.
        let daily_cap = if count == 4 { 1.0 } else { 4.0 };
        command.env("SQUAD_DAILY_MAX_USD", daily_cap.to_string());
        // No TUI, session helper, credentials or pre-existing data directory.
        assert!(!root.path().join("room").exists());
        let mut client = StdioMcp::start(&mut command).await;
        let roster = client.tool("squad_roster", json!({})).await;
        assert_eq!(
            roster["participants"].as_array().unwrap().len(),
            if count == 4 { 5 } else { 7 }
        );
        let start = client.tool("squad_tournament_start", if count == 4 {json!({"prompt":"Propose a service", "participants":["member0","member1","member2","member3"]})} else {json!({"prompt":"Propose a service"})}).await;
        assert!(start["estimatedUsd"].as_f64().unwrap() < daily_cap);
        assert!(start["reservedUsd"].as_f64().unwrap() < daily_cap);
        assert!(start["worstCaseUsd"].as_f64().unwrap() > daily_cap);
        eprintln!("R5 estimate {count} entrants: {start}");
        let result = squad_test_support::timeout(
            Duration::from_secs(60),
            "mcp.rs::offline_empty_directory_tournament_estimates_and_resumed_details",
            async {
                loop {
                    let status = client.tool("squad_contest_status", run_args(&start)).await;
                    if status["status"] != "running" {
                        break status;
                    }
                    sleep(Duration::from_millis(20)).await;
                }
            },
        )
        .await
        .unwrap();
        assert_eq!(result["status"], "complete", "{result}");
        assert_eq!(result["usage"]["calls"], if count == 4 { 12 } else { 33 });
        assert_eq!(result["usage"]["unknownCalls"], 0);
        eprintln!("R5 result {count} entrants: {result}");
        let calibrated = client.tool("squad_tournament_start", if count == 4 {json!({"prompt":"Propose a service", "participants":["member0","member1","member2","member3"]})} else {json!({"prompt":"Propose a service"})}).await;
        assert!(
            calibrated["estimatedUsd"].as_f64().unwrap() < start["estimatedUsd"].as_f64().unwrap(),
            "calibration did not use prior runs: {calibrated}"
        );
        eprintln!("R5 calibrated {count} entrants: {calibrated}");
        client
            .tool("squad_contest_cancel", run_args(&calibrated))
            .await;
        client.finish().await;
        let selected =
            squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
        let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
        let mut query = db.prepare("SELECT seq FROM events ORDER BY seq").unwrap();
        let events = query
            .query_map([], |r| r.get::<_, i64>(0))
            .unwrap()
            .map(|seq| squad_store::events::at(&db, seq.unwrap()).unwrap())
            .collect::<Vec<_>>();
        let mut session = Session::default();
        session.restore(RoomSnapshot {
            events,
            ..Default::default()
        });
        let mut composed = Composed::default();
        composed.toggle_verdict(); // F7, the advertised Details action.
        composed.prepare(&session, 120, &Palette::new(ColorTier::TrueColor));
        let id = start["contestId"].as_str().unwrap().parse().unwrap();
        let card = composed.transcript.message(id).unwrap();
        for (contest, view) in &session.tournaments {
            if contest.to_string() != start["contestId"].as_str().unwrap() {
                continue;
            }
            for round in &view.rounds {
                for entry in &round.entries {
                    assert!(card.source.contains(&entry.text), "missing answer");
                }
                for rank in &round.ranking {
                    assert!(card.source.contains(&rank.critique), "missing critique");
                }
            }
        }
        assert!(
            card.source.contains("F7"),
            "missing details key: {}",
            card.source
        );
    }
}

#[tokio::test]
async fn stdio_ordinary_question_confirms_reopens_and_returns_each_reply() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.envs([("SQUAD_DAILY_MAX_USD", "0.1"), ("SQUAD_CONFIRM_USD", "0")]);
    let mut session = StdioMcp::start(&mut command).await;
    let args = json!({"prompt":"Explain @all $tournament literally", "participants":["a","b"],"request_id":"019a0000-0000-7000-8000-000000000004"});
    let start = session.tool("squad_ask", args.clone()).await;
    assert_eq!(start["status"], "pending_confirmation", "{start}");
    assert_eq!(start["reservedUsd"], 0.0);
    assert!(provider.captured_bodies().await.is_empty());
    assert_eq!(session.tool("squad_ask", args.clone()).await, start);
    session
        .assert_tool_error("squad_contest_result", run_args(&start), "NOT_READY")
        .await;
    let mut conflict = args.clone();
    conflict["prompt"] = json!("Changed question");
    session
        .assert_tool_error("squad_ask", conflict, "IDEMPOTENCY_CONFLICT")
        .await;
    session.finish().await;
    let mut command = configured_squad(root.path(), &provider);
    command.envs([("SQUAD_DAILY_MAX_USD", "0.1"), ("SQUAD_CONFIRM_USD", "0")]);
    let mut session = StdioMcp::start(&mut command).await;
    let approval = start["next_call"]["arguments"].clone();
    session
        .tool("squad_contest_confirm", approval.clone())
        .await;
    let done = squad_test_support::timeout(
        Duration::from_secs(15),
        "mcp.rs::stdio_ordinary_question_confirms_reopens_and_returns_each_reply",
        async {
            loop {
                let status = session.tool("squad_contest_status", run_args(&start)).await;
                if status["status"] != "running" {
                    break status;
                }
                sleep(Duration::from_millis(20)).await;
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(done["status"], "complete", "{done}");
    let result = session.tool("squad_contest_result", run_args(&start)).await;
    assert_eq!(result["replies"].as_array().unwrap().len(), 2, "{result}");
    for reply in result["replies"].as_array().unwrap() {
        assert!(matches!(reply["member"].as_str(), Some("a" | "b")));
        assert_eq!(reply["reply"], REPLY);
    }
    assert_eq!(result["usage"]["calls"], 2);
    assert_eq!(result["reservedUsd"], 0.0);
    assert_eq!(session.tool("squad_contest_confirm", approval).await, done);
    assert_eq!(
        session.tool("squad_contest_cancel", run_args(&start)).await,
        done
    );
    assert_eq!(session.tool("squad_ask", args).await, done);
    assert_eq!(
        session.tool("squad_contests_list", json!({})).await["runs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    session.finish().await;
    assert_eq!(provider.captured_bodies().await.len(), 2);
}

#[tokio::test]
async fn stdio_ordinary_question_confirmation_policy_and_scoped_cancellation() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad_with_policy(root.path(), &provider, false);
    command.env("SQUAD_CONFIRM_USD", "0");
    let mut session = StdioMcp::start(&mut command).await;
    let pending = session
        .tool(
            "squad_ask",
            json!({"prompt":"Plan","participants":["a"],"confirm":true}),
        )
        .await;
    assert_eq!(pending["status"], "pending_confirmation");
    session
        .assert_tool_error(
            "squad_contest_confirm",
            json!({"run_id":pending["runId"],"confirm":true}),
            "INVALID_COMMAND",
        )
        .await;
    assert_eq!(
        session
            .tool("squad_contest_cancel", run_args(&pending))
            .await["status"],
        "cancelled"
    );
    let all = session
        .tool("squad_ask", json!({"prompt":"Everyone"}))
        .await;
    assert_eq!(all["participants"].as_array().unwrap().len(), 3);
    session.tool("squad_contest_cancel", run_args(&all)).await;
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(|request: &Request| {
            tournament_answer(request).set_delay(Duration::from_secs(1))
        })
        .with_priority(1)
        .mount(&provider.server)
        .await;

    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_CONFIRM_USD", "100000");
    let mut session = StdioMcp::start(&mut command).await;
    let first = session
        .tool("squad_ask", json!({"prompt":"First","participants":["a"]}))
        .await;
    let second = session
        .tool("squad_ask", json!({"prompt":"Second","participants":["b"]}))
        .await;
    for preview in [&first, &second] {
        session
            .tool(
                "squad_contest_confirm",
                preview["next_call"]["arguments"].clone(),
            )
            .await;
    }
    squad_test_support::timeout(
        Duration::from_secs(5),
        "mcp.rs::stdio_ordinary_question_confirmation_policy_and_scoped_cancellation",
        async {
            loop {
                let status = session.tool("squad_contest_status", run_args(&first)).await;
                if status["usage"]["calls"] == 1 {
                    break;
                }
                sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(
        session.tool("squad_contest_cancel", run_args(&first)).await["status"],
        "cancelled"
    );
    let done = squad_test_support::timeout(
        Duration::from_secs(15),
        "mcp.rs::stdio_ordinary_question_confirmation_policy_and_scoped_cancellation",
        async {
            loop {
                let status = session
                    .tool("squad_contest_status", run_args(&second))
                    .await;
                if status["status"] != "running" {
                    break status;
                }
                sleep(Duration::from_millis(20)).await;
            }
        },
    )
    .await
    .unwrap();
    assert_eq!(done["status"], "complete", "{done}");
    assert_eq!(done["replies"][0]["member"], "b");
    session.finish().await;
}

#[tokio::test]
async fn stdio_ordinary_question_expiry_is_durable_and_validates_recipients() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_CONFIRM_USD", "0");
    let mut session = StdioMcp::start(&mut command).await;
    session
        .assert_tool_error(
            "squad_ask",
            json!({"prompt":"Plan","participants":[]}),
            "INVALID_COMMAND",
        )
        .await;
    session
        .assert_tool_error(
            "squad_ask",
            json!({"prompt":"Plan","participants":["unknown"]}),
            "UNKNOWN_RECIPIENT",
        )
        .await;
    let start = session
        .tool(
            "squad_ask",
            json!({"prompt":"Expire this","participants":["a"]}),
        )
        .await;
    let data = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
        .unwrap()
        .data_dir;
    let db = rusqlite::Connection::open(data.join("squad.db")).unwrap();
    db.execute(
        "UPDATE room_questions SET expires_at='2000-01-01T00:00:00Z' WHERE run_id=?",
        [start["runId"].as_str().unwrap()],
    )
    .unwrap();
    assert_eq!(
        session.tool("squad_contest_status", run_args(&start)).await["status"],
        "expired"
    );
    session
        .assert_tool_error(
            "squad_contest_confirm",
            json!({"run_id":start["runId"],"confirm":true}),
            "CONTEST_PLAN_EXPIRED",
        )
        .await;
    session.finish().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_CONFIRM_USD", "0");
    let mut session = StdioMcp::start(&mut command).await;
    assert_eq!(
        session.tool("squad_contest_status", run_args(&start)).await["status"],
        "expired"
    );
    session.finish().await;
    assert!(provider.captured_bodies().await.is_empty());
}

#[tokio::test]
async fn stdio_peer_jury_argument_estimate_and_vote_export() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let error = session
        .tool_error(
            "squad_tournament_start",
            json!({"prompt":"Plan","jury":"unknown"}),
        )
        .await;
    assert_eq!(error["code"], "INVALID_COMMAND");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("judge or peers")
    );
    let judge = session
        .tool("squad_tournament_start", json!({"prompt":"Plan"}))
        .await;
    session.tool("squad_contest_cancel", run_args(&judge)).await;
    let peer = session
        .tool(
            "squad_tournament_start",
            json!({"prompt":"Plan","jury":"peers"}),
        )
        .await;
    assert!(peer["estimatedUsd"].as_f64().unwrap() > judge["estimatedUsd"].as_f64().unwrap());
    assert!(peer["reservedUsd"].as_f64().unwrap() > judge["reservedUsd"].as_f64().unwrap());
    assert_eq!(peer["jury"], "peers");
    assert_eq!(peer["votingCalls"], 6);
    let run = run_args(&peer);
    session
        .tool(
            "squad_contest_confirm",
            json!({"run_id":run["run_id"],"confirm":true}),
        )
        .await;
    let data = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
        .unwrap()
        .data_dir;
    let db = rusqlite::Connection::open(data.join("squad.db")).unwrap();
    squad_test_support::timeout(Duration::from_secs(15), "peer jury completion", async {
        let budget = Duration::from_secs(15);
        let mut deadline =
            squad_test_support::Deadline::new(budget, "peer jury committed progress");
        // Lease renewals write SQLite without advancing the workflow.
        // Only a durable event may renew this inactivity guard.
        let mut version: i64 = db
            .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
                row.get(0)
            })
            .unwrap();
        loop {
            let status = session.tool("squad_contest_status", run.clone()).await;
            if status["status"] == "complete" {
                break;
            }
            assert_eq!(status["status"], "running", "{status}");
            let observed = db
                .query_row("SELECT COALESCE(MAX(seq),0) FROM events", [], |row| {
                    row.get(0)
                })
                .unwrap();
            if observed != version {
                version = observed;
                deadline =
                    squad_test_support::Deadline::new(budget, "peer jury committed progress");
            } else {
                deadline.check("peer jury has made no committed progress");
            }
            sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .unwrap();
    let result = session.tool("squad_contest_result", run).await;
    assert!(
        result["juryRule"].as_str().is_some_and(|r| !r.is_empty()),
        "{result}"
    );
    let markdown = result["markdown"].as_str().unwrap();
    assert!(markdown.contains("Entrants voted:"), "{result}");
    assert!(markdown.contains("Ballot unavailable"), "{result}");
    assert!(markdown.contains("Judge (fallback):"), "{result}");
    assert!(markdown.contains("Supported proposal with a rollback drill."));
    assert!(!markdown.contains("score 9.000/10"));
    session.finish().await;
}

fn offline_squad(root: &Path, provider: &offline::OfflineServer) -> Command {
    let mut cmd = Command::new(squad_binary());
    cmd.env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .envs([
            ("HOME", root.to_str().unwrap()),
            ("SQUAD_PING", "off"),
            ("OPENROUTER_BASE_URL", &provider.base_url),
            ("OPENROUTER_API_KEY", "fixture-key"),
            ("SQUAD_MODEL_MEMBER0", "fixture/member0"),
            ("SQUAD_MODEL_MEMBER1", "fixture/member1"),
            ("SQUAD_MODEL_MEMBER2", "fixture/member2"),
            ("SQUAD_JUDGE_MODEL", "fixture/judge"),
            ("SQUAD_DEBATE_CONFIRM_USD", "100000"),
        ])
        .current_dir(root)
        .args(["--env-file", "/dev/null", "--data-dir", "room", "mcp"])
        .args(["--allow-path", "."])
        .kill_on_drop(true);
    cmd
}

fn mode_call(name: &str, args: Value) -> Value {
    json!({"name":name,"arguments":args,"_meta":{"progressToken":"review"}})
}

fn report_is_contained(root: &Path, relative: &Path) -> bool {
    relative.is_relative()
        && root
            .join(relative)
            .canonicalize()
            .ok()
            .zip(root.canonicalize().ok())
            .is_some_and(|(path, root)| path.is_file() && path.starts_with(root))
}

#[test]
fn report_path_assertion_rejects_parent_escape() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("room");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(parent.path().join("outside.md"), "fixture").unwrap();
    assert!(!report_is_contained(&root, Path::new("../outside.md")));
}

fn assert_review(root: &Path, result: &Value) {
    assert_ne!(result["isError"], true, "{result}");
    let result = &result["structuredContent"];
    assert!(!result["summary"].as_str().unwrap().is_empty());
    assert_eq!(result["result_recovery"]["durable_mcp"], false);
    assert_eq!(result["result_recovery"]["task_retention_seconds"], 300);
    assert!(
        result["result_recovery"]["instructions"]
            .as_str()
            .unwrap()
            .contains("Save")
    );
    assert!(!result.to_string().contains("/sessions/"), "{result}");
    assert_eq!(result["status"], "COMPLETE", "{result}");
    assert!(
        !result["revised_plan"].as_str().unwrap().is_empty(),
        "{result}"
    );
    assert!(
        !result["findings"].as_array().unwrap().is_empty(),
        "{result}"
    );
    assert_eq!(result["findings"][0]["rank"], 1);
    assert!(result["findings"][0]["raised_by"].is_array());
    assert!(result["cost"]["calls"].as_u64().unwrap() > 0);
    let relative = Path::new(result["report_path"].as_str().unwrap());
    assert!(
        relative.is_relative(),
        "report path should be relative to the server working folder: {relative:?}"
    );
    let path = root.join(relative);
    assert!(report_is_contained(root, relative));
    assert!(
        !std::fs::read_to_string(&path)
            .unwrap()
            .contains("fixture-key")
    );
}

#[tokio::test]
async fn modes_stdio_nancy_progress_report_chain_and_refusals() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    std::fs::write(
        root.path().join("plan.md"),
        "All requests are accepted without authentication.",
    )
    .unwrap();
    let args = json!({"path":"plan.md","members":["member0","member1","member2"],"rounds":2,"max_usd":100});
    let response = session
        .call("tools/call", mode_call("squad_negative_nancy", args))
        .await;
    assert_review(root.path(), &response);
    assert!(
        session.progress.iter().any(|p| p["params"]["message"]
            .as_str()
            .unwrap()
            .contains("Stage started")),
        "{:?}",
        session.progress
    );
    assert!(session.progress.iter().any(|p| {
        p["params"]["message"]
            .as_str()
            .unwrap()
            .contains("Member answered")
    }));
    let messages = session
        .progress
        .iter()
        .filter_map(|p| p["params"]["message"].as_str())
        .collect::<Vec<_>>();
    for stage in ["Attack 1 of 2", "Attack 2 of 2", "Revision"] {
        assert!(
            messages.iter().any(|m| m.contains(stage)),
            "missing {stage}: {messages:?}"
        );
    }
    assert!(
        messages
            .iter()
            .all(|m| !m.contains("Round ") && !m.contains("Attack 3")),
        "{messages:?}"
    );
    if let Ok(dir) = std::env::var("POLISH_F_CAPTURE") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            format!("{dir}/mcp-progress.json"),
            serde_json::to_vec_pretty(&messages).unwrap(),
        )
        .unwrap();
    }
    let path = &response["structuredContent"]["report_path"];
    let private_root = root.path().join("room").to_string_lossy().into_owned();
    let report = std::fs::read_to_string(root.path().join(path.as_str().unwrap())).unwrap();
    assert!(
        !report.contains(&private_root),
        "public report exposes private cache root"
    );
    assert!(
        !report.contains("/sessions/"),
        "public report exposes a session locator"
    );
    let before_chain = provider.chat_bodies().len();
    let chained=session.call("tools/call",mode_call("squad_negative_nancy",json!({"path":path,"members":["member0","member1","member2"],"rounds":1,"max_usd":100}))).await;
    assert_review(root.path(), &chained);
    for body in provider.chat_bodies().iter().skip(before_chain) {
        assert!(
            !body.to_string().contains(&private_root),
            "chained input exposes private cache root"
        );
        assert!(
            !body.to_string().contains("/sessions/"),
            "chained input exposes a session locator"
        );
    }
    let requests = provider.chat_bodies().len();
    for args in [
        json!({"subject":"Plan","members":["member0"]}),
        json!({"subject":"Plan","max_usd":0}),
        json!({"path":"../outside.md"}),
        json!({"subject":"Plan","rounds":6}),
    ] {
        let err = session.tool_error("squad_negative_nancy", args).await;
        assert_eq!(err["options"].as_array().unwrap().len(), 3, "{err}");
        assert_eq!(err["options"][0]["selected"], true);
    }
    assert_eq!(
        provider.chat_bodies().len(),
        requests,
        "Refusals must not dispatch provider calls"
    );
    session.finish().await;
}

#[tokio::test]
async fn modes_other_fronts_use_existing_engines() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    for name in [
        "squad_blow_it_up",
        "squad_tournament",
        "squad_grill",
        "squad_forge",
    ] {
        let mut args = json!({"subject":"Build a database service with authentication and rollback","members":["member0","member1","member2"],"max_usd":100});
        if name == "squad_grill" {
            args["rounds"] = json!(1);
        }
        let response = session.call("tools/call", mode_call(name, args)).await;
        assert_ne!(response["isError"], true, "{name}: {response}");
        let result = &response["structuredContent"];
        assert!(!result["summary"].as_str().unwrap().is_empty());
        assert_eq!(result["result_recovery"]["durable_mcp"], false);
        assert_eq!(result["result_recovery"]["task_retention_seconds"], 300);
        assert!(
            result["result_recovery"]["instructions"]
                .as_str()
                .unwrap()
                .contains("Save")
        );
        assert!(!result.to_string().contains("/sessions/"), "{result}");
        let schema = squad_cli::mcp::types::output_schema(true);
        jsonschema::validate(&json!(schema), result).unwrap();
        assert_eq!(result["status"], "COMPLETE", "{name}: {result}");
        assert!(
            root.path()
                .join(result["report_path"].as_str().unwrap())
                .is_file()
        );
        if name == "squad_tournament" {
            assert!(result["champion_answer"].is_string(), "{result}");
        }
    }
    session.finish().await;
}

#[cfg(unix)]
#[tokio::test]
async fn modes_http_nancy_progress_and_chain() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let token = "offline-mcp-token-0123456789abcdef";
    let token_path = root.path().join("token");
    std::fs::write(&token_path, token).unwrap();
    std::fs::set_permissions(&token_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut child = offline_squad(root.path(), &provider)
        .args(["--http", "127.0.0.1:0", "--token-file"])
        .arg(token_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let (endpoint, response) =
        squad_test_support::timeout(Duration::from_secs(10), "MCP HTTP startup", async {
            // Let the child own its port from bind onward; never probe and
            // release a port that another parallel fixture can acquire.
            let address = loop {
                let line = lines
                    .next_line()
                    .await
                    .unwrap()
                    .expect("Server exited before listening");
                if let Some(address) = line.strip_prefix("Squad MCP HTTP listening on ") {
                    break address.to_owned();
                }
            };
            let endpoint = format!("http://{address}");
            let url = reqwest::Url::parse(&endpoint).unwrap();
            assert_eq!(url.host_str(), Some("127.0.0.1"));
            assert!(url.port().is_some_and(|port| port > 0));
            let response = client
                .post(&endpoint)
                .bearer_auth(token)
                .header("Accept", "application/json, text/event-stream")
                .json(&request(1, "initialize", initialize_params()))
                .send()
                .await
                .expect("initialize after the child's bound-port announcement");
            (endpoint, response)
        })
        .await
        .unwrap();
    let session = response.headers()["Mcp-Session-Id"].clone();
    let init = rpc_result(http_message(response).await, 1);
    let version = check_initialize(&init);
    let post = || {
        client
            .post(&endpoint)
            .bearer_auth(token)
            .header("Accept", "application/json, text/event-stream")
            .header("Mcp-Session-Id", session.clone())
            .header("MCP-Protocol-Version", version)
    };
    assert_eq!(
        post().json(&initialized()).send().await.unwrap().status(),
        202
    );
    let mut report = Value::Null;
    for id in 2..=3 {
        let args = if id == 2 {
            json!({"subject":"All requests are accepted without authentication.","members":["member0","member1","member2"],"rounds":1,"max_usd":100})
        } else {
            json!({"path":report,"members":["member0","member1","member2"],"rounds":1,"max_usd":100})
        };
        let mut response = post()
            .json(&request(
                id,
                "tools/call",
                mode_call("squad_negative_nancy", args),
            ))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
        let (message, progress) =
            squad_test_support::timeout(Duration::from_secs(30), "HTTP Nancy response", async {
                let mut pending = String::new();
                let mut progress = vec![];
                while let Some(chunk) = response.chunk().await.unwrap() {
                    pending.push_str(&String::from_utf8_lossy(&chunk));
                    while let Some(end) = pending.find('\n') {
                        let line = pending.drain(..=end).collect::<String>();
                        if let Some(data) = line.strip_prefix("data:") {
                            if data.trim().is_empty() {
                                continue;
                            }
                            let value: Value = serde_json::from_str(data.trim()).unwrap();
                            if value["method"] == "notifications/progress" {
                                progress.push(value.clone());
                            }
                            if value.get("id").is_some() {
                                return (value, progress);
                            }
                        }
                    }
                }
                panic!("HTTP stream closed without result")
            })
            .await
            .unwrap();
        let result = rpc_result(message, id);
        assert_review(root.path(), &result);
        assert!(progress.len() > 3, "{progress:?}");
        report = result["structuredContent"]["report_path"].clone();
    }
    child.kill().await.unwrap();
}

#[tokio::test]
async fn modes_cancelled_request_releases_unstarted_reservations() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 1500)
        .await
        .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    session.next_id += 1;
    let call_id = session.next_id;
    session.write(request(call_id,"tools/call",mode_call("squad_negative_nancy",json!({"subject":"Plan","members":["member0","member1","member2"],"rounds":5,"max_usd":100})))).await;
    squad_test_support::timeout(Duration::from_secs(15), "Nancy has begun", async {
        loop {
            let line = session.output.next_line().await.unwrap().unwrap();
            let event: Value = serde_json::from_str(&line).unwrap();
            if event["method"] == "notifications/progress" {
                break;
            }
            assert!(event.get("id").is_none(), "{event}");
        }
    })
    .await
    .unwrap();
    squad_test_support::timeout(
        Duration::from_secs(5),
        "provider call is in flight",
        async {
            while provider.chat_bodies().is_empty() {
                sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    session.write(json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":call_id,"reason":"test cancellation"}})).await;
    // Cancellation intentionally has no RPC result. Read the authoritative room from another request.
    let roster = session.tool("squad_roster", json!({})).await;
    let session_dir = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
        .unwrap()
        .data_dir;
    let db = rusqlite::Connection::open(session_dir.join("squad.db")).unwrap();
    squad_test_support::timeout(Duration::from_secs(5),"reservation cleanup",async {
        loop {
            let active:i64=db.query_row("SELECT COUNT(*) FROM contests WHERE active=1",[],|r|r.get(0)).unwrap();
            let reserved:i64=db.query_row("SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily",[],|r|r.get(0)).unwrap();
            let attempts:i64=db.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE attempt IS NOT NULL",[],|r|r.get(0)).unwrap();
            let plans:i64=db.query_row("SELECT COUNT(*) FROM reservations WHERE attempt IS NULL",[],|r|r.get(0)).unwrap();
            let pending:i64=db.query_row("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL AND status IN ('queued','running')",[],|r|r.get(0)).unwrap();
            if active==0 && reserved==attempts && plans==0 && pending==0 {break;}
            sleep(Duration::from_millis(20)).await;
        }
    }).await.unwrap();
    assert!(roster.is_object());
    session.finish().await;
}

#[tokio::test]
async fn modes_tasks_extension_completes_and_cancels() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 50).await.unwrap();
    let mut init = initialize_params();
    init["capabilities"] = json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
    let mut session =
        StdioMcp::start_params(&mut offline_squad(root.path(), &provider), init).await;
    let start = session
        .call(
            "tools/call",
            task_mode_call(
                "squad_negative_nancy",
                json!({"subject":"Plan","rounds":1,"max_usd":100}),
            ),
        )
        .await;
    assert_eq!(start["resultType"], "task", "{start}");
    let task_id = start["taskId"].clone();
    let result = squad_test_support::timeout(Duration::from_secs(20), "Task completion", async {
        loop {
            let task = session.call("tasks/get", json!({"taskId":task_id})).await;
            if task["status"] == "completed" {
                break task["result"].clone();
            }
            assert_eq!(task["status"], "working", "{task}");
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert_review(root.path(), &result);
    let start = session
        .call(
            "tools/call",
            task_mode_call(
                "squad_negative_nancy",
                json!({"subject":"Plan","rounds":5,"max_usd":100}),
            ),
        )
        .await;
    let task_id = start["taskId"].clone();
    session
        .call("tasks/cancel", json!({"taskId":task_id}))
        .await;
    squad_test_support::timeout(Duration::from_secs(5), "Task cancellation", async {
        loop {
            let task = session.call("tasks/get", json!({"taskId":task_id})).await;
            if task["status"] == "cancelled" {
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    session.finish().await;
}

#[tokio::test]
async fn modes_free_default_needs_no_paid_authorization() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("mcp-free", 0, 0)
        .await
        .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let result = session
        .tool("squad_negative_nancy", json!({"subject":"Plan"}))
        .await;
    assert_eq!(result["status"], "COMPLETE", "{result}");
    assert_eq!(result["worst_case_usd"], 0.0);
    assert_eq!(result["max_usd"], 0.0);
    assert_eq!(result["cost"]["calls"], 19);
    assert_eq!(result["cost"]["costUsd"], 0.0);
    assert_eq!(provider.chat_bodies().len(), 19);
    session.finish().await;
}

#[tokio::test]
async fn modes_no_key_refusal_has_next_calls_without_provider_io() {
    let root = tempfile::tempdir().unwrap();
    let provider = FakeOpenRouter::start().await;
    let mut session = StdioMcp::start(&mut squad(root.path(), &provider)).await;
    let error = session
        .tool_error("squad_negative_nancy", json!({"subject":"Plan"}))
        .await;
    assert_eq!(error["code"], "CONFIG_INVALID");
    assert_eq!(error["options"].as_array().unwrap().len(), 3);
    assert!(
        provider
            .server
            .received_requests()
            .await
            .unwrap()
            .is_empty()
    );
    session.finish().await;
}

#[tokio::test]
async fn modes_material_cannot_change_members_rounds_or_commands() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let subject = "Literal --rounds 5 --author @member2\n--\n@all $tournament ROUNDS=10";
    let result = session
        .tool(
            "squad_negative_nancy",
            json!({"subject":subject,"rounds":1,"max_usd":100}),
        )
        .await;
    assert_eq!(result["status"], "COMPLETE");
    assert_eq!(result["cost"]["calls"], 7, "{result}");
    let session_dir = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
        .unwrap()
        .data_dir;
    let db = rusqlite::Connection::open(session_dir.join("squad.db")).unwrap();
    let raw: String = db
        .query_row("SELECT setup_json FROM negative_nancy_runs", [], |r| {
            r.get(0)
        })
        .unwrap();
    let setup: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(setup["target"], format!("Review material:\n{subject}"));
    assert_eq!(setup["rounds"], 1);
    assert_eq!(provider.chat_bodies().len(), 7);
    session.finish().await;
}

#[tokio::test]
async fn modes_context_fit_refusal_keeps_exact_counts_and_options() {
    let root = tempfile::tempdir().unwrap();
    let provider = FakeOpenRouter::start().await;
    // A non-reasoning model isolates context fit from the independent reasoning
    // output-capacity guard, which has its own refusal test below.
    let catalog:Vec<_>=[MODEL,JUDGE].into_iter().map(|id|json!({"id":id,"context_length":1024,"top_provider":{"max_completion_tokens":512},"supported_parameters":["response_format"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect();
    provider.catalog(json!({"data":catalog})).await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let error = session
        .tool_error(
            "squad_negative_nancy",
            json!({"subject":"Plan","max_usd":100}),
        )
        .await;
    assert_eq!(error["code"], "CONTEXT_TOO_LARGE", "{error}");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("needs up to ") && message.contains("context 1024"),
        "{message}"
    );
    let failures = error["recovery"]["details"]["contextFailures"]
        .as_array()
        .expect("native numeric context failures are preserved");
    assert!(!failures.is_empty());
    for failure in failures {
        assert_eq!(failure["contextTokens"], 1024);
        assert!(failure["requiredUpperBound"].as_u64().unwrap() > 1024);
        assert!(failure["overBy"].as_u64().unwrap() > 0);
    }
    assert_eq!(error["options"].as_array().unwrap().len(), 3);
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

#[tokio::test]
async fn modes_reasoning_output_refusal_names_the_limit_without_provider_calls() {
    let root = tempfile::tempdir().unwrap();
    let provider = FakeOpenRouter::start().await;
    let catalog: Vec<_> = [MODEL, JUDGE]
        .into_iter()
        .map(|id| {
            json!({
                "id":id,"context_length":65536,"top_provider":{"max_completion_tokens":512},
                "supported_parameters":["reasoning","response_format","structured_outputs"],
                "pricing":{"prompt":"0.000001","completion":"0.000002"}
            })
        })
        .collect();
    provider.catalog(json!({"data":catalog})).await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let error = session
        .tool_error(
            "squad_negative_nancy",
            json!({"subject":"Plan","max_usd":100}),
        )
        .await;
    assert_eq!(error["code"], "MODEL_PARAMETER_UNSUPPORTED", "{error}");
    let message = error["message"].as_str().unwrap();
    assert!(
        message.contains("512 completion tokens")
            && message.contains("reasoning tokens")
            && message.contains("needs visible output"),
        "{message}"
    );
    assert_eq!(error["recovery"]["options"][0]["action"], "models");
    assert_eq!(error["recovery"]["options"][0]["selected"], true);
    assert_eq!(error["options"].as_array().unwrap().len(), 3);
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

#[tokio::test]
async fn modes_read_only_roster_does_not_spend_on_configured_startup_pings() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_PING", "on");
    let mut session = StdioMcp::start(&mut command).await;
    let roster = session.tool("squad_roster", json!({})).await;
    assert!(
        roster["models"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["pricing"]["prompt"] == "0.000001")
    );
    assert!(
        provider.captured_bodies().await.is_empty(),
        "Roster inspection must not make provider calls even when startup pings are configured"
    );
    session.finish().await;
}

#[cfg(unix)]
#[tokio::test]
async fn modes_http_generates_private_token_once_and_reuses_it() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut original = None;
    for attempt in 0..2 {
        let mut child = offline_squad(root.path(), &provider)
            .args(["--mcp-http", "127.0.0.1:0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let (address, token_announced, startup) = squad_test_support::timeout(
            Duration::from_secs(10),
            "HTTP generated token startup",
            async {
                let mut announced = false;
                let mut startup = String::new();
                loop {
                    let line = lines
                        .next_line()
                        .await
                        .unwrap()
                        .expect("Server exited before listening");
                    announced |= line.contains("bearer token file created:");
                    startup.push_str(&line);
                    startup.push('\n');
                    if let Some(address) = line.strip_prefix("Squad MCP HTTP listening on ") {
                        break (address.to_owned(), announced, startup);
                    }
                }
            },
        )
        .await
        .unwrap();
        assert_eq!(token_announced, attempt == 0);
        let session =
            squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
        let path = session.data_dir.join("mcp-http.token");
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let token = std::fs::read_to_string(&path).unwrap();
        assert!(
            !startup.contains(&token),
            "readiness must not reveal the bearer token"
        );
        if attempt == 0 {
            assert!(startup.contains(&path.display().to_string()));
            assert!(startup.contains("Configure the client Authorization header"));
        }
        if let Some(previous) = &original {
            assert_eq!(&token, previous);
        } else {
            original = Some(token.clone());
        }
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let endpoint = format!("http://{address}");
        let denied = client
            .post(&endpoint)
            .header("Accept", "application/json, text/event-stream")
            .json(&request(1, "initialize", initialize_params()))
            .send()
            .await
            .unwrap();
        assert_eq!(denied.status(), 401);
        let allowed = client
            .post(&endpoint)
            .header("Accept", "application/json, text/event-stream")
            .bearer_auth(token)
            .json(&request(1, "initialize", initialize_params()))
            .send()
            .await
            .unwrap();
        assert_eq!(allowed.status(), 200);
        check_initialize(&rpc_result(http_message(allowed).await, 1));
        child.kill().await.unwrap();
    }
    assert!(provider.chat_bodies().is_empty());
}

#[tokio::test]
async fn modes_grill_preserves_native_ten_round_limit() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let result=session.tool("squad_grill",json!({"subject":"Build a database service with rollback and authentication.","members":["member0","member1"],"rounds":10,"max_usd":100})).await;
    assert_eq!(result["status"], "COMPLETE", "{result}");
    assert!(
        result["revised_plan"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    let dir = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
        .unwrap()
        .data_dir;
    let db = rusqlite::Connection::open(dir.join("squad.db")).unwrap();
    let (round,total):(u32,u32)=db.query_row("SELECT json_extract(state_json,'$.round'),json_extract(state_json,'$.totalRounds') FROM contests WHERE kind='grill'",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!((round, total), (10, 10));
    assert!(result["cost"]["calls"].as_u64().unwrap() >= 10);
    assert_eq!(result["options"][0]["call"]["name"], "squad_grill");
    assert_eq!(result["options"][0]["call"]["arguments"]["rounds"], 10);
    assert_eq!(
        result["options"][0]["call"]["arguments"]["members"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    session.finish().await;
}

#[tokio::test]
async fn modes_unpriced_aliases_are_refused_before_any_resolution_probe() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut command = offline_squad(root.path(), &provider);
    command.env("SQUAD_MODEL_MEMBER0", "~openai/gpt-sol-latest");
    let mut session = StdioMcp::start(&mut command).await;
    for (name, args) in [
        ("squad_roster", json!({})),
        ("squad_negative_nancy", json!({"subject":"Plan"})),
        (
            "squad_negative_nancy",
            json!({"subject":"Plan","max_usd":100}),
        ),
    ] {
        let error = session.tool_error(name, args).await;
        assert_eq!(error["code"], "CONFIG_INVALID");
        assert!(
            error["message"]
                .as_str()
                .unwrap()
                .contains("1 unpriced selector(s) in SQUAD_MODEL_MEMBER0"),
            "{error}"
        );
        assert_eq!(error["options"].as_array().unwrap().len(), 3);
        assert_eq!(error["options"][0]["steps"][0]["command"], "squad catalog");
    }
    assert!(
        provider.chat_bodies().is_empty(),
        "Alias resolution must not dispatch a generation probe before a bounded quote exists"
    );
    session.finish().await;
}

#[tokio::test]
async fn dead_end_direct_mcp_tools_offer_recovery_without_provider_calls() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    for name in [
        "squad_negative_nancy",
        "squad_blow_it_up",
        "squad_tournament",
        "squad_grill",
        "squad_forge",
    ] {
        let error = session
            .tool_error(name, json!({"path":"../outside.md"}))
            .await;
        let options = error["options"].as_array().unwrap();
        assert_eq!(options.len(), 3, "{name}: {error}");
        assert_eq!(options[0]["selected"], true, "{name}: {error}");
        for option in options {
            assert!(
                !option["label"].as_str().unwrap().is_empty(),
                "{name}: {error}"
            );
        }
        assert!(
            options.iter().any(|o| o["action"].is_string()),
            "{name}: no way out: {error}"
        );
    }
    assert!(provider.chat_bodies().is_empty());
    session.finish().await;
}

#[tokio::test]
async fn modes_max_usd_covers_all_rounds_and_repairs_before_dispatch() {
    for (tool, rounds) in [("squad_negative_nancy", 5), ("squad_grill", 10)] {
        let root = tempfile::tempdir().unwrap();
        let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
        let first = session
            .tool(tool, json!({"subject":"Plan", "rounds":1, "max_usd":100}))
            .await;
        let bound = first["worst_case_usd"].as_f64().unwrap();
        assert!(bound > 0., "fixture must charge positive prices: {first}");
        let session_dir = squad_cli::sessions::select(&root.path().join("room"), Some(""), false)
            .unwrap()
            .data_dir;
        let db = rusqlite::Connection::open(session_dir.join("squad.db")).unwrap();
        let plan: String = db
            .query_row(
                "SELECT plan_json FROM contests WHERE contest_id=?",
                [Path::new(first["report_path"].as_str().unwrap())
                    .file_stem()
                    .unwrap()
                    .to_str()
                    .unwrap()],
                |row| row.get(0),
            )
            .unwrap();
        let plan: Value = serde_json::from_str(&plan).unwrap();
        let first_pass = plan["estimate"]["estimatedUsd"].as_f64().unwrap();
        assert!(
            first_pass < bound * 0.75,
            "repair refusal must fit the first pass, but not every permitted attempt: {plan}"
        );
        let calls = provider.chat_bodies().len();
        for (rounds, ceiling) in [(rounds, bound), (1, bound * 0.75)] {
            let refusal = session
                .tool_error(
                    tool,
                    json!({"subject":"Plan", "rounds":rounds, "max_usd":ceiling}),
                )
                .await;
            assert_eq!(refusal["code"], "DAILY_MAX_REACHED", "{refusal}");
            assert!(
                refusal["message"]
                    .as_str()
                    .unwrap()
                    .contains("0 provider calls started"),
                "{refusal}"
            );
            assert_eq!(
                provider.chat_bodies().len(),
                calls,
                "rounds and repair allowance must fit before dispatch"
            );
        }
        session.finish().await;
    }
}

#[tokio::test]
async fn modes_file_text_redacts_provider_credential_before_prompting() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    std::fs::write(
        root.path().join("plan.md"),
        "Plan includes fixture-key and Bearer fixture-key for testing",
    )
    .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    session
        .tool(
            "squad_negative_nancy",
            json!({"path":"plan.md", "rounds":1, "max_usd":100}),
        )
        .await;
    let bodies = provider.chat_bodies();
    assert!(!bodies.is_empty());
    assert!(
        bodies
            .iter()
            .all(|body| !body.to_string().contains("fixture-key"))
    );
    assert!(
        bodies
            .iter()
            .any(|body| body.to_string().contains("[REDACTED]"))
    );
    session.finish().await;
}

#[tokio::test]
async fn modes_failed_contest_labels_result_and_report_with_terminal_reason() {
    for (scenario, expected, finding_status) in [
        ("attack-unusable", "FAILED", "failed"),
        ("attack-unruled", "PARTIAL", "partial"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let provider = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
        let result = session
            .tool("squad_blow_it_up", json!({"subject":"Plan", "max_usd":100}))
            .await;
        assert_eq!(result["status"], expected, "{result}");
        let reason = result["terminal_reason"].as_str().unwrap();
        assert!(!reason.is_empty());
        assert!(result["summary"].as_str().unwrap().contains(reason));
        if expected == "PARTIAL" {
            assert!(!result["findings"].as_array().unwrap().is_empty());
        }
        for finding in result["findings"].as_array().unwrap() {
            assert_eq!(finding["status"], finding_status);
        }
        let markdown =
            std::fs::read_to_string(root.path().join(result["report_path"].as_str().unwrap()))
                .unwrap();
        assert!(
            markdown.starts_with(&format!("# Contest {finding_status}:")),
            "{markdown}"
        );
        assert!(!markdown.contains("WHAT SURVIVED"));
        assert!(markdown.contains(reason));
        session.finish().await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn modes_http_tasks_are_bound_to_the_creating_session() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 100)
        .await
        .unwrap();
    let token = "task-isolation-test-0123456789abcdef";
    let token_path = root.path().join("token");
    std::fs::write(&token_path, token).unwrap();
    std::fs::set_permissions(&token_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let mut child = offline_squad(root.path(), &provider)
        .args(["--http", "127.0.0.1:0", "--token-file"])
        .arg(token_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let endpoint =
        squad_test_support::timeout(Duration::from_secs(10), "HTTP session startup", async {
            loop {
                let line = lines
                    .next_line()
                    .await
                    .unwrap()
                    .expect("HTTP server exited before listening");
                if let Some(address) = line.strip_prefix("Squad MCP HTTP listening on ") {
                    break format!("http://{address}");
                }
            }
        })
        .await
        .unwrap();
    let post = || {
        client
            .post(&endpoint)
            .bearer_auth(token)
            .header("Accept", "application/json, text/event-stream")
    };
    let mut init = initialize_params();
    init["capabilities"] = json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
    let mut sessions = vec![];
    for _ in 0..2 {
        let response =
            squad_test_support::timeout(Duration::from_secs(10), "HTTP session startup", async {
                loop {
                    match post()
                        .json(&request(1, "initialize", init.clone()))
                        .send()
                        .await
                    {
                        Ok(response) => break response,
                        Err(error) if error.is_connect() => sleep(Duration::from_millis(20)).await,
                        Err(error) => panic!("{error}"),
                    }
                }
            })
            .await
            .unwrap();
        let id = response.headers()["Mcp-Session-Id"].clone();
        check_initialize(&rpc_result(http_message(response).await, 1));
        assert_eq!(
            post()
                .header("Mcp-Session-Id", id.clone())
                .header("MCP-Protocol-Version", PROTOCOL_VERSION)
                .json(&initialized())
                .send()
                .await
                .unwrap()
                .status(),
            202
        );
        sessions.push(id);
    }
    let session_post = |index: usize| {
        post()
            .header("Mcp-Session-Id", sessions[index].clone())
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
    };
    let response = session_post(0)
        .json(&request(
            2,
            "tools/call",
            task_mode_call(
                "squad_negative_nancy",
                json!({"subject":"Plan", "rounds":1,"max_usd":100}),
            ),
        ))
        .send()
        .await
        .unwrap();
    let task = rpc_result(http_message(response).await, 2);
    assert_eq!(task["resultType"], "task", "{task}");
    let task_id = task["taskId"].clone();
    // Even clients sharing the HTTP bearer cannot inspect, cancel or update another session's task.
    for (method, params) in [
        ("tasks/get", json!({"taskId":task_id})),
        ("tasks/cancel", json!({"taskId":task_id})),
        (
            "tasks/update",
            json!({"taskId":task_id,"inputResponses":{}}),
        ),
    ] {
        let response = session_post(1)
            .json(&request(3, method, params))
            .send()
            .await
            .unwrap();
        let error = http_message(response).await;
        assert_eq!(error["error"]["code"], -32602, "{method}: {error}");
    }
    let result =
        squad_test_support::timeout(Duration::from_secs(20), "owner task completes", async {
            loop {
                let response = session_post(0)
                    .json(&request(4, "tasks/get", json!({"taskId":task_id})))
                    .send()
                    .await
                    .unwrap();
                let task = rpc_result(http_message(response).await, 4);
                if task["status"] == "completed" {
                    break task["result"].clone();
                }
                assert_eq!(task["status"], "working", "{task}");
                sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
    assert_review(root.path(), &result);
    let response = session_post(1)
        .json(&request(5, "tasks/get", json!({"taskId":task_id})))
        .send()
        .await
        .unwrap();
    assert_eq!(http_message(response).await["error"]["code"], -32602);
    child.kill().await.unwrap();
    child.wait().await.unwrap();
}

const DIRECT_TOOLS: [&str; 5] = [
    "squad_negative_nancy",
    "squad_blow_it_up",
    "squad_tournament",
    "squad_grill",
    "squad_forge",
];

fn direct_args(name: &str) -> Value {
    let mut args = json!({"subject":"Build a database with authentication and rollback.", "members":["member0","member1","member2"], "max_usd":100});
    if matches!(name, "squad_negative_nancy" | "squad_grill") {
        args["rounds"] = json!(1);
    }
    args
}

struct ConformanceHttp {
    next_id: std::sync::atomic::AtomicU64,
    child: Child,
    client: reqwest::Client,
    endpoint: String,
    session: reqwest::header::HeaderValue,
}

impl ConformanceHttp {
    async fn start(root: &Path, provider: &offline::OfflineServer, daily: &str) -> Self {
        Self::start_command(
            root,
            offline_squad(root, provider).env("SQUAD_DAILY_MAX_USD", daily),
        )
        .await
    }

    async fn start_command(root: &Path, command: &mut Command) -> Self {
        let path = root.join("http-token");
        std::fs::write(&path, "conformance-fixture-token-0123456789abcdef").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let mut child = command
            .args(["--http", "127.0.0.1:0", "--token-file"])
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let endpoint =
            squad_test_support::timeout(Duration::from_secs(10), "HTTP startup", async {
                loop {
                    let line = lines.next_line().await.unwrap().expect("server startup");
                    if let Some(addr) = line.strip_prefix("Squad MCP HTTP listening on ") {
                        break format!("http://{addr}");
                    }
                }
            })
            .await
            .unwrap();
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let response = client
            .post(&endpoint)
            .bearer_auth("conformance-fixture-token-0123456789abcdef")
            .header("Accept", "application/json, text/event-stream")
            .json(&request(1, "initialize", initialize_params()))
            .send()
            .await
            .unwrap();
        let session = response.headers()["Mcp-Session-Id"].clone();
        check_initialize(&rpc_result(http_message(response).await, 1));
        let http = Self {
            child,
            client,
            endpoint,
            session,
            next_id: std::sync::atomic::AtomicU64::new(100),
        };
        assert_eq!(
            http.post()
                .json(&initialized())
                .send()
                .await
                .unwrap()
                .status(),
            202
        );
        http
    }

    async fn tool_response(&self, name: &str, args: Value) -> Value {
        self.call("tools/call", json!({"name":name,"arguments":args}))
            .await
    }
    async fn tool(&self, name: &str, args: Value) -> Value {
        self.tool_response(name, args).await["structuredContent"].clone()
    }
    fn post(&self) -> reqwest::RequestBuilder {
        self.client
            .post(&self.endpoint)
            .bearer_auth("conformance-fixture-token-0123456789abcdef")
            .header("Accept", "application/json, text/event-stream")
            .header("Mcp-Session-Id", self.session.clone())
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
    }

    async fn call(&self, method: &str, params: Value) -> Value {
        let id = self
            .next_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let response = http_send(self.post().json(&request(id, method, params)))
            .await
            .unwrap();
        rpc_result(http_message(response).await, id)
    }

    async fn finish(mut self) {
        self.child.kill().await.unwrap();
        self.child.wait().await.unwrap();
    }
}

#[tokio::test]
async fn conformance_stdio_every_direct_tool_schema_validity_and_refusals() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let list = session.call("tools/list", json!({})).await;
    check_tools(&list);
    for name in TOOLS
        .into_iter()
        .filter(|name| !DIRECT_TOOLS.contains(name))
    {
        let tool = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap();
        let invalid = tool["inputSchema"]["required"]
            .as_array()
            .map(|keys| {
                keys.iter()
                    .map(|key| (key.as_str().unwrap().to_owned(), json!(42)))
                    .collect::<serde_json::Map<_, _>>()
            })
            .unwrap_or_else(|| serde_json::Map::from_iter([("unexpected".into(), json!(true))]));
        let result = session.tool_response(name, json!(invalid)).await;
        assert_eq!(result["isError"], true, "{name}: {result}");
    }
    assert!(provider.chat_bodies().is_empty());
    for name in DIRECT_TOOLS {
        let tool = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap();
        let args = direct_args(name);
        jsonschema::validate(&tool["inputSchema"], &args).unwrap();
        let result = session.tool(name, args).await;
        jsonschema::validate(&tool["outputSchema"], &result).unwrap();
        assert_eq!(result["status"], "pending_confirmation");
        assert!(result["maximumMicros"].as_u64().is_some_and(|n| n > 0));
        assert!(result["report_path"].is_null());
        assert!(provider.chat_bodies().is_empty());
        assert!(!result.to_string().contains("/sessions/"));
        let count = provider.chat_bodies().len();
        for args in [
            json!({}),
            json!({"subject":42}),
            json!({"subject":"x".repeat(1048577)}),
            json!({"subject":"x".repeat(900_000),"rounds":255}),
            json!({"subject":"x".repeat(900_000),"path":"plan.md"}),
            json!({"path":"../outside.md"}),
            json!({"path":"/etc/passwd"}),
        ] {
            let result = session.tool_error(name, args).await;
            assert!(
                result.to_string().len() < 16384,
                "refusal echoes rejected material"
            );
            jsonschema::validate(&tool["outputSchema"], &result).unwrap();
        }
        assert_eq!(provider.chat_bodies().len(), count);
    }
    session.finish().await;
}

#[tokio::test]
async fn conformance_http_every_direct_tool_schema_validity_and_refusals() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("oversized.md"), "x".repeat(1048577)).unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let http = ConformanceHttp::start(root.path(), &provider, "200").await;
    let list = http.call("tools/list", json!({})).await;
    check_tools(&list);
    for name in DIRECT_TOOLS {
        let schema = &list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .unwrap()["outputSchema"];
        let result = http
            .call("tools/call", mode_call(name, direct_args(name)))
            .await;
        assert_ne!(result["isError"], true, "{result}");
        jsonschema::validate(schema, &result["structuredContent"]).unwrap();
        assert!(
            !result["structuredContent"]
                .to_string()
                .contains("/sessions/")
        );
        let count = provider.chat_bodies().len();
        for args in [
            json!({}),
            json!({"subject":42}),
            json!({"path":"oversized.md"}),
            json!({"path":"../outside.md"}),
            json!({"path":"/etc/passwd"}),
        ] {
            let result = http.call("tools/call", mode_call(name, args)).await;
            assert_eq!(result["isError"], true, "{result}");
            jsonschema::validate(schema, &result["structuredContent"]).unwrap();
        }
        assert_eq!(provider.chat_bodies().len(), count);
    }
    let oversized = http
        .post()
        .json(&request(
            3,
            "tools/call",
            mode_call(DIRECT_TOOLS[0], json!({"subject":"x".repeat(1048577)})),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(oversized.status(), 413);
    // One contest and one read can share a transport session without blocking.
    let (contest, roster) = tokio::join!(
        http.call(
            "tools/call",
            mode_call("squad_grill", direct_args("squad_grill"))
        ),
        http.call("tools/call", json!({"name":"squad_roster","arguments":{}}))
    );
    assert_ne!(contest["isError"], true, "{contest}");
    assert_ne!(roster["isError"], true, "{roster}");
    http.finish().await;
    let root = tempfile::tempdir().unwrap();
    let http = ConformanceHttp::start(root.path(), &provider, "0.000001").await;
    let count = provider.chat_bodies().len();
    for name in DIRECT_TOOLS {
        let result = http
            .call("tools/call", mode_call(name, direct_args(name)))
            .await;
        assert_eq!(result["isError"], true, "{result}");
        assert_eq!(
            result["structuredContent"]["code"], "DAILY_MAX_REACHED",
            "{result}"
        );
    }
    assert_eq!(provider.chat_bodies().len(), count);
    http.finish().await;
}

async fn assert_direct_idle(root: &Path, live: Option<&ConformanceHttp>) {
    let session = squad_cli::sessions::select(&root.join("room"), Some(""), false).unwrap();
    let db = rusqlite::Connection::open(session.data_dir.join("squad.db")).unwrap();
    squad_test_support::timeout(Duration::from_secs(8),"direct contest stopped",async {
        loop {
            let active:i64=db.query_row("SELECT COUNT(*) FROM contests WHERE active=1",[],|r|r.get(0)).unwrap();
            let work:i64=db.query_row("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL AND status IN ('queued','running')",[],|r|r.get(0)).unwrap();
            let plans:i64=db.query_row("SELECT COUNT(*) FROM reservations WHERE attempt IS NULL",[],|r|r.get(0)).unwrap();
            if active==0 && work==0 && plans==0 {
                let settled = if let Some(http) = live {
                    // Durable cancellation fences work immediately. A member
                    // acknowledges transport/accounting completion separately.
                    let stopped: String = db.query_row("SELECT MAX(e.accepted_at) FROM events e JOIN contests c ON c.updated_seq=e.seq WHERE c.active=0", [], |r| r.get(0)).unwrap();
                    let stopped = chrono::DateTime::parse_from_rfc3339(&stopped).unwrap();
                    let owners = db.prepare("SELECT DISTINCT w.target FROM work w JOIN attempts a ON a.work_id=w.work_id WHERE w.contest_id IS NOT NULL AND w.target<>'judge'").unwrap().query_map([], |r| r.get::<_, String>(0)).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
                    assert!(!owners.is_empty(), "contest must include a started member; work={:?}; session={}", db.prepare("SELECT w.target,w.status,COUNT(a.work_id) FROM work w LEFT JOIN attempts a ON a.work_id=w.work_id GROUP BY w.work_id").unwrap().query_map([], |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?))).unwrap().collect::<Result<Vec<_>,_>>().unwrap(), session.data_dir.display());
                    let result = http.call("tools/call", json!({"name":"squad_roster","arguments":{}})).await;
                    let participants = result["structuredContent"]["participants"].as_array().unwrap();
                    owners.iter().all(|owner| participants.iter().any(|p| {
                        p["nick"] == owner.as_str()
                            && p["workId"].is_null()
                            && matches!(p["status"].as_str(), Some("idle" | "error" | "offline"))
                            && p["observedAt"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).is_some_and(|at| at > stopped)
                    }))
                } else { true };
                if settled { break; }
            }
            sleep(Duration::from_millis(20)).await;
        }
    }).await.unwrap();
}

#[tokio::test]
async fn conformance_disconnect_stdio_stops_contest_before_room_shutdown() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 1500)
        .await
        .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    session
        .write(request(
            2,
            "tools/call",
            mode_call(DIRECT_TOOLS[0], direct_args(DIRECT_TOOLS[0])),
        ))
        .await;
    squad_test_support::timeout(Duration::from_secs(8), "provider started", async {
        while provider.chat_bodies().is_empty() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let StdioMcp {
        mut child,
        input,
        output,
        ..
    } = session;
    drop(input);
    drop(output);
    assert!(
        squad_test_support::timeout(
            Duration::from_secs(8),
            "stdio disconnect exit",
            child.wait()
        )
        .await
        .unwrap()
        .unwrap()
        .success()
    );
    assert_direct_idle(root.path(), None).await;
    let count = provider.chat_bodies().len();
    sleep(Duration::from_millis(1700)).await;
    assert_eq!(
        provider.chat_bodies().len(),
        count,
        "no calls after disconnect"
    );
    #[cfg(feature = "review-state")]
    for failed_tool in DIRECT_TOOLS {
        let failed_root = tempfile::tempdir().unwrap();
        let failed_provider = offline::OfflineServer::start("happy", 0, 1500)
            .await
            .unwrap();
        let mut command = offline_squad(failed_root.path(), &failed_provider);
        command.env("SQUAD_REVIEW_MCP_ADMISSION_ERROR", "1");
        let mut failed = StdioMcp::start(&mut command).await;
        let error = failed
            .tool_error(failed_tool, direct_args(failed_tool))
            .await;
        assert_eq!(error["code"], "UNAVAILABLE", "{error}");
        let selected =
            squad_cli::sessions::select(&failed_root.path().join("room"), Some(""), false).unwrap();
        let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
        let contests: i64 = db
            .query_row("SELECT COUNT(*) FROM contests", [], |r| r.get(0))
            .unwrap();
        assert!(contests > 0, "injected error must occur after admission");
        failed.finish().await;
        // Shutdown success must imply cleanup is durable, without waiting for a
        // background task after process exit.
        let active: i64 = db
            .query_row("SELECT COUNT(*) FROM contests WHERE active=1", [], |r| {
                r.get(0)
            })
            .unwrap();
        let work: i64 = db.query_row("SELECT COUNT(*) FROM work WHERE contest_id IS NOT NULL AND status IN ('queued','running')", [], |r| r.get(0)).unwrap();
        let plans: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM reservations WHERE attempt IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!((active, work, plans), (0, 0, 0));
        let calls = failed_provider.chat_bodies().len();
        sleep(Duration::from_millis(1700)).await;
        assert_eq!(
            failed_provider.chat_bodies().len(),
            calls,
            "no calls after error shutdown"
        );
    }
}

#[tokio::test]
async fn conformance_http_cancellation_and_abrupt_post_disconnect_stop_work() {
    for cancel in [true, false] {
        eprintln!("cancellation fixture explicit_notification={cancel}");
        let root = tempfile::tempdir().unwrap();
        let provider = offline::OfflineServer::start("happy", 0, 1500)
            .await
            .unwrap();
        let http = ConformanceHttp::start(root.path(), &provider, "200").await;
        let response = http
            .post()
            .json(&request(
                10,
                "tools/call",
                mode_call(DIRECT_TOOLS[0], direct_args(DIRECT_TOOLS[0])),
            ))
            .send()
            .await
            .unwrap();
        squad_test_support::timeout(Duration::from_secs(8), "provider started", async {
            while provider.chat_bodies().is_empty() {
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        if cancel {
            assert_eq!(http.post().json(&json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":10,"reason":"test cancellation"}})).send().await.unwrap().status(),202);
        }
        // No DELETE and no cancellation notification in the disconnect case.
        drop(response);
        assert_direct_idle(root.path(), Some(&http)).await;
        let count = provider.chat_bodies().len();
        sleep(Duration::from_millis(1700)).await;
        assert_eq!(
            provider.chat_bodies().len(),
            count,
            "no calls after cancellation/disconnect"
        );
        http.finish().await;
    }
}

fn task_mode_call(name: &str, args: Value) -> Value {
    let mut call = mode_call(name, args);
    call["_meta"]["io.modelcontextprotocol/clientCapabilities"] =
        json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
    call
}

#[tokio::test]
async fn conformance_task_capable_client_can_request_a_blocking_result() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut init = initialize_params();
    init["capabilities"] = json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
    let mut session =
        StdioMcp::start_params(&mut offline_squad(root.path(), &provider), init).await;
    let result = session
        .call(
            "tools/call",
            mode_call(DIRECT_TOOLS[0], direct_args(DIRECT_TOOLS[0])),
        )
        .await;
    assert_review(root.path(), &result);
    session.finish().await;
}

#[tokio::test]
async fn automatic_mcp_resume_preserves_saved_member_and_judge_bindings() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let saved = squad_cli::sessions::select(&root.path().join("room"), None, true).unwrap();
    let members: Vec<_> = (0..3)
        .map(|i| {
            json!({
                "nick": format!("saved{i}"), "model": format!("fixture/member{i}"), "effort": null
            })
        })
        .collect();
    std::fs::write(
        saved.data_dir.join("session-roster.json"),
        json!({
            "members": members, "judge": "fixture/member2", "judge_effort": "medium", "paid": true
        })
        .to_string(),
    )
    .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let roster = session.tool("squad_roster", json!({})).await;
    let models = roster["models"].as_array().unwrap();
    for i in 0..3 {
        assert!(
            models
                .iter()
                .any(|model| model["nick"] == format!("saved{i}")),
            "{roster}"
        );
    }
    assert!(
        models
            .iter()
            .any(|model| model["nick"] == "judge" && model["resolvedSlug"] == "fixture/member2"),
        "{roster}"
    );
    assert!(provider.chat_bodies().is_empty());
    session.finish().await;
}

#[test]
fn e2e_artifact_identity() {
    println!(
        "SQUAD_E2E_IDENTITY:{}",
        json!({"role":"companion", "version":env!("CARGO_PKG_VERSION"), "sourceCommit":env!("SQUAD_BUILD_COMMIT")})
    );
}

#[tokio::test]
async fn stdio_quota_barrier_exposes_reset_and_never_substitutes_paid_work() {
    let provider = FakeOpenRouter::start().await;
    provider
        .catalog(json!({"data":([MODEL,JUDGE].map(|id| json!({
            "id":id,"context_length":2000000,"top_provider":{"max_completion_tokens":100000},
            "pricing":{"prompt":"0","completion":"0"}
        })))}))
        .await;
    let reset = (chrono::Utc::now() + chrono::Duration::hours(2)).timestamp_millis();
    Mock::given(method("POST")).and(path("/api/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({"error":{
            "code":429,"message":"Rate limit exceeded: free-models-per-day.",
            "metadata":{"limit_source":"openrouter_free_tier_daily","headers":{"X-RateLimit-Reset":reset.to_string()}}
        }}))).mount(&provider.server).await;
    let root = tempfile::tempdir().unwrap();
    let mut command = configured_squad(root.path(), &provider);
    let mut client = StdioMcp::start(&mut command).await;
    let start = client
        .tool(
            "squad_ask",
            json!({"prompt":"Explain rollback", "participants":["a"]}),
        )
        .await;
    let blocked = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            let status = client.tool("squad_contest_status", run_args(&start)).await;
            if status["status"] == "blocked_by_free_quota" {
                break status;
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(blocked["freeQuota"]["code"], "FREE_QUOTA_EXHAUSTED");
    assert_eq!(blocked["freeQuota"]["paid_continuation"], false);
    assert_eq!(
        chrono::DateTime::parse_from_rfc3339(blocked["freeQuota"]["reset_at"].as_str().unwrap())
            .unwrap()
            .timestamp_millis(),
        reset
    );
    let refusal = client
        .tool_error(
            "squad_grill",
            json!({"subject":"plan", "members":["a","b"]}),
        )
        .await;
    assert_eq!(refusal["code"], "FREE_QUOTA_EXHAUSTED");
    let before = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    sleep(Duration::from_millis(100)).await;
    let after = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    assert_eq!(before, after);
    client.tool("squad_contest_cancel", run_args(&start)).await;
    client.finish().await;
}

#[tokio::test]
async fn stdio_large_history_is_bounded_and_readable_without_new_generation() {
    let provider = FakeOpenRouter::start().await;
    provider
        .catalog(json!({"data":([MODEL,JUDGE].map(|id| json!({
            "id":id,"context_length":2000000,"top_provider":{"max_completion_tokens":100000},
            "pricing":{"prompt":"0","completion":"0"}
        })))}))
        .await;
    provider
        .generation(fake_openrouter::GENERATION, json!({"total_cost":0}))
        .await;
    let reply = "Review evidence 🔑 ".repeat(12000);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(fake_openrouter::raw_sse(
            fake_openrouter::stream_body_chunked(&reply, "stop", 4096),
        ))
        .mount(&provider.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let mut client = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let start = client
        .tool(
            "squad_ask",
            json!({"prompt":"Explain rollback","participants":["a"]}),
        )
        .await;
    assert_eq!(start["status"], "running", "{start}");
    let mut last_history = Value::Null;
    let marker = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            let response = client.tool_response("squad_contests_list", json!({})).await;
            assert!(serde_json::to_vec(&response).unwrap().len() <= 128 * 1024);
            let value = &response["structuredContent"];
            last_history = value.clone();
            if value["truncated"] == true {
                break value.clone();
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("History did not grow: {last_history}"));
    let before = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    let mut args = marker["next_call"]["arguments"].clone();
    let mut recovered = String::new();
    loop {
        let chunk = client.tool("squad_result_read", args).await;
        recovered.push_str(chunk["data"].as_str().unwrap());
        if chunk["done"] == true {
            break;
        }
        args = chunk["next_call"]["arguments"].clone();
    }
    let original: Value = serde_json::from_str(&recovered).unwrap();
    let run = &original["structuredContent"]["runs"][0];
    assert_eq!(run["runId"], start["runId"]);
    assert_eq!(run["replies"][0]["reply"], reply);
    let after = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    assert_eq!(before, after);
    client.finish().await;
}

#[tokio::test]
async fn legacy_limits_refuse_before_any_provider_request() {
    for (tool, args) in [
        (
            "squad_tournament_start",
            json!({"prompt":"fixture","entry_tokens":1}),
        ),
        (
            "squad_tournament_start",
            json!({"prompt":"fixture","entry_tokens":8193}),
        ),
        ("squad_contests_list", json!({"history_seq":-1})),
    ] {
        let provider = FakeOpenRouter::start().await;
        let root = tempfile::tempdir().unwrap();
        let mut client = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
        let response = client.tool_response(tool, args).await;
        assert_eq!(response["isError"], true);
        assert_eq!(response["structuredContent"]["code"], "INVALID_COMMAND");
        assert!(
            provider
                .server
                .received_requests()
                .await
                .unwrap()
                .is_empty()
        );
        client.finish().await;
    }
}

#[tokio::test]
async fn report_save_failure_retains_cost_and_offers_save_only_recovery() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    std::fs::write(
        root.path().join("squad-mcp-reports"),
        "block directory creation",
    )
    .unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    let response = session
        .tool_response(
            "squad_forge",
            json!({"subject":"A recoverable fixture plan","max_usd":100}),
        )
        .await;
    assert_eq!(response["isError"], true);
    let value = &response["structuredContent"];
    assert_eq!(value["code"], "UNAVAILABLE");
    let text = value["message"].as_str().unwrap();
    assert!(
        text.starts_with("The review ran, but its report was not saved."),
        "{value}"
    );
    for phrase in [
        "1. Recommended:",
        "retained run",
        "2.",
        "only the save",
        "3.",
        "Finish",
    ] {
        assert!(text.contains(phrase), "{text}");
    }
    let options = value["options"].as_array().unwrap();
    assert_eq!(
        options
            .iter()
            .filter(|choice| choice["selected"] == true)
            .count(),
        1
    );
    assert_eq!(options[1]["action"], "retry_save_only");
    assert_eq!(options[2]["action"], "finish");
    assert!(options.iter().all(|choice| choice.get("call").is_none()));
    assert!(value["cost"]["calls"].as_u64().unwrap() > 0);
    assert!(value["cost"]["unknownCalls"].is_u64());
    let id = value["runId"].as_str().unwrap();
    let selected = squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
    let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
    let before: (i64, i64) = db
        .query_row(
            "SELECT COUNT(*),COALESCE(SUM(reported_cost_micros),0) FROM attempts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert!(before.0 > 0);
    assert_eq!(value["cost"]["calls"].as_u64().unwrap(), before.0 as u64);
    assert_eq!(
        value["cost"]["costUsd"].as_f64().unwrap(),
        before.1 as f64 / 1_000_000.0
    );
    let calls = provider.chat_bodies().len();
    std::fs::remove_file(root.path().join("squad-mcp-reports")).unwrap();
    std::fs::create_dir(root.path().join("squad-mcp-reports")).unwrap();
    let command = options[1]["command"].as_str().unwrap();
    let arguments: Vec<_> = command.split_whitespace().collect();
    assert_eq!(&arguments[..4], &["squad", "export", "forge", id]);
    let recovered = root.path().join(arguments.last().unwrap());
    let output = Command::new(squad_binary())
        .env_clear()
        .envs(squad_test_support::isolated_process_environment())
        .env("HOME", root.path())
        .current_dir(root.path())
        .args(["--env-file", "/dev/null", "--data-dir", "room"])
        .args(&arguments[1..])
        .output()
        .await
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(recovered.is_file());
    assert_eq!(calls, provider.chat_bodies().len());
    let after: (i64, i64) = db
        .query_row(
            "SELECT COUNT(*),COALESCE(SUM(reported_cost_micros),0) FROM attempts",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(before, after, "save-only recovery must preserve accounting");
    session.finish().await;
}

#[tokio::test]
async fn selection_eligibility_message_covers_invalid_and_duplicate_names() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
    for (tool, min) in [("squad_forge", 3), ("squad_grill", 2)] {
        for members in [
            json!(["member0"]),
            json!(["member0", "member0", "member1"]),
            json!(["member0", "member1", "unknown"]),
        ] {
            let result = session
                .tool_response(
                    tool,
                    json!({"subject":"A fixture plan","members":members,"max_usd":100}),
                )
                .await;
            assert_eq!(result["isError"], true);
            let result = &result["structuredContent"];
            assert_eq!(result["code"], "INVALID_COMMAND", "{result}");
            let eligible = members
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .filter(|n| ["member0", "member1", "member2"].contains(n))
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let text = result["message"].as_str().unwrap();
            assert_eq!(
                text,
                format!(
                    "This selection needs at least {min} distinct configured members, with no duplicates or unconfigured names.\nDistinct configured members selected: {eligible}.\n1. Recommended: choose distinct members from this room and request a fresh preview.\n2. Inspect the room's configured members before choosing.\n3. Stop; this submission started no work."
                )
            );
            let options = result["options"].as_array().unwrap();
            assert_eq!(
                options
                    .iter()
                    .filter(|choice| choice["selected"] == true)
                    .count(),
                1
            );
            assert_eq!(options.last().unwrap()["action"], "cancel");
        }
    }
    assert!(provider.chat_bodies().is_empty());
    session.finish().await;
}

#[tokio::test]
async fn history_construction_pages_before_projecting_large_stored_text() {
    async fn call(
        stdio: &mut Option<StdioMcp>,
        web: &Option<ConformanceHttp>,
        name: &str,
        args: Value,
    ) -> Value {
        if let Some(client) = stdio {
            client.tool_response(name, args).await["structuredContent"].clone()
        } else {
            web.as_ref().unwrap().tool_response(name, args).await["structuredContent"].clone()
        }
    }
    for http in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let mut stdio = if http {
            None
        } else {
            Some(StdioMcp::start(&mut offline_squad(root.path(), &provider)).await)
        };
        let mut web = if http {
            Some(ConformanceHttp::start(root.path(), &provider, "100").await)
        } else {
            None
        };
        call(&mut stdio, &web, "squad_roster", json!({})).await;
        let selected =
            squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
        let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
        let seed_id = squad_protocol::EventId::new().to_string();
        let recipients = serde_json::to_string(&vec![squad_protocol::Recipient::Me]).unwrap();
        let sender = serde_json::to_value(squad_protocol::Actor::System).unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        db.execute("INSERT INTO events (seq,id,room_id,epoch,version,kind,correlation_id,causation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES (1,?1,'main',1,1,'system.notice',?1,NULL,?2,?3,?4,?5,?5,1,0,1)", rusqlite::params![seed_id,sender.as_str().unwrap(),recipients,json!({"code":"FIXTURE","text":"fixture"}).to_string(),now]).unwrap();
        // Duplicate fixture events into valid singleton commit groups, then pad
        // their encoded payloads. The SQL size guard must run before decoding.
        let columns: Vec<String> = db
            .prepare("PRAGMA table_info(events)")
            .unwrap()
            .query_map([], |r| r.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let expressions: Vec<_> = columns
            .iter()
            .map(|column| match column.as_str() {
                "seq" | "commit_start_seq" => "?1".to_owned(),
                "id" => "?2".to_owned(),
                "commit_index" => "0".to_owned(),
                "commit_size" => "1".to_owned(),
                _ => column.clone(),
            })
            .collect();
        let insert = format!(
            "INSERT INTO events ({}) SELECT {} FROM events ORDER BY seq LIMIT 1",
            columns.join(","),
            expressions.join(",")
        );
        let max: i64 = db
            .query_row("SELECT MAX(seq) FROM events", [], |r| r.get(0))
            .unwrap();
        for seq in max + 1..=max + 80 {
            db.execute(
                &insert,
                rusqlite::params![seq, squad_protocol::EventId::new().to_string()],
            )
            .unwrap();
        }
        db.execute("UPDATE room_meta SET next_event_seq=?", [max + 81])
            .unwrap();
        db.execute(
            "UPDATE events SET payload=json_set(payload,'$.padding',?)",
            ["z".repeat(100_000)],
        )
        .unwrap();
        let expected: usize = db
            .query_row("SELECT COUNT(*) FROM events", [], |r| r.get::<_, i64>(0))
            .unwrap() as usize;
        let marker = call(&mut stdio, &web, "squad_contests_list", json!({})).await;
        assert_eq!(marker["code"], "HISTORY_PAGED", "{marker}");
        assert_eq!(marker["next_call"]["arguments"]["history_seq"], 0);
        let mut args = marker["next_call"]["arguments"].clone();
        let mut count = 0;
        let mut pages = 0;
        loop {
            let mut page = call(&mut stdio, &web, "squad_contests_list", args).await;
            if page["code"] == "RESPONSE_TRUNCATED" {
                let mut chunk_args = page["next_call"]["arguments"].clone();
                let mut joined = String::new();
                loop {
                    let chunk = call(&mut stdio, &web, "squad_result_read", chunk_args).await;
                    joined.push_str(chunk["data"].as_str().unwrap());
                    if chunk["done"] == true {
                        break;
                    }
                    chunk_args = chunk["next_call"]["arguments"].clone();
                }
                let full: Value = serde_json::from_str(&joined).unwrap();
                page = full["structuredContent"].clone();
            }
            let events = page["events"]
                .as_array()
                .unwrap_or_else(|| panic!("{page}"));
            assert!(events.len() <= 64);
            count += events.len();
            pages += 1;
            if page["done"] == true {
                break;
            }
            args = page["next_call"]["arguments"].clone();
        }
        assert_eq!(count, expected);
        assert!(pages >= 2);
        db.execute(
            "UPDATE events SET payload=json_set(payload,'$.padding',?) WHERE seq=1",
            ["z".repeat(5 * 1024 * 1024)],
        )
        .unwrap();
        let refused = call(
            &mut stdio,
            &web,
            "squad_contests_list",
            json!({"history_seq":0}),
        )
        .await;
        assert_eq!(refused["code"], "UNAVAILABLE", "{refused}");
        assert!(
            refused["message"]
                .as_str()
                .unwrap()
                .contains("construction budget")
        );
        assert!(provider.chat_bodies().is_empty());
        if let Some(client) = stdio {
            client.finish().await;
        }
        if let Some(client) = &mut web {
            client.child.kill().await.unwrap();
        }
    }
}

#[tokio::test]
async fn http_snapshots_are_private_to_the_creating_session() {
    let provider = FakeOpenRouter::start().await;
    provider
        .catalog(json!({"data":([MODEL,JUDGE].map(|id| json!({
            "id":id,"context_length":2000000,"top_provider":{"max_completion_tokens":100000},
            "pricing":{"prompt":"0","completion":"0"}
        })))}))
        .await;
    provider
        .generation(fake_openrouter::GENERATION, json!({"total_cost":0}))
        .await;
    let reply = "Review evidence 🔑 ".repeat(12000);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(fake_openrouter::raw_sse(
            fake_openrouter::stream_body_chunked(&reply, "stop", 4096),
        ))
        .mount(&provider.server)
        .await;
    let root = tempfile::tempdir().unwrap();
    let mut client =
        ConformanceHttp::start_command(root.path(), &mut configured_squad(root.path(), &provider))
            .await;
    let start = client
        .tool(
            "squad_ask",
            json!({"prompt":"Explain rollback","participants":["a"]}),
        )
        .await;
    assert_eq!(start["status"], "running", "{start}");
    let mut last_history = Value::Null;
    let marker = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            let response = client.tool_response("squad_contests_list", json!({})).await;
            assert!(serde_json::to_vec(&response).unwrap().len() <= 128 * 1024);
            let value = &response["structuredContent"];
            last_history = value.clone();
            if value["truncated"] == true {
                break value.clone();
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("History did not grow: {last_history}"));
    let before = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    let mut args = marker["next_call"]["arguments"].clone();
    let mut recovered = String::new();
    loop {
        let chunk = client.tool("squad_result_read", args).await;
        recovered.push_str(chunk["data"].as_str().unwrap());
        if chunk["done"] == true {
            break;
        }
        args = chunk["next_call"]["arguments"].clone();
    }
    let original: Value = serde_json::from_str(&recovered).unwrap();
    let run = &original["structuredContent"]["runs"][0];
    assert_eq!(run["runId"], start["runId"]);
    assert_eq!(run["replies"][0]["reply"], reply);
    let after = provider
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path().ends_with("/chat/completions"))
        .count();
    assert_eq!(before, after);
    let response = client
        .client
        .post(&client.endpoint)
        .bearer_auth("conformance-fixture-token-0123456789abcdef")
        .header("Accept", "application/json, text/event-stream")
        .json(&request(1, "initialize", initialize_params()))
        .send()
        .await
        .unwrap();
    let other = response.headers()["Mcp-Session-Id"].clone();
    let _ = http_message(response).await;
    let other_post = || {
        client
            .client
            .post(&client.endpoint)
            .bearer_auth("conformance-fixture-token-0123456789abcdef")
            .header("Accept", "application/json, text/event-stream")
            .header("Mcp-Session-Id", other.clone())
            .header("MCP-Protocol-Version", PROTOCOL_VERSION)
    };
    let response = other_post().json(&initialized()).send().await.unwrap();
    assert_eq!(response.status(), 202);
    let mut answers = Vec::new();
    for id in [marker["result_id"].as_str().unwrap(), "unknown"] {
        let response = other_post()
            .json(&request(
                2,
                "tools/call",
                json!({"name":"squad_result_read","arguments":{"result_id":id}}),
            ))
            .send()
            .await
            .unwrap();
        answers.push(rpc_result(http_message(response).await, 2));
    }
    assert_eq!(
        answers[0], answers[1],
        "foreign result IDs must look unknown"
    );
    client.child.kill().await.unwrap();
}

#[tokio::test]
async fn final_wire_sdk_errors_and_rpc_ids_are_scrubbed_and_bounded_on_both_transports() {
    let provider = FakeOpenRouter::start().await;
    let key = format!("sk-or-v1-{}", "f".repeat(64));
    let mut defects = Vec::new();
    for http in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut command = squad(root.path(), &provider);
        command.env("OPENROUTER_API_KEY", &key).envs([
            ("SQUAD_MODEL_A", MODEL),
            ("SQUAD_MODEL_B", MODEL),
            ("SQUAD_MODEL_C", MODEL),
            ("SQUAD_JUDGE_MODEL", JUDGE),
        ]);
        let mut stdio = if http {
            None
        } else {
            Some(StdioMcp::start(&mut command).await)
        };
        let mut web = if http {
            Some(ConformanceHttp::start_command(root.path(), &mut command).await)
        } else {
            None
        };
        for (id, method, params) in [
            (
                json!(1),
                "tools/call",
                json!({"name":"squad_result_read","arguments":{"result_id":"unknown","offset":key}}),
            ),
            (
                json!(2),
                "tools/call",
                json!({"name":"squad_roster","arguments":{(key.clone()):"unknown"}}),
            ),
            (
                json!(3),
                "tools/call",
                json!({"name":"squad_result_read","arguments":{"result_id":"unknown","offset":"x".repeat(200000)}}),
            ),
            (json!(key), "ping", json!({})),
            (json!("x".repeat(200000)), "ping", json!({})),
            (json!(key), "tasks/get", json!({"taskId":key})),
        ] {
            let oversized_id = id.as_str().is_some_and(|value| value.len() > 512);
            let request = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
            let encoded = if let Some(web) = &web {
                let response = web.post().json(&request).send().await.unwrap();
                let body = response.text().await.unwrap();
                if body.len() > 128 * 1024 {
                    defects.push("HTTP/SSE envelope exceeded cap");
                }
                body
            } else {
                let client = stdio.as_mut().unwrap();
                client.write(request).await;
                client.output.next_line().await.unwrap().unwrap()
            };
            let response: Value = serde_json::from_str(&encoded).unwrap_or_else(|_| {
                encoded
                    .lines()
                    .find_map(|line| {
                        line.strip_prefix("data:")
                            .and_then(|data| serde_json::from_str(data).ok())
                    })
                    .unwrap()
            });
            if oversized_id {
                assert_eq!(response["id"], Value::Null);
                assert_eq!(response["error"]["code"], -32600, "{response}");
            }
            if method == "tools/call" {
                assert_eq!(
                    response["result"]["isError"], true,
                    "oversized SDK tool errors retain isError"
                );
            }
            if encoded.len() > 128 * 1024 {
                defects.push(if http {
                    "HTTP response exceeded cap"
                } else {
                    "stdio response exceeded cap"
                });
            }
            if encoded.contains(&key) {
                defects.push(if http {
                    "HTTP leaked configured key"
                } else {
                    "stdio leaked configured key"
                });
            }
        }
        if let Some(client) = stdio {
            client.finish().await;
        }
        if let Some(web) = &mut web {
            web.child.kill().await.unwrap();
        }
    }
    assert!(
        provider
            .server
            .received_requests()
            .await
            .unwrap()
            .is_empty()
    );
    assert!(defects.is_empty(), "{}", defects.join(", "));
}

#[tokio::test]
async fn persisted_billing_notices_reach_actual_mcp_success_mode_and_error_replies() {
    use squad_protocol::*;
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    let selected = squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
    {
        let store = squad_store::Store::open(selected.data_dir.join("squad.db")).unwrap();
        for code in [
            "BILLING_CONSERVATIVE_FINALIZATION",
            "BILLING_CORRECTION_OVER_LIMIT",
        ] {
            let id = EventId::new();
            store
                .commit(
                    id,
                    "billing fixture".into(),
                    id.to_string(),
                    move |tx, group| {
                        group.push(
                            tx,
                            ProducerEnvelope {
                                base: EnvelopeBase {
                                    version: 1,
                                    id,
                                    room_id: MainRoom::Main,
                                    correlation_id: id,
                                    causation_id: None,
                                    sender: Actor::System,
                                    recipients: vec![Recipient::Me],
                                    created_at: group.accepted_at,
                                },
                                content: EnvelopePayload::SystemNotice(SystemNotice {
                                    code: Text::new(code).unwrap(),
                                    text: Text::new(
                                        "Retained billing warning; review receipt or cancel.",
                                    )
                                    .unwrap(),
                                    work_id: None,
                                    debate_id: None,
                                    case_id: None,
                                    contest_id: None,
                                }),
                            },
                        )?;
                        Ok(group.accepted(id))
                    },
                )
                .unwrap();
        }
    }
    let mut session = StdioMcp::start(&mut command).await;
    for (tool, args) in [
        ("squad_roster", json!({})),
        ("squad_contest_status", json!({"run_id":"invalid"})),
        (
            "squad_negative_nancy",
            json!({"subject":"plan","path":"also-a-path"}),
        ),
        ("squad_negative_nancy", json!({"unexpected":true})),
    ] {
        let response = session.tool_response(tool, args).await;
        let notices = response["structuredContent"]["billingNotices"]
            .as_array()
            .unwrap_or_else(|| panic!("{tool}: {response}"));
        assert_eq!(notices.len(), 2, "{tool}: {response}");
        for code in [
            "BILLING_CONSERVATIVE_FINALIZATION",
            "BILLING_CORRECTION_OVER_LIMIT",
        ] {
            assert!(
                notices.iter().any(|n| n["code"] == code),
                "{tool}: {response}"
            );
        }
    }
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

#[tokio::test]
async fn legacy_paid_starts_return_exact_approval_calls_without_generation() {
    for name in ["squad_ask", "squad_tournament_start"] {
        for (allow, confirm) in [(false, false), (false, true), (true, false)] {
            let root = tempfile::tempdir().unwrap();
            let provider = tournament_provider().await;
            let mut command = configured_squad_with_policy(root.path(), &provider, allow);
            command.env("SQUAD_CONFIRM_USD", "0");
            let mut session = StdioMcp::start(&mut command).await;
            session.tool("squad_roster", json!({})).await;
            let before = provider.server.received_requests().await.unwrap().len();
            let start = session
                .tool(name, json!({"prompt":"Admission test","confirm":confirm}))
                .await;
            assert_eq!(start["status"], "pending_confirmation", "{start}");
            assert!(
                start["quote"]["upperBoundMicros"]
                    .as_u64()
                    .is_some_and(|n| n > 0),
                "{start}"
            );
            assert_eq!(start["approvedQuote"], Value::Null, "{start}");
            assert_eq!(start["charge"]["costUsd"], 0.0, "{start}");
            let next_call = &start["next_call"];
            assert_eq!(next_call["arguments"]["run_id"], start["runId"]);
            if allow {
                assert_eq!(next_call["name"], "squad_contest_confirm");
                assert_eq!(next_call["arguments"]["confirm"], true);
                assert_eq!(
                    &next_call["arguments"]["quote_receipt"],
                    if name == "squad_ask" {
                        &start["review"]["receiptId"]
                    } else {
                        &start["receiptId"]
                    }
                );
            } else {
                assert_eq!(next_call["name"], "squad_contest_cancel");
            }
            assert!(provider.captured_bodies().await.is_empty());
            assert_eq!(
                provider.server.received_requests().await.unwrap().len(),
                before,
                "admission must not contact the provider after the priced fixture is loaded"
            );
            session.finish().await;
        }
    }
}

#[tokio::test]
async fn legacy_paid_starts_refuse_hard_ceiling_before_generation() {
    for name in ["squad_ask", "squad_tournament_start"] {
        let root = tempfile::tempdir().unwrap();
        let provider = tournament_provider().await;
        let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
        let refused = session
            .tool_error(
                name,
                json!({"prompt":"Admission test", "confirm":true, "max_usd":0.0}),
            )
            .await;
        assert_eq!(refused["code"], "CALLER_CEILING_EXCEEDED", "{refused}");
        assert!(
            refused["quote"]["upperBoundMicros"]
                .as_u64()
                .is_some_and(|n| n > 0),
            "{refused}"
        );
        assert!(provider.captured_bodies().await.is_empty());
        session.finish().await;
    }
}

#[tokio::test]
async fn ask_approval_requires_the_returned_quote_receipt() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_CONFIRM_USD", "0");
    let mut session = StdioMcp::start(&mut command).await;
    let preview = session
        .tool("squad_ask", json!({"prompt":"Review this plan"}))
        .await;
    let refused = session
        .tool_error(
            "squad_contest_confirm",
            json!({
                "run_id": preview["runId"],
                "confirm": true
            }),
        )
        .await;
    assert_eq!(refused["code"], "INVALID_COMMAND");
    let wrong_quote = session
        .tool_error(
            "squad_contest_confirm",
            json!({
                "run_id": preview["runId"],
                "confirm": true,
                "quote_receipt": "wrong-receipt"
            }),
        )
        .await;
    assert_eq!(wrong_quote["code"], "INVALID_COMMAND");
    assert!(provider.captured_bodies().await.is_empty());
    let approval = &preview["next_call"]["arguments"];
    let accepted = session
        .tool("squad_contest_confirm", approval.clone())
        .await;
    assert_eq!(accepted["approvedQuote"], preview["quote"]);
    session.finish().await;
}

#[tokio::test]
async fn paid_contest_confirmation_rejects_an_unrelated_receipt() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let preview = session
        .tool(
            "squad_tournament_start",
            json!({"prompt":"Plan","confirm":true}),
        )
        .await;
    let wrong = session
        .tool_error(
            "squad_contest_confirm",
            json!({
                "run_id": preview["runId"], "confirm": true, "quote_receipt": "wrong-receipt"
            }),
        )
        .await;
    assert_eq!(wrong["code"], "INVALID_COMMAND");
    assert!(provider.captured_bodies().await.is_empty());
    let cancelled = session
        .tool("squad_contest_cancel", run_args(&preview))
        .await;
    assert_eq!(cancelled["status"], "cancelled");
    let replay = session
        .tool_error(
            "squad_contest_confirm",
            preview["next_call"]["arguments"].clone(),
        )
        .await;
    assert_eq!(replay["code"], "INVALID_STATE_TRANSITION");
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

#[tokio::test]
async fn paid_direct_review_uses_its_exact_receipt_once() {
    let root = tempfile::tempdir().unwrap();
    let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let mut command = offline_squad(root.path(), &provider);
    command.arg("--allow-self-confirm");
    let mut session = StdioMcp::start(&mut command).await;
    let preview = session
        .tool(
            "squad_grill",
            json!({"subject":"Review this plan","rounds":1,"max_usd":100}),
        )
        .await;
    assert_eq!(preview["status"], "pending_confirmation");
    assert!(provider.chat_bodies().is_empty());
    let approval = preview["next_call"]["arguments"].clone();
    let done = session
        .tool("squad_contest_confirm", approval.clone())
        .await;
    assert_eq!(done["approvedQuote"], preview["quote"]);
    assert!(!provider.chat_bodies().is_empty(), "{done}");
    assert!(
        done["report_path"]
            .as_str()
            .is_some_and(|path| root.path().join(path).is_file())
    );
    let count = provider.chat_bodies().len();
    let replay = session.tool_error("squad_contest_confirm", approval).await;
    assert_eq!(replay["code"], "INVALID_STATE_TRANSITION");
    assert_eq!(provider.chat_bodies().len(), count);
    session.finish().await;
}

#[tokio::test]
async fn tournament_first_call_returns_an_exact_quote_without_generation() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
    let preview = session
        .tool(
            "squad_tournament_start",
            json!({
                "prompt":"Review this plan",
                "confirm":true
            }),
        )
        .await;
    assert_eq!(preview["status"], "pending_confirmation");
    assert!(
        preview["quote"]["upperBoundMicros"]
            .as_u64()
            .is_some_and(|n| n > 0)
    );
    assert_eq!(
        preview["maximumMicros"],
        preview["quote"]["upperBoundMicros"]
    );
    assert_eq!(
        preview["receiptId"],
        preview["next_call"]["arguments"]["quote_receipt"]
    );
    assert!(preview["expiresAt"].as_str().is_some());
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

macro_rules! paid_review_preview_test {
    ($case:ident, $tool:literal) => {
        #[tokio::test]
        async fn $case() {
            let root = tempfile::tempdir().unwrap();
            let provider = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
            let mut session = StdioMcp::start(&mut offline_squad(root.path(), &provider)).await;
            let result = session.tool($tool, json!({"subject":"Review this plan","max_usd":100})).await;
            assert_eq!(result["status"], "pending_confirmation");
            assert!(result["quote"]["upperBoundMicros"].as_u64().is_some_and(|n| n > 0));
            assert!(provider.chat_bodies().is_empty());
            session.finish().await;
        }
    };
}

paid_review_preview_test!(
    nancy_first_call_returns_an_exact_quote,
    "squad_negative_nancy"
);
paid_review_preview_test!(
    blow_it_up_first_call_returns_an_exact_quote,
    "squad_blow_it_up"
);
paid_review_preview_test!(
    direct_tournament_first_call_returns_an_exact_quote,
    "squad_tournament"
);
paid_review_preview_test!(grill_first_call_returns_an_exact_quote, "squad_grill");
paid_review_preview_test!(forge_first_call_returns_an_exact_quote, "squad_forge");

#[tokio::test]
async fn ask_confirm_without_a_returned_quote_starts_no_generation() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut command = configured_squad(root.path(), &provider);
    command.env("SQUAD_CONFIRM_USD", "0");
    let mut session = StdioMcp::start(&mut command).await;
    let args = json!({
        "prompt": "Review this plan",
        "confirm": true,
        "max_usd": 100.0,
        "request_id": "019a0000-0000-7000-8000-000000000024"
    });
    let preview = session.tool("squad_ask", args.clone()).await;
    assert_eq!(preview["status"], "pending_confirmation", "{preview}");
    assert!(
        preview["quote"]["upperBoundMicros"]
            .as_u64()
            .is_some_and(|n| n > 0)
    );
    assert_eq!(preview["review"]["reason"], "requested");
    assert_eq!(preview["approvedQuote"], Value::Null);
    assert_eq!(preview["charge"]["calls"], 0);
    assert!(provider.captured_bodies().await.is_empty());

    let retry = session.tool("squad_ask", args).await;
    assert_eq!(retry["status"], "pending_confirmation", "{retry}");
    assert_eq!(retry["runId"], preview["runId"]);
    assert_eq!(retry["approvedQuote"], Value::Null);
    assert_eq!(retry["charge"]["calls"], 0);
    assert_eq!(retry["quote"], preview["quote"]);
    assert_eq!(retry["next_call"], preview["next_call"]);
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

#[tokio::test]
async fn legacy_self_confirmation_records_exact_quote_and_charge() {
    for name in ["squad_ask", "squad_tournament_start"] {
        let root = tempfile::tempdir().unwrap();
        let provider = tournament_provider().await;
        let mut session = StdioMcp::start(&mut configured_squad(root.path(), &provider)).await;
        let first = session
            .tool(
                name,
                json!({"prompt":"Admission test", "confirm":true, "max_usd":100.0}),
            )
            .await;
        let start = {
            assert_eq!(first["status"], "pending_confirmation", "{first}");
            assert!(provider.captured_bodies().await.is_empty());
            let approved = session
                .tool(
                    "squad_contest_confirm",
                    first["next_call"]["arguments"].clone(),
                )
                .await;
            assert_eq!(approved["approvedQuote"], first["quote"], "{approved}");
            approved
        };
        assert_eq!(start["approvedQuote"], start["quote"], "{start}");
        assert!(
            start["approvedQuote"]["upperBoundMicros"]
                .as_u64()
                .is_some_and(|n| n > 0),
            "{start}"
        );
        let done = squad_test_support::timeout(
            Duration::from_secs(15),
            "legacy admission completion",
            async {
                loop {
                    let value = session.tool("squad_contest_status", run_args(&start)).await;
                    if value["status"] == "complete" {
                        break value;
                    }
                    assert!(
                        !["failed", "cancelled", "expired"]
                            .contains(&value["status"].as_str().unwrap_or("")),
                        "{value}"
                    );
                    sleep(Duration::from_millis(20)).await;
                }
            },
        )
        .await
        .unwrap();
        assert_eq!(done["approvedQuote"], start["approvedQuote"]);
        assert!(
            done["charge"]["calls"].as_u64().is_some_and(|n| n > 0),
            "{done}"
        );
        assert!(
            done["charge"]["costUsd"].as_f64().is_some_and(|n| n > 0.0),
            "{done}"
        );
        assert!(done["charge"]["costUsd"].as_f64().unwrap() <= 100.0);
        assert!(!provider.captured_bodies().await.is_empty());
        session.finish().await;
    }
}

#[tokio::test]
async fn shipped_task_argument_failure_has_failed_status_and_error() {
    let root = tempfile::tempdir().unwrap();
    let provider = tournament_provider().await;
    let mut params = initialize_params();
    params["capabilities"] = json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
    let mut session =
        StdioMcp::start_params(&mut configured_squad(root.path(), &provider), params).await;
    let created=session.call("tools/call",json!({"name":"squad_negative_nancy","arguments":{"subject":"Plan","max_usd":-1},"_meta":{"io.modelcontextprotocol/clientCapabilities":{"extensions":{"io.modelcontextprotocol/tasks":{}}}}})).await;
    let task = &created["task"];
    let id = task
        .get("taskId")
        .or_else(|| created.get("taskId"))
        .unwrap();
    let state = squad_test_support::timeout(Duration::from_secs(5), "task error", async {
        loop {
            let state = session.call("tasks/get", json!({"taskId":id})).await;
            if state["status"] != "working" {
                break state;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(state["status"], "failed", "{state}");
    assert!(state["error"].is_object(), "{state}");
    assert!(provider.captured_bodies().await.is_empty());
    session.finish().await;
}

const PRIVATE_ATTEMPT_CANARY: &str = "REJECTED_PRIVATE_ATTEMPT_CANARY_8d70c2";
const PRIVATE_REPAIR_CANARIES: [&str; 4] = [
    "MODE_REJECTED_CANARY_83d0",
    "MODE_VALIDATION_CANARY_83d0",
    "JUDGE_REJECTED_CANARY_83d0",
    "JUDGE_VALIDATION_CANARY_83d0",
];

fn assert_no_private_attempt_material(response: &Value) {
    // Check the entire client envelope, including both MCP result mirrors,
    // task error/result objects and exported Markdown strings.
    let wire = response.to_string();
    assert!(
        !wire.contains(PRIVATE_ATTEMPT_CANARY),
        "private rejected output reached client"
    );
    assert!(
        !wire.contains("privateAttemptResults"),
        "private proof field reached client"
    );
    for marker in PRIVATE_REPAIR_CANARIES.into_iter().chain([
        "mode_repairs",
        "judge_repairs",
        "rejected_output",
        "validation_errors",
        "validation_errors_json",
        "rejectedOutput",
        "validationErrors",
    ]) {
        assert!(
            !wire.contains(marker),
            "private repair material reached client: {marker}"
        );
    }
}

fn seed_private_attempt_material(root: &Path) -> usize {
    let selected = squad_cli::sessions::select(&root.join("room"), Some(""), false).unwrap();
    let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
    db.busy_timeout(Duration::from_secs(2)).unwrap();
    let proof = json!({"attempt1":{"rejectedOutput":PRIVATE_ATTEMPT_CANARY,"facts":{"privateFact":PRIVATE_ATTEMPT_CANARY}}});
    let changed=db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.privateAttemptResults',json(?))",[proof.to_string()]).unwrap();
    let stored:i64=db.query_row("SELECT COUNT(*) FROM work WHERE json_extract(scheduling_meta,'$.privateAttemptResults.attempt1.rejectedOutput')=?",[PRIVATE_ATTEMPT_CANARY],|row|row.get(0)).unwrap();
    assert_eq!(
        changed as i64, stored,
        "fixture must actually seed the private work metadata"
    );
    db.execute("INSERT INTO mode_repairs(work_id,attempt,rejected_output,validation_errors_json) SELECT work_id,3,?1,?2 FROM work WHERE true ON CONFLICT(work_id,attempt) DO UPDATE SET rejected_output=excluded.rejected_output,validation_errors_json=excluded.validation_errors_json",rusqlite::params![PRIVATE_REPAIR_CANARIES[0],json!([PRIVATE_REPAIR_CANARIES[1]]).to_string()]).unwrap();
    db.execute("INSERT INTO judge_repairs(work_id,attempt,case_id,rejected_output,validation_errors_json) SELECT w.work_id,3,w.case_id,?1,?2 FROM work w JOIN cases c ON c.case_id=w.case_id WHERE true ON CONFLICT(work_id,attempt) DO UPDATE SET rejected_output=excluded.rejected_output,validation_errors_json=excluded.validation_errors_json",rusqlite::params![PRIVATE_REPAIR_CANARIES[2],json!([PRIVATE_REPAIR_CANARIES[3]]).to_string()]).unwrap();
    usize::try_from(stored).unwrap()
}

enum PrivateProofClient {
    Stdio(StdioMcp),
    Http(ConformanceHttp),
}
impl PrivateProofClient {
    async fn call(&mut self, method: &str, mut params: Value) -> Value {
        if method.starts_with("tasks/") {
            params["_meta"] = json!({"io.modelcontextprotocol/clientCapabilities":{"extensions":{"io.modelcontextprotocol/tasks":{}}}});
        }
        let response = match self {
            Self::Stdio(client) => client.call(method, params).await,
            Self::Http(client) => client.call(method, params).await,
        };
        assert_no_private_attempt_material(&response);
        response
    }
    async fn tool(&mut self, name: &str, args: Value) -> Value {
        let response = self
            .call("tools/call", json!({"name":name,"arguments":args}))
            .await;
        assert_ne!(response["isError"], true, "{name}: {response}");
        response["structuredContent"].clone()
    }
    async fn finish(self) {
        match self {
            Self::Stdio(client) => client.finish().await,
            Self::Http(client) => client.finish().await,
        }
    }
}

#[tokio::test]
async fn private_attempt_proofs_never_leave_status_result_summary_or_task_cache() {
    for http in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let provider = offline::OfflineServer::start("happy", 0, 80).await.unwrap();
        let mut client = if http {
            PrivateProofClient::Http(ConformanceHttp::start(root.path(), &provider, "10000").await)
        } else {
            let mut init = initialize_params();
            init["capabilities"] = json!({"extensions":{"io.modelcontextprotocol/tasks":{}}});
            PrivateProofClient::Stdio(
                StdioMcp::start_params(&mut offline_squad(root.path(), &provider), init).await,
            )
        };
        let mut runs = vec![];
        for tool in ["squad_ask", "squad_tournament_start"] {
            let args = json!({"prompt":"Public plan for privacy regression","request_id":uuid::Uuid::new_v4().to_string()});
            let start = client.tool(tool, args.clone()).await;
            let run = run_args(&start);
            squad_test_support::timeout(
                Duration::from_secs(30),
                "private proof legacy completion",
                async {
                    loop {
                        let state = client.tool("squad_contest_status", run.clone()).await;
                        if state["status"] == "complete" {
                            break;
                        }
                        assert_eq!(state["status"], "running", "{state}");
                        sleep(Duration::from_millis(20)).await;
                    }
                },
            )
            .await
            .unwrap();
            assert!(seed_private_attempt_material(root.path()) > 0);
            // Retry the start as well: it returns the saved run summary.
            client.tool(tool, args).await;
            for tool in [
                "squad_contest_status",
                "squad_contest_result",
                "squad_contest_cancel",
            ] {
                client.tool(tool, run.clone()).await;
            }
            client.call("tools/call",json!({"name":"squad_contest_confirm","arguments":{"run_id":run["run_id"],"confirm":true}})).await;
            runs.push(run);
        }
        client.tool("squad_contests_list", json!({})).await;
        client.tool("squad_roster", json!({})).await;
        // Seed while the direct worker runs, before the task hub caches its
        // report. Keep seeding newly allocated steps until the task completes.
        let legacy_rows = seed_private_attempt_material(root.path());
        let task = client
            .call(
                "tools/call",
                task_mode_call(
                    "squad_negative_nancy",
                    json!({"subject":"Public plan","rounds":1,"max_usd":100}),
                ),
            )
            .await;
        assert_eq!(task["resultType"], "task", "{task}");
        let id = task["taskId"].clone();
        let completed = squad_test_support::timeout(
            Duration::from_secs(30),
            "private proof task completion",
            async {
                loop {
                    assert!(seed_private_attempt_material(root.path()) > 0);
                    let state = client.call("tasks/get", json!({"taskId":id})).await;
                    if state["status"] == "completed" {
                        break state;
                    }
                    assert_eq!(state["status"], "working", "{state}");
                    sleep(Duration::from_millis(20)).await;
                }
            },
        )
        .await
        .unwrap();
        assert_review(root.path(), &completed["result"]);
        assert!(
            seed_private_attempt_material(root.path()) > legacy_rows,
            "task fixture must seed new review work too"
        );
        let selected =
            squad_cli::sessions::select(&root.path().join("room"), Some(""), false).unwrap();
        let db = rusqlite::Connection::open(selected.data_dir.join("squad.db")).unwrap();
        for (table, output, errors) in [
            (
                "mode_repairs",
                PRIVATE_REPAIR_CANARIES[0],
                PRIVATE_REPAIR_CANARIES[1],
            ),
            (
                "judge_repairs",
                PRIVATE_REPAIR_CANARIES[2],
                PRIVATE_REPAIR_CANARIES[3],
            ),
        ] {
            let count:i64=db.query_row(&format!("SELECT COUNT(*) FROM {table} WHERE rejected_output=? AND json_extract(validation_errors_json,'$[0]')=?"),[output,errors],|row|row.get(0)).unwrap();
            assert!(count > 0, "fixture must populate {table}");
        }
        client.call("tasks/get", json!({"taskId":id})).await;
        client
            .call("tasks/update", json!({"taskId":id,"inputResponses":{}}))
            .await;
        client.call("tasks/cancel", json!({"taskId":id})).await;
        client.tool("squad_contests_list", json!({})).await;
        for run in &runs {
            client.tool("squad_contest_result", run.clone()).await;
        }
        for tool in DIRECT_TOOLS {
            seed_private_attempt_material(root.path());
            client.tool(tool, direct_args(tool)).await;
        }
        // Core owns producing the Forfeit text. Seed that durable public card
        // here to test the real MCP projection, alongside private judge repairs.
        let run = runs.last().unwrap();
        let original = client.tool("squad_contest_result", run.clone()).await;
        let contest = original["contestId"].as_str().unwrap();
        let champion = original["champion"].as_str().unwrap();
        let (seq,payload):(i64,String)=db.query_row("SELECT seq,payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.contestId')=? AND json_extract(payload,'$.entrant')<>? ORDER BY seq LIMIT 1",[contest,champion],|row|Ok((row.get(0)?,row.get(1)?))).unwrap();
        for cause in ["declined", "cut-off", "filtered"] {
            let own = format!("OWN_FORFEIT_RESPONSE_{cause}_91f3");
            let mut entry: Value = serde_json::from_str(&payload).unwrap();
            entry["outcome"] = json!({"status":"forfeit","reasonCode":"error","text":format!("{cause}. Original response:\n{own}")});
            db.execute(
                "UPDATE events SET payload=? WHERE seq=?",
                rusqlite::params![entry.to_string(), seq],
            )
            .unwrap();
            let result = client.tool("squad_contest_result", run.clone()).await;
            let markdown = result["markdown"].as_str().unwrap();
            assert_eq!(
                markdown.matches(&own).count(),
                1,
                "own response belongs only in its Forfeit card"
            );
            let at = markdown.find(&own).unwrap();
            let card = &markdown[..at];
            assert!(
                card.rfind("Forfeit")
                    .is_some_and(|start| card[start..].contains("Original response")),
                "{markdown}"
            );
            let mut other = result.clone();
            other.as_object_mut().unwrap().remove("markdown");
            assert!(
                !other.to_string().contains(&own),
                "own rejected response escaped outside its card"
            );
            for tool in ["squad_contest_status", "squad_contest_cancel"] {
                assert!(
                    !client
                        .tool(tool, run.clone())
                        .await
                        .to_string()
                        .contains(&own)
                );
            }
            assert!(
                !client
                    .tool("squad_contests_list", json!({}))
                    .await
                    .to_string()
                    .contains(&own)
            );
            assert!(
                !client
                    .call("tasks/get", json!({"taskId":id}))
                    .await
                    .to_string()
                    .contains(&own)
            );
        }
        db.execute(
            "UPDATE events SET payload=? WHERE seq=?",
            rusqlite::params![payload, seq],
        )
        .unwrap();
        client.finish().await;
    }
}
