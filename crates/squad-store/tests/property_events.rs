use proptest::prelude::*;
use squad_protocol::*;
use squad_store::{Store, events, export};

proptest! {
    #![proptest_config(squad_test_support::property::config())]
    #[test]
    fn property_event_storage_replay_round_trip(texts in prop::collection::vec(".{1,256}", 1..8), limit in 1usize..10) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("room.db")).unwrap();
        let mut expected = Vec::new();
        for text in texts {
            let id = EventId::new();
            let committed = store.commit(id, "property".into(), id.to_string(), move |tx, group| {
                group.push(tx, ProducerEnvelope {
                    base: EnvelopeBase { version: 1, id, room_id: MainRoom::Main, correlation_id: id,
                        causation_id: None, sender: Actor::System, recipients: vec![Recipient::Me], created_at: group.accepted_at },
                    content: EnvelopePayload::SystemNotice(SystemNotice { code: Text::new("PROPERTY").unwrap(),
                        text: Text::new(text).unwrap(), work_id: None, debate_id: None, case_id: None, contest_id: None }),
                })?;
                Ok(group.accepted(id))
            }).unwrap().events;
            expected.extend(committed);
        }
        let db = squad_store::open(dir.path().join("room.db")).unwrap();
        let mut found = Vec::new();
        let mut after = None;
        loop {
            let page = events::page(&db, after, limit).unwrap();
            if page.is_empty() { break; }
            after = page.last().map(|event| event.commit.seq);
            found.extend(page);
            prop_assert!(found.len() <= expected.len());
        }
        prop_assert_eq!(serde_json::to_value(&found).unwrap(), serde_json::to_value(&expected).unwrap());
        let mut db = db;
        prop_assert_eq!(serde_json::to_value(export::room(&mut db).unwrap()).unwrap(), serde_json::to_value(expected).unwrap());
        store.close();
    }
}

macro_rules! state_property {
    ($module:ident, $ty:ty) => {
        mod $module {
            use super::*;
            proptest! {
                #![proptest_config(squad_test_support::property::config())]
                #[test]
                fn property_stored_state(value in prop_oneof![squad_test_support::property::json(),
                    squad_test_support::property::schema_json(squad_protocol::validation::schema::<$ty>())]) {
                    let db = rusqlite::Connection::open_in_memory().unwrap();
                    db.execute_batch("CREATE TABLE room_meta(epoch INTEGER); INSERT INTO room_meta VALUES(1); CREATE TABLE contests(contest_id TEXT, kind TEXT, epoch INTEGER, state_json TEXT);").unwrap();
                    let id = ContestId::new();
                    let raw = serde_json::to_string(&value).unwrap();
                    db.execute("INSERT INTO contests VALUES (?,?,1,?)", rusqlite::params![id.to_string(), stringify!($module), raw]).unwrap();
                    match squad_store::$module::state(&db, id) {
                        Ok(state) => {
                            let encoded = serde_json::to_value(&state).unwrap();
                            let decoded: $ty = serde_json::from_value(encoded.clone()).unwrap();
                            prop_assert!(state == decoded, "typed stored state changed after round trip");
                            prop_assert_eq!(serde_json::to_value(decoded).unwrap(), encoded);
                        }
                        Err(error) => prop_assert!(!error.to_string().is_empty()),
                    }
                    let retained: String = db.query_row("SELECT state_json FROM contests", [], |r| r.get(0)).unwrap();
                    prop_assert_eq!(retained, raw);
                }
            }
        }
    };
}
state_property!(
    bass_ackwards_prd,
    squad_protocol::bass_ackwards_prd::BassAckwardsPrdState
);
state_property!(blow_it_up, squad_protocol::blow_it_up::BlowItUpState);
state_property!(census, squad_protocol::census::CensusState);
state_property!(crosscheck, squad_protocol::crosscheck::CrosscheckState);
state_property!(decide, squad_protocol::decide::DecideState);
state_property!(grill, squad_protocol::grill::GrillState);
state_property!(
    negative_nancy,
    squad_protocol::negative_nancy::NegativeNancyState
);
state_property!(negotiate, squad_protocol::negotiate::NegotiateState);
state_property!(probe, squad_protocol::probe::ProbeState);
