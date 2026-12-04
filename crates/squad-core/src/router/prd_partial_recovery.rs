//! Human recovery directions and complete retained checks for incomplete exports.
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use squad_protocol::{bass_ackwards_prd::*, *};
use squad_store::{Result, bass_ackwards_prd as store};
use std::{collections::BTreeMap, path::Path};

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}
fn text_block(out: &mut String, text: &str) {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    out.push_str(&format!("{fence}text\n{text}\n{fence}\n\n"));
}

pub(super) fn instructions(db: &Connection, setup: &BassAckwardsPrdSetup) -> Result<String> {
    let has_metadata: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='session_meta')",
        [],
        |row| row.get(0),
    )?;
    let session: Option<String> = if has_metadata {
        db.query_row("SELECT id FROM session_meta LIMIT 1", [], |row| row.get(0))
            .optional()?
    } else {
        None
    };
    let room: String = db.query_row("SELECT room_id FROM room_meta LIMIT 1", [], |row| {
        row.get(0)
    })?;
    let directory = Path::new(&setup.data_dir);
    let managed = session.as_ref().and_then(|id| {
        let sessions = directory.parent()?;
        if directory.file_name()?.to_str() == Some(id.as_str())
            && sessions.file_name()?.to_str() == Some("sessions")
        {
            sessions.parent()
        } else {
            None
        }
    });
    let mut out = format!(
        "### Finish this saved PRD\n\nSession ID: `{}`. Room ID: `{room}`. PRD ID: `{}`.\n\nSession data directory: `{}`.\n\n",
        session
            .as_deref()
            .unwrap_or("legacy store; not yet assigned"),
        setup.contest_id,
        setup.data_dir
    );
    if let (Some(root), Some(session_id)) = (managed, session.as_deref()) {
        out.push_str("1. **Reopen and choose how to finish (recommended):** run this command, then open this failed PRD result and choose its retained-step recovery. Earlier completed steps stay saved.\n\n");
        text_block(
            &mut out,
            &format!(
                "squad --data-dir {} --resume {}",
                shell_quote(&root.to_string_lossy()),
                shell_quote(session_id)
            ),
        );
    } else if session.is_none() {
        out.push_str("1. **Reopen and choose how to finish (recommended):** this legacy store has no CLI session ID yet. The command below imports that existing store into the session layout and resumes it; keep the same data directory. Then open this failed PRD result and choose its retained-step recovery.\n\n");
        text_block(
            &mut out,
            &format!("squad --data-dir {} --resume", shell_quote(&setup.data_dir)),
        );
    } else {
        out.push_str("1. **Keep this partial and stop (recommended):** the recorded session ID does not match the managed session-folder layout, so a safe CLI resume command cannot be inferred. Preserve the exact store directory and session ID above; reopen it through the application that created it.\n\n");
    }
    out.push_str("2. **Review another model and its price:** in the reopened result, choose the free retry for $0, or deliberately select the paid-quote route and review its exact quote before approving. Enter on the free route keeps the free price class.\n3. **Keep the partial and stop:** no further model request is needed. This file is incomplete until the missing step above finishes.\n\nFull retained rejection checks and evidence paths are in **Failure details** below.\n\n");
    Ok(out)
}

