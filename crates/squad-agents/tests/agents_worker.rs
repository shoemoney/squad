use squad_agents::worker::{self, ExecutionFuture, WorkExecutor};
use squad_protocol::*;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

struct Job {
    grant: ExecutionGrant,
    runnable: bool,
    completed: bool,
}
struct Harness {
    jobs: Mutex<Vec<Job>>,
    requests: Mutex<Vec<ExecutorRequest>>,
    executions: Mutex<Vec<WorkId>>,
    release: tokio::sync::Semaphore,
    cancelled: Mutex<std::collections::BTreeSet<WorkId>>,
    pause_thinking: std::sync::atomic::AtomicBool,
    thinking_entered: tokio::sync::Notify,
    thinking_release: tokio::sync::Semaphore,
    work_reads: std::sync::atomic::AtomicUsize,
}
impl Harness {
    fn new(count: usize) -> Arc<Self> {
        Arc::new(Self { jobs: Mutex::new((0..count).map(|_| {
            let work = serde_json::from_value(serde_json::json!({"workId":WorkId::new(),"messageId":MessageId::new(),"inReplyToMessageId":MessageId::new(),"kind":"reply","target":"alice","contextId":"alice","triggerEventId":EventId::new(),"historyThrough":"1","attempt":1})).unwrap();
            Job { grant: ExecutionGrant { price_ceiling: None, binding: ExecutorBinding { model: Text::new("fixture/model").unwrap(), effort: ReasoningEffort::Low }, work, owner: ExecutorKey::Member(MemberNick::new("alice").unwrap()), fence: 1, epoch: 1, lease_until: chrono::Utc::now() + chrono::Duration::seconds(60), deadline: None }, runnable: true, completed: false }
        }).collect()), requests: Mutex::new(vec![]), executions: Mutex::new(vec![]), release: tokio::sync::Semaphore::new(0), cancelled: Mutex::new(std::collections::BTreeSet::new()), pause_thinking: std::sync::atomic::AtomicBool::new(false), thinking_entered: tokio::sync::Notify::new(), thinking_release: tokio::sync::Semaphore::new(0), work_reads: std::sync::atomic::AtomicUsize::new(0) })
    }
    fn context(self: &Arc<Self>) -> (AgentContext, tokio::sync::mpsc::Sender<Wakeup>) {
        let (tx, mailbox) = tokio::sync::mpsc::channel(1);
        (
            AgentContext {
                executor: ExecutorKey::Member(MemberNick::new("alice").unwrap()),
                mailbox,
                history: self.clone(),
                work: self.clone(),
                submit: self.clone(),
                render: self.clone(),
                cancel: CancellationToken::new(),
            },
            tx,
        )
    }
    async fn until_count(&self, count: usize) {
        squad_test_support::timeout(
            Duration::from_secs(2),
            "agents_worker.rs::until_count",
            async {
                loop {
                    if self.executions.lock().unwrap().len() >= count {
                        break;
                    }
                    tokio::task::yield_now().await;
                }
            },
        )
        .await
        .unwrap();
    }
}
impl WorkReader for Harness {
    fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>> {
        Box::pin(async {
            Ok(self
                .jobs
                .lock()
                .unwrap()
                .iter()
                .filter(|j| !j.completed)
                .map(|j| WorkRecord {
                    work_id: j.grant.work.work_id,
                    message_id: j.grant.work.message_id,
                    in_reply_to_message_id: j.grant.work.in_reply_to_message_id,
                    kind: j.grant.work.kind.clone(),
                    target: j.grant.work.target.clone(),
                    context_id: j.grant.work.context_id.clone(),
                    status: if self
                        .cancelled
                        .lock()
                        .unwrap()
                        .contains(&j.grant.work.work_id)
                    {
                        WorkStatus::Cancelled
                    } else {
                        WorkStatus::Queued
                    },
                    attempt: j.grant.work.attempt,
                    runnable: j.runnable,
                    executable: Some(j.grant.work.clone()),
                    lease_until: None,
                    deadline: None,
                    error: None,
                })
                .collect())
        })
    }
    fn get(&self, id: WorkId) -> ReaderFuture<'_, Option<WorkRecord>> {
        Box::pin(async move {
            self.work_reads
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(self
                .unfinished()
                .await?
                .into_iter()
                .find(|r| r.work_id == id)
                .map(|mut r| {
                    if r.status != WorkStatus::Cancelled {
                        r.status = WorkStatus::Running;
                    }
                    r
                }))
        })
    }
    fn repair_for_attempt(&self, _: WorkId, _: u32) -> ReaderFuture<'_, Option<JudgeRepairData>> {
        Box::pin(async { Ok(None) })
    }
}
impl HistoryReader for Harness {
    fn for_work(&self, _: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async { Ok(vec![]) })
    }
}
impl PromptRenderer for Harness {
    fn render(&self, _: &PromptRef, _: &BTreeMap<String, String>) -> Result<String, ReaderError> {
        Ok(String::new())
    }
}
impl ExecutorSubmit for Harness {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request.clone());
            if matches!(&request, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Thinking)
                && self
                    .pause_thinking
                    .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                self.thinking_entered.notify_one();
                self.thinking_release.acquire().await.unwrap().forget();
            }
            let jobs = self.jobs.lock().unwrap();
            match request {
                ExecutorRequest::Claim { work_id } => {
                    RequestResult::Internal(InternalResult::Claimed(
                        jobs.iter()
                            .find(|j| j.grant.work.work_id == work_id)
                            .unwrap()
                            .grant
                            .clone(),
                    ))
                }
                ExecutorRequest::StartAttempt { work_id, .. } => {
                    RequestResult::Internal(InternalResult::Started(
                        jobs.iter()
                            .find(|j| j.grant.work.work_id == work_id)
                            .unwrap()
                            .grant
                            .clone(),
                    ))
                }
                _ => RequestResult::Accepted {
                    request_id: EventId::new(),
                    event_ids: vec![],
                    cursor: None,
                },
            }
        })
    }
}
impl WorkExecutor for Harness {
    fn execute<'a>(
        &'a self,
        _: &'a AgentContext,
        grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            self.executions.lock().unwrap().push(grant.work.work_id);
            tokio::select! { biased; _ = cancel.cancelled() => return Err(ReaderError::StaleWork), permit = self.release.acquire() => permit.unwrap().forget() }
            self.jobs
                .lock()
                .unwrap()
                .iter_mut()
                .find(|j| j.grant.work.work_id == grant.work.work_id)
                .unwrap()
                .completed = true;
            Ok(())
        })
    }
}
#[tokio::test]
async fn fifo_and_duplicate_wakeups_never_overlap_generations() {
    let h = Harness::new(3);
    let order: Vec<_> = h
        .jobs
        .lock()
        .unwrap()
        .iter()
        .map(|j| j.grant.work.work_id)
        .collect();
    let (ctx, tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    h.until_count(1).await;
    tx.try_send(Wakeup).unwrap();
    assert!(tx.try_send(Wakeup).is_err());
    assert_eq!(h.executions.lock().unwrap().len(), 1);
    h.release.add_permits(1);
    h.until_count(2).await;
    h.release.add_permits(1);
    h.until_count(3).await;
    h.release.add_permits(1);
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(*h.executions.lock().unwrap(), order);
}
#[tokio::test]
async fn held_ordinary_queue_allows_runnable_contest_then_resumes_on_release() {
    let h = Harness::new(2);
    {
        let mut jobs = h.jobs.lock().unwrap();
        jobs[0].runnable = false;
        jobs[1].grant.work.kind = WorkKind::DebateTurn;
        let contest = ContestId::new();
        jobs[1].grant.work.debate_id = Some(contest);
        jobs[1].grant.work.contest_id = Some(contest);
        jobs[1].grant.work.round = Some(0);
    }
    let ids: Vec<_> = h
        .jobs
        .lock()
        .unwrap()
        .iter()
        .map(|j| j.grant.work.work_id)
        .collect();
    let (ctx, tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    h.until_count(1).await;
    assert_eq!(h.executions.lock().unwrap()[0], ids[1]);
    h.jobs.lock().unwrap()[0].runnable = true;
    h.release.add_permits(1);
    tx.try_send(Wakeup).unwrap();
    h.until_count(2).await;
    assert_eq!(h.executions.lock().unwrap()[1], ids[0]);
    cancel.cancel();
    task.await.unwrap().unwrap();
}
#[tokio::test]
async fn bounded_queue_reports_canonical_depth_and_dispatches_one_at_a_time() {
    let h = Harness::new(constants::AGENT_QUEUE_DEPTH + 3);
    let (ctx, _tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    h.until_count(1).await;
    assert!(h.requests.lock().unwrap().iter().any(|r| matches!(r, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Thinking && p.queue_depth == constants::AGENT_QUEUE_DEPTH as u32)));
    assert_eq!(h.executions.lock().unwrap().len(), 1);
    cancel.cancel();
    task.await.unwrap().unwrap();
}

#[tokio::test(start_paused = true)]
async fn heartbeats_continue_while_a_generation_is_active() {
    let h = Harness::new(1);
    let (ctx, _tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    h.until_count(1).await;
    tokio::time::advance(Duration::from_secs(5)).await;
    tokio::task::yield_now().await;
    assert!(h.requests.lock().unwrap().iter().filter(|r| matches!(r, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Thinking)).count() >= 2);
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert!(
        h.requests.lock().unwrap().iter().any(
            |r| matches!(r, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Offline)
        )
    );
}

#[tokio::test]
async fn cancelled_during_thinking_ack_never_polls_the_executor() {
    let h = Harness::new(1);
    let id = h.jobs.lock().unwrap()[0].grant.work.work_id;
    h.pause_thinking
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let (ctx, _tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    squad_test_support::timeout(
        Duration::from_secs(2),
        "thinking acknowledgement paused",
        h.thinking_entered.notified(),
    )
    .await
    .unwrap();
    h.cancelled.lock().unwrap().insert(id);
    h.thinking_release.add_permits(1);
    squad_test_support::timeout(Duration::from_secs(2), "worker settles the cancelled grant", async {
        loop {
            if h.requests.lock().unwrap().iter().any(|r| matches!(r, ExecutorRequest::Presence(p) if p.work_id.is_none() && p.status != PresenceStatus::Thinking)) { break; }
            tokio::task::yield_now().await;
        }
    }).await.unwrap();
    cancel.cancel();
    squad_test_support::timeout(Duration::from_secs(2), "cancelled worker exits", task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(
        h.executions.lock().unwrap().is_empty(),
        "cancelled grant reached the executor"
    );
    let requests = h.requests.lock().unwrap();
    let accounts = requests
        .iter()
        .filter_map(|r| match r {
            ExecutorRequest::Account { record, .. } => Some(record),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(accounts.len(), 1, "unstarted attempt must be settled once");
    assert_eq!(accounts[0].outcome, UsageOutcome::Cancelled);
    assert!(accounts[0].provider_request_id.is_none());
    assert_eq!(
        accounts[0].usage,
        Some(Usage {
            input_tokens: 0,
            output_tokens: 0,
            cost_usd: Some(0.0),
        }),
        "a positively unsent attempt settles at known zero cost"
    );
}

#[tokio::test(start_paused = true)]
async fn internal_retry_keeps_the_original_executor_running() {
    let h = Harness::new(1);
    let (ctx, _tx) = h.context();
    let cancel = ctx.cancel.clone();
    let task = worker::spawn(ctx, h.clone());
    h.until_count(1).await;
    {
        let mut jobs = h.jobs.lock().unwrap();
        jobs[0].grant.work.attempt = 2;
        jobs[0].runnable = false;
    }
    let reads = h.work_reads.load(std::sync::atomic::Ordering::SeqCst);
    tokio::time::advance(Duration::from_millis(200)).await;
    squad_test_support::timeout(
        Duration::from_secs(2),
        "worker checks the running retry",
        async {
            while h.work_reads.load(std::sync::atomic::Ordering::SeqCst) <= reads {
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    assert!(
        !h.requests
            .lock()
            .unwrap()
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Presence(p) if p.work_id.is_none())),
        "legitimate retry was cancelled by the original worker"
    );
    h.release.add_permits(1);
    squad_test_support::timeout(Duration::from_secs(2), "retry executor completes", async {
        while !h.jobs.lock().unwrap()[0].completed {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(h.executions.lock().unwrap().len(), 1);
}

struct RejectingSubmit {
    harness: Arc<Harness>,
    rejection: ErrorPayload,
}
impl ExecutorSubmit for RejectingSubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if let ExecutorRequest::Result { work_id, .. } = &request {
                let first = self.harness.jobs.lock().unwrap()[0].grant.work.work_id;
                if *work_id == first {
                    self.harness.requests.lock().unwrap().push(request);
                    return RequestResult::Rejected {
                        request_id: EventId::new(),
                        error: self.rejection.clone(),
                    };
                }
            }
            if let ExecutorRequest::Failed { work_id, .. }
            | ExecutorRequest::Result { work_id, .. } = &request
            {
                self.harness
                    .jobs
                    .lock()
                    .unwrap()
                    .iter_mut()
                    .find(|job| job.grant.work.work_id == *work_id)
                    .unwrap()
                    .completed = true;
            }
            self.harness.submit(request).await
        })
    }
}
struct SubmittingExecutor(Arc<Harness>);
impl WorkExecutor for SubmittingExecutor {
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        _: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            self.0.executions.lock().unwrap().push(grant.work.work_id);
            squad_agents::accounting::acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Result {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        output: EnvelopePayload::Error(rejection(ErrorCode::INTERNAL_ERROR)),
                    })
                    .await,
            )
        })
    }
}
fn rejection(code: ErrorCode) -> ErrorPayload {
    serde_json::from_value(serde_json::json!({
        "code": code, "text": "The submitted result violates the current domain rule", "retryable": false,
        "workId": WorkId::new(), "relatedEventId": EventId::new(),
        "contestId": ContestId::new(), "caseId": CaseId::new(), "debateId": DebateId::new(),
        "recovery": {"details":{}, "options":[
            {"key":"1", "label":"Stop (recommended)", "selected":true, "action":"cancel"},
            {"key":"2", "label":"Edit", "selected":false, "action":"edit"},
            {"key":"3", "label":"Models", "selected":false, "action":"models"}
        ]}
    })).unwrap()
}
#[tokio::test]
async fn domain_result_rejection_preserves_cause_and_runs_next_job() {
    for code in [
        ErrorCode::INTERNAL_ERROR,
        ErrorCode::INVALID_STATE_TRANSITION,
    ] {
        let h = Harness::new(2);
        let error = rejection(code);
        let (mut ctx, _tx) = h.context();
        let cancel = ctx.cancel.clone();
        let peer = cancel.child_token();
        ctx.submit = Arc::new(RejectingSubmit {
            harness: h.clone(),
            rejection: error.clone(),
        });
        let task = worker::spawn(ctx, Arc::new(SubmittingExecutor(h.clone())));
        h.until_count(2).await;
        assert!(
            !peer.is_cancelled(),
            "a domain rejection must not cancel peers"
        );
        cancel.cancel();
        task.await.unwrap().unwrap();
        let jobs = h.jobs.lock().unwrap();
        let requests = h.requests.lock().unwrap();
        let failed: Vec<_> = requests
            .iter()
            .filter_map(|r| match r {
                ExecutorRequest::Failed {
                    work_id,
                    attempt,
                    fence,
                    epoch,
                    error,
                    ..
                } => Some((work_id, attempt, fence, epoch, error)),
                _ => None,
            })
            .collect();
        assert_eq!(failed.len(), 1);
        let (work_id, attempt, fence, epoch, actual) = failed[0];
        let grant = &jobs[0].grant;
        assert_eq!(
            (*work_id, *attempt, *fence, *epoch),
            (
                grant.work.work_id,
                grant.work.attempt,
                grant.fence,
                grant.epoch
            )
        );
        assert_eq!(actual.code, error.code);
        assert_eq!(actual.text, error.text);
        assert_eq!(actual.recovery, error.recovery);
        assert_eq!(actual.work_id, Some(grant.work.work_id));
        assert_eq!(actual.related_event_id, Some(grant.work.trigger_event_id));
        assert_eq!(actual.contest_id, grant.work.contest_id);
        assert_eq!(actual.case_id, grant.work.case_id);
        assert_eq!(actual.debate_id, grant.work.debate_id);
        assert!(requests.iter().any(
            |r| matches!(r, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Error)
        ));
        assert!(jobs[1].completed, "second result accepted");
    }
}
#[tokio::test]
async fn unavailable_result_rejection_still_stops_worker() {
    let h = Harness::new(2);
    let (mut ctx, _tx) = h.context();
    ctx.submit = Arc::new(RejectingSubmit {
        harness: h.clone(),
        rejection: rejection(ErrorCode::UNAVAILABLE),
    });
    let task = worker::spawn(ctx, Arc::new(SubmittingExecutor(h.clone())));
    let result =
        squad_test_support::timeout(Duration::from_secs(2), "unavailable stops worker", task)
            .await
            .unwrap()
            .unwrap();
    assert!(
        matches!(result, Err(ReaderError::StoreUnavailable { message }) if message == rejection(ErrorCode::UNAVAILABLE).text.as_str())
    );
    assert_eq!(h.executions.lock().unwrap().len(), 1);
    assert!(
        !h.requests
            .lock()
            .unwrap()
            .iter()
            .any(|r| matches!(r, ExecutorRequest::Failed { .. }))
    );
}

struct HistoryOutage;
impl HistoryReader for HistoryOutage {
    fn for_work(&self, _: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async {
            Err(ReaderError::StoreUnavailable {
                message: "history disk unavailable".into(),
            })
        })
    }
}
#[tokio::test]
async fn native_previous_entry_preserves_history_store_failure() {
    let h = Harness::new(1);
    let (mut ctx, _tx) = h.context();
    ctx.history = Arc::new(HistoryOutage);
    let grant = h.jobs.lock().unwrap()[0].grant.clone();
    assert_eq!(
        squad_agents::agents::tournament::previous_entry(&ctx, &grant).await,
        Err(ReaderError::StoreUnavailable {
            message: "history disk unavailable".into()
        })
    );
}

struct RejectThinking(RejectingSubmit);
impl ExecutorSubmit for RejectThinking {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            let first = self.0.harness.jobs.lock().unwrap()[0].grant.work.work_id;
            if matches!(&request, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Thinking && p.work_id == Some(first))
            {
                self.0.harness.requests.lock().unwrap().push(request);
                return RequestResult::Rejected {
                    request_id: EventId::new(),
                    error: self.0.rejection.clone(),
                };
            }
            self.0.submit(request).await
        })
    }
}
#[tokio::test]
async fn rejected_thinking_fails_only_its_work_without_polling_executor() {
    let h = Harness::new(2);
    let error = rejection(ErrorCode::INVALID_STATE_TRANSITION);
    let (mut ctx, _tx) = h.context();
    let cancel = ctx.cancel.clone();
    ctx.submit = Arc::new(RejectThinking(RejectingSubmit {
        harness: h.clone(),
        rejection: error.clone(),
    }));
    let task = worker::spawn(ctx, Arc::new(SubmittingExecutor(h.clone())));
    h.until_count(1).await;
    let ids: Vec<_> = h
        .jobs
        .lock()
        .unwrap()
        .iter()
        .map(|job| job.grant.work.work_id)
        .collect();
    assert_eq!(
        *h.executions.lock().unwrap(),
        vec![ids[1]],
        "rejected Thinking must not poll its executor"
    );
    assert!(!cancel.is_cancelled());
    cancel.cancel();
    task.await.unwrap().unwrap();
    let requests = h.requests.lock().unwrap();
    let failed = requests
        .iter()
        .find_map(|r| match r {
            ExecutorRequest::Failed { work_id, error, .. } if *work_id == ids[0] => Some(error),
            _ => None,
        })
        .expect("rejected Thinking has a work-local failure");
    assert_eq!(failed.code, error.code);
    assert_eq!(failed.text, error.text);
    assert_eq!(failed.recovery, error.recovery);
    assert_eq!(failed.work_id, Some(ids[0]));
    assert!(requests.iter().any(|r| matches!(r, ExecutorRequest::Account { record, .. } if record.work_id == ids[0] && record.usage == Some(Usage {input_tokens:0, output_tokens:0, cost_usd:Some(0.0)}))));
    assert_eq!(requests.iter().filter(|r| matches!(r, ExecutorRequest::Presence(p) if p.status == PresenceStatus::Thinking && p.work_id == Some(ids[0]))).count(),1, "do not retry rejected presence recursively");
}

