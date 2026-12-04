//! Daily quota barriers survive closing and reopening the session.
use crate::Result;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::*;

pub fn active(db: &Connection, now: DateTime) -> Result<Option<DateTime>> {
    // Match the saved error to its earliest local work-state receipt. Retries
    // can clear completed_event_seq, so that column alone loses the anchor.
    let mut query = db.prepare("SELECT w.error_json, COALESCE((SELECT e.accepted_at FROM events e WHERE e.kind='work.state' AND json_extract(e.payload,'$.workId')=w.work_id AND json_extract(e.payload,'$.error')=json(w.error_json) ORDER BY e.seq LIMIT 1), (SELECT MIN(a.ended_at) FROM attempts a WHERE a.work_id=w.work_id)) FROM work w WHERE w.epoch=(SELECT epoch FROM room_meta) AND w.error_json IS NOT NULL AND (instr(w.error_json,'openrouter_free_tier_daily')>0 OR instr(w.error_json,'free-models-per-day')>0)")?;
    let errors = query
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(errors
        .iter()
        .filter_map(|(raw, received)| {
            let error = serde_json::from_str::<ErrorPayload>(raw).ok()?;
            let received = received
                .as_deref()
                .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok());
            received.map_or_else(
                || squad_protocol::free_quota::reset(&error),
                |at| squad_protocol::free_quota::reset_at(&error, at.timestamp_millis()),
            )
        })
        .filter(|reset| *reset > now)
        .max())
}

pub fn blocked(db: &Connection, model: &str, now: DateTime) -> Result<bool> {
    if active(db, now)?.is_none() {
        return Ok(false);
    }
    let pricing: Option<String> = db
        .query_row(
            "SELECT pricing_json FROM catalog WHERE slug=?",
            [model],
            |r| r.get(0),
        )
        .optional()?;
    Ok(pricing
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .as_ref()
        .is_some_and(pricing_is_free))
}

/// Paid variants are explicit, durable choices for this retained contest.
pub fn paid_binding(
    db: &Connection,
    contest: Option<ContestId>,
    model: &str,
) -> Result<Option<String>> {
    let Some(contest) = contest else {
        return Ok(None);
    };
    let raw: Option<String> = db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'", [contest.to_string()], |r| r.get(0)).optional()?;
    Ok(raw
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|map| map.get(model).and_then(|v| v.as_str()).map(str::to_owned)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn legacy_receipt_is_filtered_at_durable_local_time_even_after_reopen() {
        let path =
            std::env::temp_dir().join(format!("squad-quota-anchor-{}.sqlite", WorkId::new()));
        let received = 1_800_000_000_000_i64;
        let reset = received + 7 * 86_400_000;
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch("CREATE TABLE room_meta(epoch INTEGER); INSERT INTO room_meta VALUES(1); CREATE TABLE work(work_id TEXT,epoch INTEGER,error_json TEXT); CREATE TABLE events(seq INTEGER PRIMARY KEY,kind TEXT,payload TEXT,accepted_at TEXT); CREATE TABLE attempts(work_id TEXT,ended_at TEXT);").unwrap();
            let error = json!({"code":"RATE_LIMITED","text":"Daily free quota reached","retryable":false,"providerStatus":429,"providerMessage":json!({"error":{"message":"free-models-per-day","metadata":{"quota_reset_ms":reset}}}).to_string()});
            db.execute("INSERT INTO work VALUES('legacy',1,?)", [error.to_string()])
                .unwrap();
            db.execute(
                "INSERT INTO events(kind,payload,accepted_at) VALUES('work.state',?,?)",
                rusqlite::params![
                    json!({"workId":"legacy","error":error}).to_string(),
                    chrono::DateTime::from_timestamp_millis(received)
                        .unwrap()
                        .to_rfc3339()
                ],
            )
            .unwrap();
            assert_eq!(
                active(
                    &db,
                    chrono::DateTime::from_timestamp_millis(received).unwrap()
                )
                .unwrap(),
                None
            );
        }
        let db = Connection::open(&path).unwrap();
        assert_eq!(
            active(
                &db,
                chrono::DateTime::from_timestamp_millis(received + 6 * 86_400_000).unwrap()
            )
            .unwrap(),
            None
        );
        // A believable legacy reset remains valid with the same saved receipt.
        let raw: String = db
            .query_row("SELECT error_json FROM work", [], |r| r.get(0))
            .unwrap();
        let mut error: serde_json::Value = serde_json::from_str(&raw).unwrap();
        error["providerMessage"]=json!(json!({"error":{"message":"free-models-per-day","metadata":{"quota_reset_ms":received+86_400_000}}}).to_string());
        db.execute("UPDATE work SET error_json=?", [error.to_string()])
            .unwrap();
        db.execute(
            "UPDATE events SET payload=?",
            [json!({"workId":"legacy","error":error}).to_string()],
        )
        .unwrap();
        assert_eq!(
            active(
                &db,
                chrono::DateTime::from_timestamp_millis(received).unwrap()
            )
            .unwrap(),
            chrono::DateTime::from_timestamp_millis(received + 86_400_000)
        );
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
