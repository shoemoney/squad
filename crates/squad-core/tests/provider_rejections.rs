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

fn body(r: &HttpRequest) -> serde_json::Value {
    serde_json::from_slice(&r.body).unwrap()
}
fn round_two(b: &serde_json::Value) -> bool {
    b["model"] == "fixture/member0"
        && b["messages"].as_array().unwrap().iter().any(|m| {
            m["content"]
                .as_str()
                .unwrap_or_default()
                .contains("Tournament entry task: round 2.")
        })
}
#[derive(Clone)]
struct Rejected {
    status: u16,
    compact_succeeds: bool,
    long_feedback: bool,
}
impl Respond for Rejected {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let b = body(r);
        if round_two(&b)
            && (!self.compact_succeeds
                || b["messages"].as_array().unwrap().last().unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .contains(&"c".repeat(512)))
        {
            return ResponseTemplate::new(self.status).set_body_json(serde_json::json!({"error":{"code":self.status,"message":"Provider returned error","metadata":{"provider_name":"FixtureCloud","raw":serde_json::json!({"error":{"message": if self.long_feedback {"prompt too long for this provider (limit 64,000 tokens)"} else {"unsupported message role in request"}}}).to_string()}}}));
        }
        if b["messages"][0]["content"]
            .as_str()
            .unwrap_or_default()
            .contains("summoned judge")
        {
            let user = b["messages"][1]["content"].as_str().unwrap();
            let data = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:\n")
                .nth(1)
                .unwrap()
                .trim_start();
            let mut de = serde_json::Deserializer::from_str(data);
            let data: serde_json::Value = serde::Deserialize::deserialize(&mut de).unwrap();
            let mut entries = data["entries"]
                .as_array()
                .unwrap()
                .iter()
                .collect::<Vec<_>>();
            // Keep the target entrant alive through round one despite shuffled
            // blind labels; the fixture recognizes its synthetic answer marker.
            entries.sort_by_key(|e| {
                !e["answer"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("ANSWER_0")
                    && !e["answer"]
                        .as_str()
                        .unwrap_or_default()
                        .contains("OWN_PLAN_")
            });
            return structured_judge(
                serde_json::json!({"ranking":entries.iter().map(|e|serde_json::json!({"label":e["label"],"score":8,"critique":if self.long_feedback {"c".repeat(1022)} else {"Supported proposal".into()}})).collect::<Vec<_>>()}),
            );
        }
        Answers.respond(r)
    }
}
async fn run_rejection(
    status: u16,
    compact_succeeds: bool,
    long_feedback: bool,
) -> (Fixture, Vec<serde_json::Value>) {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Rejected {
            status,
            compact_succeeds,
            long_feedback,
        })
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@all $tournament Original question must survive unchanged"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    f.assert_ledger();
    assert_eq!(f.count("tournament.setup"), 1);
    room.shutdown().await.unwrap();
    let requests = f
        .fake
        .captured_bodies()
        .await
        .into_iter()
        .filter(round_two)
        .collect::<Vec<_>>();
    (f, requests)
}
#[tokio::test]
async fn rejected_http_requests_are_not_requeued_and_share_only_cause_and_status() {
    for status in [400, 404, 413, 422] {
        let (f, requests) = run_rejection(status, false, false).await;
        assert_eq!(
            requests.len(),
            1,
            "status {status}: no request change is possible"
        );
        let db = f.db();
        let (attempt,raw):(u32,String)=db.query_row("SELECT attempt,error_json FROM work WHERE target='member0' AND round=2 AND kind='reply'",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
        assert_eq!(attempt, 1);
        let error: ErrorPayload = serde_json::from_str(&raw).unwrap();
        assert!(!error.retryable);
        assert_eq!(error.provider_status, Some(status));
        let public = error
            .public_cause()
            .expect("typed provider cause")
            .sentence();
        assert!(error.text.as_str().starts_with(&public), "{error:?}");
        assert!(error.text.as_str().contains(&format!("HTTP {status}")));
        assert!(!error.text.as_str().contains("unsupported message role"));
        assert!(
            !error
                .provider_message
                .as_deref()
                .unwrap_or("")
                .contains("FixtureCloud")
        );
        let saved: String = db.query_row("SELECT json_extract(payload,'$.providerMetadata.provider_error.message') FROM events WHERE kind='usage.record' AND json_extract(payload,'$.providerMetadata.provider_error.message') IS NOT NULL LIMIT 1",[],|r|r.get(0)).unwrap();
        assert_eq!(saved, public);
        assert!(!saved.contains("unsupported message role"));
        let forfeit:String=db.query_row("SELECT payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member0' AND json_extract(payload,'$.round')=2",[],|r|r.get(0)).unwrap();
        assert!(forfeit.contains("forfeit"));
        assert!(
            forfeit.contains(&squad_core::contest_failure::reason(&error)),
            "{forfeit}"
        );
        assert!(!forfeit.contains("unsupported message role"));
        let id: String = db
            .query_row(
                "SELECT contest_id FROM contests WHERE kind='tournament'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let export = squad_core::room::export_offline(
            &f.config.data_dir,
            "main",
            ExportScope::Tournament,
            Some(id.parse().unwrap()),
        )
        .unwrap();
        assert!(
            export.contains("Call failure details")
                && export.contains("Cost unknown:")
                && !export.contains("FixtureCloud")
                && !export.contains("unsupported message role"),
            "{export}"
        );
        let saved = squad_core::export::result::render(
            &export,
            ContestKind::Tournament,
            &squad_core::export::result::ResultMeta {
                label: "Tournament".into(),
                scope: "tournament".into(),
                ..Default::default()
            },
        );
        let saved_plain = saved.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            saved_plain.contains("Call failure details")
                && saved_plain.contains("Cost unknown:")
                && !saved_plain.contains("FixtureCloud")
                && !saved_plain.contains("unsupported message role in request"),
            "{saved}"
        );
    }
}
#[tokio::test]
async fn size_recovery_changes_only_feedback_once_and_keeps_the_ledger_exact() {
    for succeeds in [true, false] {
        let (f, requests) = run_rejection(400, succeeds, true).await;
        assert_eq!(requests.len(), 2, "one changed retry only");
        assert!(
            requests[0]["messages"]
                .to_string()
                .contains(&"c".repeat(512))
        );
        assert!(
            !requests[1]["messages"]
                .to_string()
                .contains(&"c".repeat(512))
        );
        let first = requests[0]["messages"].as_array().unwrap();
        let second = requests[1]["messages"].as_array().unwrap();
        assert_eq!(
            &first[..first.len() - 1],
            &second[..second.len() - 1],
            "own plans and original question history are byte-identical"
        );
        assert!(
            second.last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("Original question must survive unchanged")
        );
        let db = f.db();
        let entry:String=db.query_row("SELECT payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member0' AND json_extract(payload,'$.round')=2",[],|r|r.get(0)).unwrap();
        assert_eq!(entry.contains("provider rejected the request"), !succeeds);
        let notices:i64=db.query_row("SELECT COUNT(*) FROM events WHERE kind='system.notice' AND json_extract(payload,'$.text') LIKE '%Retrying once with critiques shortened%'",[],|r|r.get(0)).unwrap();
        assert_eq!(notices, 1);
        let attempts:i64=db.query_row("SELECT COUNT(*) FROM attempts WHERE work_id=(SELECT work_id FROM work WHERE kind='reply' AND target='member0' AND round=2)",[],|r|r.get(0)).unwrap();
        assert_eq!(attempts, 2);
        let shortened_flag:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='usage.record' AND json_extract(payload,'$.providerMetadata.provider_error.sizeRejected')=1)",[],|r|r.get(0)).unwrap();
        assert!(shortened_flag, "restart-visible recovery state");
    }
}

