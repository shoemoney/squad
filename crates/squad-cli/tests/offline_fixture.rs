//! Same provider as the launchable example, exercised through the real room.
#[path = "../../squad-agents/tests/support/offline/mod.rs"]
mod offline;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};

#[tokio::test]
async fn quota_reset_fixture_replays_recorded_refusal_then_succeeds() {
    let server = offline::OfflineServer::start("quota-reset", 0, 0)
        .await
        .unwrap();
    let client = reqwest::Client::new();
    let request = serde_json::json!({"model":"fixture/judge:free","stream":true,"messages":[{"role":"system","content":"Synthetic fixture"},{"role":"user","content":include_str!("../../squad-core/prompts/decide.explain.md").replace("{{mode_data_json}}","{}").replace("{{mode_schema_json}}","{}")}]});
    let response = client
        .post(format!("{}chat/completions", server.base_url))
        .json(&request)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 429);
    let reset = response.headers()["X-RateLimit-Reset"]
        .to_str()
        .unwrap()
        .parse::<i64>()
        .unwrap();
    assert_eq!(response.headers()["X-RateLimit-Remaining"], "0");
    let mut actual: serde_json::Value = response.json().await.unwrap();
    assert_eq!(
        actual["error"]["metadata"]["headers"]["X-RateLimit-Reset"],
        reset.to_string()
    );
    let recorded: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../squad-agents/tests/fixtures/openrouter/errors.json"
    ))
    .unwrap();
    let recorded = recorded
        .iter()
        .find(|row| {
            row["kind"] == "FreeQuotaExhausted"
                && row["body"]["error"]["metadata"]["limit_source"] == "openrouter_free_tier_daily"
        })
        .unwrap();
    actual["error"]["metadata"]["headers"]["X-RateLimit-Reset"] =
        recorded["body"]["error"]["metadata"]["headers"]["X-RateLimit-Reset"].clone();
    assert_eq!(
        actual, recorded["body"],
        "only the recorded reset timestamp may change"
    );
    let delay = reset - chrono::Utc::now().timestamp_millis() + 20;
    tokio::time::sleep(Duration::from_millis(u64::try_from(delay).unwrap())).await;
    let response = client
        .post(format!("{}chat/completions", server.base_url))
        .json(&request)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert!(response.text().await.unwrap().contains("flipConditions"));
    assert_eq!(
        server.chat_log(),
        vec![
            ("fixture/judge:free".into(), 429),
            ("fixture/judge:free".into(), 200)
        ]
    );
}

