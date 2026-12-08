//! The native Debate quote includes the worker's configured prompts in byte units.
#[path = "support/m6_room.rs"]
mod support;
use squad_core::{orchestrator::types::DebatePlan, prompts::PromptPack};
use squad_protocol::*;
use support::fake_openrouter::{raw_sse, stream_body_chunked, streaming};
use support::*;

#[tokio::test]
async fn debate_quote_covers_unicode_persona_and_instruction_override() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    f.config.agents[0].persona = "界🦀".repeat(2000);
    let overrides = f.dir.path().join("prompts");
    std::fs::create_dir(&overrides).unwrap();
    let pack = PromptPack::embedded().unwrap();
    let instruction = format!(
        "{}\n{}",
        pack.template("debate.round0").unwrap(),
        "追加指示🦀".repeat(1500)
    );
    std::fs::write(overrides.join("debate.round0.md"), &instruction).unwrap();
    f.config.prompts.directory = Some(overrides);
    f.fake
        .completions(
            (0..4)
                .map(|_| streaming("Concrete design argument.", "stop"))
                .collect(),
        )
        .await;
    let room = f.open(OpenMode::OneShot).await;
    let result = room
        .submit(f.request("@member0 @member1 $debate $ROUNDS=1 Compare designs 界🦀"))
        .await;
    assert!(
        matches!(result, RequestResult::PendingConfirmation { .. }),
        "{result:?}"
    );
    let raw: String = f
        .db()
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key='engine.plan'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let plan: DebatePlan = serde_json::from_str(&raw).unwrap();
    let opening = plan
        .calls
        .iter()
        .find(|call| {
            call.round == Some(0) && call.actor == Target::Member(f.config.agents[0].nick.clone())
        })
        .unwrap();
    assert!(
        opening.input_tokens >= (f.config.agents[0].persona.len() + instruction.len()) as u64,
        "quote {} omits the configured UTF-8 system/instruction bytes {}",
        opening.input_tokens,
        f.config.agents[0].persona.len() + instruction.len()
    );
    assert!(matches!(
        room.submit(Request::DebateConfirm {
            request_id: EventId::new(),
            debate_id: plan.preflight.debate_id,
            plan_id: plan.preflight.plan_id,
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    f.wait(|| {
        f.scalar("SELECT COUNT(*) FROM work WHERE kind='debate.turn' AND status='completed'") == 4
    })
    .await;
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 4);
    for body in bodies {
        let index = f
            .config
            .agents
            .iter()
            .position(|a| body["model"] == a.model)
            .unwrap();
        let messages: Vec<squad_agents::openrouter::ChatMessage> = body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|message| squad_agents::openrouter::ChatMessage {
                role: message["role"].as_str().unwrap().into(),
                name: message["name"].as_str().map(str::to_owned),
                content: message["content"].as_str().unwrap().into(),
            })
            .collect();
        let round = u32::from(!messages.last().unwrap().content.contains("opening round 0"));
        let bound = plan
            .calls
            .iter()
            .find(|call| {
                call.round == Some(round)
                    && call.actor == Target::Member(f.config.agents[index].nick.clone())
            })
            .unwrap();
        assert!(
            squad_agents::context::estimate(&messages) <= bound.input_tokens,
            "native round {round} request exceeds frozen quote {}",
            bound.input_tokens
        );
    }
    room.shutdown().await.unwrap();
}

fn frozen_plan(f: &Fixture) -> DebatePlan {
    let raw: String = f
        .db()
        .query_row(
            "SELECT map_json FROM contest_private_maps WHERE scope_key='engine.plan'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    serde_json::from_str(&raw).unwrap()
}
async fn approve(
    f: &Fixture,
    room: &squad_core::room::RoomHandle,
    command: &str,
) -> DebatePreflight {
    let result = room.submit(f.request(command)).await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Debate(quote),
        ..
    } = result
    else {
        panic!("expected explicit quote: {result:?}");
    };
    assert!(matches!(
        room.submit(Request::DebateConfirm {
            request_id: EventId::new(),
            debate_id: quote.debate_id,
            plan_id: quote.plan_id,
        })
        .await,
        RequestResult::Accepted { .. }
    ));
    quote
}
fn assert_quoted_amounts_unchanged(f: &Fixture, before: &DebatePlan) {
    let after = frozen_plan(f);
    assert_eq!(after.calls, before.calls);
    assert_eq!(
        after.preflight.estimate.reserved_usd,
        before.preflight.estimate.reserved_usd
    );
    let raw: String = f
        .db()
        .query_row("SELECT plan_json FROM contests", [], |row| row.get(0))
        .unwrap();
    let quote: DebatePreflight = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        quote.estimate.reserved_usd,
        before.preflight.estimate.reserved_usd
    );
    assert!(f.scalar("SELECT COUNT(*) FROM work WHERE status='failed' AND json_extract(error_json,'$.code')='COST_EXCEEDED_APPROVAL' AND error_json LIKE '%fresh quote%'") > 0);
}

