//! Private durable mode snapshots. Executor reads use frozen history capabilities.
use crate::Result;
use rusqlite::{Connection, params};
use serde::{Serialize, de::DeserializeOwned};
use squad_protocol::negative_nancy::*;
use squad_protocol::*;
pub fn insert(db: &Connection, setup: &NegativeNancySetup) -> Result<()> {
    db.execute(
        "INSERT INTO negative_nancy_runs(contest_id,setup_json) VALUES(?,?)",
        params![setup.contest_id.to_string(), serde_json::to_string(setup)?],
    )?;
    Ok(())
}
pub fn setup(db: &Connection, id: ContestId) -> Result<NegativeNancySetup> {
    read(db, id, "setup_json")
}
fn read<T: DeserializeOwned>(db: &Connection, id: ContestId, column: &str) -> Result<T> {
    let raw: String = db.query_row(
        &format!("SELECT {column} FROM negative_nancy_runs WHERE contest_id=?"),
        [id.to_string()],
        |r| r.get(0),
    )?;
    Ok(serde_json::from_str(&raw)?)
}
pub fn ballot(
    db: &Connection,
    id: ContestId,
    nick: &str,
    stage: &str,
    body: &impl Serialize,
    seq: Cursor,
) -> Result<()> {
    db.execute(
        "INSERT INTO negative_nancy_ballots VALUES(?,?,?,?,?)",
        params![
            id.to_string(),
            nick,
            stage,
            serde_json::to_string(body)?,
            seq.get()
        ],
    )?;
    Ok(())
}
pub fn ballots<T: DeserializeOwned>(
    db: &Connection,
    id: ContestId,
    stage: &str,
) -> Result<Vec<(String, T)>> {
    let mut q=db.prepare("SELECT nick,body FROM negative_nancy_ballots WHERE contest_id=? AND stage=? ORDER BY event_seq")?;
    let rows = q
        .query_map(params![id.to_string(), stage], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(n, b)| Ok((n, serde_json::from_str(&b)?)))
        .collect()
}
/// Reuse the same private draw and already committed pool after reopening.
pub fn state(db: &Connection, id: ContestId) -> Result<NegativeNancyState> {
    let raw: String = db.query_row(
        "SELECT state_json FROM contests WHERE contest_id=? AND kind='negative_nancy'",
        [id.to_string()],
        |r| r.get(0),
    )?;
    crate::error::decode_state(&raw, NegativeNancyState::validate)
}
