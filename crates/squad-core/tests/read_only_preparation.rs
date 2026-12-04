#[path = "support/m6_room.rs"]
mod support;
use rusqlite::{Connection, OpenFlags};
use squad_core::router::prepared_action::{PreparationCoverage, prepare_action};
use squad_protocol::*;
use support::{Fixture, fake_openrouter::*};

fn readonly(f: &Fixture) -> Connection {
    Connection::open_with_flags(
        f.config.data_dir.join("squad.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}
fn counts(db: &Connection) -> (i64, i64, i64, i64, i64, i64) {
    db.query_row("SELECT (SELECT COUNT(*) FROM events),(SELECT COUNT(*) FROM work),(SELECT COUNT(*) FROM superseded),(SELECT COUNT(*) FROM attempts),(SELECT COALESCE(SUM(spent_micros),0) FROM spend_daily),(SELECT COALESCE(SUM(reserved_micros),0) FROM spend_daily)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).unwrap()
}

#[tokio::test]
async fn preparation_renders_real_ordinary_work_without_writing_original_or_posting() {
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let db = readonly(&f);
    let before = counts(&db);
    let posts = f.fake.captured_bodies().await.len();
    let prepared = prepare_action(
        &db,
        &f.config,
        f.request("@member0 PREPARE_WITHOUT_ORIGINAL_WORK"),
    )
    .unwrap();
    assert_eq!(
        prepared.coverage(),
        PreparationCoverage::FirstGenerationOnly
    );
    assert_eq!(prepared.work().len(), 1);
    assert!(
        prepared.work()[0]
            .request()
            .messages
            .iter()
            .any(|m| m.content.contains("PREPARE_WITHOUT_ORIGINAL_WORK"))
    );
    assert!(
        prepared.work()[0].request().body().unwrap()["max_tokens"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(counts(&db), before);
    assert_eq!(f.fake.captured_bodies().await.len(), posts);
    prepared.validate_current(&db, &f.config).unwrap();
    let mut changed = f.config.clone();
    changed.agents[0].persona.push_str(" changed");
    assert!(prepared.validate_current(&db, &changed).is_err());
    f.db()
        .execute("UPDATE catalog SET supported_params_json='[]'", [])
        .unwrap();
    assert!(prepared.validate_current(&db, &f.config).is_err());
}

#[tokio::test]
async fn prepared_ordinary_request_matches_native_wire_material() {
    let f = Fixture::with_roster(1).await;
    let room = f.open(OpenMode::Interactive).await;
    let db = readonly(&f);
    let action = f.request("@member0 compare prepared and dispatched content");
    let prepared = prepare_action(&db, &f.config, action.clone()).unwrap();
    let expected = prepared.work()[0].request().body().unwrap();
    f.fake
        .completions(vec![streaming("actual answer", "stop")])
        .await;
    room.submit(action).await;
    f.finals(1).await;
    let bodies = f.fake.captured_bodies().await;
    assert_eq!(bodies.len(), 1);
    for key in [
        "model",
        "messages",
        "max_tokens",
        "reasoning",
        "response_format",
    ] {
        assert_eq!(expected[key], bodies[0][key], "provider field {key}");
    }
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn retry_and_regen_prepare_fresh_ids_but_preserve_original_rows() {
    for retry in [true, false] {
        let f = Fixture::with_roster(1).await;
        f.fake
            .completions(if retry {
                vec![provider_error(503), provider_error(503)]
            } else {
                vec![streaming("retained original answer", "stop")]
            })
            .await;
        let room = f.open(OpenMode::Interactive).await;
        room.submit(f.request("@member0 ORIGINAL_ACTION_MUST_REMAIN_UNCHANGED"))
            .await;
        if retry {
            f.wait(|| f.scalar("SELECT COUNT(*) FROM work WHERE status='failed'") == 1)
                .await;
        } else {
            f.finals(1).await;
        }
        room.shutdown().await.unwrap();
        let db = readonly(&f);
        let before = counts(&db);
        let posts = f.fake.captured_bodies().await.len();
        let old: WorkId = db
            .query_row("SELECT work_id FROM work LIMIT 1", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap()
            .parse()
            .unwrap();
        let action = if retry {
            Request::Retry {
                request_id: EventId::new(),
                work_id: old,
            }
        } else {
            Request::Regen {
                request_id: EventId::new(),
                message_id: None,
            }
        };
        let prepared = prepare_action(&db, &f.config, action).unwrap();
        assert_eq!(
            prepared.coverage(),
            PreparationCoverage::FirstGenerationOnly
        );
        assert_eq!(prepared.work().len(), 1);
        assert_ne!(prepared.work()[0].work_id(), old);
        assert!(
            prepared.work()[0]
                .request()
                .messages
                .iter()
                .any(|m| m.content.contains("ORIGINAL_ACTION_MUST_REMAIN_UNCHANGED"))
        );
        assert_eq!(counts(&db), before);
        assert_eq!(f.fake.captured_bodies().await.len(), posts);
        prepared.validate_current(&db, &f.config).unwrap();
    }
}

#[tokio::test]
async fn native_probe_preparation_preserves_pending_confirmation_without_confirming_it() {
    let mut f = Fixture::with_roster(4).await;
    f.config.budget.debate_confirm_usd = 0.0;
    let room = f.open(OpenMode::Interactive).await;
    room.shutdown().await.unwrap();
    let db = readonly(&f);
    let before = counts(&db);
    let prepared = prepare_action(
        &db,
        &f.config,
        f.request("@all $probe Canonical observation"),
    )
    .unwrap();
    assert_eq!(
        prepared.coverage(),
        PreparationCoverage::CanonicalPlanningOnly
    );
    assert!(matches!(
        prepared.canonical_planning_result(),
        RequestResult::PendingConfirmation { .. }
    ));
    assert!(
        prepared.work().is_empty(),
        "unknown future inputs are never fabricated as ChatRequests"
    );
    assert_eq!(counts(&db), before);
    assert!(f.fake.captured_bodies().await.is_empty());
}
