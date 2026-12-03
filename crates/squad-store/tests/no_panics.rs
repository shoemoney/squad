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
    for (field, value) in [
        ("generation", serde_json::json!(u32::MAX)),
        ("finalists", serde_json::json!(["a", "b", "c", "d"])),
        ("champions", serde_json::json!(["a", "b", "c"])),
    ] {
        let mut damaged = original.clone();
        damaged[field] = value;
        db.execute("UPDATE tune_runs SET run_json=?", [damaged.to_string()])
            .unwrap();
        let error = squad_store::tune::load(&db, id).unwrap_err();
        assert!(error.to_string().contains("Saved Tune run"), "{error}");
    }
}

#[test]
fn invalid_room_epochs_fail_before_commit_operations() {
    for epoch in [i64::MIN, -1, 0] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                db.execute_batch("PRAGMA ignore_check_constraints=ON")?;
                db.execute("UPDATE room_meta SET epoch=?", [epoch])?;
                let tx = db.transaction()?;
                let error = CommitGroup::speculative(&tx).err().expect("invalid epoch");
                assert!(error.to_string().contains("epoch must be positive"));
                Ok(())
            })
            .unwrap();
        let request = EventId::new();
        let error = store
            .commit(
                request,
                "fixture".into(),
                request.to_string(),
                move |tx, group| {
                    tx.execute(
                        "INSERT INTO scores(nick,wins,losses,trophies) VALUES('a',1,0,0)",
                        [],
                    )?;
                    Ok(group.accepted(request))
                },
            )
            .unwrap_err();
        assert!(error.to_string().contains("epoch must be positive"));
        store
            .call(|db| {
                let count: i64 = db.query_row("SELECT COUNT(*) FROM scores", [], |r| r.get(0))?;
                assert_eq!(
                    count, 0,
                    "invalid epoch must be rejected before the operation"
                );
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn corrupt_debugging_consistency_counts_fail_at_load() {
    use squad_protocol::debugging::*;
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE debugging_runs(contest_id TEXT,setup_json TEXT,data_json TEXT)")
        .unwrap();
    let id = ContestId::new();
    let setup = DebuggingSetup {
        brief: "A failure".into(),
        limits: "Read only".into(),
        participants: ["a", "b", "c"].map(|n| n.parse().unwrap()).to_vec(),
        rounds: 1,
        room_words: 300,
        plan_words: 600,
        models: ["a", "b", "c", "judge"]
            .into_iter()
            .map(|n| {
                (
                    n.to_string(),
                    ExecutorBinding {
                        model: Text::new("fixture/model").unwrap(),
                        effort: ReasoningEffort::Low,
                    },
                )
            })
            .collect(),
        prompt_refs: [
            "debug.hypothesize",
            "debug.merge",
            "debug.test",
            "debug.select",
            "debug.report",
        ]
        .into_iter()
        .map(|name| {
            (
                name.to_string(),
                PromptRef {
                    template_id: Text::new(name).unwrap(),
                    pack_version: Text::new("test").unwrap(),
                    template_hash: Text::new("hash").unwrap(),
                },
            )
        })
        .collect(),
    };
    squad_store::debugging::insert(&db, id, &setup).unwrap();
    let mut run = squad_store::debugging::run(&db, id).unwrap();
    run.differential.push(DebuggingLiveHypothesis {
        hypothesis: DebuggingMergedHypothesis {
            hypothesis_id: "H1".into(),
            cause: "A cause".into(),
            sources: vec!["A:h".into()],
            supporting: vec![],
            contradicting: vec![],
            prior_spread: vec![DebuggingPrior::High],
        },
        status: DebuggingHypothesisStatus::Live,
        consistent_results: 0,
        failed_prediction: None,
    });
    for count in [0, 1, 2, u32::MAX] {
        run.differential[0].consistent_results = count;
        squad_store::debugging::save(&db, id, &run).unwrap();
        let loaded = squad_store::debugging::run(&db, id);
        if count <= 1 {
            assert!(loaded.is_ok());
        } else {
            assert!(
                loaded
                    .unwrap_err()
                    .to_string()
                    .contains("result count exceeds")
            );
        }
    }
    // Historical evidence stays readable, while live admission remains strict.
    run.differential[0].consistent_results = 0;
    squad_store::debugging::save(&db, id, &run).unwrap();
    let mut partial = serde_json::to_value(&setup).unwrap();
    partial["participants"] = serde_json::json!([]);
    db.execute(
        "UPDATE debugging_runs SET setup_json=? WHERE contest_id=?",
        params![partial.to_string(), id.to_string()],
    )
    .unwrap();
    assert!(squad_store::debugging::run(&db, id).is_ok());
    assert!(squad_store::debugging::setup(&db, id).is_err());
    // Round-domain validation remains mandatory even for historical snapshots.
    for bad in [
        serde_json::json!(0),
        serde_json::json!(7),
        serde_json::json!(255),
        serde_json::json!(256),
        serde_json::json!(u64::MAX),
        serde_json::json!("2"),
        serde_json::Value::Null,
    ] {
        let mut saved = serde_json::to_value(&setup).unwrap();
        saved["rounds"] = bad;
        db.execute(
            "UPDATE debugging_runs SET setup_json=? WHERE contest_id=?",
            rusqlite::params![saved.to_string(), id.to_string()],
        )
        .unwrap();
        let error = squad_store::debugging::run(&db, id).unwrap_err();
        assert!(matches!(
            error,
            squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, _)
                | squad_store::StoreError::Json(_)
        ));
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn legacy_debate_and_tournament_replay_reject_extreme_progress() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE room_meta(epoch INTEGER);INSERT INTO room_meta VALUES(1);CREATE TABLE contests(contest_id TEXT,kind TEXT,epoch INTEGER,state_json TEXT)").unwrap();
    let id = ContestId::new();
    let debate = serde_json::json!({"debateId":id,"state":"ROUND_RUNNING","debaters":["a","b"],"round":1,"totalRounds":3,
        "judgeModel":"fixture/model","judgeRequested":true,"stateVersion":1,"terminalReason":null,"caseId":null,"caseIds":[]});
    let tournament = serde_json::json!({"contestId":id,"state":"ANSWERING","stateVersion":1,"round":1,"replay":0,
        "survivors":["a","b","c"],"eliminated":[],"terminalReason":null});
    for (kind, valid) in [("debate", debate), ("tournament", tournament)] {
        let load = || {
            if kind == "debate" {
                squad_store::contests::debate(&db, id).map(|_| ())
            } else {
                squad_store::tournaments::state(&db, id).map(|_| ())
            }
        };
        db.execute("DELETE FROM contests", []).unwrap();
        db.execute(
            "INSERT INTO contests VALUES(?,?,1,?)",
            params![id.to_string(), kind, valid.to_string()],
        )
        .unwrap();
        load().unwrap();
        for (field, value) in [
            ("stateVersion", serde_json::json!(u64::MAX)),
            ("round", serde_json::json!(u32::MAX)),
        ] {
            let mut bad = valid.clone();
            bad[field] = value;
            db.execute("UPDATE contests SET state_json=?", [bad.to_string()])
                .unwrap();
            assert!(
                load()
                    .unwrap_err()
                    .to_string()
                    .contains("Saved state is inconsistent")
            );
        }
    }
}

#[test]
fn saved_prd_setup_rejects_overflowing_word_limits_and_broken_rotations() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE bass_ackwards_prd_records(contest_id TEXT,record_key TEXT,body TEXT)",
    )
    .unwrap();
    let id = ContestId::new();
    let binding = serde_json::json!({"model":"fixture/model","effort":"low"});
    let prompts: serde_json::Map<String, serde_json::Value> = ["done", "freeze", "tree", "merge", "review", "revise", "must_have", "finalize", "apply"]
        .into_iter().map(|suffix| (format!("bass_ackwards_prd.{suffix}"), serde_json::json!({"packVersion":"fixture","templateId":"fixture","templateHash":"fixture"}))).collect();
    let original = serde_json::json!({
        "contestId":id,"endResult":"A useful plan","today":null,"participants":["a","b","c"],"humanReview":false,
        "rotation":["b","a","c"],"models":{"a":binding,"b":binding,"c":binding,"judge":binding},"promptRefs":prompts,
        "roomWords":300,"planWords":600,"prdWords":2400,"dataDir":"/unused-fixture","redactionTokens":[]
    });
    db.execute(
        "INSERT INTO bass_ackwards_prd_records VALUES (?,'setup',?)",
        params![id.to_string(), original.to_string()],
    )
    .unwrap();
    assert!(squad_store::bass_ackwards_prd::setup(&db, id).is_ok());
    for (field, value) in [
        ("prdWords", serde_json::json!(u32::MAX)),
        ("prdWords", serde_json::json!(0)),
        ("planWords", serde_json::json!(2401)),
        ("roomWords", serde_json::json!(0)),
        ("rotation", serde_json::json!([])),
        ("rotation", serde_json::json!(["a", "a", "b"])),
        ("participants", serde_json::json!(["a"])),
        ("models", serde_json::json!({})),
        ("promptRefs", serde_json::json!({})),
    ] {
        let mut damaged = original.clone();
        damaged[field] = value;
        db.execute(
            "UPDATE bass_ackwards_prd_records SET body=?",
            [damaged.to_string()],
        )
        .unwrap();
        let error = squad_store::bass_ackwards_prd::setup(&db, id).unwrap_err();
        assert!(error.to_string().contains("saved PRD setup"), "{error}");
    }
}

