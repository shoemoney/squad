//! Captured guided Ernie finalize failure, replayed entirely over loopback HTTP.
use super::quota_test_runtime as tokio;
use super::*;

const ERNIE: &str = "baidu/ernie-5.5-flash-preview:free";

#[derive(Clone, Default)]
struct ErnieFinalize {
    calls: Arc<Mutex<Vec<String>>>,
}
impl Respond for ErnieFinalize {
    fn respond(&self, request: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&request.body).unwrap();
        let data = extract_data(body["messages"][1]["content"].as_str().unwrap());
        let properties = &body["response_format"]["json_schema"]["schema"]["properties"];
        if properties.get("decisions").is_none() || data.get("additions").is_none() {
            return Answers.respond(request);
        }
        let model = body["model"].as_str().unwrap();
        let mut calls = self.calls.lock().unwrap();
        calls.push(model.to_owned());
        if model == ERNIE && calls.len() > 1 {
            // Captured providerMessage from guided.sqlite work
            // 01a245f9-3892-72e5-8109-c98c7dbe51bf; user_id omitted.
            return ResponseTemplate::new(429).insert_header("Retry-After", "0").set_body_json(json!({"error":{
                "code":429,"message":"Provider returned error","metadata":{
                    "is_byok":false,"limit_source":"upstream_provider_shared_pool",
                    "provider_error_code":"tpm_rate_limit_exceeded","provider_name":"Baidu",
                    "raw":"baidu/ernie-5.5-flash-preview:free is temporarily rate-limited upstream. Please retry shortly, or add your own provider key to use your own limits: https://openrouter.ai/workspaces/airanks/byok"
                }
            }}));
        }
        if calls.len() == 1 {
            assert_eq!(model, ERNIE);
            let first = &data["document"]["milestones"][0]["phases"][0]["lineItems"][0]["key"];
            let later = &data["document"]["milestones"][1]["phases"][0]["lineItems"][0]["key"];
            let source = &data["sourceIds"][0];
            let reply = json!({
                "decisions":data["sourceIds"].as_array().unwrap().iter().map(|id| {
                    if id == source { json!({"ref":id,"verdict":"accept","reason":"Captured forward dependency","appliedTo":[first],"removes":[]}) }
                    else { json!({"ref":id,"verdict":"reject","reason":"Already covered","appliedTo":[],"removes":[]}) }
                }).collect::<Vec<_>>(),
                "edits":[{"op":"setList","key":first,"field":"dependsOn","values":[later]}]
            });
            assert!(
                bass_ackwards_prd::validate_output(
                    &WorkKind::BassAckwardsPrdFinalize,
                    &data,
                    &reply
                )
                .is_err(),
                "fixture must trigger real dependency validation"
            );
            let mut free = usage();
            free["cost"] = json!(0);
            return raw_sse(format!(
                "{}{}data: [DONE]\r\n\r\n",
                event(
                    json!({"id":GENERATION,"model":ERNIE,"choices":[{"index":0,"delta":{"content":reply.to_string()},"finish_reason":"stop"}]})
                ),
                event(json!({"choices":[],"usage":free}))
            ));
        }
        Answers.respond(request)
    }
}

#[tokio::test]
async fn captured_ernie_finalize_dependency_repair_429_fails_over_and_saves_prd() {
    let answers = ErnieFinalize::default();
    let calls = answers.calls.clone();
    let mut f = Fixture::with_answers(answers).await;
    f.config.agents.truncate(3);
    for agent in &mut f.config.agents {
        agent.model.push_str(":free");
    }
    f.config.judge.model = ERNIE.into();
    f.config.budget.daily_max_usd = 0.;
    f.config.ping.enabled = false;
    let models = f.config.agents.iter().map(|a| a.model.clone())
        .chain(std::iter::once(f.config.judge.model.clone()))
        .map(|id| json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0","completion":"0"}})).collect::<Vec<_>>();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":models})))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    // Use the normal room/native sender: the manual Harness intentionally uses
    // legacy execution and cannot exercise physical rejection settlements.
    let room = f.open(OpenMode::Interactive).await;
    let result = room
        .submit(request(
            &f.config,
            "@all $bass_ackwards_prd ERNIE_FREE_REPLAY a self-hosted status page for a small SaaS, live with alerts",
        ))
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| {
        f.db()
            .query_row("SELECT COUNT(*) FROM contests WHERE active=0", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
            == 1
    })
    .await;
    let calls = calls.lock().unwrap().clone();
    for body in f.fake.captured_bodies().await {
        assert!(
            body["model"].as_str().unwrap().ends_with(":free"),
            "offline replay must use only free bindings"
        );
    }
    let alternate = calls.iter().position(|model| model != ERNIE);
    assert_eq!(
        alternate,
        Some(5),
        "invalid finalize, four bounded physical 429s, then another free judge: {calls:?}"
    );
    assert!(calls[..5].iter().all(|model| model == ERNIE));
    assert!(calls.iter().all(|model| model.ends_with(":free")));
    let db = f.db();
    let state_json: String = db
        .query_row("SELECT state_json FROM contests", [], |r| r.get(0))
        .unwrap();
    let state: BassAckwardsPrdState = serde_json::from_str(&state_json).unwrap();
    assert_eq!(state.state, BassAckwardsPrdStatus::Complete, "{state:?}");
    let repairs: i64 = db.query_row("SELECT COUNT(*) FROM mode_repairs WHERE rejected_output LIKE '%Captured forward dependency%'", [], |r| r.get(0)).unwrap();
    assert_eq!(repairs, 1, "first finalize must be rejected by validation");
    let unknown: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM admission_starts WHERE state='unknown'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(unknown, 0, "free HTTP 429 must settle before failover");
    let sealed: i64 = db.query_row(
        "SELECT COUNT(*) FROM admission_starts a JOIN work w ON w.work_id=a.generation_work_id WHERE w.kind='bass_ackwards_prd.finalize' AND a.generation_attempt=2 AND a.state='settled' AND a.settled_cost_micros=0 AND a.outcome_status=429 AND a.estimated=0 AND a.generation_no_charge=1", [], |r| r.get(0)).unwrap();
    assert_eq!(
        sealed, 4,
        "four sealed physical refusals belong to logical repair attempt 2"
    );
    let saved_json: String = db
        .query_row(
            "SELECT body FROM bass_ackwards_prd_records WHERE record_key='saved'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let saved: bass_ackwards_prd::BassAckwardsPrdSaved = serde_json::from_str(&saved_json).unwrap();
    let markdown = std::fs::read_to_string(saved.path).unwrap();
    assert_eq!(markdown.len() as u64, saved.bytes);
    assert!(markdown.contains("## Dependency order"));
    f.assert_ledger();
}
