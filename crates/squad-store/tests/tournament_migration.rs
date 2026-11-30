use squad_store::schema;
#[test]
fn migration_preserves_released_rows_and_extends_registered_mode_kinds() {
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    schema::configure(&db).unwrap();
    db.execute_batch(schema::INITIAL).unwrap();
    db.pragma_update(None, "user_version", 1).unwrap();
    db.execute(
        "INSERT INTO scores(nick,wins,losses,trophies) VALUES ('fable',2,3,4)",
        [],
    )
    .unwrap();
    schema::migrate(&mut db).unwrap();
    schema::migrate(&mut db).unwrap();
    assert_eq!(
        db.query_row("SELECT trophies FROM scores WHERE nick='fable'", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap(),
        4
    );
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        0
    );
    let events: String = db
        .query_row(
            "SELECT sql FROM sqlite_schema WHERE name='events'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(events.contains("tournament.entry"));
    for kind in [
        "grill.plan",
        "census.hunt",
        "crosscheck.review",
        "survey.vote",
        "probe.prediction",
    ] {
        assert!(events.contains(kind), "missing registered kind {kind}");
    }
    let work: String = db
        .query_row("SELECT sql FROM sqlite_schema WHERE name='work'", [], |r| {
            r.get(0)
        })
        .unwrap();
    for constraint in [
        "kind <> 'judge.tournament'",
        "kind NOT IN ('grill.question'",
        "kind NOT IN ('survey.vote'",
        "kind NOT LIKE 'survey.%'",
        "kind NOT LIKE 'probe.%'",
    ] {
        assert!(
            work.contains(constraint),
            "lost work constraint {constraint}"
        );
    }
    for table in [
        "tournament_labels",
        "tournament_rounds",
        "tournament_results",
    ] {
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE name=?",
                [table],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
    }
}

#[test]
fn review_development_schema_has_actionable_error() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("development.db");
    let mut db = rusqlite::Connection::open(&path).unwrap();
    squad_store::schema::migrate(&mut db).unwrap();
    db.execute_batch("DROP TABLE room_questions; PRAGMA user_version=21")
        .unwrap();
    drop(db);
    let error = match squad_store::Store::open(&path) {
        Ok(_) => panic!("accepted development schema"),
        Err(e) => e.to_string(),
    };
    assert!(
        error.contains("development build") && error.contains("--data-dir"),
        "{error}"
    );
}

#[test]
fn review_judge_slot_constraint_survives_peer_migration() {
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    schema::migrate(&mut db).unwrap();
    let enforced: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='trigger' AND name='tournament_judge_round_slot')",[],|r|r.get(0)).unwrap();
    assert!(
        enforced,
        "judge-mode round no longer has a uniqueness constraint"
    );
}

#[test]
fn review_judge_round_rejects_second_case_and_peers_allow_separate_cases() {
    use squad_protocol::*;
    use squad_store::Store;
    #[path = "support/mod.rs"]
    mod support;
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    store.call(move |db| {
        for peer in [false,true] {
            let contest=ContestId::new().to_string();
            db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES(?,'tournament',1,1,'{}',0)",[&contest])?;
            db.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'tournament.setup',?)",rusqlite::params![contest,if peer {r#"{"jury":"peers"}"#} else {"{}"}])?;
            for index in 0..2 {
                let case=CaseId::new().to_string();
                db.execute("INSERT INTO cases(case_id,context_id,epoch,contest_id,judge_model,material_json,opened_event_seq,state_json) VALUES (?, ?,1,?,'p/model','{}',?,'{}')",rusqlite::params![case,format!("judge:{case}"),contest,event.commit.seq.get()])?;
                let result=db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,status,epoch,contest_id,round,replay,case_id,max_output_tokens) VALUES (?,'judge.tournament','judge',?,?,?,?, 'queued',1,?,1,0,?,4096)",rusqlite::params![WorkId::new().to_string(),format!("judge:{case}"),event.commit.seq.get(),event.base.id.to_string(),MessageId::new().to_string(),contest,case]);
                assert_eq!(result.is_ok(),peer || index==0,"peer={peer},index={index}: {result:?}");
            }
        }
        Ok(())
    }).unwrap();
}