#[test]
fn model_check_cache_rejects_corrupted_timestamp_rows_and_writes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("cache.db");
    let cache = squad_store::model_ping::PingCache::open(&path).unwrap();
    for timestamp in [-1, 0, 1] {
        cache
            .save("fixture", "model", timestamp, "cached response")
            .unwrap();
        assert_eq!(
            cache.cached("fixture", "model").unwrap().unwrap().0,
            timestamp
        );
    }
    let db = Connection::open(&path).unwrap();
    for timestamp in [i64::MIN, i64::MAX] {
        let before: i64 = db
            .query_row("SELECT checked_at FROM model_ping", [], |row| row.get(0))
            .unwrap();
        let error = cache
            .save("fixture", "model", timestamp, "damaged")
            .unwrap_err();
        assert_eq!(
            error.domain_code(),
            Some(squad_protocol::ErrorCode::INVALID_REFERENCE)
        );
        assert!(error.to_string().contains("model-check timestamp"));
        let after: i64 = db
            .query_row("SELECT checked_at FROM model_ping", [], |row| row.get(0))
            .unwrap();
        assert_eq!(after, before);
        db.execute("UPDATE model_ping SET checked_at=?", [timestamp])
            .unwrap();
        let error = cache.cached("fixture", "model").unwrap_err();
        assert!(error.to_string().contains("model-check timestamp"));
        let error = cache.entries("fixture").unwrap_err();
        assert!(error.to_string().contains("model-check timestamp"));
    }
}

