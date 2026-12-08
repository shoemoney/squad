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
    forwarded_failures: Arc<Mutex<Vec<ErrorPayload>>>,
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
            if let ExecutorRequest::Failed { work_id, error, .. } = &request
                && *work_id == self.first
            {
                // Capture the public typed cause at the worker-to-router seam,
                // before core adds the separate result-unknown recovery menu.
                self.forwarded_failures.lock().unwrap().push(error.clone());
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
            // Native executors durably account immediately before dispatch. A
            // transient Result rejected by the router is not committed answer
            // proof, but this pending Account proves the provider boundary was
            // reached; it must not be cleaned up as a known-unsent local exit.
            let pending = squad_agents::accounting::AttemptAccounting::new(
                &grant,
                chrono::Utc::now(),
                chrono::Local::now().format("%Y-%m-%d").to_string(),
            )
            .record;
            squad_agents::accounting::acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Account {
                        fence: grant.fence,
                        epoch: grant.epoch,
                        record: pending,
                    })
                    .await,
            )?;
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
    // Model a paid provider boundary explicitly. These are test-catalog rates,
    // set before admission, not a change to product prices or accepted caps.
    f.store.call(|db| {
        db.execute(r#"UPDATE catalog SET pricing_json='{"prompt":"0.000001","completion":"0.000002"}'"#,[])?;
        Ok(())
    }).unwrap();
    let first = f.send("@member0 first").await[0];
    let second = f.send("@member0 second").await[0];
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code":"INTERNAL_ERROR", "text":"The result violates a domain invariant", "retryable":false,
        "workId":WorkId::new(), "contestId":ContestId::new(), "caseId":CaseId::new(),
        "providerMessage":"Original domain rejection diagnostic",
        "recovery":{"details":{
            "source":"original-recovery-canary",
            "nested":{"version":2,"values":[null,true,17,"évidence",{"retain":"all original fields"}]},
            "availableActions":{"edit":true,"models":["fixture/alternate"]}
        }, "options":[
            {"key":"1","label":"Stop (recommended)","selected":true,"action":"cancel"},
            {"key":"2","label":"Edit the original draft","selected":false,"action":"edit","draft":"@member0 preserve this exact draft — é","entryTokens":256},
            {"key":"3","label":"Models","selected":false,"action":"models","draft":"original model-selection context"}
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
    let forwarded_failures = Arc::new(Mutex::new(Vec::new()));
    context.submit = Arc::new(RejectFirstResult {
        inner: context.submit,
        first,
        error: error.clone(),
        forwarded_failures: forwarded_failures.clone(),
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
    let forwarded = forwarded_failures.lock().unwrap();
    assert_eq!(
        forwarded.len(),
        1,
        "one typed failure crosses the worker-to-router seam"
    );
    let forwarded = &forwarded[0];
    assert_eq!(
        serde_json::to_value(
            forwarded
                .recovery
                .as_ref()
                .expect("original recovery remains attached")
        )
        .unwrap(),
        serde_json::to_value(error.recovery.as_ref().unwrap()).unwrap(),
        "preserve every original recovery detail, option, draft and field before the unknown-result menu replaces the active choices"
    );
    let trigger = f
        .store
        .call(move |db| {
            Ok(squad_store::work::template(db, first)?
                .unwrap()
                .0
                .trigger_event_id)
        })
        .unwrap();
    let mut expected_cause = error.clone();
    expected_cause.work_id = Some(first);
    expected_cause.related_event_id = Some(trigger);
    expected_cause.contest_id = None;
    expected_cause.case_id = None;
    expected_cause.debate_id = None;
    assert_eq!(
        serde_json::to_value(forwarded).unwrap(),
        serde_json::to_value(expected_cause).unwrap(),
        "the complete original cause is retained; only the trusted grant supplies identities"
    );
    // A request that durably started with no local result is an unknown outcome:
    // local-sounding codes are reported as PROVIDER_ERROR so no one is told that
    // nothing was sent. Provider-owned codes are kept.
    let expected_code = if error.code == squad_protocol::ErrorCode::INTERNAL_ERROR {
        squad_protocol::ErrorCode::PROVIDER_ERROR
    } else {
        error.code
    };
    assert_eq!(actual.code, expected_code);
    assert_eq!(
        actual.provider_message, error.provider_message,
        "the public final cause keeps the original diagnostic"
    );
    assert!(
        actual.text.as_str().starts_with(error.text.as_str()),
        "retain the original domain cause: {actual:?}"
    );
    assert!(
        actual
            .text
            .as_str()
            .contains("will not be submitted again automatically")
    );
    // This mock submitted Result without committing any provider Account proof.
    // Preserve its cause, but do not pretend the rejected result was saved.
    let recovery = actual
        .recovery
        .as_ref()
        .expect("labelled unknown-result recovery");
    assert_eq!(recovery.details["resultUnknown"], true);
    assert_eq!(recovery.details["automaticResubmission"], false);
    assert!(recovery.options.iter().any(|o| o.selected
        && o.action == RecoveryAction::Cancel
        && o.label.contains("recommended")));
    assert!(
        recovery
            .options
            .iter()
            .any(|o| o.action == RecoveryAction::Submit && o.draft.as_deref() == Some("/stop"))
    );
    let first_attempts = f
        .store
        .call(move |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM attempts WHERE work_id=?",
                [first.to_string()],
                |r| r.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(
        first_attempts, 1,
        "domain rejection never automatically resends the missing answer"
    );
    let unresolved_charge: (i64, i64) = f.store.call(move |db| {
        Ok(db.query_row(
            "SELECT COUNT(*),COALESCE(SUM((SELECT SUM(r.amount_micros) FROM reservations r WHERE r.work_id=a.work_id AND r.attempt=a.attempt)),0) FROM attempts a WHERE a.work_id=? AND a.unresolved=1",
            [first.to_string()], |r| Ok((r.get(0)?,r.get(1)?))
        )?)
    }).unwrap();
    assert_eq!(unresolved_charge.0, 1);
    assert!(
        unresolved_charge.1 > 0,
        "rejection cannot turn the possible charge into zero"
    );
    assert_eq!(actual.work_id, Some(first));
    assert_eq!(actual.contest_id, None);
    assert_eq!(actual.case_id, None);
    let event_error: ErrorPayload = f.store.call(move |db| {
        let raw: String = db.query_row("SELECT json_extract(payload,'$.error') FROM events WHERE kind='work.state' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.status')='failed'", [first.to_string()], |r| r.get(0))?;
        Ok(serde_json::from_str(&raw)?)
    }).unwrap();
    assert_eq!(event_error, actual);
}
