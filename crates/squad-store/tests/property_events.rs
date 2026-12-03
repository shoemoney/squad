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
