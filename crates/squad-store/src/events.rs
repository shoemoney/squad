//! Durable replay returns whole commit groups, including when the target limit is small.
use crate::{Result, error::decode};
use rusqlite::{Connection, OptionalExtension, params};
use squad_protocol::*;
pub fn by_id(db: &Connection, id: EventId) -> Result<Option<CommittedEnvelope>> {
    let seq = db
        .query_row("SELECT seq FROM events WHERE id=?", [id.to_string()], |r| {
            r.get(0)
        })
        .optional()?;
    seq.map(|seq| at(db, seq)).transpose()
}
const EVENT_JSON: &str = "json_object('version',version,'id',id,'roomId',room_id,'correlationId',correlation_id,'causationId',causation_id,'sender',sender,'recipients',json(recipients),'createdAt',created_at,'seq',CAST(seq AS TEXT),'acceptedAt',accepted_at,'commitIndex',commit_index,'commitSize',commit_size,'kind',kind,'payload',json(payload))";

fn decode_event(value: String, start: i64) -> Result<CommittedEnvelope> {
    let event: CommittedEnvelope = decode(value)?;
    if event
        .commit
        .seq
        .get()
        .checked_sub(i64::from(event.commit.commit_index))
        != Some(start)
    {
        return Err(invalid_group());
    }
    commit_end(
        event.commit.seq.get(),
        event.commit.commit_index,
        event.commit.commit_size,
    )?;
    Ok(event)
}

pub fn at(db: &Connection, seq: i64) -> Result<CommittedEnvelope> {
    let (value, start) = db.query_row(
        &format!("SELECT {EVENT_JSON},commit_start_seq FROM events WHERE seq=?"),
        [seq],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
    )?;
    decode_event(value, start)
}

pub fn page(
    db: &Connection,
    after: Option<Cursor>,
    limit: usize,
) -> Result<Vec<CommittedEnvelope>> {
    let (next, floor): (i64, Option<i64>) = db.query_row(
        "SELECT next_event_seq,replay_floor FROM room_meta",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let after = after.map_or(0, Cursor::get);
    if after >= next {
        return Err(crate::StoreError::Domain(
            ErrorCode::CURSOR_INVALID,
            "Cursor is ahead of the room",
        ));
    }
    if floor.is_some_and(|floor| after != 0 && after < floor) {
        return Err(crate::StoreError::Domain(
            ErrorCode::CURSOR_EXPIRED,
            "Cursor belongs to cleared history",
        ));
    }
    if limit == 0 {
        return Ok(Vec::new());
    }
    let mut statement =
        db.prepare("SELECT seq,commit_start_seq,commit_size FROM events WHERE seq>? ORDER BY seq")?;
    let rows = statement.query_map([after], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })?;
    let mut end = after;
    let mut start = None;
    for row in rows {
        let (seq, group, size) = row?;
        start.get_or_insert(group);
        end = group_end(group, size)?;
        if seq < group || seq > end {
            return Err(invalid_group());
        }
        if seq.saturating_sub(after) >= i64::try_from(limit).unwrap_or(i64::MAX) {
            break;
        }
    }
    let expected = after.saturating_add(1).max(floor.unwrap_or(1));
    let Some(start) = start else {
        return if expected < next {
            Err(invalid_group())
        } else {
            Ok(Vec::new())
        };
    };
    // Deleted whole groups have no surviving sibling to validate. The durable
    // counter and clear floor distinguish a missing prefix/tail from valid EOF.
    if start > expected {
        return Err(invalid_group());
    }
    complete_range(db, start, end)
}