pub(super) fn failure_details(
    db: &Connection,
    setup: &BassAckwardsPrdSetup,
    stage: Option<BassAckwardsPrdStatus>,
) -> Result<String> {
    let mut out = String::from("\n### Failure details\n\n");
    if let Some(reason) = store::optional::<String>(db, setup.contest_id, "chain_limit_reason")? {
        out.push_str("Automatic chain limit:\n\n");
        text_block(&mut out, &reason);
    }
    let kind = match stage {
        Some(BassAckwardsPrdStatus::Revising) => Some("bass_ackwards_prd.revise"),
        Some(BassAckwardsPrdStatus::Finalizing) => Some("bass_ackwards_prd.finalize"),
        Some(BassAckwardsPrdStatus::Applying) => Some("bass_ackwards_prd.apply"),
        Some(BassAckwardsPrdStatus::Reviewing) => Some("bass_ackwards_prd.review"),
        Some(BassAckwardsPrdStatus::MustHaves) => Some("bass_ackwards_prd.must_have"),
        _ => None,
    };
    let mut errors = BTreeMap::new();
    let mut query=db.prepare("SELECT work_id,error_json FROM work WHERE contest_id=? AND status IN ('failed','cancelled') AND (? IS NULL OR kind=?) ORDER BY rowid")?;
    for row in query.query_map(
        rusqlite::params![setup.contest_id.to_string(), kind, kind],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
    )? {
        let (id, raw) = row?;
        if let Some(raw) = raw {
            errors.insert(id, serde_json::from_str::<ErrorPayload>(&raw)?);
        }
    }
    let mut archived = std::collections::BTreeSet::new();
    let root = Path::new(&setup.data_dir).join("rejections/prd");
    if let Ok(entries) = std::fs::read_dir(&root) {
        let mut paths = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_file() || metadata.len() > 1024 * 1024 {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let Ok(record) = serde_json::from_slice::<Value>(&bytes) else {
                continue;
            };
            let Some(id) = record["workId"]
                .as_str()
                .filter(|id| errors.contains_key(*id))
            else {
                continue;
            };
            let Some(rules) = record["rules"].as_str() else {
                continue;
            };
            archived.insert(id.to_owned());
            out.push_str(&format!(
                "Work `{id}`, attempt {}. {}.\n\n",
                record["attempt"],
                squad_agents::prd_rejections::explanation(rules)
            ));
            out.push_str(&format!(
                "Private rejection evidence: `{}`.\n\n",
                path.display()
            ));
            if record["rulesTruncated"] == true {
                out.push_str("The recorded checks reached the private evidence size limit.\n\n");
            }
            text_block(&mut out, rules);
        }
    }
    for (id, error) in errors {
        let evidence = error
            .recovery
            .as_ref()
            .and_then(|recovery| recovery.details.get("prdRejectionEvidence"));
        if archived.contains(&id)
            && evidence
                .and_then(|evidence| evidence.get("archiveError"))
                .is_none()
        {
            continue;
        }
        out.push_str(&format!("Work `{id}`:\n\n"));
        text_block(&mut out, error.text.as_str());
        if let Some(evidence) = evidence {
            if let Some(rules) = evidence["rules"].as_str() {
                text_block(&mut out, rules);
            }
            if let Some(path) = evidence["path"].as_str() {
                out.push_str(&format!("Private rejection evidence: `{path}`.\n\n"));
            }
            if let Some(reason) = evidence["archiveError"].as_str() {
                text_block(&mut out, reason);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(directory: String) -> BassAckwardsPrdSetup {
        BassAckwardsPrdSetup {
            contest_id: ContestId::new(),
            end_result: "A saved status page".into(),
            today: None,
            participants: vec![],
            human_review: true,
            rotation: vec![],
            models: BTreeMap::new(),
            prompt_refs: BTreeMap::new(),
            room_words: 100,
            plan_words: 100,
            prd_words: 1000,
            data_dir: directory,
            redaction_tokens: vec![],
        }
    }
    fn db(session: Option<&str>) -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE room_meta(room_id TEXT); INSERT INTO room_meta VALUES('room-main');",
        )
        .unwrap();
        if let Some(id) = session {
            db.execute_batch("CREATE TABLE session_meta(id TEXT);")
                .unwrap();
            db.execute("INSERT INTO session_meta VALUES(?)", [id])
                .unwrap();
        }
        db
    }
    #[test]
    fn partial_reopen_command_quotes_the_proven_session_root_and_identifies_work() {
        let session = EventId::new().to_string();
        let setup = setup(format!("/tmp/Squad User's files/sessions/{session}"));
        let text = instructions(&db(Some(&session)), &setup).unwrap();
        assert!(
            text.contains(&format!(
                "squad --data-dir '/tmp/Squad User'\"'\"'s files' --resume '{session}'"
            )),
            "{text}"
        );
        assert!(text.contains(&setup.contest_id.to_string()));
        assert!(text.contains("room-main"));
        assert!(text.contains("Earlier completed steps stay saved"));
        assert!(text.contains("Keep the partial and stop"));
    }
    #[test]
    fn partial_legacy_import_and_nonstandard_layout_explain_the_exact_next_step() {
        let legacy = setup("/tmp/old data".into());
        let text = instructions(&db(None), &legacy).unwrap();
        assert!(text.contains("squad --data-dir '/tmp/old data' --resume"));
        let text = instructions(&db(Some("existing-session")), &legacy).unwrap();
        assert!(text.contains("safe CLI resume command cannot be inferred"));
        assert!(!text.contains("squad --data-dir"));
        assert!(text.contains("Keep this partial and stop (recommended)"));
    }
    #[test]
    fn partial_failure_details_keep_full_rules_and_only_the_private_body_pointer() {
        let root = tempfile::tempdir().unwrap();
        let setup = setup(root.path().to_string_lossy().into());
        let db = db(None);
        db.execute_batch("CREATE TABLE bass_ackwards_prd_records(contest_id TEXT,record_key TEXT,body TEXT,PRIMARY KEY(contest_id,record_key)); CREATE TABLE work(work_id TEXT,contest_id TEXT,status TEXT,kind TEXT,error_json TEXT);").unwrap();
        let work = WorkId::new().to_string();
        let rule = format!(
            "The finalizer omitted a decision for H1. {} END-OF-UNTRUNCATED-CAUSE",
            "details ".repeat(300)
        );
        let failure = crate::router::error(ErrorCode::JUDGE_INVALID_MODE_OUTPUT, &rule);
        db.execute(
            "INSERT INTO work VALUES(?,?,'failed','bass_ackwards_prd.finalize',?)",
            rusqlite::params![
                work,
                setup.contest_id.to_string(),
                serde_json::to_string(&failure).unwrap()
            ],
        )
        .unwrap();
        let folder = root.path().join("rejections/prd");
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("rejected.json");
        std::fs::write(&path,serde_json::to_vec(&serde_json::json!({"workId":work,"attempt":2,"rules":rule,"body":"PRIVATE BODY MUST STAY LOCAL"})).unwrap()).unwrap();
        let text = failure_details(&db, &setup, Some(BassAckwardsPrdStatus::Finalizing)).unwrap();
        assert!(
            text.contains(&rule),
            "full cause must survive beyond 120/240 characters"
        );
        assert!(text.contains(&path.to_string_lossy().to_string()));
        assert!(!text.contains("PRIVATE BODY MUST STAY LOCAL"));
        // An earlier archived reply cannot stand in for the exhausted reply
        // whose private evidence could not be saved.
        std::fs::write(&path,serde_json::to_vec(&serde_json::json!({"workId":work,"attempt":1,"rules":rule,"body":"PRIVATE BODY MUST STAY LOCAL"})).unwrap()).unwrap();
        let archive_error = "Attempt 2 rejection evidence could not be saved: permission denied";
        let latest_rule = "Attempt 2 omitted the final H2 decision";
        let mut latest = failure.clone();
        latest.recovery = Some(RecoveryDecision {
            options: vec![],
            details: serde_json::json!({"prdRejectionEvidence":{"rules":latest_rule,"archiveError":archive_error}}),
        });
        db.execute(
            "UPDATE work SET error_json=? WHERE work_id=?",
            rusqlite::params![serde_json::to_string(&latest).unwrap(), work],
        )
        .unwrap();
        let mixed = failure_details(&db, &setup, Some(BassAckwardsPrdStatus::Finalizing)).unwrap();
        assert!(
            mixed.contains(&rule),
            "the earlier archived checks stay accessible"
        );
        assert!(mixed.contains(&path.to_string_lossy().to_string()));
        assert!(
            mixed.contains(archive_error),
            "the latest archive failure must remain visible beside an earlier archive"
        );
        assert!(
            mixed.contains(latest_rule),
            "the exhausted reply's checks cannot be replaced by an older reply"
        );
        assert!(!mixed.contains("PRIVATE BODY MUST STAY LOCAL"));
        std::fs::remove_file(path).unwrap();
        let fallback =
            failure_details(&db, &setup, Some(BassAckwardsPrdStatus::Finalizing)).unwrap();
        assert!(
            fallback.contains(&rule),
            "the complete stored error must remain available when no archive exists"
        );
    }
}
