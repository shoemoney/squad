//! Frozen scoped calls and crash-safe publication of a committed PRD report.
use squad_agents::{agents::ExecutionError, worker::WorkExecutor};
use squad_protocol::bass_ackwards_prd::*;
use squad_protocol::*;
use squad_store::{Result, bass_ackwards_prd as store, commit::CommitOutcome};
pub async fn execute(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &squad_agents::openrouter::OpenRouterClient,
    _pack: &crate::prompts::PromptPack,
    config: &SquadConfig,
    cancel: tokio_util::sync::CancellationToken,
) -> std::result::Result<(), ExecutionError> {
    let entries = context.history.for_work(grant.work.work_id).await?;
    let material: serde_json::Value =
        serde_json::from_str(&entries.last().ok_or(ReaderError::NotRunnable)?.content)
            .map_err(|_| ReaderError::NotRunnable)?;
    let model: squad_agents::resolver::Model =
        serde_json::from_value(material["model"].clone()).map_err(|_| ReaderError::NotRunnable)?;
    let registry =
        squad_agents::registry::Registry::new(config).map_err(|_| ReaderError::NotRunnable)?;
    let member = match &grant.work.target {
        Target::Member(n) => config.agents.iter().find(|a| &a.nick == n),
        Target::Judge => None,
    };
    let request = registry
        .work_request(member, &model, grant)
        .map_err(ExecutionError::Transport)?;
    // Reuse the executor's streaming, context guard, deadlines and repair path.
    // Only candidate document validation is supplied by core.
    let scoped = AgentContext {
        executor: context.executor.clone(),
        mailbox: tokio::sync::mpsc::channel(1).1,
        history: context.history.clone(),
        work: context.work.clone(),
        render: context.render.clone(),
        cancel: context.cancel.clone(),
        submit: std::sync::Arc::new(QualitySubmit {
            inner: context.submit.clone(),
            work: context.work.clone(),
            kind: grant.work.kind.clone(),
            data: material["data"].clone(),
            trigger: grant.work.trigger_event_id,
            case: grant.work.case_id,
            contest: grant.work.contest_id,
        }),
    };
    squad_agents::agents::bass_ackwards_prd::BassAckwardsPrdExecutor {
        client: client.clone(),
        request,
        context_length: u64::from(model.context_length),
    }
    .execute(&scoped, grant.clone(), cancel)
    .await?;
    Ok(())
}
struct QualitySubmit {
    inner: std::sync::Arc<dyn ExecutorSubmit>,
    work: std::sync::Arc<dyn WorkReader>,
    kind: WorkKind,
    data: serde_json::Value,
    trigger: EventId,
    case: Option<CaseId>,
    contest: Option<ContestId>,
}
impl ExecutorSubmit for QualitySubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if let ExecutorRequest::Result {
                work_id,
                attempt,
                fence,
                epoch,
                ref output,
            } = request
                && let EnvelopePayload::ContestArtifact(artifact) = output
                && let Some(body) = &artifact.body
            {
                let findings = crate::orchestrator::bass_ackwards_prd::quality_findings(
                    &self.kind, &self.data, body,
                );
                if !findings.is_empty() {
                    let repaired = self
                        .work
                        .repair_for_attempt(work_id, attempt)
                        .await
                        .map(|repair| repair.is_some())
                        .unwrap_or(true);
                    let repair = (!repaired
                        && attempt < u32::from(constants::attempt_limit(&self.kind)))
                    .then(|| JudgeRepairData {
                        attempt: attempt + 1,
                        rejected_output: body.to_string(),
                        validation_errors: findings
                            .into_iter()
                            .take(8)
                            .map(|f| {
                                f.chars()
                                    .scan(0, |bytes, c| {
                                        *bytes += c.len_utf8();
                                        (*bytes <= 200).then_some(c)
                                    })
                                    .collect()
                            })
                            .collect(),
                    });
                    return self.inner.submit(ExecutorRequest::Failed {
                        work_id, attempt, fence, epoch, repair,
                        error: ErrorPayload {
                            code: ErrorCode::JUDGE_INVALID_MODE_OUTPUT,
                            text: Text::new("PRD requirements or producer dependencies failed structure checks.").expect("constant error"),
                            retryable: false, related_event_id: Some(self.trigger),
                            work_id: Some(work_id), debate_id: None, case_id: self.case,
                            earliest_cursor: None, retry_action: None, contest_id: self.contest,
                            provider_status: None, recovery: None, provider_message: None,
                        },
                    }).await;
                }
            }
            self.inner.submit(request).await
        })
    }
}
pub fn save_file(router: &mut crate::router::Router, contest: ContestId) -> Result<CommitOutcome> {
    use sha2::{Digest, Sha256};
    let (setup, mut report, state) = router.store.call(move |db| {
        Ok((
            store::setup(db, contest)?,
            store::get::<BassAckwardsPrdReport>(db, contest, "report")?,
            store::state(db, contest)?,
        ))
    })?;
    let doc = router
        .store
        .call(move |db| store::get::<BassAckwardsPrdDocument>(db, contest, "document"))?;
    let filename = format!(
        "{}-{contest}-prd.md",
        crate::orchestrator::bass_ackwards_prd::slug(&doc.title)
    );
    let (protected_report, source_fields) =
        crate::export::owned::protect_prd_report(&report).map_err(|_| store::invalid())?;
    report = protected_report;
    report.markdown = crate::export::bass_ackwards_prd::saved_report_text(&report);
    let events = router
        .store
        .call(|db| squad_store::events::page(db, None, usize::MAX))?;
    let mut meta = crate::export::result::metadata(
        &events,
        contest,
        ContestKind::BassAckwardsPrd,
        &doc.title,
        false,
    );
    let prices = router
        .store
        .call(|db| crate::export::advice::retained_prices(db))?;
    meta.provenance =
        crate::export::advice::provenance_with_prices(&events, Some(contest), None, &prices);
    meta.sources = source_fields;
    meta.session_id = router
        .store
        .call(|db| Ok(crate::export::managed_session_id(db)))?;
    report.markdown =
        crate::export::result::render(&report.markdown, ContestKind::BassAckwardsPrd, &meta);
    let write = crate::export::write_export_file(
        std::path::Path::new(&setup.data_dir),
        &filename,
        report.markdown.as_bytes(),
    );
    let id = EventId::new();
    router.store.commit(
        id,
        "contest-engine".into(),
        squad_store::commit::digest(&state)?,
        move |tx, g| {
            let mut s = store::state(tx, contest)?;
            if s != state || s.state != BassAckwardsPrdStatus::Saving {
                return Err(store::invalid());
            }
            // Saving owns its own durable step; it can be reconstructed after a crash.
            let step = ContestStep {
                contest_id: contest,
                step_id: StepId::new(),
                ordinal: 12,
                script_version: Text::new("bass-ackwards-prd-v1").expect("script"),
                move_name: ContestMove::Report,
                inputs: vec![],
                assignments: vec![],
            };
            let seq = g.push(
                tx,
                crate::router::envelope(
                    id,
                    Actor::System,
                    vec![Recipient::Me],
                    EnvelopePayload::ContestStep(step.clone()),
                ),
            )?;
            squad_store::contests::associate(tx, contest, ContestKind::BassAckwardsPrd, seq)?;
            squad_store::contest_steps::insert(tx, &step, seq)?;
            s.step_id = Some(step.step_id);
            let mut report = report;
            let reason = match write {
                Ok(path) => {
                    let saved = BassAckwardsPrdSaved {
                        filename,
                        path: path.to_string_lossy().into_owned(),
                        bytes: report.markdown.len() as u64,
                        sha256: format!("{:x}", Sha256::digest(report.markdown.as_bytes())),
                    };
                    crate::router::bass_ackwards_prd::artifact(
                        tx,
                        g,
                        id,
                        &s,
                        "saved",
                        serde_json::to_value(&saved)?,
                    )?;
                    store::put(tx, contest, "saved", &saved)?;
                    // The published report must describe the bytes actually written,
                    // including final document metadata and authoritative provenance.
                    crate::router::bass_ackwards_prd::artifact(
                        tx,
                        g,
                        id,
                        &s,
                        "report",
                        serde_json::to_value(&report)?,
                    )?;
                    store::put(tx, contest, "report", &report)?;
                    if store::optional::<bool>(tx, contest, "judge_failed")?.unwrap_or(false) {
                        "judge_failed"
                    } else if report.checks.covered {
                        "saved"
                    } else {
                        "saved_with_findings"
                    }
                }
                Err(e) => {
                    report.path = None;
                    report.save_error = Some(e.to_string());
                    crate::router::bass_ackwards_prd::artifact(
                        tx,
                        g,
                        id,
                        &s,
                        "report",
                        serde_json::to_value(&report)?,
                    )?;
                    store::put(tx, contest, "report", &report)?;
                    "save_failed"
                }
            };
            s.state = if reason == "judge_failed" {
                BassAckwardsPrdStatus::Failed
            } else {
                BassAckwardsPrdStatus::Complete
            };
            s.terminal_reason = Some(Text::new(reason).expect("reason"));
            let version = s.state_version;
            s.state_version = s.state_version.saturating_add(1);
            crate::router::bass_ackwards_prd::save(tx, g, id, &s, Some(version))?;
            Ok(g.accepted(id))
        },
    )
}