#[tokio::test]
async fn member_initial_context_preserves_store_outage_without_fabricated_settlement() {
    member_context_outage(false, false).await;
}

#[tokio::test]
async fn member_retry_context_preserves_store_outage_without_fabricated_failure() {
    member_context_outage(true, false).await;
}

struct HistoryOutageOnRetry(std::sync::atomic::AtomicUsize);
impl HistoryReader for HistoryOutageOnRetry {
    fn for_work(&self, _: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async {
            if self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                return Ok(vec![serde_json::from_value(serde_json::json!({
                    "position":"1", "role":"user", "content":"Design a bridge",
                    "meta":{"originEventId":EventId::new(),"originSeq":"1","author":"me","projectionKey":"fixture"}
                })).unwrap()]);
            }
            Err(ReaderError::StoreUnavailable {
                message: "history disk unavailable".into(),
            })
        })
    }
}

#[tokio::test]
async fn member_initial_context_retains_original_outage_when_zero_account_is_rejected() {
    member_context_outage(false, true).await;
}

struct RejectUnsentAccount(Arc<Harness>);
impl ExecutorSubmit for RejectUnsentAccount {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if matches!(request, ExecutorRequest::Account { .. }) {
                self.0.requests.lock().unwrap().push(request);
                return RequestResult::Rejected {
                    request_id: EventId::new(),
                    error: rejection(ErrorCode::UNAVAILABLE),
                };
            }
            self.0.submit(request).await
        })
    }
}

