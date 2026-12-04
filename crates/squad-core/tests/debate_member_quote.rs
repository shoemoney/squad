//! The native Debate quote includes the worker's configured prompts in byte units.
#[path = "support/m6_room.rs"]
mod support;
use squad_core::{orchestrator::types::DebatePlan, prompts::PromptPack};
use squad_protocol::*;
use support::fake_openrouter::streaming;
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
