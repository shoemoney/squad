use rusqlite::Connection;
#[test]
fn populated_v23_upgrade_preserves_work_indexes_triggers_and_foreign_keys() {
    let mut db = Connection::open_in_memory().unwrap();
    db.pragma_update(None, "foreign_keys", false).unwrap();
    let mut paths = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .get(..4)
                .and_then(|s| s.parse::<u32>().ok())
                .is_some_and(|v| v <= 23)
        })
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        db.execute_batch(&std::fs::read_to_string(path).unwrap())
            .unwrap();
    }
    db.pragma_update(None, "user_version", 23).unwrap();
    db.execute_batch("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'event','main',1,1,'user.message','event','me','[\"me\"]','{}','time','time',1,0,1);
    INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch) VALUES('work','reply','a','a',1,'event','reply','question','queued',1);
    CREATE TABLE migration_trigger_log(value TEXT);
    CREATE TRIGGER preserve_custom_work_trigger AFTER INSERT ON work BEGIN INSERT INTO migration_trigger_log VALUES(NEW.work_id); END;").unwrap();
    fn dependents(db: &Connection) -> Vec<(String, String)> {
        db.prepare("SELECT name,sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL ORDER BY name").unwrap().query_map([],|r|Ok((r.get(0)?,r.get(1)?))).unwrap().map(Result::unwrap).collect()
    }
    let before = dependents(&db);
    squad_store::schema::migrate(&mut db).unwrap();
    let managed = |name: &str| {
        matches!(
            name,
            "tournament_work_slot"
                | "work_round_judge_idx"
                | "tournament_jury_case_slot"
                | "tournament_judge_round_slot"
                | "tournament_judge_round_slot_update"
                | "work_replacement_requires_failure"
                | "work_replacement_insert_guard"
                | "work_replaced_stays_terminal"
        )
    };
    // Historical/custom objects survive byte-for-byte; schema 26's managed judge
    // constraints and schema 28's replacement-aware slot index match a fresh store.
    let mut fresh = Connection::open_in_memory().unwrap();
    squad_store::schema::migrate(&mut fresh).unwrap();
    let mut expected = before
        .into_iter()
        .filter(|(name, _)| !managed(name))
        .collect::<Vec<_>>();
    let canonical = dependents(&fresh)
        .into_iter()
        .filter(|(name, _)| managed(name))
        .collect::<Vec<_>>();
    assert_eq!(canonical.len(), 8);
    expected.extend(canonical);
    expected.sort();
    assert_eq!(expected, dependents(&db));
    assert_eq!(
        db.query_row(
            "SELECT context_id FROM work WHERE work_id='work'",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "a"
    );
    db.execute_batch("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch) VALUES('fresh','reply','a','followup:event:a',1,'event','fresh-reply','question','queued',1);").unwrap();
    assert_eq!(
        db.query_row("SELECT value FROM migration_trigger_log", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "fresh"
    );
    assert!(
        db.execute(
            "UPDATE work SET context_id='followup:event:b' WHERE work_id='fresh'",
            []
        )
        .is_err()
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r
            .get::<_, i64>(
            0
        ))
        .unwrap(),
        0
    );
    squad_store::schema::migrate(&mut db).unwrap();
}
