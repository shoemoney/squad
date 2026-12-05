//! Both independent v0.8 development branches wrote schema 24. Upgrade each real
//! historical table definition, including queued work and local database objects.
use rusqlite::Connection;

fn v23() -> Connection {
    let db = Connection::open_in_memory().unwrap();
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
    db
}
// Schemas 26 and 28 intentionally update judge/entrant slot constraints; all other objects survive unchanged.
fn dependents(db: &Connection) -> Vec<(String, String, String)> {
    db.prepare("SELECT type,name,sql FROM sqlite_schema WHERE tbl_name='work' AND type IN ('index','trigger') AND sql IS NOT NULL AND name NOT IN ('tournament_work_slot','work_round_judge_idx','tournament_jury_case_slot','tournament_judge_round_slot','tournament_judge_round_slot_update','work_replacement_requires_failure','work_replacement_insert_guard','work_replaced_stays_terminal') ORDER BY name").unwrap()
        .query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap().map(Result::unwrap).collect()
}
#[test]
fn both_development_v24_databases_keep_work_constraints_and_custom_objects() {
    let mut fresh = Connection::open_in_memory().unwrap();
    squad_store::schema::migrate(&mut fresh).unwrap();
    let current_version = fresh
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .unwrap();
    for nancy in [false, true] {
        let mut db = v23();
        if nancy {
            db.execute_batch(include_str!("fixtures/v24_negative_nancy.sql"))
                .unwrap();
        } else {
            let objects = dependents(&db);
            db.execute_batch("PRAGMA legacy_alter_table=ON; DROP TABLE work;")
                .unwrap();
            db.execute_batch(include_str!("fixtures/v24_followup_work.sql"))
                .unwrap();
            for (_, _, sql) in objects {
                db.execute_batch(&sql).unwrap();
            }
            db.execute_batch("PRAGMA legacy_alter_table=OFF;").unwrap();
        }
        db.pragma_update(None, "user_version", 24).unwrap();
        db.execute_batch("INSERT INTO events(seq,id,room_id,epoch,version,kind,correlation_id,sender,recipients,payload,created_at,accepted_at,commit_start_seq,commit_index,commit_size) VALUES(1,'event','main',1,1,'user.message','event','me','[\"me\"]','{}','time','time',1,0,1);
            CREATE TABLE migration_trigger_log(value TEXT);
            CREATE TRIGGER preserve_custom_work_trigger AFTER INSERT ON work BEGIN INSERT INTO migration_trigger_log VALUES(NEW.work_id); END;
            CREATE INDEX preserve_custom_work_index ON work(target,context_id);").unwrap();
        let context = if nancy { "a" } else { "followup:event:a" };
        db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch) VALUES('old','reply','a',?1,1,'event','old-message','question','queued',1)",[context]).unwrap();
        let before = dependents(&db);
        squad_store::schema::migrate(&mut db).unwrap();
        assert_eq!(
            db.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .unwrap(),
            current_version
        );
        assert_eq!(before, dependents(&db), "nancy={nancy}");
        assert_eq!(
            db.query_row("SELECT context_id FROM work WHERE work_id='old'", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            context
        );
        db.execute_batch("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch) VALUES('fresh','reply','a','followup:event:a',1,'event','fresh-message','question','queued',1);
            INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES('nancy-contest','negative_nancy',1,0,'{}',0);
            INSERT INTO contest_steps(step_id,contest_id,ordinal,script_version,move,state_json,inputs_json) VALUES('nancy-step','nancy-contest',1,'1','fanout','{}','[]');
            INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,status,epoch,contest_id,step_id) VALUES('nancy','negative_nancy.attack','a','contest:nancy-contest:nancy-step:a',1,'event','nancy-message','queued',1,'nancy-contest','nancy-step');").unwrap();
        for wrong in [
            "followup:event:b",
            "followup:other:a",
            "contest:other:followup:a",
        ] {
            assert!(
                db.execute(
                    "UPDATE work SET context_id=?1 WHERE work_id='fresh'",
                    [wrong]
                )
                .is_err(),
                "nancy={nancy}: accepted {wrong}"
            );
        }
        assert_eq!(
            db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            0
        );
        squad_store::schema::migrate(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT count(*) FROM work", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            3
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM migration_trigger_log", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            3
        );
        assert_eq!(before, dependents(&db));
    }
}
