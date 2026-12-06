//! M3.P1.L2.T5: standalone judge questions, verdict follow-ups and explicit debate judging
//! through `RoomHandle` with real SQLite and a mocked provider.
#[path = "support/m6_room.rs"]
mod support;
use squad_protocol::*;
use support::{fake_openrouter::*, *};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

fn verdict() -> serde_json::Value {
    let scores=["member0","member1"].map(|nick|serde_json::json!({"nick":nick,"criteria":(["fit","feasibility","originality","survivedAttacks"].map(|id|serde_json::json!({"criterionId":id,"score":5,"reasoning":"Supported by the evidence"})))}));
    serde_json::json!({"winner":"member0","scores":scores,"reasoning":"Member0 wins the tie-breaker.","whatToStealFromLoser":[],"tallyOverrideReason":null})
}

#[derive(Clone)]
struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let messages = body["messages"].to_string();
        if body["model"] == "fixture/judge" {
            if messages.contains("Score round ") {
                tied_round_score("member0", "member1")
            } else if messages.contains("Compare designs") {
                structured_judge(verdict())
            } else {
                free_form_case("The ruling is: the quoted plan is coherent.")
            }
        } else {
            streaming("A supported proposal with a concrete tradeoff.", "stop")
        }
    }
}

async fn fixture() -> Fixture {
    let f = Fixture::new().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Answers)
        .with_priority(10)
        .mount(&f.fake.server)
        .await;
    f
}

#[tokio::test]
async fn explicit_judge_of_an_unjudged_debate_reuses_turns_and_missing_debates_are_rejected() {
    let f = fixture().await;
    let room = f.open(OpenMode::Interactive).await;
    let nothing = room
        .submit(Request::Judge {
            request_id: EventId::new(),
            debate_id: None,
        })
        .await;
    assert!(
        matches!(
            nothing,
            RequestResult::Rejected { ref error, .. } if error.code == ErrorCode::DEBATE_NOT_FOUND
        ),
        "{nothing:?}"
    );
    let unknown = room
        .submit(Request::Judge {
            request_id: EventId::new(),
            debate_id: Some(DebateId::new()),
        })
        .await;
    assert!(
        matches!(unknown, RequestResult::Rejected { .. }),
        "{unknown:?}"
    );
    room.submit(f.request("@member0 @member1 $debate $ROUNDS=1 Compare designs"))
        .await;
    f.wait(|| {
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='debate.turn'") == 4
            && f.scalar("SELECT COUNT(*) FROM contests WHERE active=1") == 0
    })
    .await;
    // No `@judge` was requested, so the debate finished unjudged: no score work or verdict yet.
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='verdict'"),
        0
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM work WHERE kind LIKE 'judge%'"),
        0
    );
    let result = room
        .submit(Request::Judge {
            request_id: EventId::new(),
            debate_id: None,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    f.wait(|| f.scalar("SELECT COUNT(*) FROM events WHERE kind='verdict'") == 1)
        .await;
    // Judging reuses the committed turns; it never replays them.
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='debate.turn'"),
        4
    );
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='case.opened'"),
        1
    );
    let state = room.state().await;
    assert_eq!(state.debates.len(), 1);
    // A debate that already has its verdict has nothing left to judge.
    let again = room
        .submit(Request::Judge {
            request_id: EventId::new(),
            debate_id: None,
        })
        .await;
    assert!(matches!(again, RequestResult::Rejected { .. }), "{again:?}");
    assert_eq!(
        f.scalar("SELECT COUNT(*) FROM events WHERE kind='verdict'"),
        1
    );
    room.shutdown().await.unwrap();
}