#[test]
fn saved_human_step_metadata_must_match_its_durable_columns() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE contests(contest_id TEXT,kind TEXT,state_version INTEGER,active INTEGER);CREATE TABLE contest_human_steps(contest_id TEXT,step_id TEXT,state_version INTEGER,pending_json TEXT,closed INTEGER)").unwrap();
    let id = ContestId::new();
    let original = squad_protocol::parser::PendingHuman {
        contest_id: id,
        kind: squad_protocol::ContestKind::Readback,
        state_version: 1,
        step_id: squad_protocol::StepId::new(),
        prompt: "Choose a reading".into(),
        items: vec![],
        choices: vec![],
        outcome_labels: vec![],
        answers: Default::default(),
    };
    db.execute(
        "INSERT INTO contests VALUES (?,'readback',1,1)",
        [id.to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO contest_human_steps VALUES (?,?,1,?,0)",
        params![
            id.to_string(),
            original.step_id.to_string(),
            serde_json::to_string(&original).unwrap()
        ],
    )
    .unwrap();
    assert!(
        squad_store::contest_steps::pending_human(&db)
            .unwrap()
            .is_some()
    );
    for case in 0..5 {
        let mut pending = original.clone();
        match case {
            0 => pending.state_version = 0,
            1 => pending.state_version = u64::MAX,
            2 => pending.contest_id = ContestId::new(),
            3 => pending.step_id = squad_protocol::StepId::new(),
            _ => pending.kind = squad_protocol::ContestKind::Debugging,
        }
        db.execute(
            "UPDATE contest_human_steps SET pending_json=?",
            [serde_json::to_string(&pending).unwrap()],
        )
        .unwrap();
        let error = squad_store::contest_steps::pending_human(&db).unwrap_err();
        assert_eq!(
            error.domain_code(),
            Some(squad_protocol::ErrorCode::INVALID_REFERENCE)
        );
        assert!(
            error
                .to_string()
                .contains("Saved human step does not match"),
            "{error}"
        );
    }
}
