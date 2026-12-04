//! Observable participant gates for the two owned planning stages.
use super::*;
use rusqlite::{OptionalExtension, params};
const SCOPE: &str = "owned.participants.wait";

fn projection(
    db: &rusqlite::Connection,
    members: &[Nick],
    nancy: bool,
    now: DateTime,
) -> Result<(bool, String, Vec<String>)> {
    let mut query = db.prepare("SELECT work_id,target,status,execution_deadline FROM work WHERE kind='reply' AND held_by_contest_id IS NULL AND status IN ('queued','running') AND target IN (SELECT value FROM json_each(?1)) AND (?2=0 OR (step_id IS NULL AND json_type(scheduling_meta,'$.openModeDormant') IS NULL)) ORDER BY target,trigger_event_seq")?;
    let rows = query
        .query_map(params![serde_json::to_string(members)?, nancy], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let labels = rows
        .iter()
        .map(|(_, target, status, deadline)| {
            let deadline = deadline
                .as_deref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok());
            let detail = match deadline {
                Some(at) if at.with_timezone(&chrono::Utc) <= now => {
                    "overdue; awaiting settlement".into()
                }
                Some(at) => format!(
                    "deadline {}",
                    at.with_timezone(&chrono::Local).format("%H:%M:%S %Z")
                ),
                None => "not started".into(),
            };
            format!("{target} ({status}; {detail})")
        })
        .collect::<Vec<_>>();
    Ok((
        rows.is_empty(),
        serde_json::to_string(&(rows, &labels))?,
        labels,
    ))
}
fn previous(db: &rusqlite::Connection, contest: ContestId) -> Result<Option<String>> {
    Ok(db.query_row("SELECT json_extract(map_json,'$.signature') FROM contest_private_maps WHERE contest_id=? AND scope_key=?",params![contest.to_string(),SCOPE],|r|r.get(0)).optional()?)
}
/// Wake once to publish changed blockers; an unchanged wait must not spin.
pub(super) fn needs_advance(
    db: &rusqlite::Connection,
    contest: ContestId,
    members: &[Nick],
    nancy: bool,
) -> Result<bool> {
    let (empty, signature, _) = projection(db, members, nancy, chrono::Utc::now())?;
    Ok(empty || previous(db, contest)?.as_deref() != Some(&signature))
}
pub(super) fn participants(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    id: EventId,
    contest: ContestId,
    members: &[Nick],
    nancy: bool,
) -> Result<bool> {
    let (empty, signature, labels) = projection(tx, members, nancy, group.accepted_at)?;
    if empty {
        tx.execute(
            "DELETE FROM contest_private_maps WHERE contest_id=? AND scope_key=?",
            params![contest.to_string(), SCOPE],
        )?;
        return Ok(false);
    }
    if previous(tx, contest)?.as_deref() != Some(&signature) {
        tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES(?,?,?) ON CONFLICT(contest_id,scope_key) DO UPDATE SET map_json=excluded.map_json",params![contest.to_string(),SCOPE,serde_json::json!({"signature":signature}).to_string()])?;
        group.push(
            tx,
            envelope(
                id,
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::SystemNotice(SystemNotice {
                    code: Text::new("PARTICIPANTS_WAIT").expect("notice"),
                    text: Text::diagnostic(format!(
                        "Waiting for earlier replies (No overall time limit): {}. /stop cancels.",
                        labels.join(", ")
                    )),
                    work_id: None,
                    debate_id: None,
                    case_id: None,
                    contest_id: Some(contest),
                }),
            ),
        )?;
    }
    Ok(true)
}
