//! Private serial workers. Durable work is authoritative; mailbox items are hints.
use crate::accounting::acknowledged;
use squad_protocol::*;
use std::{collections::BTreeSet, future::Future, pin::Pin, sync::Arc, time::Duration};
use tokio_util::sync::CancellationToken;

pub type ExecutionFuture<'a> = Pin<Box<dyn Future<Output = Result<(), ReaderError>> + Send + 'a>>;
pub trait WorkExecutor: Send + Sync {
    /// Normally the supplied grant has started its provider-call attempt.
    /// Executors opting into admission after rendering must start it before sending.
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a>;
    /// Defer unsized admission until the final request has been rendered.
    /// The executor must submit its exact input bound before provider execution.
    fn admission_after_render(&self, _grant: &ExecutionGrant) -> bool {
        false
    }
    /// Estimated prompt tokens of the request this grant would send, using the
    /// same estimator as the context-fit check. `None` makes dispatch reserve the
    /// worst case the context window admits.
    fn estimate_input<'a>(
        &'a self,
        _context: &'a AgentContext,
        _grant: &'a ExecutionGrant,
    ) -> Pin<Box<dyn Future<Output = Option<u64>> + Send + 'a>> {
        Box::pin(async { None })
    }
}
pub fn spawn(
    context: AgentContext,
    executor: Arc<dyn WorkExecutor>,
) -> tokio::task::JoinHandle<Result<(), ReaderError>> {
    tokio::spawn(run(context, executor))
}
async fn presence(
    context: &AgentContext,
    status: PresenceStatus,
    work_id: Option<WorkId>,
    depth: usize,
) -> Result<(), ReaderError> {
    if let ExecutorKey::Member(nick) = &context.executor {
        acknowledged(
            context
                .submit
                .submit(ExecutorRequest::Presence(Presence {
                    nick: nick.clone(),
                    status: status.clone(),
                    work_id,
                    queue_depth: u32::try_from(depth.min(constants::AGENT_QUEUE_DEPTH))
                        .unwrap_or(u32::MAX),
                    error_code: (status == PresenceStatus::Error)
                        .then_some(ErrorCode::PROVIDER_ERROR),
                    observed_at: chrono::Utc::now(),
                }))
                .await,
        )?;
    }
    Ok(())
}
/// Presence without an active assignment cannot create a work failure. Keep its
/// full rejection in diagnostics; only a real store outage stops the worker.
async fn passive_presence(
    context: &AgentContext,
    status: PresenceStatus,
    depth: usize,
) -> Result<(), ReaderError> {
    match presence(context, status, None, depth).await {
        Err(error @ ReaderError::StoreUnavailable { .. }) => Err(error),
        Err(ReaderError::SubmissionRejected { error }) => {
            tracing::warn!(?error, "Presence without active work rejected");
            Ok(())
        }
        Ok(())
        | Err(
            ReaderError::StaleWork
            | ReaderError::Forbidden
            | ReaderError::NotFound
            | ReaderError::NotRunnable,
        ) => Ok(()),
    }
}