#[cfg(test)]
mod quality_submit_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct NoEarlierRepair;
    impl WorkReader for NoEarlierRepair {
        fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>> {
            Box::pin(async { Ok(vec![]) })
        }
        fn get(&self, _: WorkId) -> ReaderFuture<'_, Option<WorkRecord>> {
            Box::pin(async { Ok(None) })
        }
        fn repair_for_attempt(
            &self,
            _: WorkId,
            _: u32,
        ) -> ReaderFuture<'_, Option<JudgeRepairData>> {
            Box::pin(async { Ok(None) })
        }
    }
    #[derive(Default)]
    struct CapturedSubmit(Mutex<Vec<ExecutorRequest>>);
    impl ExecutorSubmit for CapturedSubmit {
        fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
            self.0.lock().unwrap().push(request);
            Box::pin(async {
                RequestResult::Accepted {
                    request_id: EventId::new(),
                    event_ids: vec![],
                    cursor: None,
                }
            })
        }
    }
    #[tokio::test]
    async fn quality_failure_after_transport_retries_never_requests_an_unauthorized_attempt() {
        let captured: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap();
        let kind = WorkKind::BassAckwardsPrdMerge;
        let limit = u32::from(constants::attempt_limit(&kind));
        let data =
            serde_json::json!({"endResult":captured["setup"]["endResult"],"done":captured["done"]});
        let body = captured["document"].clone();
        assert!(
            !crate::orchestrator::bass_ackwards_prd::quality_findings(&kind, &data, &body)
                .is_empty()
        );
        for attempt in [1, limit] {
            let inner = Arc::new(CapturedSubmit::default());
            let work_id = WorkId::new();
            let submit = QualitySubmit {
                inner: inner.clone(),
                work: Arc::new(NoEarlierRepair),
                kind: kind.clone(),
                data: data.clone(),
                trigger: EventId::new(),
                case: None,
                contest: Some(ContestId::new()),
            };
            let request = ExecutorRequest::Result {
                work_id,
                attempt,
                fence: 7,
                epoch: 9,
                output: EnvelopePayload::ContestArtifact(ContestArtifact {
                    kind: Some(ContestKind::BassAckwardsPrd),
                    round: Some(0),
                    actor: Some(Actor::Judge),
                    audience: Some(ArtifactAudience::Human),
                    body: Some(body.clone()),
                    contest_id: ContestId::new(),
                    step_id: StepId::new(),
                    artifact_kind: Text::new("merge").unwrap(),
                    work_id: Some(work_id),
                    source_refs: vec![],
                    data: body.clone(),
                }),
            };
            assert!(matches!(
                submit.submit(request).await,
                RequestResult::Accepted { .. }
            ));
            let forwarded = inner.0.lock().unwrap();
            assert_eq!(forwarded.len(), 1);
            let ExecutorRequest::Failed {
                work_id: actual,
                attempt: actual_attempt,
                fence,
                epoch,
                repair,
                error,
            } = &forwarded[0]
            else {
                panic!("quality-invalid output must become a settled failure")
            };
            assert_eq!(
                (*actual, *actual_attempt, *fence, *epoch),
                (work_id, attempt, 7, 9)
            );
            assert_eq!(error.code, ErrorCode::JUDGE_INVALID_MODE_OUTPUT);
            if attempt == limit {
                assert!(
                    repair.is_none(),
                    "no repair is authorized after the final transport attempt"
                );
            } else {
                assert_eq!(repair.as_ref().unwrap().attempt, attempt + 1);
            }
        }
    }
}
