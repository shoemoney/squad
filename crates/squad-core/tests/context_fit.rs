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
