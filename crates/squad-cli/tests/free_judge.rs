//! Load the shipped free configuration, then exercise every participant pair.
use serde_json::{Value, json};
use squad_protocol::*;
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, MockServer, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
struct FreeAnswers;
impl Respond for FreeAnswers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let v: Value = serde_json::from_slice(&r.body).unwrap();
        if v["stream"] != true {
            return ResponseTemplate::new(200).set_body_json(json!({"id":"fixture-free","model":v["model"],"choices":[{"message":{"content":"PONG"},"finish_reason":"stop"}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0.0}}));
        }
        let prompt = v["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str()
            .unwrap();
        let marker = if prompt.contains("Target-round material, supplied as evidence:") {
            Some("Target-round material, supplied as evidence:")
        } else if prompt.contains("Case record, supplied as evidence:") {
            Some("Case record, supplied as evidence:")
        } else {
            None
        };
        let text = if let Some(marker) = marker {
            let data: Value =
                serde_json::from_str(prompt.split_once(marker).unwrap().1.trim()).unwrap();
            let nicks = data["solutions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["nick"].as_str().unwrap())
                .collect::<Vec<_>>();
            if marker.starts_with("Target") {
                json!({"scores":nicks.iter().map(|n|(n.to_string(),json!({"score":7,"reason":"Supported"}))).collect::<serde_json::Map<_,_>>()}).to_string()
            } else {
                let scores=nicks.iter().map(|n|json!({"nick":n,"criteria":(["fit","feasibility","originality","survivedAttacks"].map(|id|json!({"criterionId":id,"score":5,"reasoning":"Supported"})))})).collect::<Vec<_>>();
                json!({"winner":nicks[0],"scores":scores,"reasoning":"Tie breaker","whatToStealFromLoser":[],"tallyOverrideReason":null}).to_string()
            }
        } else {
            "Fixture proposal".into()
        };
        let body = format!(
            "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
            json!({"id":"fixture-free","model":v["model"],"choices":[{"index":0,"delta":{"content":text},"finish_reason":null}]}),
            json!({"choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2,"cost":0.0}})
        );
        ResponseTemplate::new(200)
            .insert_header("content-type", "text/event-stream")
            .set_body_string(body)
    }
}
#[tokio::test]
async fn shipped_free_config_reaches_a_verdict_for_every_member_pair() {
    let root = tempfile::tempdir().unwrap();
    let server = MockServer::start().await;
    let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.example.free");
    let options = config::LoadOptions {
        env_file: Some(shipped),
        data_dir: Some(root.path().into()),
        working_dir: root.path().into(),
        config_dir: None,
        default_data_dir: root.path().into(),
    };
    let cfg = config::SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "synthetic-free".into()),
            (
                "OPENROUTER_BASE_URL".into(),
                format!("{}/api/v1/", server.uri()),
            ),
            ("SQUAD_ROUNDS".into(), "1".into()),
        ]),
    )
    .unwrap();
    assert_eq!(cfg.agents.len(), 3);
    exercise(cfg, server).await;
}