#[tokio::test]
async fn oversized_judge_override_stops_at_approved_share_before_any_judge_post() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let overrides = f.dir.path().join("prompts");
    std::fs::create_dir(&overrides).unwrap();
    let pack = PromptPack::embedded().unwrap();
    let instruction = format!(
        "{}\n{}",
        pack.template("judge.system").unwrap(),
        "監査指示🦀".repeat(2000)
    );
    assert!(instruction.len() > 8192);
    std::fs::write(overrides.join("judge.system.md"), &instruction).unwrap();
    f.config.prompts.directory = Some(overrides);
    f.fake
        .completions(
            (0..4)
                .map(|_| streaming("A concrete short design argument.", "stop"))
                .collect(),
        )
        .await;
    let room = f.open(OpenMode::OneShot).await;
    let quote = approve(
        &f,
        &room,
        "@member0 @member1 @judge $debate $ROUNDS=1 Compare designs",
    )
    .await;
    let before = frozen_plan(&f);
    f.wait(|| f.scalar("SELECT COUNT(*) FROM contests WHERE active=1") == 0)
        .await;
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(
        bodies.len(),
        4,
        "only the four member turns may reach the provider"
    );
    assert!(bodies.iter().all(|body| body["model"] != "fixture/judge"));
    assert_eq!(f.scalar("SELECT COUNT(*) FROM attempts a JOIN work w ON w.work_id=a.work_id WHERE w.kind IN ('judge','judge.round')"),0);
    assert_quoted_amounts_unchanged(&f, &before);
    assert!(
        quote
            .warning
            .as_ref()
            .is_some_and(|warning| warning.as_str().contains("planning estimates")),
        "the displayed quote must disclose estimated future/judge input sizes: {:?}",
        quote.warning
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn legal_one_word_utf8_openings_cannot_silently_enlarge_later_turn_quotes() {
    let mut f = Fixture::new().await;
    f.config.budget.debate_confirm_usd = 0.;
    let long_word = "界🦀".repeat(2000);
    assert_eq!(long_word.split_whitespace().count(), 1);
    assert!(
        long_word.len()
            > squad_core::router::bounds::limited(
                constants::DEBATE_TURN_VISIBLE_TOKENS,
                f.config.prompts.limits.final_turn_words
            ) as usize
    );
    f.fake
        .completions(vec![
            raw_sse(stream_body_chunked(&long_word, "stop", 1024)),
            raw_sse(stream_body_chunked(&long_word, "stop", 1024)),
        ])
        .await;
    let room = f.open(OpenMode::OneShot).await;
    let quote = approve(
        &f,
        &room,
        "@member0 @member1 $debate $ROUNDS=1 Compare designs",
    )
    .await;
    let before = frozen_plan(&f);
    f.wait(|| f.scalar("SELECT COUNT(*) FROM contests WHERE active=1") == 0)
        .await;
    assert_eq!(
        f.fake.captured_bodies().await.len(),
        2,
        "later turns must stop before POST instead of enlarging their accepted shares"
    );
    assert_eq!(
        f.scalar(
            "SELECT COUNT(*) FROM work WHERE kind='debate.turn' AND round=0 AND status='completed'"
        ),
        2
    );
    let raw: String = f
        .db()
        .query_row(
            "SELECT payload FROM events WHERE kind='debate.setup'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let setup: DebateSetup = serde_json::from_str(&raw).unwrap();
    assert!(
        !setup.judge_swapped,
        "input-size disclosure must not mark a judge substitution"
    );
    assert!(
        setup
            .solutions
            .iter()
            .all(|solution| solution.text == long_word)
    );
    assert_quoted_amounts_unchanged(&f, &before);
    assert!(
        quote
            .warning
            .as_ref()
            .is_some_and(|warning| warning.as_str().contains("planning estimates")),
        "the displayed quote must disclose estimated future input sizes: {:?}",
        quote.warning
    );
    room.shutdown().await.unwrap();
}