#[tokio::test]
async fn provider_specific_context_and_completion_caps_reach_admission() {
    let f = Fixture::new().await;
    let models=f.config.agents.iter().map(|a|serde_json::json!({
        "id":a.model,"context_length":1_000_000,
        "top_provider":{"context_length":if a.nick.as_str()=="member0" {64000} else {1_000_000},"max_completion_tokens":if a.nick.as_str()=="member0" {2048} else {65536}},
        "supported_parameters":["max_tokens"],"pricing":{"prompt":"0.000001","completion":"0.000002"}
    })).chain(std::iter::once(serde_json::json!({"id":"fixture/judge","context_length":1_000_000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}}))).collect::<Vec<_>>();
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"data":models})))
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    let RequestResult::Rejected { error, .. } = room
        .submit(request(&f.config, "@all @peers $tournament Make a plan"))
        .await
    else {
        panic!("provider limit must participate in admission")
    };
    assert_eq!(error.code, ErrorCode::CONTEXT_TOO_LARGE);
    let recovery = error.recovery.unwrap();
    let failures = recovery.details["contextFailures"].as_array().unwrap();
    assert!(
        failures
            .iter()
            .any(|f| f["contextTokens"] == 64000 && f["visibleOutputTokens"] == 2048)
    );
    assert!(f.fake.captured_bodies().await.is_empty());
    let limits: (u32, u32) = f
        .db()
        .query_row(
            "SELECT context_length,max_output FROM catalog WHERE slug='fixture/member0'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(limits, (64000, 2048));
    room.shutdown().await.unwrap();
}

