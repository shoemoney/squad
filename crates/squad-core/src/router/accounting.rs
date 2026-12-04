//! Provider accounting may reconcile after completion fencing or room clear.
use rusqlite::{Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError};
pub(super) struct NativeAccountSource {
    pub(super) id: String,
    pub(super) day: String,
    state: String,
}

fn source_mismatch() -> StoreError {
    StoreError::Domain(
        ErrorCode::INVALID_STATE_TRANSITION,
        "Accounting receipt does not identify one physical send for this work",
    )
}

/// Resolve the billing day and correction baseline before Account snapshots the
/// ledger. An explicit source selects a row, but cannot override its identity.
pub(super) fn native_source(
    db: &Transaction<'_>,
    record: &UsageRecord,
) -> Result<Option<NativeAccountSource>> {
    let explicit = record
        .provider_metadata
        .get(billing::NATIVE_SEND_START_ID_KEY)
        .map(|value| {
            value
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or_else(source_mismatch)
        })
        .transpose()?;
    let provider_id = record.provider_request_id.as_deref();
    if explicit.is_none() && provider_id.is_none() {
        return Ok(None);
    }
    let mut query = db.prepare(
        "SELECT s.start_id,s.day,s.state FROM admission_starts s
         JOIN attempts a ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt
         WHERE a.work_id=?1 AND a.attempt=?2
           AND (?3 IS NULL OR s.start_id=?3)
           AND (?4 IS NULL OR s.provider_request_id=?4)
           AND a.target=?5 AND a.context_id=?6 AND a.model=?7
           AND a.debate_id IS ?8 AND a.case_id IS ?9 AND a.contest_id IS ?10
           AND (s.state IN ('sending','unknown','settled') OR s.start_id=?3) LIMIT 2",
    )?;
    let mut sources = query.query_map(
        params![
            record.work_id.to_string(),
            record.attempt,
            explicit,
            provider_id,
            record.target.to_string(),
            record.context_id.0,
            record.model.as_str(),
            record.debate_id.map(|id| id.to_string()),
            record.case_id.map(|id| id.to_string()),
            record.contest_id.map(|id| id.to_string()),
        ],
        |row| {
            Ok(NativeAccountSource {
                id: row.get(0)?,
                day: row.get(1)?,
                state: row.get(2)?,
            })
        },
    )?;
    let source = sources.next().transpose()?;
    if sources.next().transpose()?.is_some() {
        return Err(source_mismatch());
    }
    if source.is_none() {
        if explicit.is_some()
            || db.query_row(
                "SELECT EXISTS(SELECT 1 FROM admission_starts
                            WHERE generation_work_id=? AND generation_attempt=?)",
                params![record.work_id.to_string(), record.attempt],
                |row| row.get::<_, bool>(0),
            )?
        {
            return Err(source_mismatch());
        }
    }
    Ok(source)
}

pub fn reconcile(db: &Transaction<'_>, owner: &ExecutorKey, record: &UsageRecord) -> Result<()> {
    let owns = match owner {
        ExecutorKey::Member(nick) => {
            record.target == Target::Member(nick.clone())
                && (record.context_id.0 == nick.as_str()
                    || record
                        .context_id
                        .0
                        .strip_prefix("followup:")
                        .and_then(|tail| tail.strip_suffix(&format!(":{nick}")))
                        .is_some_and(|id| id.parse::<EventId>().is_ok())
                    || record.contest_id.is_some_and(|contest| {
                        record
                            .context_id
                            .0
                            .starts_with(&format!("contest:{contest}:"))
                            && record.context_id.0.ends_with(&format!(":{nick}"))
                    }))
        }
        ExecutorKey::Case(case) => {
            record.target == Target::Judge
                && record.case_id == Some(*case)
                && record.context_id.0 == format!("judge:{case}")
        }
    };
    if !owns {
        return Err(StoreError::Domain(
            ErrorCode::PRODUCER_FORBIDDEN,
            "Accounting belongs to another executor",
        ));
    }
    let Some(source) = native_source(db, record)? else {
        return squad_store::accounting::reconcile(db, record);
    };
    if matches!(source.state.as_str(), "prepared" | "abandoned") {
        // A final-gate refusal can produce a local zero in the legacy
        // renderer. It carries no provider evidence or spending authority.
        return if record.provider_request_id.is_none()
            && billing::reported_cost_usd(record).is_none_or(|cost| cost == 0.0)
        {
            Ok(())
        } else {
            Err(source_mismatch())
        };
    }
    let mut normalized = record.clone();
    normalized.day.clone_from(&source.day);
    normalized.provider_metadata.insert(
        billing::NATIVE_SEND_START_ID_KEY.into(),
        serde_json::json!(source.id),
    );
    if let Some(receipt) = crate::admission::ProviderReceipt::from_record(&normalized)
        .map_err(|_| StoreError::Unavailable)?
    {
        let settlement = crate::admission::settle_in(db, &source.id, &receipt)
            .map_err(|_| StoreError::Unavailable)?;
        // Known evidence can be replayed after settlement has moved on.
        if settlement.counted_micros != receipt.cost_micros() {
            return Ok(());
        }
        normalized.estimated_cost_usd = None;
    }
    squad_store::accounting::reconcile(db, &normalized)
}
