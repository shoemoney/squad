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
    let evidence = std::sync::Arc::new(squad_agents::prd_rejections::Evidence::new(
        &config.data_dir,
        config.openrouter_api_key.clone(),
        grant,
    ));
    // Reuse the executor's streaming, context guard, deadlines and repair path.
    // Core adds evidence pointers to failures; prose findings never reject output.
    let scoped = AgentContext {
        executor: context.executor.clone(),
        mailbox: tokio::sync::mpsc::channel(1).1,
        history: context.history.clone(),
        work: context.work.clone(),
        render: context.render.clone(),
        cancel: context.cancel.clone(),
        submit: std::sync::Arc::new(EvidenceSubmit {
            inner: context.submit.clone(),
            evidence: Some(evidence.clone()),
        }),
    };
    squad_agents::agents::bass_ackwards_prd::BassAckwardsPrdExecutor {
        client: client.clone(),
        request,
        context_length: u64::from(model.context_length),
        evidence: Some(evidence),
    }
    .execute(&scoped, grant.clone(), cancel)
    .await?;
    Ok(())
}
struct EvidenceSubmit {
    inner: std::sync::Arc<dyn ExecutorSubmit>,
    evidence: Option<std::sync::Arc<squad_agents::prd_rejections::Evidence>>,
}
impl ExecutorSubmit for EvidenceSubmit {
    fn submit(&self, mut request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            // Lost results settle during Account, before any Failed callback.
            // Carry only the sanitized private-file pointer and checks, never body bytes.
            if let ExecutorRequest::Account { record, .. } = &mut request
                && record.provider_metadata.get("resultUnknown")
                    == Some(&serde_json::Value::Bool(true))
                && let Some(summary) = self
                    .evidence
                    .as_ref()
                    .and_then(|sink| sink.latest_rejection())
            {
                record
                    .provider_metadata
                    .insert("prdRejectionEvidence".into(), summary);
            }
            if let ExecutorRequest::Failed { error, .. } = &mut request
                && let Some(summary) = self
                    .evidence
                    .as_ref()
                    .and_then(|sink| sink.latest_rejection())
                && !error.recovery.as_ref().is_some_and(|recovery| {
                    recovery.details.get("prdRejectionEvidence") == Some(&summary)
                })
            {
                let rules = summary["rules"].as_str().unwrap_or_default();
                error.text = Text::diagnostic(format!(
                    "{}. Rejected reply: {rules}.{}",
                    error.text,
                    squad_agents::prd_rejections::disclosure(&summary)
                ));
                let recovery = error
                    .recovery
                    .get_or_insert_with(|| squad_agents::prd_rejections::recovery(summary.clone()));
                recovery.details["prdRejectionEvidence"] = summary;
            }
            self.inner.submit(request).await
        })
    }
}
pub fn save_file(router: &mut crate::router::Router, contest: ContestId) -> Result<CommitOutcome> {
    use sha2::{Digest, Sha256};
    let (setup, report, state) = router.store.call(move |db| {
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
    async fn transport_evidence_preserves_provider_classification_and_existing_recovery() {
        let directory = tempfile::tempdir().unwrap();
        let config = SquadConfig::load_with_env(
            &config::LoadOptions {
                env_file: None,
                data_dir: None,
                working_dir: directory.path().into(),
                config_dir: None,
                default_data_dir: directory.path().into(),
            },
            &std::collections::BTreeMap::from([(
                "OPENROUTER_API_KEY".into(),
                "fixture-key".into(),
            )]),
        )
        .unwrap();
        let work_id = WorkId::new();
        let evidence = Arc::new(squad_agents::prd_rejections::Evidence::for_attempt(
            directory.path(),
            config.openrouter_api_key,
            work_id,
            3,
            "fixture/model".into(),
            WorkKind::BassAckwardsPrdMerge,
        ));
        evidence.remember_partial("PRIVATE TRANSPORT FRAGMENT");
        evidence.reject(
            "transport",
            &["The reply ended before completion: connection closed".into()],
            "",
        );
        let inner = Arc::new(CapturedSubmit::default());
        let submit = EvidenceSubmit {
            inner: inner.clone(),
            evidence: Some(evidence),
        };
        let mut original =
            crate::router::error(ErrorCode::RATE_LIMITED, "Original provider failure");
        original.provider_status = Some(429);
        original.provider_message=Some(serde_json::json!({"error":{"message":"Rate limit exceeded: free-models-per-day-high-balance.","metadata":{"limit_source":"openrouter_free_tier_daily"}}}).to_string());
        original.recovery = Some(squad_agents::prd_rejections::recovery(
            serde_json::json!({}),
        ));
        original.recovery.as_mut().unwrap().details["existing"] = serde_json::json!("kept");
        assert!(free_quota::is_allowance_refusal(&original));
        submit
            .submit(ExecutorRequest::Failed {
                work_id,
                attempt: 3,
                fence: 7,
                epoch: 9,
                error: original.clone(),
                repair: None,
            })
            .await;
        let requests = inner.0.lock().unwrap();
        let ExecutorRequest::Failed { error, repair, .. } = &requests[0] else {
            panic!("failure was replaced")
        };
        assert_eq!(error.code, original.code);
        assert_eq!(error.provider_status, original.provider_status);
        assert_eq!(error.provider_message, original.provider_message);
        assert_eq!(error.retryable, original.retryable);
        assert_eq!(error.retry_action, original.retry_action);
        assert!(free_quota::is_allowance_refusal(error));
        assert!(repair.is_none());
        assert_eq!(
            error.recovery.as_ref().unwrap().options,
            original.recovery.as_ref().unwrap().options
        );
        assert_eq!(error.recovery.as_ref().unwrap().details["existing"], "kept");
        assert!(error.text.as_str().contains("Full cause and reply:"));
        assert!(
            !serde_json::to_string(error)
                .unwrap()
                .contains("PRIVATE TRANSPORT FRAGMENT")
        );
    }

    #[tokio::test]
    async fn prose_findings_forward_original_result_without_repair() {
        let captured: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/prd-quality/captured-task-tracker.json"
        ))
        .unwrap();
        for prose in [
            "Do not start before task 1",
            "Telemetry client is optional; offline logs suffice",
            "Requires K3; K4 is optional",
        ] {
            let mut body = captured["document"].clone();
            body["milestones"][0]["phases"][0]["lineItems"][0]["text"] =
                serde_json::json!("Build the telemetry client");
            body["milestones"][0]["phases"][0]["lineItems"][1]["precondition"] =
                serde_json::json!(prose);
            let inner = Arc::new(CapturedSubmit::default());
            let submit = EvidenceSubmit {
                inner: inner.clone(),
                evidence: None,
            };
            let work_id = WorkId::new();
            submit
                .submit(ExecutorRequest::Result {
                    work_id,
                    attempt: 1,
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
                })
                .await;
            let forwarded = inner.0.lock().unwrap();
            let ExecutorRequest::Result {
                output: EnvelopePayload::ContestArtifact(artifact),
                ..
            } = &forwarded[0]
            else {
                panic!("prose finding must never reject or repair: {prose}")
            };
            assert_eq!(artifact.body.as_ref(), Some(&body));
            assert_eq!(forwarded.len(), 1);
        }
    }
}
