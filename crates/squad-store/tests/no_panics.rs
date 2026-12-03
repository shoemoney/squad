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

#[test]
fn corrupt_saved_rank_tallies_and_ballot_references_fail_at_load() {
    use squad_protocol::rank::*;
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE rank_runs(contest_id TEXT, setup_json TEXT, run_json TEXT)")
        .unwrap();
    let id = ContestId::new();
    let pairs = vec![
        RankPair {
            pair_id: "P1".into(),
            left: 0,
            right: 1,
        },
        RankPair {
            pair_id: "P2".into(),
            left: 0,
            right: 2,
        },
        RankPair {
            pair_id: "P3".into(),
            left: 1,
            right: 2,
        },
    ];
    let participants: Vec<MemberNick> = vec!["alice".parse().unwrap(), "bob".parse().unwrap()];
    let setup = RankSetup {
        criterion: "useful".into(),
        items: (0..3)
            .map(|i| RankItem {
                item_id: format!("I{i}"),
                text: format!("item {i}"),
            })
            .collect(),
        deal: participants
            .iter()
            .cloned()
            .map(|nick| {
                (
                    nick,
                    pairs
                        .iter()
                        .map(|p| RankDeal {
                            pair_id: p.pair_id.clone(),
                            a: p.left,
                            b: p.right,
                        })
                        .collect(),
                )
            })
            .collect(),
        participants,
        pairs,
        votes_per_pair: 2,
        models: Default::default(),
        prompt_refs: Default::default(),
        room_words: 100,
    };
    setup.validate().unwrap();
    let run = squad_store::rank::Run {
        case_id: CaseId::new(),
        batches: Default::default(),
        tally: None,
        explanation: None,
        skipped: vec![],
    };
    db.execute(
        "INSERT INTO rank_runs VALUES (?,?,?)",
        params![
            id.to_string(),
            serde_json::to_string(&setup).unwrap(),
            serde_json::to_string(&run).unwrap()
        ],
    )
    .unwrap();
    assert!(squad_store::rank::run(&db, id).is_ok());
    let good = serde_json::json!({"wins":[[0,0,0],[0,0,0],[0,0,0]],"strengths":[1.,1.,1.],"scores":[0.,0.,0.],"order":[0,1,2],"gaps":[],"cycles":[],"cycleCount":0,"splitPairs":[],"components":[],"judgments":0});
    for (field, bad) in [
        ("wins", serde_json::json!([])),
        ("wins", serde_json::json!([[0], [0], [0]])),
        (
            "wins",
            serde_json::json!([[u32::MAX, 1, 0], [0, 0, 0], [0, 0, 0]]),
        ),
        ("order", serde_json::json!([usize::MAX])),
        (
            "cycles",
            serde_json::json!([{"cycleId":"C1","items":[0,1,usize::MAX],"margin":1}]),
        ),
        ("components", serde_json::json!([[usize::MAX]])),
    ] {
        let mut tally = good.clone();
        tally[field] = bad;
        let mut raw = serde_json::to_value(&run).unwrap();
        raw["tally"] = tally;
        db.execute("UPDATE rank_runs SET run_json=?", [raw.to_string()])
            .unwrap();
        let error = squad_store::rank::run(&db, id).unwrap_err();
        assert!(error.to_string().contains("Rank run"), "{error}");
    }
    let mut raw = serde_json::to_value(run).unwrap();
    raw["batches"] = serde_json::json!({"outsider":{"choices":[]}});
    db.execute("UPDATE rank_runs SET run_json=?", [raw.to_string()])
        .unwrap();
    assert!(
        squad_store::rank::run(&db, id)
            .unwrap_err()
            .to_string()
            .contains("Rank run")
    );
}

#[test]
fn replay_pages_reject_corrupt_commit_arithmetic_before_loading_payloads() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE room_meta(next_event_seq INTEGER,replay_floor INTEGER); INSERT INTO room_meta VALUES(10,NULL); CREATE TABLE events(seq INTEGER,commit_start_seq INTEGER,commit_size INTEGER);").unwrap();
    for (seq, start, size) in [
        (1, 1, 0),
        (1, 1, -1),
        (1, -1, 3),
        (1, i64::MAX, 2),
        (2, 1, i64::MAX),
        (4, 1, 2),
    ] {
        db.execute("DELETE FROM events", []).unwrap();
        db.execute(
            "INSERT INTO events VALUES (?,?,?)",
            params![seq, start, size],
        )
        .unwrap();
        let error = squad_store::events::page(&db, None, 1).unwrap_err();
        assert!(error.to_string().contains("commit group"), "{error}");
    }
}

#[test]
fn saved_tune_setup_limits_and_rotation_are_validated_before_replay() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE tune_runs(contest_id TEXT, run_json TEXT)")
        .unwrap();
    let id = ContestId::new();
    let original = serde_json::json!({
        "setup":{"prompt":"Original prompt","task":"Write a plan","participants":["alice","bob","carol"],"executor":{"model":"test/model","effort":"low"},"generations":1,"lengthBudget":152,"rotation":["bob","carol","alice"],"seed":"seed"},
        "proposals":{},"suite":null,"candidates":[],"champion":"original","champions":[],"generation":0,"generations":[],"sheets":[],"digests":[],"holdout":null,"report":null,"jobs":[],"maps":{},"finalists":[],"skipped":[],"redaction":[]
    });
    db.execute(
        "INSERT INTO tune_runs VALUES (?,?)",
        params![id.to_string(), original.to_string()],
    )
    .unwrap();
    assert!(squad_store::tune::load(&db, id).is_ok());
    for (field, value) in [
        ("lengthBudget", serde_json::json!(0)),
        ("lengthBudget", serde_json::json!(1801)),
        ("lengthBudget", serde_json::json!(usize::MAX)),
        ("participants", serde_json::json!([])),
        ("rotation", serde_json::json!([])),
        ("rotation", serde_json::json!(["alice", "alice", "carol"])),
        ("generations", serde_json::json!(0)),
    ] {
        let mut damaged = original.clone();
        damaged["setup"][field] = value;
        db.execute("UPDATE tune_runs SET run_json=?", [damaged.to_string()])
            .unwrap();
        let error = squad_store::tune::load(&db, id).unwrap_err();
        assert!(error.to_string().contains("Saved Tune setup"), "{error}");
    }
}