async fn run(command: &str) {
    run_scenario(command, "happy").await;
}
async fn run_scenario(command: &str, scenario: &str) {
    run_expected(command, scenario, false).await;
}
async fn run_expected(command: &str, scenario: &str, malformed: bool) {
    run_roster(command, scenario, malformed, false).await;
}
async fn run_roster(command: &str, scenario: &str, malformed: bool, full_roster: bool) {
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            ("SQUAD_ROUNDS".into(), "1".into()),
        ]),
    )
    .unwrap();
    config.agents = (0..6)
        .map(|i| config::AgentConfig {
            nick: format!("member{i}").parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    if full_roster || command.contains("perplexity") {
        config.agents.push(config::AgentConfig {
            nick: "perplexity".parse().unwrap(),
            model: "perplexity/sonar-pro-search".into(),
            persona: String::new(),
            reasoning_effort: None,
        });
    }
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 200.;
    config.budget.debate_confirm_usd = 100.;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap();
    let ctx = parser::ParseContext {
        roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
        vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
        ..Default::default()
    };
    let meta = Default::default();
    let parsed = parse(command, &meta, &ctx).unwrap();
    let result = room
        .submit(
            Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true).unwrap(),
        )
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{command}: {result:?}"
    );
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    let mut human_steps = 0;
    let done=squad_test_support::timeout(Duration::from_secs(90), "offline_fixture.rs::run_expected",async {
        loop {
            let status: Option<(bool,String)>=db.query_row("SELECT active=0,COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests ORDER BY rowid DESC LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).ok();
            if let Some((true,status))=status { let expected=if malformed {"FAILED"} else if command.contains("$debate") {"COMPLETED"} else {"COMPLETE"};
                if status!=expected {
                    let errors:Vec<String>=db.prepare("SELECT COALESCE(error_json,'') FROM work").unwrap().query_map([],|r|r.get(0)).unwrap().map(Result::unwrap).collect();
                    panic!("{command}: {status}: {errors:?}");
                } break; }
            if let Some(ContestState::Selection(selection)) = room.state().await.active_contest
                && selection.state == ContestSelectionStatus::AwaitingPick {
                let receipt=room.submit(Request::ContestPick {request_id:EventId::new(),contest_id:selection.contest_id,nicks:(0..selection.required_picks).map(|i|format!("member{i}").parse().unwrap()).collect()}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            let raw: String=db.query_row("SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",[],|r|r.get(0)).unwrap();
            let state:serde_json::Value=serde_json::from_str(&raw).unwrap();
            if state["status"]=="WAITING_FOR_PLAN" {
                let receipt=room.submit(Request::CensusContinue { request_id:EventId::new(),contest_id:serde_json::from_value(state["contestId"].clone()).unwrap(),expected_state_version:state["stateVersion"].as_u64().unwrap(),plan_event_id:None,replacement_text:None}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            if let Some(pending) = squad_store::contest_steps::pending_human(&db).unwrap() {
                human_steps += 1;
                let text = if command.contains("$debug") {Some("O1 resolver returned no address".into())} else {None};
                let receipt=room.submit(Request::HumanAnswer {request_id:EventId::new(),contest_id:pending.contest_id,expected_state_version:pending.state_version,text}).await;
                assert!(matches!(receipt,RequestResult::Accepted{..}),"{receipt:?}");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }).await;
    if let Err(timeout) = done {
        let state: String = db
            .query_row(
                "SELECT state_json FROM contests ORDER BY rowid DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let errors: Vec<String> = db
            .prepare("SELECT COALESCE(error_json,'') FROM work")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        panic!("{timeout}; {command}: {state}; {errors:?}");
    }
    let failures: Vec<(String, String)> = db
        .prepare("SELECT kind,error_json FROM work WHERE error_json IS NOT NULL")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    if malformed {
        assert!(
            failures
                .iter()
                .any(|(_, error)| error.contains("MODE_INVALID_OUTPUT")),
            "{failures:?}"
        );
    } else {
        assert!(
            failures.is_empty(),
            "happy fixture must not hide failed work: {failures:?}"
        );
    }
    if scenario == "human-steps" {
        assert!(human_steps > 0);
    }
    squad_test_support::timeout(
        Duration::from_secs(3),
        "offline_fixture.rs::run_expected",
        async {
            loop {
                let state = room.state().await;
                let mut events = Vec::new();
                let mut cursor = None;
                loop {
                    let page = room.events_after(cursor, 500).await.unwrap();
                    if page.is_empty() {
                        break;
                    }
                    cursor = page.last().map(|e| e.commit.seq);
                    events.extend(page);
                }
                let budget = events
                    .iter()
                    .rev()
                    .find_map(|event| match &event.content {
                        EnvelopePayload::BudgetState(b) => Some(b),
                        _ => None,
                    })
                    .expect("published accounting");
                // A midnight boundary may give these two observations distinct
                // local days. Each must converge to its own durable balance.
                let ledger = |day: &str| -> (f64, f64) {
                    let (spent, held): (i64, i64) = db.query_row(
                        "SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0) FROM spend_daily WHERE day=?",
                        [day], |r| Ok((r.get(0)?,r.get(1)?))
                    ).unwrap();
                    (spent as f64 / 1e6, held as f64 / 1e6)
                };
                if (budget.spent_usd, budget.reserved_usd) == ledger(&budget.day)
                    && (state.daily_spend.spent_usd, state.daily_spend.reserved_usd)
                        == ledger(&state.daily_spend.day)
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .expect("live balance must converge to the durable reservation release");
    assert_fixture_transcript_is_human(&room, command).await;
    room.shutdown().await.unwrap();
}
macro_rules! mode {
    ($name:ident,$command:expr) => {
        #[tokio::test]
        async fn $name() {
            run($command).await;
        }
    };
}
mode!(
    happy_debate,
    "@member0 @member1 $debate Compare designs @judge"
);
mode!(
    happy_negative_nancy,
    "@all $negative_nancy Deploy without a rollback plan"
);
mode!(happy_tournament, "@all $tournament Propose a service");
mode!(happy_grill, "@all $grill Build a database service");
mode!(happy_census, "@all $census Build a database service");
mode!(
    happy_crosscheck,
    "@all $crosscheck Maintain service.\n--\nKeep the service available; no extra staff."
);
mode!(happy_survey, "@all $survey Why test software?");
mode!(
    happy_probe,
    "@all $probe Intermittent noise, fan ruled out, inspect indicator only"
);
mode!(
    happy_forge,
    "@all $forge Write a concise announcement -- Keep it direct"
);
mode!(
    happy_forecast,
    "@all $forecast Will the project launch by 2027-12-31?"
);
mode!(happy_decide, "@all $decide Choose a database");
mode!(
    happy_negotiate,
    "@all $negotiate Reliable delivery -- Supplier needs cash"
);
mode!(
    happy_blow_it_up,
    "@all $blow_it_up ```All requests are accepted without authentication.``` -- access abuse"
);
mode!(
    happy_rank,
    "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons"
);

#[test]
fn list_names_every_scenario() {
    let unique: std::collections::BTreeSet<_> = offline::SCENARIOS.iter().collect();
    assert_eq!(
        unique.len(),
        offline::SCENARIOS.len(),
        "fixture names must be unique"
    );
    let required = [
        "accounting-timeout",
        "attack-degraded",
        "attack-fallback",
        "attack-single",
        "attack-unruled",
        "attack-unusable",
        "auth-401",
        "catalog-down",
        "quota-reset",
        "chaos-chain",
        "chaos-chain-paid",
        "chain-paid-8192",
        "fail-once-429",
        "fail-once-500",
        "happy",
        "human-steps",
        "judge-429",
        "large-plans",
        "malformed",
        "mcp-free",
        "nancy-all-format",
        "one-member-offline",
        "partial-stream",
        "patch-all-429",
        "patch-champion-429",
        "patch-format",
        "patch-length",
        "peer-jury",
        "peer-showcase",
        "ping-all-pass",
        "ping-free",
        "ping-member-failed",
        "ping-mixed",
        "ping-rate-limited",
        "ping-timeout",
        "ping-timeout-response",
        "proof-cheap",
        "rate-429",
        "ready-repair",
        "ready-shaky",
        "ready-unusable",
        "recording-compact",
        "recording-showcase",
        "server-500",
        "singleton-429",
        "slow",
        "soak",
        "stream-barrier",
        "wizard-all-fail",
        "wizard-bad-key",
        "wizard-free",
        "wizard-paid",
        "wizard-recording-compact",
    ];
    for name in required {
        assert!(
            offline::SCENARIOS.contains(&name),
            "missing required fixture: {name}"
        );
    }
}

#[tokio::test]
async fn peer_showcase_runs_a_full_peer_voted_tournament_without_failed_work() {
    run_scenario(
        "@member0 @member1 @member2 @member3 @member4 $tournament Pitch a tool that ends works on my machine @peers",
        "peer-showcase",
    )
    .await;
}

async fn transport_failure(scenario: &str) -> squad_agents::openrouter::TransportError {
    use squad_agents::openrouter::{
        ChatMessage, ChatRequest, DeadlineClass, ExecutionPolicy, StreamEvent,
    };
    let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
    let client = OpenRouterClient::new(&server.base_url, "fixture-key").unwrap();
    let mut stream = client.stream(
        ChatRequest {
            model: "fixture/member0".into(),
            messages: vec![ChatMessage {
                role: "user".into(),
                name: None,
                content: "hello".into(),
            }],
            visible_ceiling: 2048,
            published_output_limit: 16384,
            supports_reasoning: true,
            supports_structured_output: true,
            reasoning_effort: ReasoningEffort::Medium,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
        },
        tokio_util::sync::CancellationToken::new(),
    );
    squad_test_support::timeout(
        Duration::from_secs(5),
        "offline_fixture.rs::transport_failure",
        async {
            while let Some(event) = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
                match event {
                    StreamEvent::AttemptFailed { error, .. } => return error,
                    StreamEvent::Complete { .. } => panic!("{scenario} unexpectedly completed"),
                    _ => {}
                }
            }
            panic!("{scenario} ended without a classified failure")
        },
    )
    .await
    .expect("fixture failure must arrive promptly")
}

async fn failure(scenario: &str, expected: u16) {
    assert_eq!(
        transport_failure(scenario).await.http_status(),
        Some(expected)
    );
    let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
    let http = reqwest::Client::new();
    let response=http.post(format!("{}chat/completions",server.base_url)).json(&serde_json::json!({"model":"fixture/member0","messages":[{"content":"system"},{"content":"hello"}]})).send().await.unwrap();
    assert_eq!(response.status().as_u16(), expected);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["error"]["code"], expected);
}
#[tokio::test]
async fn auth_401() {
    failure("auth-401", 401).await;
}
#[tokio::test]
async fn rate_429() {
    failure("rate-429", 429).await;
}
#[tokio::test]
async fn server_500() {
    failure("server-500", 500).await;
}
#[tokio::test]
async fn one_member_offline() {
    failure("one-member-offline", 503).await;
    let server = offline::OfflineServer::start("one-member-offline", 0, 0)
        .await
        .unwrap();
    let response=reqwest::Client::new().post(format!("{}chat/completions",server.base_url)).json(&serde_json::json!({"model":"fixture/member1","messages":[{"content":"system"},{"content":"hello"}]})).send().await.unwrap();
    assert_eq!(response.status(), 200);
    assert!(response.text().await.unwrap().contains("[DONE]"));
}
#[tokio::test]
async fn catalog_down() {
    let server = offline::OfflineServer::start("catalog-down", 0, 0)
        .await
        .unwrap();
    assert_eq!(
        OpenRouterClient::new(&server.base_url, "fixture-key")
            .unwrap()
            .fetch_catalog()
            .await
            .unwrap_err()
            .http_status(),
        Some(503)
    );
    assert_eq!(
        reqwest::get(format!("{}models", server.base_url))
            .await
            .unwrap()
            .status(),
        503
    );
}
#[tokio::test]
async fn accounting_timeout() {
    let server = offline::OfflineServer::start("accounting-timeout", 0, 0)
        .await
        .unwrap();
    let response=reqwest::Client::new().post(format!("{}chat/completions",server.base_url)).json(&serde_json::json!({"model":"fixture/member1","messages":[{"content":"system"},{"content":"hello"}]})).send().await.unwrap().text().await.unwrap();
    assert!(
        !response.contains("\"cost\":"),
        "streamed cost must be absent to trigger generation lookup"
    );
    let error = reqwest::Client::new()
        .get(format!("{}generation?id=fixture", server.base_url))
        .timeout(Duration::from_millis(80))
        .send()
        .await
        .unwrap_err();
    assert!(error.is_timeout());
}
#[tokio::test]
async fn partial_stream() {
    assert_eq!(
        transport_failure("partial-stream").await,
        squad_agents::openrouter::TransportError::Network
    );
    let server = offline::OfflineServer::start("partial-stream", 0, 0)
        .await
        .unwrap();
    let result = reqwest::Client::new()
        .post(format!("{}chat/completions", server.base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
        .unwrap()
        .text()
        .await;
    assert!(result.is_err(), "truncated HTTP body must fail");
}
#[tokio::test]
async fn malformed() {
    let server = offline::OfflineServer::start("malformed", 0, 0)
        .await
        .unwrap();
    let text = reqwest::Client::new()
        .post(format!("{}chat/completions", server.base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let visible: String = text
        .lines()
        .filter_map(|l| l.strip_prefix("data: "))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            v["choices"][0]["delta"]["content"]
                .as_str()
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(visible, "{invalid-json");
    assert!(serde_json::from_str::<serde_json::Value>(&visible).is_err());
    assert!(text.contains("[DONE]"));
}
mode!(
    happy_trace,
    "@all $trace Retention\n--\nRecords are retained for thirty days."
);
mode!(
    happy_tune,
    "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers"
);
mode!(
    happy_prd,
    "@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts"
);
mode!(
    happy_readback,
    "@all $readback The service retains records. The operator deletes backups. The client retries requests."
);
mode!(happy_debug, "@all $debug DNS resolution fails");

#[tokio::test]
async fn slow_stream_delays_and_human_steps_preserves_happy_contract() {
    let started = std::time::Instant::now();
    let slow = offline::OfflineServer::start("slow", 0, 80).await.unwrap();
    let request = serde_json::json!({"model":"fixture/member1","messages":[{"content":"system"},{"content":"hello"}]});
    let response = reqwest::Client::new()
        .post(format!("{}chat/completions", slow.base_url))
        .json(&request)
        .send()
        .await
        .unwrap();
    assert!(started.elapsed() >= Duration::from_millis(80));
    let first = std::time::Instant::now();
    assert!(response.text().await.unwrap().contains("[DONE]"));
    assert!(first.elapsed() >= Duration::from_millis(40));
    let human = offline::OfflineServer::start("human-steps", 0, 0)
        .await
        .unwrap();
    assert_eq!(
        reqwest::get(format!("{}models", human.base_url))
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap(),
        offline::catalog()
    );
}
#[tokio::test]
async fn unknown_scenario_is_rejected() {
    assert!(
        offline::OfflineServer::start("unknown", 0, 0)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn human_steps_reaches_real_answer_gate() {
    run_scenario("@all $debug DNS resolution fails", "human-steps").await;
}

#[tokio::test]
async fn environment_block_loads_concrete_fixture_models() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let exports: BTreeMap<String, String> = server
        .environment()
        .lines()
        .map(|line| {
            let (key, value) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            (key.to_owned(), value.trim_matches('\'').to_owned())
        })
        .collect();
    assert_eq!(exports["OPENROUTER_BASE_URL"], server.base_url);
    assert_eq!(exports["OPENROUTER_API_KEY"], "fixture-key");
    assert_eq!(exports["SQUAD_FX"], "off");
    let root = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let config = SquadConfig::load_with_env(&options, &exports).unwrap();
    assert_eq!(config.agents.len(), 7);
    for (i, agent) in config.agents.iter().take(6).enumerate() {
        assert_eq!(agent.nick.to_string(), format!("member{i}"));
        assert_eq!(agent.model, format!("fixture/member{i}"));
    }
    assert_eq!(config.agents[6].nick.as_str(), "perplexity");
    assert_eq!(config.agents[6].model, "perplexity/sonar-pro-search");
    assert_eq!(config.judge.model, "fixture/judge");
    assert_eq!(config.defaults.rounds, 1);
}

#[tokio::test]
async fn malformed_members_report_mode_invalid_output() {
    run_expected(
        "@all $rank prioritize by user impact\n--\nRepair data loss\nImprove search\nRefresh icons",
        "malformed",
        true,
    )
    .await;
}

#[tokio::test]
async fn leftover_slow_catalog_has_no_completion_delay() {
    let server = offline::OfflineServer::start("slow", 0, 10_000)
        .await
        .unwrap();
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        reqwest::get(format!("{}models", server.base_url)),
    )
    .await
    .expect("catalog must not inherit the ten-second completion delay")
    .unwrap();
    assert!(response.status().is_success());
}

#[tokio::test]
async fn seven_member_room_completes_rank_without_response_format_and_debate_with_perplexity() {
    run("@all $rank prioritize by user impact for the perplexity fixture\n--\nRepair data loss\nImprove search\nRefresh icons").await;
    run("@member0 @perplexity $debate Compare release approaches @judge").await;
}

#[tokio::test]
async fn seven_member_all_and_perplexity_replies_preserve_sources_and_actual_cost() {
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let env = server
        .environment()
        .lines()
        .map(|line| {
            let (k, v) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            (k.to_owned(), v.trim_matches('\'').to_owned())
        })
        .collect::<BTreeMap<_, _>>();
    let root = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(root.path().join("data")),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().join("data"),
    };
    let config = SquadConfig::load_with_env(&options, &env).unwrap();
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        OpenRouterClient::new(&server.base_url, "fixture-key").unwrap(),
    )
    .await
    .unwrap();
    let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
    for (command, count) in [
        ("@all Give a release tip", 7_i64),
        ("@perplexity Give a source", 8),
    ] {
        let ctx = parser::ParseContext {
            roster: config.agents.iter().map(|a| a.nick.clone()).collect(),
            ..Default::default()
        };
        let meta = Default::default();
        let parsed = parse(command, &meta, &ctx).unwrap();
        assert!(matches!(
            room.submit(
                Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true)
                    .unwrap()
            )
            .await,
            RequestResult::Accepted { .. }
        ));
        squad_test_support::timeout(Duration::from_secs(30), "offline_fixture.rs::seven_member_all_and_perplexity_replies_preserve_sources_and_actual_cost", async {
            loop {
                let n: i64 = db
                    .query_row(
                        "SELECT COUNT(*) FROM work WHERE status='completed'",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                if n == count {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
    }
    let events = squad_store::events::page(&db, None, usize::MAX).unwrap();
    let sources=events.iter().filter(|e| matches!(&e.content,EnvelopePayload::MessageFinal(m) if m.content.contains("Sources\n- https://example.com/fixture-source"))).count();
    assert_eq!(sources, 2);
    let accounts = events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::UsageRecord(_)))
        .count();
    let budgets = events
        .iter()
        .filter(|e| matches!(e.content, EnvelopePayload::BudgetState(_)))
        .count();
    eprintln!(
        "eight replies: {accounts} UsageRecord events, {budgets} BudgetState events, {} total events",
        events.len()
    );
    assert!(accounts <= 8 * 6, "per-chunk accounting: {accounts}");
    let mut per_work = BTreeMap::new();
    for event in &events {
        if let EnvelopePayload::UsageRecord(record) = &event.content {
            *per_work.entry(record.work_id).or_insert(0usize) += 1;
        }
    }
    assert_eq!(per_work.len(), 8);
    assert!(per_work.values().all(|count| *count == 4), "{per_work:?}");

    assert!(events.iter().any(|e| matches!(&e.content,EnvelopePayload::UsageRecord(u) if u.provider_metadata.contains_key("citations") && u.provider_metadata.contains_key("search_results"))));
    room.shutdown().await.unwrap();
}

// Use the actual shipped help inventory; copied fixture recipes missed these regressions.
macro_rules! help_mode {
    ($test:ident, $context:ident) => {
        #[tokio::test]
        async fn $test() {
            let example = squad_tui::help::topic(squad_tui::help::HelpContext::$context)
                .commands
                .iter()
                .find(|(command, _)| command.starts_with('@'))
                .unwrap()
                .0;
            run_roster(example, "happy", false, true).await;
        }
    };
}
help_mode!(help_example_debate, Debate);
help_mode!(help_example_grill, Grill);
help_mode!(help_example_tournament, Tournament);
help_mode!(help_example_census, Census);
help_mode!(help_example_crosscheck, Crosscheck);
help_mode!(help_example_survey, Survey);
help_mode!(help_example_probe, Probe);
help_mode!(help_example_forge, Forge);
help_mode!(help_example_forecast, Forecast);
help_mode!(help_example_decide, Decide);
help_mode!(help_example_negotiate, Negotiate);
help_mode!(help_example_blow_it_up, BlowItUp);
help_mode!(help_example_readback, Readback);
help_mode!(help_example_debug, Debugging);
help_mode!(help_example_trace, Trace);
help_mode!(help_example_rank, Rank);
help_mode!(help_example_tune, Tune);
help_mode!(help_example_prd, BassAckwardsPrd);

#[tokio::test]
async fn stream_barrier_holds_finish_until_explicit_release() {
    let server = offline::OfflineServer::start("stream-barrier", 0, 0)
        .await
        .unwrap();
    let client = reqwest::Client::new();
    let mut response = client.post(format!("{}chat/completions", server.base_url))
        .json(&serde_json::json!({"model":"fixture/member0","messages":[{"role":"user","content":"Hello"}],"stream":true})).send().await.unwrap();
    let mut first = Vec::new();
    while !String::from_utf8_lossy(&first).contains("FIRST_TOKEN") {
        first.extend_from_slice(
            &squad_test_support::timeout(
                Duration::from_secs(3),
                "offline_fixture.rs::stream_barrier_holds_finish_until_explicit_release",
                response.chunk(),
            )
            .await
            .unwrap()
            .unwrap()
            .unwrap(),
        );
    }
    assert!(!String::from_utf8_lossy(&first).contains("[DONE]"));
    assert!(
        tokio::time::timeout(Duration::from_millis(100), response.chunk())
            .await
            .is_err()
    );
    let release = server.base_url.replace("api/v1/", "fixture/release");
    assert!(
        client
            .post(release)
            .send()
            .await
            .unwrap()
            .status()
            .is_success()
    );
    let mut rest = Vec::new();
    while let Some(chunk) = squad_test_support::timeout(
        Duration::from_secs(3),
        "offline_fixture.rs::stream_barrier_holds_finish_until_explicit_release",
        response.chunk(),
    )
    .await
    .unwrap()
    .unwrap()
    {
        rest.extend_from_slice(&chunk);
    }
    assert!(String::from_utf8_lossy(&rest).contains("[DONE]"));
}

#[tokio::test]
async fn doctor_checks_fixture_key_validity_and_rejected_keys() {
    for (scenario, success) in [("happy", true), ("auth-401", false)] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let response = reqwest::Client::new()
            .get(format!("{}key", server.base_url))
            .bearer_auth("fixture-key")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status().is_success(), success);
        if success {
            let data: serde_json::Value = response.json().await.unwrap();
            assert_eq!(data["data"]["label"], "Offline fixture");
        }
    }
}

#[tokio::test]
async fn session_navigation_uses_real_index_and_failed_destination_keeps_current_room_usable() {
    use squad_tui::session_picker::SessionNavigation;
    let root = tempfile::tempdir().unwrap();
    let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
    let first = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let second = squad_cli::sessions::select(root.path(), None, true).unwrap();
    let env = server
        .environment()
        .lines()
        .map(|line| {
            let (k, v) = line
                .strip_prefix("export ")
                .unwrap()
                .split_once('=')
                .unwrap();
            (k.to_owned(), v.trim_matches('\'').to_owned())
        })
        .collect();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(first.data_dir.clone()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    let config = SquadConfig::load_with_env(&options, &env).unwrap();
    let current = RoomHandle::open(config.clone(), "main", OpenMode::Interactive)
        .await
        .unwrap();
    let navigation = squad_cli::sessions::Navigation {
        config,
        root: root.path().into(),
    };
    assert_eq!(navigation.list().unwrap().len(), 2);
    // Another open of the locked current room fails; the original remains usable.
    assert!(navigation.open(&first.id).await.is_err());
    assert!(current.try_state().await.is_ok());
    let (_, next) = navigation.open(&second.id).await.unwrap();
    assert_eq!(navigation.list().unwrap()[0].id, second.id);
    next.shutdown().await.unwrap();
    current.shutdown().await.unwrap();
}

mode!(
    happy_negative_nancy_1,
    "@all $negative_nancy --rounds 1 All requests are accepted without authentication."
);
mode!(
    happy_negative_nancy_3,
    "@all $negative_nancy --rounds 3 All requests are accepted without authentication."
);
mode!(
    happy_negative_nancy_5,
    "@all $negative_nancy --rounds 5 All requests are accepted without authentication."
);
help_mode!(help_example_negative_nancy, NegativeNancy);

mode!(
    happy_why_it_fails_alias,
    "@all $why_it_fails --rounds 1 All requests are accepted without authentication."
);

// Exercise every mode's production transcript after every event and in
// saved history. Raw artifacts remain available through F7.
async fn assert_fixture_transcript_is_human(room: &RoomHandle, command: &str) {
    use squad_tui::{
        composed::Composed,
        fx::{FeedOrigin, FxQueue},
        session::Session,
    };
    let mut session = Session::default();
    let mut composed = Composed::default();
    let mut queue = FxQueue::new();
    let mut cursor = None;
    let mut human_context = squad_cli::output::HumanContext::default();
    loop {
        let page = room.events_after(cursor, 500).await.unwrap();
        if page.is_empty() {
            break;
        }
        cursor = page.last().map(|e| e.commit.seq);
        for event in page {
            assert_default_headless_result(&event, command, &mut human_context);
            session.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut queue,
            );
            assert_rendered_transcript(&session, &mut composed, command);
        }
    }
    assert_rendered_transcript(&session, &mut composed, command);
}

fn assert_default_headless_result(
    event: &CommittedEnvelope,
    command: &str,
    context: &mut squad_cli::output::HumanContext,
) {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    squad_cli::output::Output {
        quiet: false,
        json: false,
        stdout: &mut stdout,
        stderr: &mut stderr,
    }
    .human_event_with_context(event, None, context)
    .unwrap();
    let output = String::from_utf8(stdout).unwrap();
    let normalized = output.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        !output.contains(&event.base.id.to_string()),
        "internal event identity in {command}: {output}"
    );
    if matches!(
        &event.content,
        EnvelopePayload::CensusReport(_)
            | EnvelopePayload::CrosscheckReport(_)
            | EnvelopePayload::SurveyReport(_)
            | EnvelopePayload::ProbeReport(_)
    ) || matches!(&event.content, EnvelopePayload::ContestArtifact(artifact) if artifact.audience == Some(ArtifactAudience::Human) && artifact.artifact_kind.as_str().ends_with(".report"))
    {
        assert!(
            !normalized.is_empty(),
            "a completed human report was omitted for {command}: {}",
            serde_json::to_value(&event.content).unwrap()["kind"]
        );
    }
    match &event.content {
        EnvelopePayload::ContestArtifact(artifact) => {
            let value = artifact.body.as_ref().unwrap_or(&artifact.data);
            match artifact.artifact_kind.as_str() {
                "forecast.report" => {
                    let report: forecast::ForecastReport =
                        serde_json::from_value(value.clone()).unwrap();
                    assert!(normalized.contains("Pooled probability:"), "{output}");
                    assert!(
                        normalized.contains(
                            &report
                                .frame
                                .question
                                .as_str()
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .join(" ")
                        ),
                        "{output}"
                    );
                }
                "decide.report" => {
                    let report: decide::DecideReport =
                        serde_json::from_value(value.clone()).unwrap();
                    for option in report.options {
                        assert!(
                            normalized.contains(option.name.as_str()),
                            "missing option {}: {output}",
                            option.name
                        );
                    }
                }
                "forge.report" => {
                    let report: forge::ForgeReport = serde_json::from_value(value.clone()).unwrap();
                    let body = report.body.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert_eq!(
                        normalized.matches(&body).count(),
                        1,
                        "mirrored artifact repeated or missing in {output}"
                    );
                }
                _ => {}
            }
        }
        EnvelopePayload::GrillQuestion(questions) => {
            for text in &questions.questions {
                assert!(
                    normalized.contains(&text.split_whitespace().collect::<Vec<_>>().join(" ")),
                    "{output}"
                );
            }
        }
        EnvelopePayload::GrillAnswer(answers) => {
            for answer in &answers.answers {
                assert!(
                    normalized.contains(
                        &answer
                            .answer
                            .split_whitespace()
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    "{output}"
                );
            }
        }
        _ => {}
    }
}
fn assert_rendered_transcript(
    session: &squad_tui::session::Session,
    composed: &mut squad_tui::composed::Composed,
    command: &str,
) {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::fx::{ColorTier, Palette};
    let palette = Palette::new(ColorTier::NoColor);
    composed.prepare(session, 80, &palette);
    let area = Rect::new(0, 0, 80, 24);
    for top in (0..composed.transcript.total_rows()).step_by(24) {
        let mut buffer = Buffer::empty(area);
        squad_tui::widgets::transcript::render(
            &composed.transcript,
            top,
            area,
            &mut buffer,
            &palette,
        );
        for y in 0..24 {
            let line = (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>();
            assert_human_line(command, &line);
        }
    }
    if let Some(notice) = &session.last_error {
        assert_human_line(command, notice);
    }
}
fn assert_human_line(command: &str, line: &str) {
    assert!(
        !line.contains("{\"") && !line.contains("\":"),
        "serialized object in {command}: {line}"
    );
    let uuid = line.as_bytes().windows(36).any(|value| {
        value.iter().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                *b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    });
    assert!(!uuid, "internal identifier in {command}: {line}");
    for word in line.split(|c: char| !c.is_ascii_alphanumeric()) {
        let camel = word.as_bytes().windows(3).any(|b| {
            b[0].is_ascii_lowercase() && b[1].is_ascii_uppercase() && b[2].is_ascii_lowercase()
        });
        assert!(
            !camel || ["OpenRouter", "PgUp", "PgDn", "Chao1"].contains(&word),
            "internal camelCase key in {command}: {line}"
        );
    }
}

#[tokio::test]
async fn setup_quota_fixtures_preserve_plain_daily_and_mixed_availability_evidence() {
    let super_free = "nvidia/nemotron-3.5-super-vl:free";
    let other_free = "nvidia/nemotron-3-ultra-550b-a55b:free";
    for scenario in [
        "wizard-free-rate-limit",
        "wizard-free-account-quota",
        "wizard-free-mixed-quota",
    ] {
        let server = offline::OfflineServer::start(scenario, 0, 0).await.unwrap();
        let http = reqwest::Client::new();
        let key: serde_json::Value = http
            .get(format!("{}key", server.base_url))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(
            key["data"]["is_free_tier"],
            scenario != "wizard-free-account-quota"
        );
        let catalog: serde_json::Value = http
            .get(format!("{}models", server.base_url))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        for model in [super_free, other_free] {
            let row = catalog["data"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == model)
                .unwrap();
            assert!(
                pricing_is_free(&row["pricing"]),
                "fixture free-role pricing must be real"
            );
            let response = http
                .post(format!("{}chat/completions", server.base_url))
                .json(
                    &serde_json::json!({"model":model,"stream":false,"max_tokens":16,
                    "messages":[{"role":"user","content":"Answer with one word: ping"}]}),
                )
                .send()
                .await
                .unwrap();
            let should_answer = scenario == "wizard-free-mixed-quota" && model == super_free;
            assert_eq!(
                response.status().as_u16(),
                if should_answer { 200 } else { 429 }
            );
            let reset = response
                .headers()
                .get("x-ratelimit-reset")
                .map(|value| value.to_str().unwrap().parse::<i64>().unwrap());
            let value: serde_json::Value = response.json().await.unwrap();
            if should_answer {
                assert!(value["choices"][0]["message"]["content"].is_string());
            } else if scenario == "wizard-free-rate-limit" {
                assert!(reset.is_none());
                assert!(
                    !value["error"]["message"]
                        .as_str()
                        .unwrap()
                        .contains("free-models-per-day")
                );
            } else {
                assert!(reset.is_some_and(|reset| reset > chrono::Utc::now().timestamp_millis()));
                assert!(
                    value["error"]["message"]
                        .as_str()
                        .unwrap()
                        .contains("free-models-per-day")
                );
            }
        }
    }
}

#[tokio::test]
async fn delete_only_open_session_lands_in_new_room_and_archives_ledger() {
    use squad_tui::session_picker::{SessionDestination, SessionNavigation, navigate};
    for (others, files, partial) in [
        (false, false, false),
        (false, true, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
        (false, true, true),
    ] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let first = squad_cli::sessions::select(root.path(), None, true).unwrap();
        if others {
            squad_cli::sessions::select(root.path(), None, true).unwrap();
        }
        let env = server
            .environment()
            .lines()
            .map(|line| {
                let (k, v) = line
                    .strip_prefix("export ")
                    .unwrap()
                    .split_once('=')
                    .unwrap();
                (k.to_owned(), v.trim_matches('\'').to_owned())
            })
            .collect();
        let options = config::LoadOptions {
            env_file: None,
            data_dir: Some(first.data_dir.clone()),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().into(),
        };
        let config = SquadConfig::load_with_env(&options, &env).unwrap();
        let current = RoomHandle::open(config.clone(), "main", OpenMode::Interactive)
            .await
            .unwrap();
        let db = squad_store::open(first.data_dir.join("squad.db")).unwrap();
        let day = current.state().await.daily_spend.day.clone();
        let limit = squad_store::accounting::reported_micros(config.budget.daily_max_usd).unwrap();
        assert!(limit > 0);
        db.execute("INSERT OR REPLACE INTO spend_daily(day,spent_micros,reserved_micros,unknown_calls) VALUES (?,?,0,0)",rusqlite::params![day,limit]).unwrap();
        drop(db);
        std::fs::write(first.data_dir.join("saved.md"), "keep only when requested").unwrap();
        let nav = squad_cli::sessions::Navigation {
            config: config.clone(),
            root: root.path().into(),
        };
        assert!(matches!(
            nav.delete_outcome(&first.id, true),
            squad_tui::session_picker::DeletionOutcome::Kept(_)
        ));
        let refused = std::process::Command::new(env!("CARGO_BIN_EXE_squad"))
            .env_clear()
            .env("HOME", root.path())
            .env("PATH", "/usr/bin:/bin")
            .args(["--env-file", "/dev/null", "--data-dir"])
            .arg(root.path())
            .args(["sessions", "delete", &first.id, "--yes", "--with-files"])
            .output()
            .unwrap();
        assert!(!refused.status.success());
        assert!(String::from_utf8_lossy(&refused.stderr).contains("Nothing deleted"));
        assert!(first.data_dir.join("saved.md").exists());
        assert!(current.try_state().await.is_ok());
        let requests_before = server.all_http_requests();
        let mut invalid = config.clone();
        invalid.judge.model = "fixture/missing-destination-model".into();
        assert!(
            navigate(
                &nav,
                &SessionDestination::New,
                invalid,
                &current,
                Some((&first.id, files))
            )
            .await
            .is_err()
        );
        assert!(current.try_state().await.is_ok());
        assert_eq!(nav.list().unwrap().len(), if others { 2 } else { 1 });
        let reader = partial.then(|| {
            let reader = squad_store::open(first.data_dir.join("squad.db")).unwrap();
            reader
                .execute_batch("BEGIN; SELECT * FROM events;")
                .unwrap();
            reader
        });
        let (id, next_config, room, notice, deleted) = navigate(
            &nav,
            &SessionDestination::New,
            config.clone(),
            &current,
            Some((&first.id, files)),
        )
        .await
        .unwrap();
        assert_eq!(
            server.all_http_requests(),
            requests_before,
            "new destination must not contact the provider"
        );
        assert!(deleted);
        assert_eq!(first.data_dir.join("saved.md").exists(), !files || partial);
        assert_ne!(id, first.id);
        assert_eq!(next_config.agents, config.agents);
        assert_eq!(next_config.budget, config.budget);
        let notice = notice.unwrap();
        for (w, h) in [(80, 24), (120, 36)] {
            let mut app = squad_tui::app::App::new(
                squad_tui::fx::TerminalCaps::resolve(|_| None, false, (w, h).into()).unwrap(),
            );
            app.session_navigation = Some(std::sync::Arc::new(squad_cli::sessions::Navigation {
                config: next_config.clone(),
                root: root.path().into(),
            }));
            app.show_session_outcome(notice.clone());
            let area = ratatui::layout::Rect::new(0, 0, w, h);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            squad_tui::session_picker::render(
                app.session_picker.as_ref().unwrap(),
                area,
                &mut buffer,
            );
            let screen: String = buffer.content.iter().map(|c| c.symbol()).collect();
            assert!(
                screen.contains("Return to room (recommended)")
                    && screen.contains("Manage sessions / recovery")
                    && screen.contains("Esc: return")
            );
            app.handle(
                crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                    crossterm::event::KeyCode::Esc,
                    crossterm::event::KeyModifiers::NONE,
                )),
                std::time::Duration::ZERO,
            );
            assert!(app.session_picker.is_none() && !app.quit);
        }
        assert!(notice.contains(if partial {
            "Conversation deleted"
        } else {
            "spending ledger kept"
        }));
        let rows = nav.list().unwrap();
        assert_eq!(
            rows.len(),
            (if others { 2 } else { 1 }) + usize::from(partial)
        );
        assert!(rows.iter().any(|row| row.id == id));
        assert_eq!(rows.iter().any(|row| row.id == first.id), partial);
        if partial {
            let pending = rows.iter().find(|row| row.id == first.id).unwrap();
            assert!(pending.unavailable && pending.label.contains("cleanup pending"));
        }
        let ledger_path = if partial {
            first.data_dir.join("squad.db")
        } else {
            root.path()
                .join("deleted-sessions")
                .join(&first.id)
                .join("ledger.db")
        };
        let ledger = squad_store::open(ledger_path).unwrap();
        assert_eq!(
            squad_store::accounting::daily(&ledger, &day)
                .unwrap()
                .spent_micros,
            limit
        );
        let state = room.state().await;
        assert_eq!(state.daily_spend.spent_usd, limit as f64 / 1_000_000.0);
        let replacement = squad_store::open(next_config.data_dir.join("squad.db")).unwrap();
        let refusal =
            squad_store::accounting::reserve(&replacement, "after-delete", None, &day, 1, limit)
                .unwrap_err();
        assert_eq!(refusal.domain_code(), Some(ErrorCode::DAILY_MAX_REACHED));
        assert_eq!(
            replacement
                .query_row(
                    "SELECT count(*) FROM reservations WHERE reservation_id='after-delete'",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            0
        );
        assert!(
            state
                .events
                .iter()
                .all(|e| !matches!(e.content, EnvelopePayload::UserMessage(_)))
        );
        room.shutdown().await.unwrap();
        drop(reader);
    }
}

#[tokio::test]
async fn current_room_recovery_releases_its_lease_only_after_new_destination_opens() {
    use squad_tui::session_picker::{SessionNavigation, navigate_recovery};
    for finish in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let server = offline::OfflineServer::start("happy", 0, 0).await.unwrap();
        let first = squad_cli::sessions::select(root.path(), None, true).unwrap();
        let env = server
            .environment()
            .lines()
            .map(|line| {
                let (k, v) = line
                    .strip_prefix("export ")
                    .unwrap()
                    .split_once('=')
                    .unwrap();
                (k.to_owned(), v.trim_matches('\'').to_owned())
            })
            .collect();
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: Some(first.data_dir.clone()),
                working_dir: root.path().into(),
                config_dir: None,
                default_data_dir: root.path().into(),
            },
            &env,
        )
        .unwrap();
        let current = RoomHandle::open(config.clone(), "main", OpenMode::Interactive)
            .await
            .unwrap();
        let db = squad_store::open(first.data_dir.join("squad.db")).unwrap();
        db.execute_batch("CREATE TABLE recovery_witness(value TEXT); INSERT INTO recovery_witness VALUES ('original');").unwrap();
        drop(db);
        std::fs::write(first.data_dir.join("result.md"), "saved").unwrap();
        std::fs::write(
            first.data_dir.join(".deleted"),
            squad_store::session_lifecycle::PENDING_DELETE_RECEIPT,
        )
        .unwrap();
        let nav = squad_cli::sessions::Navigation {
            config: config.clone(),
            root: root.path().into(),
        };
        let mut app = squad_tui::app::App::new(
            squad_tui::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
        );
        app.session_id = Some(first.id.clone());
        app.session_navigation = Some(std::sync::Arc::new(squad_cli::sessions::Navigation {
            config: config.clone(),
            root: root.path().into(),
        }));
        app.open_sessions();
        let key = |app: &mut squad_tui::app::App, code| {
            app.handle(
                crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
                    code,
                    crossterm::event::KeyModifiers::NONE,
                )),
                Duration::ZERO,
            )
        };
        key(&mut app, crossterm::event::KeyCode::Down);
        key(&mut app, crossterm::event::KeyCode::Enter);
        if finish {
            key(&mut app, crossterm::event::KeyCode::Down);
        }
        key(&mut app, crossterm::event::KeyCode::Enter);
        assert!(matches!(
            app.switch_session,
            Some(squad_tui::session_picker::SessionDestination::New)
        ));
        assert!(first.data_dir.join(".deleted").exists());
        assert!(current.try_state().await.is_ok());
        let requests = server.all_http_requests();
        let (id, _, next, notice, retired) =
            navigate_recovery(&nav, config, &current, &first.id, finish)
                .await
                .unwrap();
        assert_ne!(id, first.id);
        assert_eq!(retired, finish);
        assert!(notice.is_some());
        assert_eq!(server.all_http_requests(), requests);
        assert!(!nav.needs_recovery(&first.id));
        if finish {
            assert!(!first.data_dir.exists());
        } else {
            let db = squad_store::open(first.data_dir.join("squad.db")).unwrap();
            assert_eq!(
                db.query_row("SELECT count(*) FROM recovery_witness", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                1
            );
            assert!(first.data_dir.join("result.md").exists());
        }
        next.shutdown().await.unwrap();
    }
}
