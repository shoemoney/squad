//! Isolated member contexts for explicitly requested result follow-ups.
use rusqlite::Connection;
use squad_protocol::*;
use squad_store::Result;
pub fn enabled(db: &Connection, contest: ContestId) -> Result<bool> {
    Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM contest_private_maps WHERE contest_id=? AND scope_key='followup.fresh')", [contest.to_string()], |r|r.get(0))?)
}
pub fn mark(db: &Connection, contest: ContestId) -> Result<()> {
    squad_store::contest_steps::private_map(
        db,
        contest,
        "followup.fresh",
        &serde_json::json!({"fresh":true}),
    )
}
pub fn context(db: &Connection, contest: ContestId, nick: &MemberNick) -> Result<ContextId> {
    Ok(if enabled(db, contest)? {
        ContextId(format!("contest:{contest}:followup:{nick}"))
    } else {
        ContextId(nick.to_string())
    })
}
