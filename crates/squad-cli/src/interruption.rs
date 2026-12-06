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
    let known: f64 = charges
        .values()
        .flatten()
        .fold(0.0, |total, cost| total + cost);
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

/// Resolves on SIGINT or, on Unix, SIGTERM, so service managers and `kill` pause
/// durable work exactly as Ctrl+C does instead of leaving it mid-flight. The
/// handlers are installed when this is called, not when the future is first
/// polled, so a signal that arrives while the room is still opening is kept.
/// Create it once and pass it down; a second listener would miss that signal.
pub fn interrupted() -> impl std::future::Future<Output = std::io::Result<()>> {
    #[cfg(unix)]
    let terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate());
    #[cfg(unix)]
    let interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt());
    async move {
        #[cfg(unix)]
        {
            let (mut terminate, mut interrupt) = (terminate?, interrupt?);
            tokio::select! {
                _ = interrupt.recv() => Ok(()),
                _ = terminate.recv() => Ok(()),
            }
        }
        #[cfg(not(unix))]
        {
            tokio::signal::ctrl_c().await
        }
    }
}

/// Signal-handler fallback also works while a synchronous syscall blocks Tokio.
pub(crate) struct ForceExit {
    #[cfg(unix)]
    registrations: [signal_hook::SigId; 2],
    #[cfg(unix)]
    armed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl ForceExit {
    pub(crate) fn new() -> std::io::Result<Self> {
        #[cfg(unix)]
        {
            let armed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let registration = signal_hook::flag::register_conditional_shutdown(
                signal_hook::consts::SIGINT,
                130,
                armed.clone(),
            )?;
            // signal-hook guarantees action order. Arm in the handler after
            // testing the exit condition, even if the runtime cannot yet poll.
            let arm_registration =
                match signal_hook::flag::register(signal_hook::consts::SIGINT, armed.clone()) {
                    Ok(registration) => registration,
                    Err(error) => {
                        signal_hook::low_level::unregister(registration);
                        return Err(error);
                    }
                };
            Ok(Self {
                registrations: [registration, arm_registration],
                armed,
            })
        }
        #[cfg(not(unix))]
        {
            Ok(Self {})
        }
    }
    pub(crate) fn arm(&self) {
        #[cfg(unix)]
        self.armed.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}
impl Drop for ForceExit {
    fn drop(&mut self) {
        #[cfg(unix)]
        for registration in self.registrations {
            signal_hook::low_level::unregister(registration);
        }
    }
}