// Validate the complete selected range before returning any events. A locally
// valid row cannot establish that its siblings survived or agree on the group.
fn complete_range(db: &Connection, start: i64, end: i64) -> Result<Vec<CommittedEnvelope>> {
    let mut query = db.prepare(&format!(
        "SELECT {EVENT_JSON},commit_start_seq FROM events WHERE seq BETWEEN ? AND ? ORDER BY seq"
    ))?;
    let mut events = Vec::new();
    let mut expected = start;
    let mut index = 0;
    let mut size = 0;
    for row in query.query_map(params![start, end], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })? {
        let (value, group_start) = row?;
        let event = decode_event(value, group_start)?;
        let seq = event.commit.seq.get();
        if seq != expected {
            return Err(invalid_group());
        }
        if index == 0 {
            size = event.commit.commit_size;
        }
        if event.commit.commit_index != index || event.commit.commit_size != size {
            return Err(invalid_group());
        }
        index += 1;
        if index == size {
            index = 0;
        }
        events.push(event);
        expected = seq.saturating_add(1);
    }
    if index != 0 || events.last().map(|event| event.commit.seq.get()) != Some(end) {
        return Err(invalid_group());
    }
    Ok(events)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Boundaries {
    pub high_water: Option<Cursor>,
    pub replay_floor: Option<Cursor>,
}
/// Snapshot callers use a read transaction to hold this boundary across pages.
pub fn boundaries(db: &Connection) -> Result<Boundaries> {
    let (high, floor): (Option<i64>, Option<i64>) = db.query_row(
        "SELECT (SELECT MAX(seq) FROM events),replay_floor FROM room_meta",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(Boundaries {
        high_water: high
            .map(Cursor::new)
            .transpose()
            .map_err(crate::error::invalid)?,
        replay_floor: floor
            .map(Cursor::new)
            .transpose()
            .map_err(crate::error::invalid)?,
    })
}

#[derive(Debug)]
pub enum ReplayError {
    Store(crate::StoreError),
    Cursor {
        code: ErrorCode,
        earliest_cursor: Option<Cursor>,
    },
}
impl From<crate::StoreError> for ReplayError {
    fn from(value: crate::StoreError) -> Self {
        Self::Store(value)
    }
}
/// Validate an untrusted API cursor and preserve the explicit-reset boundary.
/// The optional high water must be a complete commit boundary, captured after
/// subscribing to the live feed. Groups crossing that boundary are not emitted.
pub fn replay(
    db: &Connection,
    after: Option<&str>,
    through: Option<Cursor>,
    limit: usize,
) -> std::result::Result<Vec<CommittedEnvelope>, ReplayError> {
    let invalid = || ReplayError::Cursor {
        code: ErrorCode::CURSOR_INVALID,
        earliest_cursor: None,
    };
    let after = after
        .map(|s| {
            serde_json::from_value::<Cursor>(serde_json::Value::String(s.into()))
                .map_err(|_| invalid())
        })
        .transpose()?;
    let bounds = boundaries(db)?;
    if after.is_some_and(|c| bounds.high_water.is_none_or(|high| c > high)) {
        return Err(invalid());
    }
    if after.is_some_and(|c| bounds.replay_floor.is_some_and(|floor| c < floor)) {
        return Err(ReplayError::Cursor {
            code: ErrorCode::CURSOR_EXPIRED,
            earliest_cursor: bounds.replay_floor,
        });
    }
    if through.is_some_and(|c| {
        bounds.high_water.is_none_or(|high| c > high) || after.is_some_and(|a| a > c)
    }) {
        return Err(invalid());
    }
    let events = page(db, after, limit)?;
    let mut retained = Vec::new();
    for event in events {
        let end = commit_end(
            event.commit.seq.get(),
            event.commit.commit_index,
            event.commit.commit_size,
        )?;
        if through.is_none_or(|through| end <= through.get()) {
            retained.push(event);
        }
    }
    Ok(retained)
}

/// Backward transcript paging, still returned in ascending order and with complete groups.
pub fn before(
    db: &Connection,
    before: Option<Cursor>,
    limit: usize,
) -> Result<Vec<CommittedEnvelope>> {
    if limit == 0 {
        return Ok(Vec::new());
    }
    let bounds = boundaries(db)?;
    if before.is_some_and(|c| {
        bounds
            .high_water
            .is_none_or(|high| c.get() > high.get().saturating_add(1))
    }) {
        return Err(crate::StoreError::Domain(
            ErrorCode::CURSOR_INVALID,
            "Cursor is ahead of the room",
        ));
    }
    if before.is_some_and(|c| bounds.replay_floor.is_some_and(|floor| c < floor)) {
        return Err(crate::StoreError::Domain(
            ErrorCode::CURSOR_EXPIRED,
            "Cursor belongs to cleared history",
        ));
    }
    let (next, floor): (i64, Option<i64>) = db.query_row(
        "SELECT next_event_seq,replay_floor FROM room_meta",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let floor = floor.unwrap_or(1);
    let end = before.map_or(next, Cursor::get);
    let start: Option<i64> = db.query_row("SELECT MIN(commit_start_seq) FROM (SELECT commit_start_seq FROM events WHERE seq<?1 ORDER BY seq DESC LIMIT ?2)",params![end,i64::try_from(limit).unwrap_or(i64::MAX)],|r|r.get(0))?;
    let Some(start) = start else {
        return if end > floor {
            Err(invalid_group())
        } else {
            Ok(Vec::new())
        };
    };
    let earlier: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM events WHERE seq<?)",
        [start],
        |row| row.get(0),
    )?;
    if !earlier && start > floor {
        return Err(invalid_group());
    }
    // A cursor inside a group requests that entire group, including its tail.
    let (last_start, last_size): (i64, i64) = db.query_row(
        "SELECT commit_start_seq,commit_size FROM events WHERE seq<? ORDER BY seq DESC LIMIT 1",
        [end],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let last = group_end(last_start, last_size)?;
    if last < end.saturating_sub(1) {
        return Err(invalid_group());
    }
    complete_range(db, start, last)
}

/// Tracks only the last complete durable group. Ephemeral items never advance it.
/// Subscribe before creating this reader; on lag call catch_up and discard chunks.
#[derive(Default)]
pub struct FeedReplay {
    pub after: Option<Cursor>,
}
impl FeedReplay {
    pub fn catch_up(
        &mut self,
        db: &Connection,
        limit: usize,
    ) -> std::result::Result<Vec<CommittedEnvelope>, ReplayError> {
        let after = self.after.map(|c| c.get().to_string());
        let events = replay(db, after.as_deref(), boundaries(db)?.high_water, limit)?;
        if let Some(last) = events.last() {
            self.after = Some(last.commit.seq);
        }
        Ok(events)
    }
}

fn invalid_group() -> crate::StoreError {
    crate::StoreError::Domain(
        ErrorCode::INVALID_REFERENCE,
        "Saved event commit group has invalid or overflowing bounds",
    )
}
fn group_end(start: i64, size: i64) -> Result<i64> {
    if start <= 0 || size <= 0 || size > i64::from(u32::MAX) {
        return Err(invalid_group());
    }
    start.checked_add(size - 1).ok_or_else(invalid_group)
}
fn commit_end(seq: i64, index: u32, size: u32) -> Result<i64> {
    if index >= size {
        return Err(invalid_group());
    }
    let start = seq
        .checked_sub(i64::from(index))
        .ok_or_else(invalid_group)?;
    group_end(start, i64::from(size))
}

#[cfg(test)]
mod group_tests {
    #[test]
    fn commit_end_rejects_zero_underflow_and_overflow() {
        for (seq, index, size) in [(1, 0, 0), (1, 1, 1), (1, 2, 3), (i64::MAX, 0, 2)] {
            assert!(
                super::commit_end(seq, index, size)
                    .unwrap_err()
                    .to_string()
                    .contains("commit group")
            );
        }
        assert_eq!(super::commit_end(1, 0, 1).unwrap(), 1);
        assert_eq!(super::commit_end(i64::MAX, 0, 1).unwrap(), i64::MAX);
        assert_eq!(super::commit_end(i64::MAX, 1, 2).unwrap(), i64::MAX);
    }
}
