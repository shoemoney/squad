//! Replace an unavailable model while retaining the step's logical role and inputs.
use super::*;
use rusqlite::{OptionalExtension, params};

pub(crate) fn try_next(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    id: EventId,
    work: &Work,
    failure: &ErrorPayload,
) -> Result<bool> {
    if !(failure.provider_status.is_some()
        || matches!(
            failure.code,
            ErrorCode::PROVIDER_TIMEOUT
                | ErrorCode::RATE_LIMITED
                | ErrorCode::PROVIDER_ERROR
                | ErrorCode::PROVIDER_NETWORK_ERROR
                | ErrorCode::CONTEXT_TOO_LARGE
                | ErrorCode::MODE_INVALID_OUTPUT
                | ErrorCode::JUDGE_INVALID_MODE_OUTPUT
                | ErrorCode::JUDGE_INVALID_VERDICT
        ))
    {
        return Ok(false);
    }
    let normalized = super::quota_pause::normalize(failure, group.accepted_at);
    let failure = &normalized;
    let quota_reset = squad_protocol::free_quota::reset_at(failure, group.accepted_at.timestamp_millis());
