//! A funded job sequences physical calls only after Store acknowledges the last one.
use super::*;
use futures::StreamExt;
use squad_agents::openrouter::{
    EventStream, OpenRouterClient, ProviderFailureKind, StreamEvent, TransportError,
};
use tokio_util::sync::CancellationToken;

struct JobCleanup {
    owner: AdmissionOwner,
    run: String,
    job: String,
    fingerprint: String,
}
impl Drop for JobCleanup {
    fn drop(&mut self) {
        self.owner
            .release_job_later(self.run.clone(), self.job.clone(), self.fingerprint.clone());
    }
}

fn remap(event: &mut StreamEvent, number: u8) {
    match event {
        StreamEvent::AttemptStarted { attempt }
        | StreamEvent::Metadata { attempt, .. }
        | StreamEvent::Delta { attempt, .. }
        | StreamEvent::Finish { attempt, .. }
        | StreamEvent::Usage { attempt, .. }
        | StreamEvent::AttemptFailed { attempt, .. }
        | StreamEvent::Complete { attempt } => *attempt = number,
        _ => {}
    }
}

fn refusal(reason: Refusal, receipt_id: Option<String>) -> TransportError {
    TransportError::AdmissionRefused {
        code: reason.public_code(),
        message: reason.message().into(),
        receipt_id,
    }
}

fn retry_class(error: &TransportError) -> bool {
    matches!(
        error.failure_kind(),
        Some(
            ProviderFailureKind::UnsupportedParameters
                | ProviderFailureKind::ParameterCombinationRejected
                | ProviderFailureKind::RateLimited
                | ProviderFailureKind::InFlightBudget
        )
    ) || error.retryable() && matches!(error.http_status(), Some(500..=599))
}

impl AdmissionOwner {
    /// Consume exact, previously funded contracts. Completion ends the job;
    /// only a durably settled HTTP rejection can select another contract.
    pub fn stream_job(
        &self,
        job: FundedJob,
        client: &OpenRouterClient,
        cancel: CancellationToken,
    ) -> Result<EventStream, Refusal> {
        if job.calls.is_empty() || job.calls.len() > usize::from(u8::MAX) {
            return Err(Refusal::InvalidQuote);
        }
        let owner = self.clone();
        let client = client.clone();
        // Construct outside the generator so dropping an unpolled stream also
        // releases its unused funding through the serialized cleanup owner.
        let cleanup = JobCleanup {
            owner: owner.clone(),
            run: job.run_id.clone(),
            job: job.job_id.clone(),
            fingerprint: job.fingerprint.clone(),
        };
        Ok(Box::pin(async_stream::stream! {
            let _cleanup = cleanup;
            for (index, contract) in job.calls.into_iter().enumerate() {
                let number = (index + 1) as u8;
                if cancel.is_cancelled() {
                    yield StreamEvent::AttemptFailed { attempt: number, error: TransportError::Cancelled };
                    return;
                }
                let run_id = job.run_id.clone();
                let job_id = job.job_id.clone();
                let fingerprint = job.fingerprint.clone();
                let policy = owner.policy_snapshot();
                let admitted = owner.store.call(move |db| {
                    let result = (|| -> Result<AdmissionDecision, Refusal> {
                        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
                        let saved: String = tx.query_row(
                            "SELECT fingerprint FROM admission_jobs WHERE run_id=? AND job_id=?",
                            params![run_id, job_id], |r| r.get(0),
                        ).map_err(storage)?;
                        if saved != fingerprint { return Err(Refusal::InvalidQuote); }
                        let mut run = RunBudget { id: run_id };
                        let current = contract.clone().rebuild(&tx)?;
                        if current.quote() != contract.quote() {
                            let decision = review(
                                &tx, &run, &job_id, current.quote().clone(),
                                ApprovalReason::ChangedQuote,
                            )?;
                            tx.commit().map_err(storage)?;
                            return Ok(decision);
                        }
                        let decision = decide_admission_in(
                            &tx, &mut run, AdmissionRequest::Invocation(contract), &policy, None,
                        );
                        if let AdmissionDecision::Run(permit) = &decision {
                            let changed = tx.execute(
                                "UPDATE admission_starts SET attempt_no=? WHERE start_id=? AND state='prepared'",
                                params![number, permit.id],
                            ).map_err(storage)?;
                            if changed != 1 { return Err(Refusal::InvalidDailyState); }
                        }
                        tx.commit().map_err(storage)?;
                        Ok(decision)
                    })();
                    Ok(result)
                });
                let permit = match admitted {
                    Ok(Ok(AdmissionDecision::Run(permit))) => permit,
                    Ok(Ok(AdmissionDecision::NeedsApproval { review, .. })) => {
                        yield StreamEvent::AttemptFailed {
                            attempt: number,
                            error: refusal(Refusal::ApprovalRequired, Some(review.receipt_id().to_owned())),
                        };
                        return;
                    }
                    Ok(Ok(AdmissionDecision::Refuse(reason))) | Ok(Err(reason)) => {
                        yield StreamEvent::AttemptFailed { attempt: number, error: refusal(reason, None) };
                        return;
                    }
                    Err(_) => {
                        yield StreamEvent::AttemptFailed {
                            attempt: number, error: refusal(Refusal::InvalidDailyState, None),
                        };
                        return;
                    }
                };
                let start_id = permit.id.clone();
                let mut stream = owner.stream(permit, &client, cancel.clone());
                let mut eligible = false;
                while let Some(mut event) = stream.next().await {
                    remap(&mut event, number);
                    let complete = matches!(event, StreamEvent::Complete { .. });
                    let failed = if let StreamEvent::AttemptFailed { error, .. } = &event {
                        eligible = retry_class(error);
                        true
                    } else { false };
                    // The single-call observer has saved settlement before
                    // returning this event. A consumer can change policy here.
                    yield event;
                    if complete { return; }
                    if failed { break; }
                }
                drop(stream);
                if !eligible { return; }
                // Neither an emitted event nor a caller acknowledgement is
                // evidence: consult the actual durable owner Store.
                let settled = owner.store.call(move |db| {
                    db.query_row(
                        "SELECT state='settled' AND estimated=0 AND outcome_status IS NOT NULL FROM admission_starts WHERE start_id=?",
                        [start_id], |r| r.get::<_, bool>(0),
                    ).map_err(Into::into)
                });
                match settled {
                    Ok(true) => {}
                    Ok(false) => return,
                    Err(_) => {
                        yield StreamEvent::AttemptFailed {
                            attempt: number,
                            error: TransportError::AccountingFailed {
                                message: "The saved rejection could not be checked. Reopen for recovery (recommended), reconcile billing, or stop.".into(),
                            },
                        };
                        return;
                    }
                }
            }
        }))
    }
}