async fn exercise(mut cfg: config::SquadConfig, server: MockServer) {
    cfg.openrouter_base_url = format!("{}/api/v1/", server.uri());
    assert_eq!(cfg.budget.daily_max_usd, 0.0);
    let data=cfg.agents.iter().map(|a| a.model.clone()).chain((cfg.judge.model != "fixture/missing").then(||cfg.judge.model.clone())).collect::<std::collections::BTreeSet<_>>().into_iter().map(|model|json!({"id":model,"name":"Free fixture","context_length":100000,"top_provider":{"max_completion_tokens":4096},"supported_parameters":["response_format","structured_outputs"],"pricing":{"prompt":"0","completion":"0","request":"0"}})).collect::<Vec<_>>();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":data})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(FreeAnswers)
        .mount(&server)
        .await;
    let mode = if cfg.judge.model == "fixture/missing" {
        OpenMode::OneShot
    } else {
        OpenMode::Interactive
    };
    let opened = squad_core::RoomHandle::open(cfg.clone(), "main", mode).await;
    if cfg.judge.model == "fixture/missing" {
        let error = opened
            .err()
            .expect("an unknown startup binding is a configuration error");
        assert_eq!(error.code, ErrorCode::CONFIG_INVALID);
        assert!(
            error
                .message
                .contains("Unknown OpenRouter model in SQUAD_JUDGE_MODEL: fixture/missing"),
            "{}",
            error.message
        );
        assert!(
            server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .all(|r| r.method.as_str() != "POST"),
            "invalid startup bindings dispatch no provider calls"
        );
        return;
    }
    let room = opened.unwrap();
    let db = rusqlite::Connection::open(cfg.data_dir.join("squad.db")).unwrap();
    let ctx = parser::ParseContext {
        roster: cfg.agents.iter().map(|a| a.nick.clone()).collect(),
        vars: BTreeMap::from([(parser::VariableName::Rounds, 1)]),
        ..Default::default()
    };
    let mut count = 0;
    for (i, a) in cfg.agents.iter().enumerate() {
        for b in cfg.agents.iter().skip(i + 1) {
            let command = format!("@{} @{} $debate Compare designs @judge", a.nick, b.nick);
            let meta = Default::default();
            let parsed = parse(&command, &meta, &ctx).unwrap();
            let receipt = room
                .submit(
                    Request::from_parsed_with_context(EventId::new(), parsed, &meta, &ctx, true)
                        .unwrap(),
                )
                .await;
            if cfg.judge.conflict_fallbacks.is_empty()
                && (cfg.judge.model == a.model || cfg.judge.model == "fixture/missing")
            {
                let rendered = format!("{receipt:?}");
                assert!(rendered.contains("A debate needs a judge that is not debating. Add a third model with /models."), "{rendered}");
                let RequestResult::Rejected { error, .. } = receipt else {
                    panic!("{rendered}")
                };
                assert!(
                    error
                        .text
                        .as_str()
                        .contains("Eligible judges: 0; required: 1")
                );
                let recovery = error.recovery.expect("pre-start judge recovery");
                assert!(recovery.options.iter().any(|o| o.selected));
                assert!(
                    recovery
                        .options
                        .iter()
                        .any(|o| o.action == squad_protocol::RecoveryAction::Cancel)
                );
                // Engine preparation already has a contest id; the marker keeps
                // the decision visible without treating runtime failures as setup.
                if error.contest_id.is_some() {
                    assert_eq!(recovery.details["preStart"], true);
                }
                room.shutdown().await.unwrap();
                return;
            }
            assert!(
                matches!(receipt, RequestResult::Accepted { .. }),
                "{command}: {receipt:?}"
            );
            squad_test_support::timeout(
                Duration::from_secs(15),
                "free_judge.rs::shipped_free_config_reaches_a_verdict_for_every_member_pair",
                async {
                    loop {
                        let (active, raw): (bool, String) = db
                        .query_row(
                            "SELECT active,state_json FROM contests ORDER BY rowid DESC LIMIT 1",
                            [],
                            |r| Ok((r.get(0)?, r.get(1)?)),
                        )
                        .unwrap();
                        if !active {
                            let state: Value = serde_json::from_str(&raw).unwrap();
                            assert_eq!(state["state"], "COMPLETED", "{command}: {raw}");
                            assert_ne!(state["judgeModel"], a.model);
                            assert_ne!(state["judgeModel"], b.model);
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                },
            )
            .await
            .unwrap();
            count += 1;
        }
    }
    let expected =
        u32::try_from(cfg.agents.len() * cfg.agents.len().saturating_sub(1) / 2).unwrap();
    assert_eq!(count, expected);
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM events WHERE kind='verdict'",
            [],
            |r| r.get::<_, u32>(0)
        )
        .unwrap(),
        expected
    );
    assert_eq!(room.state().await.daily_spend.spent_usd, 0.0);
    room.shutdown().await.unwrap();
}
