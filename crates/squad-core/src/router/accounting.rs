//! Provider accounting may reconcile after completion fencing or room clear.
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{Result, StoreError};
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
    // A delayed generation lookup enters through the original executor's
    // accounting route. Locate the exact unresolved physical send before
    // applying its receipt to either ledger.
    if let Some(provider_id) = record.provider_request_id.as_deref()
        && let Some(receipt) = crate::admission::ProviderReceipt::from_record(record)
            .map_err(|_| StoreError::Unavailable)?
    {
        let explicit = record
            .provider_metadata
            .get(billing::NATIVE_SEND_START_ID_KEY)
            .and_then(serde_json::Value::as_str);
        let physical: Option<String> = db
            .query_row(
                "SELECT MIN(s.start_id) FROM admission_starts s JOIN attempts a
                ON a.work_id=s.generation_work_id AND a.attempt=s.generation_attempt
             WHERE a.work_id=?1 AND a.attempt=?2 AND s.provider_request_id=?3
               AND (?4 IS NULL OR s.start_id=?4)
               AND a.target=?5 AND a.context_id=?6 AND a.model=?7 AND s.day=?8
               AND s.state='unknown'
             HAVING COUNT(*)=1",
                params![
                    record.work_id.to_string(),
                    record.attempt,
                    provider_id,
                    explicit,
                    record.target.to_string(),
                    record.context_id.0,
                    record.model.as_str(),
                    record.day
                ],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = physical {
            crate::admission::settle_in(db, &id, &receipt).map_err(|_| StoreError::Unavailable)?;
        }
    }
    squad_store::accounting::reconcile(db, record)
}
