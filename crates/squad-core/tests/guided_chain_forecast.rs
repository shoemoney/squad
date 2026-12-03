//! First-stage planning must disclose the rest of the paid guided path before dispatch.
mod support;
use squad_protocol::*;
#[tokio::test]
async fn paid_tournament_preflight_forecasts_attack_patch_nancy_and_prd_before_dispatch() {
    let fixture = support::Fixture::new(3, 4_000_000).await;
    fixture.store.call(|db| {
        db.execute("UPDATE catalog SET context_length=4000000,pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}'",[])?;
        Ok(())
    }).unwrap();
    let context = parser::ParseContext {
        roster: fixture
            .config
            .agents
            .iter()
            .map(|agent| agent.nick.clone())
            .collect(),
        ..Default::default()
    };
    let parsed = parse(
        "@all $tournament Design a public status page for a model-routing API",
        &Default::default(),
        &context,
    )
    .unwrap();
    let input = UserMessageInput {
        message_id: MessageId::new(),
        text: Text::new("@all $tournament Design a public status page for a model-routing API")
            .unwrap(),
        quote: None,
        reply_to: None,
        tournament_entry_tokens: None,
    };
    let result = fixture
        .bus
        .send(Request::ContestPreview {
            input,
            parsed,
            material: "Design a public status page for a model-routing API".into(),
            focus: None,
        })
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Tournament(plan),
        ..
    } = result
    else {
        panic!("expected read-only tournament preflight: {result:?}")
    };
    let forecast = &plan.base.settings["guidedChain"];
    let stages = forecast["stages"]
        .as_array()
        .expect("released first-stage-only quote omits the guided-chain forecast");
    let names: Vec<_> = stages
        .iter()
        .map(|stage| stage["stage"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["tournament", "attack", "patch", "nancy", "prd"]);
    assert!(
        stages
            .iter()
            .all(|stage| stage["reservedUsd"].as_f64().is_some_and(|cost| cost > 0.))
    );
    let total: f64 = stages
        .iter()
        .map(|stage| stage["reservedUsd"].as_f64().unwrap())
        .sum();
    assert!((forecast["reservedUsd"].as_f64().unwrap() - total).abs() < 0.000001);
    assert_eq!(
        forecast["affordable"], false,
        "the whole paid chain does not fit the captured $4 budget"
    );
    fixture
        .store
        .call(|db| {
            for table in ["work", "attempts", "reservations"] {
                let count: i64 =
                    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                        row.get(0)
                    })?;
                assert_eq!(
                    count, 0,
                    "forecast must precede provider dispatch and spend"
                );
            }
            Ok(())
        })
        .unwrap();
}
