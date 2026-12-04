#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

#[path = "support/tournament_fixture.rs"]
mod tournament_fixture;
use tournament_fixture::*;

// Only Nemo's production context was supplied with the incident. Other contexts
// here are deliberately roomy synthetic values, not claims about live catalog data.
async fn incident_fixture(nemo_context: u32) -> Fixture {
    let mut f = Fixture::new().await;
    let models = [
        "google/gemini-2.5-flash-lite",
        "qwen/qwen3.7-flash",
        "reflection/beam-1.0-501b-a23b",
        "upstage/solar-mini-4-5",
        "mistralai/mistral-nemo",
    ];
    f.config.agents.truncate(5);
    for (agent, model) in f.config.agents.iter_mut().zip(models) {
        agent.model = model.into();
    }
    f.config.budget.daily_max_usd = 5.;
    Mock::given(method("GET")).and(path("/api/v1/models")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data": f.config.agents.iter().map(|a| serde_json::json!({"id": a.model, "context_length": if a.model == models[4] { nemo_context } else { 1_000_000 }, "top_provider":{"max_completion_tokens":65536}, "supported_parameters": if a.model == models[4] { vec!["max_tokens"] } else { vec!["reasoning"] }, "pricing":{"prompt":"0.0000001","completion":"0.0000004"}})).chain(std::iter::once(serde_json::json!({"id": "fixture/judge", "context_length": 1_000_000, "top_provider":{"max_completion_tokens":65536}, "supported_parameters":["reasoning"], "pricing":{"prompt":"0.0000001","completion":"0.0000004"}}))).collect::<Vec<_>>() }))).with_priority(1).mount(&f.fake.server).await;
    f
}

#[tokio::test]
async fn five_paid_models_get_computed_choices_and_each_run_choice_reprices_and_starts() {
    let question = "x".repeat(744);
    for choose_shorter in [false, true] {
        let f = incident_fixture(131_072).await;
        let room = f.open(OpenMode::Interactive).await;
        let raw = format!("@all @peers $tournament {question}");
        let RequestResult::Rejected { error, .. } = room.submit(request(&f.config, &raw)).await
        else {
            panic!("worst-case bytes must not be mistaken for quarter-sized token counts");
        };
        assert_eq!(error.code, ErrorCode::CONTEXT_TOO_LARGE);
        assert!(error.text.as_str().contains("mistralai/mistral-nemo"));
        assert!(error.text.as_str().contains("131072"));
        let wire = serde_json::to_value(&error).unwrap();
        let recovery = error.recovery.unwrap();
        let failures = recovery.details["contextFailures"].as_array().unwrap();
        assert!(!failures.is_empty());
        for failure in failures {
            assert_eq!(failure["member"], "member4");
            let total = [
                "templateBytes",
                "messageFrameBytes",
                "schemaBytes",
                "wireSchemaBytes",
                "dataBytes",
                "repairBytes",
                "visibleOutputTokens",
                "reasoningTokens",
                "safetyTokens",
            ]
            .iter()
            .map(|key| failure[key].as_u64().unwrap())
            .sum::<u64>();
            assert_eq!(total, failure["requiredUpperBound"].as_u64().unwrap());
        }
        assert!(wire["recovery"]["options"].is_array());
        assert_eq!(f.count("tournament.setup"), 0);
        assert!(f.fake.captured_bodies().await.is_empty());
        let option = recovery
            .options
            .iter()
            .find(|o| {
                o.action == RecoveryAction::Submit
                    && o.label.starts_with(if choose_shorter {
                        "Shorter"
                    } else {
                        "Run with"
                    })
            })
            .unwrap();
        let mut retry = request(&f.config, option.draft.as_deref().unwrap());
        if let Request::UserMessage { input, .. } = &mut retry {
            input.tournament_entry_tokens = option.entry_tokens;
        }
        let result = room.submit(retry).await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } = result
        else {
            panic!("recovery must show a fresh confirmation: {result:?}");
        };
        assert_eq!(plan.participants.len(), if choose_shorter { 5 } else { 4 });
        assert!(plan.estimate.reserved_usd <= 5.);
        let tokens = plan.settings["entryVisibleTokens"].as_u64().unwrap();
        assert_eq!(tokens, u64::from(option.entry_tokens.unwrap()));
        assert!(matches!(
            room.submit(Request::ContestConfirm {
                request_id: EventId::new(),
                contest_id: plan.contest_id,
                plan_id: plan.plan_id
            })
            .await,
            RequestResult::Accepted { .. }
        ));
        f.wait(|| f.terminal("COMPLETE")).await;
        f.assert_ledger();
        let db = f.db();
        let max_entry: i64 = db.query_row("SELECT MAX(max_output_tokens) FROM work WHERE kind='reply' AND contest_id IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(max_entry as u64, tokens);
        room.shutdown().await.unwrap();
    }
}

#[tokio::test]
async fn tiny_context_offers_no_impossible_run_and_room_stays_unstarted() {
    let f = incident_fixture(512).await;
    let room = f.open(OpenMode::Interactive).await;
    let RequestResult::Rejected { error, .. } = room
        .submit(request(
            &f.config,
            "@all @peers $tournament Design a bridge",
        ))
        .await
    else {
        panic!()
    };
    let recovery = error.recovery.unwrap();
    assert!(
        !recovery
            .options
            .iter()
            .any(|o| o.label.starts_with("Shorter"))
    );
    assert!(
        recovery
            .options
            .iter()
            .any(|o| o.action == RecoveryAction::Cancel)
    );
    assert_eq!(f.count("tournament.setup"), 0);
    assert!(f.fake.captured_bodies().await.is_empty());
    room.shutdown().await.unwrap();
}

#[test]
fn maximum_serialized_ballot_fixture_is_below_its_bound_without_round_multiplication() {
    use squad_core::{
        prompts::PromptPack,
        router::{bounds, tournaments},
    };
    let pack = PromptPack::from_override_dir(None).unwrap();
    let entrants = (0..5)
        .map(|i| nick(&format!("member{i}")))
        .collect::<Vec<_>>();
    let prompt = "x".repeat(744);
    let steps =
        tournaments::planned_steps(&pack, &entrants, &prompt, 0, TournamentJury::Peers).unwrap();
    // A max-length accepted string, with exactly the same JSON byte allowance
    // used at router acceptance. Quote/control-character expansion is included.
    let answer = "x".repeat(8192 * 4 - 2);
    assert_eq!(bounds::json_text(&answer), 8192 * 4);
    for count in [4, 5] {
        let material = TournamentCaseMaterial {
            prompt: prompt.clone(),
            round: 1,
            entries: (0..count)
                .map(|i| TournamentBlindEntry {
                    label: ((b'A' + i as u8) as char).to_string(),
                    answer: Some(answer.clone()),
                })
                .collect(),
        };
        let mut rendered = pack
            .render_composition(
                "judge.tournament",
                &pack.tournament_judge_inputs(&material).unwrap(),
                false,
            )
            .unwrap();
        if count == 4 {
            rendered.user.push('\n');
            rendered
                .user
                .push_str(pack.template("tournament.voter").unwrap());
        }
        let messages = [
            squad_agents::openrouter::ChatMessage {
                role: "system".into(),
                name: None,
                content: rendered.system,
            },
            squad_agents::openrouter::ChatMessage {
                role: "user".into(),
                name: Some("squad".into()),
                content: rendered.user,
            },
        ];
        let actual = squad_agents::context::estimate(&messages);
        let step = steps
            .iter()
            .find(|s| s.kind == WorkKind::JudgeTournament && (s.target == "judge") == (count == 5))
            .unwrap();
        let bound = step.template + step.schema + step.data + 160;
        assert!(actual <= bound, "maximum request {actual} > {bound}");
        assert!(
            bound - actual < 4000,
            "unnecessary slack: maximum {actual}, bound {bound}"
        );
        println!(
            "{count} plans: actual {actual}; bound {bound}; template {}; schema {}; data {}; frame 160",
            step.template, step.schema, step.data
        );
    }
}

#[derive(Clone)]
struct MaximumAnswers;
impl Respond for MaximumAnswers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge")
        {
            let user = body["messages"][1]["content"].as_str().unwrap();
            let data = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:\n")
                .nth(1)
                .unwrap()
                .trim_start();
            let mut de = serde_json::Deserializer::from_str(data);
            let data: serde_json::Value = serde::Deserialize::deserialize(&mut de).unwrap();
            let ranking = serde_json::json!({"ranking":data["entries"].as_array().unwrap().iter().map(|e| serde_json::json!({"label":e["label"],"score":8,"critique":"x".repeat(1022)})).collect::<Vec<_>>()});
            raw_sse(stream_body_chunked(&ranking.to_string(), "stop", 4096))
        } else {
            raw_sse(stream_body_chunked(&"x".repeat(8192 * 4 - 2), "stop", 4096))
        }
    }
}
#[tokio::test]
async fn largest_accepted_entries_cover_actual_later_round_requests_and_money_shares() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(MaximumAnswers)
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let command = format!(
        "@member0 @member1 @member2 @member3 @member4 @peers $tournament {}",
        "x".repeat(744)
    );
    assert!(matches!(
        room.submit(request(&f.config, &command)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    let raw: String = f
        .db()
        .query_row(
            "SELECT plan_json FROM contests WHERE kind='tournament'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let plan: TournamentPreflight = serde_json::from_str(&raw).unwrap();
    let mut latest_round = 0;
    for body in f.fake.captured_bodies().await {
        let messages = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| squad_agents::openrouter::ChatMessage {
                role: m["role"].as_str().unwrap().into(),
                name: m["name"].as_str().map(str::to_owned),
                content: m["content"].as_str().unwrap().into(),
            })
            .collect::<Vec<_>>();
        let judge = messages[0].content.contains("summoned judge");
        let kind = if judge { "judge.tournament" } else { "reply" };
        let input = squad_agents::context::estimate(&messages);
        assert!(
            input
                <= plan.base.settings["stepInputBounds"][kind]
                    .as_u64()
                    .unwrap()
        );
        if !judge {
            let task = &messages.last().unwrap().content;
            for round in 1..=4 {
                if task.contains(&format!("Tournament entry task: round {round}.")) {
                    latest_round = latest_round.max(round);
                }
            }
        }
    }
    assert_eq!(latest_round, 4);
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn incident_roster_with_roomy_contexts_admits_without_a_recovery_decision() {
    let f = incident_fixture(1_000_000).await;
    let room = f.open(OpenMode::Interactive).await;
    let raw = format!("@all @peers $tournament {}", "x".repeat(744));
    let result = room.submit(request(&f.config, &raw)).await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.terminal("COMPLETE")).await;
    f.assert_ledger();
    assert_eq!(f.count("tournament.setup"), 1);
    room.shutdown().await.unwrap();
}

#[derive(Clone)]
struct MaximumReplayAnswers {
    db_path: std::path::PathBuf,
}
impl Respond for MaximumReplayAnswers {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        if body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge")
        {
            let user = body["messages"][1]["content"].as_str().unwrap();
            let data = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:\n")
                .nth(1)
                .unwrap()
                .trim_start();
            let mut de = serde_json::Deserializer::from_str(data);
            let data: serde_json::Value = serde::Deserialize::deserialize(&mut de).unwrap();
            // Fail every eligible judge until the actual round replay begins.
            // A fixed three-call counter permits a paid replacement to succeed
            // in replay zero and no longer exercises the maximum replay bound.
            let db = rusqlite::Connection::open_with_flags(
                &self.db_path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            let replay: u32 = db
                .query_row(
                    "SELECT MAX(replay) FROM tournament_rounds WHERE round=?",
                    [data["round"].as_i64().unwrap()],
                    |row| row.get(0),
                )
                .unwrap();
            if replay == 0 {
                return raw_sse(stream_body_chunked(r#"{"ranking":[]}"#, "stop", 4096));
            }
        }
        MaximumAnswers.respond(request)
    }
}

#[tokio::test]
async fn every_round_replay_with_maximum_entries_stays_within_bounds_and_shares() {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(MaximumReplayAnswers {
            db_path: f.config.data_dir.join("squad.db"),
        })
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let mut feed = room.subscribe();
    let raw = format!(
        "@member0 @member1 @member2 @member3 @member4 $tournament {}",
        "x".repeat(744)
    );
    assert!(matches!(
        room.submit(request(&f.config, &raw)).await,
        RequestResult::Accepted { .. }
    ));
    // This deliberately exhausts every judge before each of four replays.
    // Synchronize on committed feed progress and the terminal barrier rather
    // than treating the whole maximum-size workflow as a 15-second operation.
    // Preserve ledger checks and the existing 15-second guard between progress
    // events, rather than applying it to all rounds and replays together.
    let ledger = f.db();
    // This fixture measures context across four forced replays. Give that
    // scenario a second block up front so it can exercise all four replays.
    // The default limit and renewal flow have their own tests.
    ledger.busy_timeout(Duration::from_secs(5)).unwrap();
    let mut fixture_budget_set = false;
    while !f.terminal("COMPLETE") {
        assert!(!f.terminal("FAILED"), "maximum replay tournament failed");
        assert!(
            !f.terminal("STOPPED"),
            "maximum replay tournament stopped before completion; check the chain request and elapsed limits"
        );
        if !fixture_budget_set {
            fixture_budget_set = ledger
                .execute(
                    "UPDATE contest_private_maps SET map_json=json_set(map_json,'$.maximum',?1) WHERE scope_key GLOB 'chain.limits:*'",
                    [2 * squad_core::router::chain_limits::REQUEST_LIMIT as i64],
                )
                .unwrap()
                == 1;
        }
        Fixture::assert_ledger_on(&ledger);
        match squad_test_support::timeout(
            Duration::from_secs(15),
            "maximum replay committed feed progress",
            feed.recv(),
        )
        .await
        .expect("maximum replay stopped making progress")
        {
            Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
            Err(error) => panic!("tournament feed closed before completion: {error}"),
        }
    }
    let raw: String = f
        .db()
        .query_row(
            "SELECT plan_json FROM contests WHERE kind='tournament'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let plan: TournamentPreflight = serde_json::from_str(&raw).unwrap();
    assert_eq!(f.count("tournament.entry"), 28);
    assert_eq!(f.db().query_row("SELECT COUNT(*) FROM tournament_rounds WHERE replay=1 AND ranking_event_seq IS NOT NULL", [], |r| r.get::<_,i64>(0)).unwrap(), 4);
    for body in f.fake.captured_bodies().await {
        let messages = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| squad_agents::openrouter::ChatMessage {
                role: m["role"].as_str().unwrap().into(),
                name: m["name"].as_str().map(str::to_owned),
                content: m["content"].as_str().unwrap().into(),
            })
            .collect::<Vec<_>>();
        let kind = if messages[0].content.contains("summoned judge") {
            "judge.tournament"
        } else {
            "reply"
        };
        let input = squad_agents::context::estimate(&messages);
        // Frozen stepInputBounds records first attempts; repairs separately add
        // the capped rejected output plus diagnostics to the priced share.
        if kind == "reply" {
            assert!(
                input
                    <= plan.base.settings["stepInputBounds"][kind]
                        .as_u64()
                        .unwrap(),
                "{input} exceeds reply bound"
            );
        }
        let worst_micros = (input as f64 * 0.000001
            + body["max_tokens"].as_u64().unwrap() as f64 * 0.000002)
            * 1e6;
        assert!(worst_micros <= plan.base.settings["attemptShares"][kind].as_i64().unwrap() as f64);
    }
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn completed_tournament_history_does_not_inflate_a_new_contest_bound() {
    let f = incident_fixture(1_000_000).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(MaximumAnswers)
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let raw = format!("@all @peers $tournament {}", "x".repeat(744));
    assert!(matches!(
        room.submit(request(&f.config, &raw)).await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    f.db()
        .execute(
            "UPDATE catalog SET context_length=131072 WHERE slug='mistralai/mistral-nemo'",
            [],
        )
        .unwrap();
    let RequestResult::Rejected { error, .. } = room.submit(request(&f.config, &raw)).await else {
        panic!()
    };
    let recovery = error.recovery.unwrap();
    let failures = recovery.details["contextFailures"].as_array().unwrap();
    assert!(failures.iter().all(|f| f["step"] == "judge.tournament"));
    let wire_schema = squad_agents::context::schema_wire_bound(
        validation::schema::<TournamentJudgeResponse>()
            .to_string()
            .len() as u64,
    );
    assert_eq!(
        failures
            .iter()
            .filter_map(|f| f["requiredUpperBound"].as_u64())
            .max(),
        Some(167664 + wire_schema)
    );
    // The original 5,888-token quote needed 130,800 units in Nemo's
    // 131,072-unit context. Each 256-token reduction saves four peers' four
    // serialized bytes per token (4,096 units); fund the extra wire copy too.
    let shorter = 5888 - wire_schema.saturating_sub(272).div_ceil(4096) * 256;
    assert_eq!(recovery.details["shorterEntryTokens"], shorter);
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[derive(Clone, Default)]
struct PriorReply {
    started: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Respond for PriorReply {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        let judge = body["messages"][0]["content"]
            .as_str()
            .unwrap()
            .contains("summoned judge");
        let tournament = body["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap()
            .contains("Tournament entry task:");
        if !judge && !tournament {
            self.started
                .store(true, std::sync::atomic::Ordering::SeqCst);
            raw_sse(stream_body_chunked(
                &format!("LATE_ORDINARY_ANSWER {}", "x".repeat(3000)),
                "stop",
                4096,
            ))
            .set_delay(Duration::from_secs(2))
        } else {
            Answers.respond(request)
        }
    }
}

#[tokio::test]
async fn busy_entrant_completes_its_reply_without_enlarging_frozen_contest_history() {
    let f = Fixture::new().await;
    let prior = PriorReply::default();
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(prior.clone())
        .with_priority(2)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(&f.config, "@member0 Answer this earlier task"))
            .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| prior.started.load(std::sync::atomic::Ordering::SeqCst))
        .await;
    assert_eq!(f.count("message.final"), 0);
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@member0 @member1 @member2 $tournament Design a bridge from the known brief"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    assert_eq!(f.count("message.final"), 1);
    assert!(
        f.db()
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM history WHERE content LIKE 'LATE_ORDINARY_ANSWER%')",
                [],
                |r| r.get::<_, bool>(0)
            )
            .unwrap()
    );
    for body in f.fake.captured_bodies().await {
        let messages = body["messages"].as_array().unwrap();
        if messages.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .contains("Tournament entry task:")
        {
            assert!(messages.iter().all(|m| {
                !m["content"]
                    .as_str()
                    .unwrap()
                    .contains("LATE_ORDINARY_ANSWER")
            }));
        }
    }
    f.assert_ledger();
    room.shutdown().await.unwrap();
}

#[test]
fn overridden_repair_template_is_included_in_the_maximum_request_share() {
    use squad_core::{
        prompts::PromptPack,
        router::{bounds, tournaments},
    };
    let defaults = PromptPack::from_override_dir(None).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let repair = format!(
        "{}{}",
        defaults.template("tournament.repair").unwrap(),
        "\nExtra repair instruction.".repeat(500)
    );
    std::fs::write(directory.path().join("tournament.repair.md"), repair).unwrap();
    let pack = PromptPack::from_override_dir(Some(directory.path())).unwrap();
    let entrants = (0..5)
        .map(|i| nick(&format!("member{i}")))
        .collect::<Vec<_>>();
    let prompt = "x".repeat(744);
    let planned =
        tournaments::planned_steps(&pack, &entrants, &prompt, 0, TournamentJury::Judge).unwrap();
    let step = planned
        .iter()
        .find(|s| s.kind == WorkKind::JudgeTournament)
        .unwrap();
    let material = TournamentCaseMaterial {
        prompt,
        round: 1,
        entries: (0..5)
            .map(|i| TournamentBlindEntry {
                label: ((b'A' + i as u8) as char).to_string(),
                answer: Some("x".repeat(8192 * 4 - 2)),
            })
            .collect(),
    };
    let mut inputs = pack.tournament_judge_inputs(&material).unwrap();
    inputs.insert(
        "invalid_output_json".into(),
        serde_json::json!("x".repeat(4096 * 4 - 2)),
    );
    inputs.insert(
        "validation_errors_json".into(),
        serde_json::json!(["e".repeat(1020)]),
    );
    let rendered = pack
        .render_composition("judge.tournament", &inputs, true)
        .unwrap();
    let messages = [
        squad_agents::openrouter::ChatMessage {
            role: "system".into(),
            name: None,
            content: rendered.system,
        },
        squad_agents::openrouter::ChatMessage {
            role: "user".into(),
            name: Some("squad".into()),
            content: rendered.user,
        },
    ];
    let actual = squad_agents::context::estimate(&messages);
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE catalog(slug TEXT,context_length INTEGER,pricing_json TEXT,supported_params_json TEXT,max_output INTEGER); INSERT INTO catalog VALUES('fixture/repair',1000000,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[\"reasoning\"]',NULL);").unwrap();
    let bindings = BTreeMap::from([(
        "judge".into(),
        ExecutorBinding {
            model: "fixture/repair".parse().unwrap(),
            effort: ReasoningEffort::Medium,
        },
    )]);
    let priced = bounds::price(&db, &bindings, std::slice::from_ref(step)).unwrap();
    let cost_micros = actual
        + 2 * u64::from(constants::FINAL_JUDGE_VISIBLE_TOKENS + constants::REASONING_HIGH_TOKENS);
    assert!(cost_micros <= priced.shares["judge.tournament"] as u64);
    db.execute("UPDATE catalog SET context_length=200000", [])
        .unwrap();
    let failure = bounds::price(&db, &bindings, std::slice::from_ref(step)).unwrap_err();
    assert_eq!(failure.domain_code(), Some(ErrorCode::CONTEXT_TOO_LARGE));
}
