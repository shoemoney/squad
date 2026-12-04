#[path = "support/m6_room.rs"]
mod support;
use rusqlite::OptionalExtension;
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};

#[tokio::test]
async fn regen_preserves_free_predecessor_choice_after_catalog_refresh() {
    let mut f = Fixture::with_roster(1).await;
    f.config.budget.debate_confirm_usd = 0.0;
    f.fake.server.reset().await;
    let models=f.config.agents.iter().map(|agent|agent.model.clone()).chain(std::iter::once(f.config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0","completion":"0"}})).collect::<Vec<_>>();
    f.fake.catalog(serde_json::json!({"data":models})).await;
    f.fake
        .completions(vec![
            streaming("original free answer", "stop"),
            streaming("MUST NOT RUN AS PAID", "stop"),
        ])
        .await;
    let room = f.open(OpenMode::Interactive).await;
    room.submit(f.request("@member0 preserve the free regeneration choice"))
        .await;
    f.finals(1).await;
    let db = f.db();
    let original: String = db
        .query_row("SELECT work_id FROM work", [], |row| row.get(0))
        .unwrap();
    db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.attemptReservationMicros',0) WHERE work_id=?",[&original]).unwrap();
    db.execute(
        "UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}'",
        [],
    )
    .unwrap();
    let calls = f.fake.captured_bodies().await.len();
    let result = room
        .submit(Request::Regen {
            request_id: EventId::new(),
            message_id: None,
        })
        .await;
    let manufactured:i64=db.query_row("SELECT COUNT(*) FROM work WHERE work_id<>? AND json_extract(scheduling_meta,'$.selectedPriceClass')='paid'",[&original],|row|row.get(0)).unwrap();
    assert_eq!(
        manufactured, 0,
        "regeneration must retain the predecessor's free choice until fresh paid approval"
    );
    let inherited:Option<(String,String,i64)>=db.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass'),json_extract(scheduling_meta,'$.selectedPriceModel'),json_extract(scheduling_meta,'$.attemptReservationMicros') FROM work WHERE work_id<>?",[&original],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))).optional().unwrap();
    if let Some(inherited) = inherited {
        assert_eq!(
            inherited,
            ("free".into(), f.config.agents[0].model.clone(), 0),
            "regeneration inherits the exact predecessor selection and zero-price share"
        );
    } else {
        assert!(
            !matches!(result, RequestResult::Accepted { .. }),
            "accepted regeneration allocates replacement work"
        );
    }
    if matches!(result, RequestResult::Accepted { .. }) {
        f.wait(||f.scalar("SELECT COUNT(*) FROM work WHERE status='failed' OR (status='queued' AND runnable=0)")>0 || f.scalar("SELECT COUNT(*) FROM events WHERE kind='message.final'")>1).await;
    }
    assert_eq!(f.fake.captured_bodies().await.len(), calls);
    room.shutdown().await.unwrap();
}