async fn member_context_outage(on_retry: bool, reject_account: bool) {
    use squad_agents::{
        agents::member::MemberExecutor,
        context::MemberPrompt,
        openrouter::{ChatRequest, DeadlineClass, ExecutionPolicy, OpenRouterClient},
    };
    let h = Harness::new(1);
    let (mut ctx, _tx) = h.context();
    if reject_account {
        ctx.submit = Arc::new(RejectUnsentAccount(h.clone()));
    }
    ctx.history = if on_retry {
        Arc::new(HistoryOutageOnRetry(std::sync::atomic::AtomicUsize::new(0)))
    } else {
        Arc::new(HistoryOutage)
    };
    let grant = h.jobs.lock().unwrap()[0].grant.clone();
    let server = wiremock::MockServer::start().await;
    if on_retry {
        wiremock::Mock::given(wiremock::matchers::method("POST"))
            .respond_with(
                wiremock::ResponseTemplate::new(500).set_body_json(serde_json::json!({
                    "error": {"code": 500, "message": "provider unavailable"},
                    "usage": {"prompt_tokens": 0, "completion_tokens": 0, "cost": 0}
                })),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    let executor = MemberExecutor {
        client: OpenRouterClient::new(&format!("{}/api/v1/", server.uri()), "fixture-key").unwrap(),
        request: ChatRequest {
            model: grant.binding.model.to_string(),
            messages: vec![],
            visible_ceiling: 100,
            published_output_limit: 8192,
            supports_reasoning: true,
            supports_structured_output: true,
            reasoning_effort: ReasoningEffort::Low,
            reasoning_explicit: false,
            response_format: None,
            policy: ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary),
        },
        prompt: MemberPrompt {
            system: PromptRef {
                template_id: Text::new("room.system.md").unwrap(),
                pack_version: Text::new("fixture").unwrap(),
                template_hash: Text::new("fixture").unwrap(),
            },
            roster: vec![MemberNick::new("alice").unwrap()],
            user_name: "Jeremy".into(),
            persona: "precise".into(),
        },
        context_length: 100_000,
    };
    // Writes remain healthy: this must exercise the history read itself.
    assert!(matches!(
        ctx.submit
            .submit(ExecutorRequest::Claim {
                work_id: grant.work.work_id,
            })
            .await,
        RequestResult::Internal(InternalResult::Claimed(_))
    ));
    h.requests.lock().unwrap().clear();
    assert_eq!(
        executor
            .execute(&ctx, grant, CancellationToken::new())
            .await,
        Err(ReaderError::StoreUnavailable {
            message: "history disk unavailable".into()
        })
    );
    let requests = h.requests.lock().unwrap().clone();
    assert!(
        !requests.iter().any(|r| matches!(
            r,
            ExecutorRequest::Failed { .. } | ExecutorRequest::Result { .. }
        )),
        "a genuine read outage must not fabricate INTERNAL_ERROR or Result/forfeit"
    );
    if !on_retry {
        assert_eq!(
            requests.len(),
            1,
            "only the known-unsent attempt is settled"
        );
        let ExecutorRequest::Account { record, .. } = &requests[0] else {
            panic!("initial context outage must settle its admitted unsent attempt");
        };
        assert_eq!(record.outcome, UsageOutcome::Cancelled);
        assert!(record.provider_request_id.is_none());
        assert_eq!(
            record.usage,
            Some(Usage {
                input_tokens: 0,
                output_tokens: 0,
                cost_usd: Some(0.0),
            })
        );
    } else {
        assert!(
            !requests
                .iter()
                .any(|r| matches!(r, ExecutorRequest::StartAttempt { .. })),
            "retry must not start before its context is available"
        );
        assert!(!requests.iter().any(|r| matches!(r, ExecutorRequest::Account { record, .. }
            if record.usage == Some(Usage { input_tokens: 0, output_tokens: 0, cost_usd: Some(0.0) }))),
            "retry context outage must not overwrite a prior provider call with known zero");
    }
    assert_eq!(
        server.received_requests().await.unwrap().len(),
        usize::from(on_retry)
    );
}