#[derive(Clone)]
struct HiddenProviderLimit;
fn estimated_input(b: &serde_json::Value) -> usize {
    b["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            m["content"].as_str().unwrap_or_default().len()
                + m["name"].as_str().unwrap_or_default().len()
                + 16
        })
        .sum()
}
impl Respond for HiddenProviderLimit {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let b = body(r);
        if b["model"] == "fixture/member0" {
            let size = estimated_input(&b);
            if size > 64000 {
                return ResponseTemplate::new(400).set_body_json(serde_json::json!({"error":{"code":400,"message":"Provider returned error","metadata":{"provider_name":"LimitedFixtureCloud","raw":format!("prompt too long for this provider (fixture limit 64,000 input units; received {size})")}}}));
            }
            // This fixture measures context growth, not single-character SSE
            // fragmentation. Batch deltas without changing the full answer;
            // the shared streaming helper still exercises character-sized frames.
            return raw_sse(stream_body_chunked(
                &format!("OWN_PLAN_{}", "p".repeat(28000)),
                "stop",
                1024,
            ));
        }
        Rejected {
            status: 400,
            compact_succeeds: false,
            long_feedback: false,
        }
        .respond(r)
    }
}
#[tokio::test]
async fn hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection() {
    let mut f = Fixture::new().await;
    f.config.agents.truncate(3);
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(HiddenProviderLimit)
        .with_priority(1)
        .mount(&f.fake.server)
        .await;
    let room = f.open(OpenMode::Interactive).await;
    assert!(matches!(
        room.submit(request(
            &f.config,
            &format!("@member0 Seed history {}", "h".repeat(12000))
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.count("message.final") == 1).await;
    assert!(matches!(
        room.submit(request(
            &f.config,
            "@all $tournament Improve the complete plan"
        ))
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| f.terminal("COMPLETE")).await;
    f.assert_ledger();
    let bodies = f.fake.captured_bodies().await;
    let round_one = bodies
        .iter()
        .find(|b| {
            b["model"] == "fixture/member0"
                && b["messages"]
                    .to_string()
                    .contains("Tournament entry task: round 1.")
        })
        .unwrap();
    let round_two = bodies.iter().filter(|b| round_two(b)).collect::<Vec<_>>();
    eprintln!(
        "hidden-limit round-one input: {}; round-two request count: {}",
        estimated_input(round_one),
        round_two.len()
    );
    assert_eq!(
        round_two.len(),
        1,
        "short critiques cannot shrink this request, so do not replay it"
    );
    let first = estimated_input(round_one);
    let second = estimated_input(round_two[0]);
    assert!(first <= 64000 && second > 64000);
    let full_answer = format!("OWN_PLAN_{}", "p".repeat(28000));
    for (round, request) in [(1, round_one), (2, round_two[0])] {
        assert!(
            request["messages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|message| {
                    message["content"]
                        .as_str()
                        .unwrap_or_default()
                        .contains(&full_answer)
                }),
            "round {round} must retain the complete 28,009-character answer"
        );
    }
    eprintln!(
        "Hidden provider context reproduction: round 1 input {first}; round 2 input {second}; upstream limit 64000; catalog 1000000; round 2 HTTP requests 1."
    );
    let outcome:String=f.db().query_row("SELECT payload FROM events WHERE kind='tournament.entry' AND json_extract(payload,'$.entrant')='member0' AND json_extract(payload,'$.round')=2",[],|r|r.get(0)).unwrap();
    assert!(
        outcome.contains("provider rejected the request"),
        "{outcome}"
    );
    assert!(!outcome.contains("fixture limit 64,000"), "{outcome}");
    room.shutdown().await.unwrap();
}
