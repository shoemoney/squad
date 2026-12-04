//! Daily quota barriers survive closing and reopening the session.
use crate::Result;
use rusqlite::{Connection, OptionalExtension};
use squad_protocol::*;

pub fn active(db: &Connection, now: DateTime) -> Result<Option<DateTime>> {
    let mut query = db.prepare("SELECT error_json FROM work WHERE epoch=(SELECT epoch FROM room_meta) AND error_json IS NOT NULL AND (instr(error_json,'openrouter_free_tier_daily')>0 OR instr(error_json,'free-models-per-day')>0)")?;
    let errors = query
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(errors
        .iter()
        .filter_map(|raw| serde_json::from_str::<ErrorPayload>(raw).ok())
        .filter_map(|error| squad_protocol::free_quota::reset(&error))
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
