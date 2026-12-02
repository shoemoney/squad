use rusqlite::{Connection, params};
use squad_protocol::*;
use squad_store::{StoreError, commit::CommitGroup};

#[test]
fn corrupt_state_rows_reach_each_mode_decoder() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE room_meta(epoch INTEGER); INSERT INTO room_meta VALUES(1);
        CREATE TABLE contests(contest_id TEXT, kind TEXT, epoch INTEGER, state_json TEXT);",
    )
    .unwrap();
    let id = ContestId::new();
    macro_rules! check {
        ($module:ident, $raw:expr) => {{
            db.execute("DELETE FROM contests", []).unwrap();
            db.execute(
                "INSERT INTO contests VALUES (?,?,1,?)",
                params![id.to_string(), stringify!($module), $raw],
            )
            .unwrap();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                squad_store::$module::state(&db, id)
            }));
            assert!(
                matches!(result, Ok(Err(StoreError::Json(_)))),
                "{} must decode and reject the stored row",
                stringify!($module)
            );
        }};
    }
    for raw in ["", "{", "null", "[]", "{\"stateVersion\":\"hostile\"}"] {
        check!(bass_ackwards_prd, raw);
        check!(blow_it_up, raw);
        check!(census, raw);
        check!(crosscheck, raw);
        check!(decide, raw);
        check!(grill, raw);
        check!(negative_nancy, raw);
        check!(negotiate, raw);
        check!(probe, raw);
    }
}

#[test]
fn corrupt_tune_rows_fail_at_load() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE tune_runs(contest_id TEXT, run_json TEXT)")
        .unwrap();
    let id = ContestId::new();
    for raw in ["", "{", "[]", "{\"jobs\":false}", "{\"jobs\":[null]}"] {
        db.execute("DELETE FROM tune_runs", []).unwrap();
        db.execute(
            "INSERT INTO tune_runs VALUES (?,?)",
            params![id.to_string(), raw],
        )
        .unwrap();
        let error = squad_store::tune::load(&db, id).unwrap_err();
        assert!(matches!(error, StoreError::Json(_)));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn corrupt_sequence_and_history_positions_return_errors_before_writes() {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE room_meta(epoch INTEGER,next_event_seq INTEGER); INSERT INTO room_meta VALUES(1,0)").unwrap();
    for position in [i64::MIN, -1, 0, i64::MAX] {
        db.execute("UPDATE room_meta SET next_event_seq=?", [position])
            .unwrap();
        let tx = db.transaction().unwrap();
        let mut group = CommitGroup::speculative(&tx).unwrap();
        let id = EventId::new();
        let event = ProducerEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: id,
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: chrono::Utc::now(),
            },
            content: EnvelopePayload::SystemNotice(SystemNotice {
                code: Text::new("TEST").unwrap(),
                text: Text::new("test").unwrap(),
                work_id: None,
                debate_id: None,
                case_id: None,
                contest_id: None,
            }),
        };
        let error = group.push(&tx, event).unwrap_err();
        assert!(matches!(error, StoreError::Domain(_, _)), "{error:?}");
        assert!(error.to_string().contains("sequence"));
    }
    db.execute_batch("CREATE TABLE history(pos INTEGER,role TEXT,name TEXT,content TEXT,meta TEXT,context_id TEXT,excluded INTEGER);").unwrap();
    for position in [i64::MIN, -1, 0] {
        db.execute("DELETE FROM history", []).unwrap();
        db.execute(
            "INSERT INTO history VALUES (?,'user',NULL,'input','{\"anonymous\":true}','a',0)",
            [position],
        )
        .unwrap();
        let error = squad_store::history::read(
            &db,
            &ContextId("a".into()),
            HistoryPosition::new(1).unwrap(),
        )
        .unwrap_err();
        assert!(error.to_string().contains("history position"));
    }
}
