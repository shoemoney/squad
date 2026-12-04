use squad_core::export::advice::{provenance_with_prices, retained_prices};
use squad_protocol::*;

#[test]
fn frozen_work_pricing_survives_roster_changes_and_zero_billed_cost() {
    let records: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/live_modes/survey.headless.json")).unwrap();
    let payload: EnvelopePayload = serde_json::from_value(
        records
            .into_iter()
            .find(|record| record["kind"] == "survey.report")
            .unwrap(),
    )
    .unwrap();
    let EnvelopePayload::SurveyReport(report) = &payload else {
        panic!("report fixture")
    };
    assert_eq!(report.completed.usage.as_ref().unwrap().cost_usd, Some(0.0));
    let work = report.completed.generation.work_id;
    let model = report.completed.model.to_string();
    let contest = report.contest_id;
    let source =
        squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], payload);
    let event = CommittedEnvelope {
        base: source.base,
        content: source.content,
        commit: CommitFields {
            seq: Cursor::new(1).unwrap(),
            accepted_at: "2026-12-04T00:00:00Z".parse().unwrap(),
            commit_index: 0,
            commit_size: 1,
        },
    };
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE work(work_id TEXT,target TEXT,context_id TEXT,trigger_event_id TEXT,history_through INTEGER,contest_id TEXT,scheduling_meta TEXT);
         CREATE TABLE history(pos INTEGER,context_id TEXT,origin_event_id TEXT,projection_key TEXT,content TEXT);
         CREATE TABLE contest_private_maps(contest_id TEXT,scope_key TEXT,map_json TEXT);
         CREATE TABLE contests(contest_id TEXT,kind TEXT,plan_json TEXT,plan_id TEXT);
         CREATE TABLE models(model TEXT,pricing_json TEXT);
         CREATE TABLE catalog(model TEXT,pricing_json TEXT);",
    )
    .unwrap();
    let frozen = serde_json::json!({
        "model":{"id":model,"pricing":{"prompt":"0.001","completion":"0.002"}},
        "data":{"model":{"id":"authored/fake","pricing":{"prompt":"0","completion":"0"}}}
    });
    db.execute(
        "INSERT INTO work VALUES (?,'alpha','alpha','step',1,NULL,'{}')",
        [work.to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO history VALUES (1,'alpha','step','debug.step',?)",
        [frozen.to_string()],
    )
    .unwrap();
    let prices = retained_prices(&db).unwrap();
    assert_eq!(prices.len(), 1);
    assert_eq!(prices[0].model, model);
    assert!(!prices[0].free);
    let label = |prices: &[_]| {
        provenance_with_prices(std::slice::from_ref(&event), Some(contest), None, prices).line()
    };
    assert!(label(&prices).contains("tier: paid"));

    // Later discovery/current pricing must never rewrite historical exports.
    db.execute(
        "INSERT INTO models VALUES (?,'{\"prompt\":\"0\",\"completion\":\"0\"}')",
        [&model],
    )
    .unwrap();
    db.execute(
        "INSERT INTO catalog VALUES (?,'{\"prompt\":\"0\",\"completion\":\"0\"}')",
        [&model],
    )
    .unwrap();
    assert_eq!(retained_prices(&db).unwrap(), prices);

    db.execute(
        "UPDATE history SET content=?",
        [
            serde_json::json!({"model":{"id":model,"pricing":{"prompt":"0","completion":"0"}}})
                .to_string(),
        ],
    )
    .unwrap();
    assert!(label(&retained_prices(&db).unwrap()).contains("tier: free"));
    // An identical JSON object inside authored history is not engine metadata.
    db.execute("UPDATE history SET projection_key='message.body'", [])
        .unwrap();
    assert!(retained_prices(&db).unwrap().is_empty());
    assert!(label(&[]).contains("tier: unknown"));
}
