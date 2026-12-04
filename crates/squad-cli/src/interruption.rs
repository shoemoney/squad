//! CLI interruption uses durable /stop and reports committed, non-final charges.
use crate::{
    output::Output,
    room_api::{RoomApi, RoomError},
};
use serde_json::json;
use squad_protocol::*;
use std::collections::BTreeMap;

pub async fn stop_and_report<R: RoomApi>(
    room: &R,
    start: Option<Cursor>,
    request_id: EventId,
    output: &mut Output<'_>,
) -> Result<u8, RoomError> {
    let result = room
        .submit(Request::Stop {
            request_id: EventId::new(),
            target: None,
        })
        .await;
    let stopped = !matches!(&result, RequestResult::Rejected { error, .. } if error.code != ErrorCode::NOTHING_TO_STOP);
    let events = crate::send::recent_events(room, start).await?;
    let state = room.state().await;
    let mut charges = BTreeMap::new();
    for event in events
        .into_iter()
        .filter(|event| R::relevant(&state, request_id, event))
    {
        match event.content {
            // A leased attempt may reach the provider before a running event or
            // usage record is committed. Stop's terminal work event retains its
            // positive attempt ordinal; treat its absent receipt as unknown.
            EnvelopePayload::WorkState(work) if work.attempt > 0 => {
                charges.entry((work.work_id, work.attempt)).or_insert(None);
            }
            EnvelopePayload::UsageRecord(record) => {
                charges.insert(
                    (record.work_id, record.attempt),
                    record.usage.and_then(|usage| usage.cost_usd),
                );
            }
            _ => {}
        }
    }
    let known: f64 = charges.values().flatten().sum();
    let unknown = charges.values().filter(|cost| cost.is_none()).count();
    let check = "squad -r export room --json";
    let message = if stopped {
        "Stopped durably; completed work is saved."
    } else {
        "The durable stop could not be confirmed; saved work may resume when reopened."
    };
    let written = if output.json {
        output.record(json!({"type":"usage.total","interrupted":true,"stopped":stopped,
            "calls":charges.len(),"knownCostUsd":known,"unknownCostCalls":unknown,
            "chargesFinal":false,"checkCommand":check,
            "message":format!("{message} Late charges may still arrive. Check later (recommended): {check}; retain the same --data-dir/--resume selection. Review provider usage: compare its final invoice. Leave: completed work remains saved.")}))
    } else if !output.quiet {
        writeln!(
            output.stdout,
            "{message}\nCharged (known): ${known:.6}; unknown/not-final calls: {unknown}. Late charges may still arrive.\nCheck later (recommended): {check}; retain the same --data-dir/--resume selection.\nReview provider usage: compare its final invoice.\nLeave: completed work remains saved."
        )
    } else {
        Ok(())
    };
    written.map_err(|_| RoomError {code:ErrorCode::NOT_READY,message:"Could not write cancellation charges; saved events remain available with squad export room.".into(),retryable:false})?;
    if let RequestResult::Rejected { error, .. } = result
        && error.code != ErrorCode::NOTHING_TO_STOP
    {
        output
            .error(None, error.code, error.text.as_str(), error.retryable)
            .map_err(|_| RoomError {
                code: ErrorCode::NOT_READY,
                message: "Could not write stop diagnostic.".into(),
                retryable: false,
            })?;
    }
    Ok(130)
}
