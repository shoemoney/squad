//! Domain rejection crosses the real failure router without stopping peer work.
mod support;
use squad_agents::worker::{self, ExecutionFuture, WorkExecutor};
use squad_protocol::*;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use support::*;
use tokio_util::sync::CancellationToken;

struct NoRender;
impl PromptRenderer for NoRender {
    fn render(
        &self,
        _: &PromptRef,
        _: &std::collections::BTreeMap<String, String>,
    ) -> Result<String, ReaderError> {
        Ok(String::new())
    }
}
struct RejectFirstResult {
    inner: Arc<dyn ExecutorSubmit>,
    first: WorkId,
    error: ErrorPayload,
}
impl ExecutorSubmit for RejectFirstResult {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if matches!(&request, ExecutorRequest::Result { work_id, .. } if *work_id == self.first)
            {
                return squad_core::router::rejected(
                    EventId::new(),
                    squad_store::StoreError::Refusal(Box::new(self.error.clone())),
                );
            }
            self.inner.submit(request).await
        })
    }
}
struct SubmitResults {
    executions: Mutex<Vec<WorkId>>,
}
impl WorkExecutor for SubmitResults {
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        _: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            self.executions.lock().unwrap().push(grant.work.work_id);
            squad_agents::accounting::acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Result {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        output: EnvelopePayload::AgentReply(Completion {
                            completed: CompletedGeneration {
                                generation: GenerationIdentity {
                                    work_id: grant.work.work_id,
                                    message_id: grant.work.message_id,
                                    trigger_event_id: grant.work.trigger_event_id,
                                    attempt: grant.work.attempt,
                                },
                                model: grant.binding.model.clone(),
                                finish_reason: FinishReason::Stop,
                                usage: None,
                            },
                            in_reply_to_message_id: grant.work.in_reply_to_message_id.unwrap(),
                            content: "Finished this job".into(),
                        }),
                    })
                    .await,
            )
        })
    }
}
#[tokio::test]
async fn domain_rejection_reaches_durable_work_state_and_next_job() {
    let f = Fixture::new(2, 20_000_000).await;
    let first = f.send("@member0 first").await[0];
    let second = f.send("@member0 second").await[0];
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code":"INTERNAL_ERROR", "text":"The result violates a domain invariant", "retryable":false,
        "workId":WorkId::new(), "contestId":ContestId::new(), "caseId":CaseId::new(),
        "recovery":{"details":{}, "options":[
            {"key":"1","label":"Stop (recommended)","selected":true,"action":"cancel"},
            {"key":"2","label":"Edit","selected":false,"action":"edit"},
            {"key":"3","label":"Models","selected":false,"action":"models"}
        ]}
    }))
    .unwrap();
    let cancel = CancellationToken::new();
    let peer = cancel.child_token();
    let mut context = squad_core::runtime::contexts::agent_context(
        f.store.clone(),
        &f.bus,
        ExecutorKey::Member(nick("member0")),
        1,
        Arc::new(NoRender),
        cancel.clone(),
    );
    context.submit = Arc::new(RejectFirstResult {
        inner: context.submit,
        first,
        error: error.clone(),
    });
    let executor = Arc::new(SubmitResults {
        executions: Mutex::new(vec![]),
    });
    let task = worker::spawn(context, executor.clone());
    squad_test_support::timeout(
        Duration::from_secs(3),
        "second work completes after rejected result",
        async {
            loop {
                let done = f
                    .store
                    .call(move |db| {
                        Ok(db.query_row(
                            "SELECT status='completed' FROM work WHERE work_id=?",
                            [second.to_string()],
                            |r| r.get::<_, bool>(0),
                        )?)
                    })
                    .unwrap();
                if done {
                    break;
                }
                tokio::task::yield_now().await;
            }
        },
    )
    .await
    .unwrap();
    assert!(!peer.is_cancelled());
    cancel.cancel();
    task.await.unwrap().unwrap();
    assert_eq!(*executor.executions.lock().unwrap(), vec![first, second]);
    let actual: ErrorPayload = f
        .store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT error_json FROM work WHERE work_id=? AND status='failed'",
                [first.to_string()],
                |r| r.get(0),
            )?;
            Ok(serde_json::from_str(&raw)?)
        })
        .unwrap();
    assert_eq!(actual.code, error.code);
    assert_eq!(actual.text, error.text);
    assert_eq!(actual.recovery, error.recovery);
    assert_eq!(actual.work_id, Some(first));
    assert_eq!(actual.contest_id, None);
    assert_eq!(actual.case_id, None);
    let event_error: ErrorPayload = f.store.call(move |db| {
        let raw: String = db.query_row("SELECT json_extract(payload,'$.error') FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='failed'", [first.to_string()], |r| r.get(0))?;
        Ok(serde_json::from_str(&raw)?)
    }).unwrap();
    assert_eq!(event_error, actual);
}