pub async fn start_attempt(
    context: &AgentContext,
    grant: &ExecutionGrant,
    attempt: u32,
) -> Result<ExecutionGrant, ReaderError> {
    start_attempt_sized(context, grant, attempt, None).await
}
/// Start an attempt whose dispatch reservation is sized from `input_tokens`.
pub async fn start_attempt_sized(
    context: &AgentContext,
    grant: &ExecutionGrant,
    attempt: u32,
    input_tokens: Option<u64>,
) -> Result<ExecutionGrant, ReaderError> {
    match context
        .submit
        .submit(ExecutorRequest::StartAttempt {
            work_id: grant.work.work_id,
            attempt,
            fence: grant.fence,
            input_tokens,
        })
        .await
    {
        RequestResult::Internal(InternalResult::Started(started))
            if started.owner == context.executor
                && started.work.work_id == grant.work.work_id
                && started.work.attempt == attempt
                && started.epoch == grant.epoch
                && started.fence == grant.fence
                && started.binding == grant.binding =>
        {
            Ok(started)
        }
        // A budget refusal is a truthful, typed cause. Surface it so the caller
        // (and the worker) fail the work with it instead of calling it stale.
        RequestResult::Rejected { error, .. }
            if error.code == ErrorCode::COST_EXCEEDED_APPROVAL =>
        {
            Err(ReaderError::SubmissionRejected {
                error: Box::new(error),
            })
        }
        _ => Err(ReaderError::StaleWork),
    }
}
struct PresenceObserver {
    inner: Arc<dyn ExecutorSubmit>,
    status: Arc<std::sync::Mutex<PresenceStatus>>,
    /// Attempts for which an accounting record was submitted. An executor submits
    /// one immediately before it reaches the provider, so an attempt absent here
    /// never made a provider call.
    accounted: std::sync::Mutex<BTreeSet<(WorkId, u32)>>,
    started: std::sync::Mutex<BTreeSet<(WorkId, u32)>>,
}
impl PresenceObserver {
    fn started_attempt(&self, id: WorkId, attempt: u32) -> bool {
        self.started
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&(id, attempt))
    }
    fn reached_provider(&self, id: WorkId, attempt: u32) -> bool {
        self.accounted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .range((id, attempt)..)
            .next()
            .is_some_and(|(work, _)| *work == id)
    }
}
impl ExecutorSubmit for PresenceObserver {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        if let ExecutorRequest::Presence(presence) = &request {
            *self
                .status
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = presence.status.clone();
        }
        if let ExecutorRequest::Account { record, .. } = &request {
            self.accounted
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert((record.work_id, record.attempt));
        }
        Box::pin(async move {
            let result = self.inner.submit(request).await;
            if let RequestResult::Internal(InternalResult::Started(grant)) = &result {
                self.started
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert((grant.work.work_id, grant.work.attempt));
            }
            result
        })
    }
}
pub async fn run(
    mut context: AgentContext,
    executor: Arc<dyn WorkExecutor>,
) -> Result<(), ReaderError> {
    let status = Arc::new(std::sync::Mutex::new(PresenceStatus::Idle));
    let observer = Arc::new(PresenceObserver {
        inner: context.submit.clone(),
        status: status.clone(),
        accounted: std::sync::Mutex::new(BTreeSet::new()),
        started: std::sync::Mutex::new(BTreeSet::new()),
    });
    context.submit = observer.clone();
    let mut completed = BTreeSet::new();
    let mut heartbeat = tokio::time::interval(Duration::from_secs(5));
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        if context.cancel.is_cancelled() {
            passive_presence(&context, PresenceStatus::Offline, 0).await?;
            return Ok(());
        }
        let mut records = context.work.unfinished().await?;
        completed.retain(|(id, attempt)| {
            records
                .iter()
                .any(|r| r.work_id == *id && r.attempt == *attempt)
        });
        records.retain(|r| {
            (r.status == WorkStatus::Queued || !completed.contains(&(r.work_id, r.attempt)))
                && matches!(r.status, WorkStatus::Queued | WorkStatus::Running)
        });
        // WorkReader supplies durable FIFO order. Do not reorder same-millisecond
        // UUIDs, whose random tail is not an acceptance sequence.
        if matches!(context.executor, ExecutorKey::Case(_)) && records.is_empty() {
            return Ok(());
        }
        let depth = records.len().min(constants::AGENT_QUEUE_DEPTH);
        // Held ordinary jobs must not block eligible contest work. Admission and
        // hold release remain router decisions represented by `runnable`.
        let next = records
            .iter()
            .find(|r| r.runnable && r.kind != WorkKind::Reply)
            .or_else(|| {
                records
                    .iter()
                    .take(constants::AGENT_QUEUE_DEPTH)
                    .find(|r| r.runnable)
            });
        if let Some(record) = next {
            let id = record.work_id;
            let attempt = record.attempt;
            let grant = match context
                .submit
                .submit(ExecutorRequest::Claim { work_id: id })
                .await
            {
                RequestResult::Internal(InternalResult::Claimed(grant))
                    if grant.owner == context.executor
                        && context.executor.owns(&grant.work)
                        && grant.work.work_id == id
                        && grant.work.validate().is_ok() =>
                {
                    grant
                }
                _ => {
                    tokio::select! { _ = context.cancel.cancelled() => {}, _ = heartbeat.tick() => {} }
                    continue;
                }
            };
            let input_tokens = executor.estimate_input(&context, &grant).await;
            let grant = if input_tokens.is_none() && executor.admission_after_render(&grant) {
                // Native requests render their immutable first/repair material
                // inside execute. Admission follows that rendering, before send.
                grant
            } else {
                match start_attempt_sized(&context, &grant, grant.work.attempt, input_tokens).await
                {
                    Ok(grant) => grant,
                    Err(_) => {
                        tokio::select! { _ = context.cancel.cancelled() => {}, _ = heartbeat.tick() => {} }
                        continue;
                    }
                }
            };
            let active_depth = records
                .len()
                .saturating_sub(1)
                .min(constants::AGENT_QUEUE_DEPTH);
            let thinking =
                presence(&context, PresenceStatus::Thinking, Some(id), active_depth).await;
            // Thinking acknowledgement may race a committed Stop. Do not poll
            // an executor whose durable grant has already been cancelled/replaced.
            let mut result = match thinking {
                Err(error) => Err(error),
                Ok(()) => match context.work.get(id).await {
                    Ok(Some(current))
                        if current.status == WorkStatus::Running
                            && current.attempt == grant.work.attempt =>
                    {
                        let cancel = context.cancel.child_token();
                        let future = executor.execute(&context, grant.clone(), cancel.clone());
                        tokio::pin!(future);
                        let mut renewal = tokio::time::interval(Duration::from_millis(
                            constants::WORK_LEASE_RENEWAL_MS,
                        ));
                        renewal.tick().await;
                        let mut cancellation_check =
                            tokio::time::interval(Duration::from_millis(100));
                        let mut stopping = false;
                        let mut presence_error = None;
                        loop {
                            tokio::select! {
                                biased;
                                _ = context.cancel.cancelled(), if !stopping => { stopping = true; cancel.cancel(); },
                                _ = cancellation_check.tick() => {
                                    match context.work.get(id).await {
                                        // The executor can start its next attempt while
                                        // retaining this worker and lease.
                                        Ok(Some(current)) if current.status == WorkStatus::Running => {},
                                        _ => cancel.cancel(),
                                    }
                                },
                                result = &mut future => break presence_error.map_or(result, Err),
                                _ = heartbeat.tick(), if presence_error.is_none() => {
                                    match context.work.get(id).await {
                                        Ok(Some(current)) if matches!(current.status, WorkStatus::Running) => {},
                                        _ => cancel.cancel(),
                                    }
                                    let observed_status = status.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
                                    if let Err(error) = presence(&context, observed_status, Some(id), active_depth).await {
                                        presence_error = Some(error);
                                        cancel.cancel();
                                    }
                                },
                                _ = renewal.tick() => {
                                    if !matches!(context.submit.submit(ExecutorRequest::RenewLease { work_id: id, fence: grant.fence }).await,
                                        RequestResult::Internal(InternalResult::LeaseRenewed { work_id, fence, .. }) if work_id == id && fence == grant.fence) { cancel.cancel(); }
                                }
                            }
                        }
                    }
                    Ok(_) => Err(ReaderError::StaleWork),
                    Err(error) => Err(error),
                },
            };
            completed.insert((id, attempt));
            // An executor returning without a terminal result or a queued retry
            // has abandoned this assignment, even if it reached the provider.
            if !matches!(result, Err(ReaderError::StoreUnavailable { .. }))
                && let Ok(Some(current)) = context.work.get(id).await
                && current.status == WorkStatus::Running
            {
                let mut current_grant = grant.clone();
                current_grant.work.attempt = current.attempt;
                let failure = match &result {
                    Err(ReaderError::SubmissionRejected { error }) => {
                        let mut error = error.as_ref().clone();
                        // The rejection supplies the cause; only this grant supplies identity.
                        error.work_id = Some(current_grant.work.work_id);
                        error.related_event_id = Some(current_grant.work.trigger_event_id);
                        error.debate_id = current_grant.work.debate_id;
                        error.case_id = current_grant.work.case_id;
                        error.contest_id = current_grant.work.contest_id;
                        if let Some(action) = &mut error.retry_action {
                            action.work_id = current_grant.work.work_id;
                        }
                        acknowledged(
                            context
                                .submit
                                .submit(ExecutorRequest::Failed {
                                    work_id: current_grant.work.work_id,
                                    attempt: current_grant.work.attempt,
                                    fence: current_grant.fence,
                                    epoch: current_grant.epoch,
                                    error,
                                    repair: None,
                                })
                                .await,
                        )
                    }
                    Ok(())
                    | Err(
                        ReaderError::Forbidden
                        | ReaderError::NotFound
                        | ReaderError::NotRunnable
                        | ReaderError::StaleWork,
                    ) => {
                        crate::agents::failed(&context, &current_grant, ErrorCode::INTERNAL_ERROR)
                            .await
                    }
                    Err(error @ ReaderError::StoreUnavailable { .. }) => Err(error.clone()),
                };
                if let Err(error @ ReaderError::StoreUnavailable { .. }) = failure {
                    result = Err(error);
                }
            }

            // StartAttempt already moved a reservation share into a hold and counted
            // an unknown call. When the executor stopped before any provider call
            // (validation, history, rendering, a stop), nothing will ever settle
            // that attempt, so fail the work and release the hold at zero cost.
            if observer.started_attempt(id, grant.work.attempt)
                && !observer.reached_provider(id, grant.work.attempt)
                && !matches!(result, Err(ReaderError::StoreUnavailable { .. }))
            {
                if result.is_err()
                    && matches!(
                        context.work.get(id).await,
                        Ok(Some(current)) if current.status == WorkStatus::Running
                    )
                {
                    let _ =
                        crate::agents::failed(&context, &grant, ErrorCode::INTERNAL_ERROR).await;
                }
                crate::agents::abandon(&context, &grant).await;
            }
            passive_presence(
                &context,
                if result.is_ok() {
                    PresenceStatus::Idle
                } else {
                    PresenceStatus::Error
                },
                active_depth,
            )
            .await?;
            if let Err(error @ ReaderError::StoreUnavailable { .. }) = result {
                return Err(error);
            }
            continue;
        }
        passive_presence(&context, PresenceStatus::Idle, depth).await?;
        tokio::select! {
            biased;
            _ = context.cancel.cancelled() => {},
            wakeup = context.mailbox.recv() => if wakeup.is_none() { return Ok(()); },
            _ = heartbeat.tick() => {},
        }
    }
}
