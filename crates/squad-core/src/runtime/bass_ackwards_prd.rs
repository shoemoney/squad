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
struct QualitySubmit {
    inner: std::sync::Arc<dyn ExecutorSubmit>,
    work: std::sync::Arc<dyn WorkReader>,
    kind: WorkKind,
    data: serde_json::Value,
    trigger: EventId,
    case: Option<CaseId>,
    contest: Option<ContestId>,
    evidence: Option<std::sync::Arc<squad_agents::prd_rejections::Evidence>>,
}
impl ExecutorSubmit for QualitySubmit {
    fn submit(&self, mut request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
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
                    let evidence = self
                        .evidence
                        .as_ref()
                        .filter(|sink| sink.enabled())
                        .map(|sink| sink.reject("quality", &findings, &body.to_string()));
                    let explanation = squad_agents::prd_rejections::explanation(&findings[0]);
                    let location = evidence
                        .as_ref()
                        .map(squad_agents::prd_rejections::disclosure)
                        .unwrap_or_default();
                    let detail = findings[0].split_whitespace().collect::<Vec<_>>().join(" ");
                    let detail: String = detail.chars().take(240).collect();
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
                    return self
                        .inner
                        .submit(ExecutorRequest::Failed {
                            work_id,
                            attempt,
                            fence,
                            epoch,
                            repair,
                            error: ErrorPayload {
                                code: ErrorCode::JUDGE_INVALID_MODE_OUTPUT,
                                text: Text::diagnostic(format!(
                                    "{explanation}. PRD structure checks failed: {detail}.{location}"
                                )),
                                retryable: false,
                                related_event_id: Some(self.trigger),
                                work_id: Some(work_id),
                                debate_id: None,
                                case_id: self.case,
                                earliest_cursor: None,
                                retry_action: None,
                                contest_id: self.contest,
                                provider_status: None,
                                recovery: evidence.map(squad_agents::prd_rejections::recovery),
                                provider_message: None,
                            },
                        })
                        .await;
                }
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
        let submit = QualitySubmit {
            inner: inner.clone(),
            work: Arc::new(NoEarlierRepair),
            kind: WorkKind::BassAckwardsPrdMerge,
            data: serde_json::json!({}),
            trigger: EventId::new(),
            case: None,
            contest: None,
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
        for (attempt, archive_fails) in [(1, false), (limit, false), (limit, true)] {
            let inner = Arc::new(CapturedSubmit::default());
            let work_id = WorkId::new();
            let directory = tempfile::tempdir().unwrap();
            let config = SquadConfig::load_with_env(
                &squad_protocol::config::LoadOptions {
                    env_file: None,
                    data_dir: None,
                    working_dir: directory.path().to_owned(),
                    config_dir: None,
                    default_data_dir: directory.path().to_owned(),
                },
                &std::collections::BTreeMap::from([(
                    "OPENROUTER_API_KEY".into(),
                    "fixture-key".into(),
                )]),
            )
            .unwrap();
            if archive_fails {
                std::fs::write(directory.path().join("rejections"), "occupied").unwrap();
            }
            let evidence = Arc::new(squad_agents::prd_rejections::Evidence::for_attempt(
                directory.path(),
                config.openrouter_api_key,
                work_id,
                attempt,
                "fixture/model".into(),
                kind.clone(),
            ));
            let raw_reply = format!(" \n{}\n", serde_json::to_string_pretty(&body).unwrap());
            evidence.remember(&raw_reply, FinishReason::Length);
            let submit = QualitySubmit {
                inner: inner.clone(),
                work: Arc::new(NoEarlierRepair),
                kind: kind.clone(),
                data: data.clone(),
                trigger: EventId::new(),
                case: None,
                contest: Some(ContestId::new()),
                evidence: Some(evidence),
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
            let summary = &error.recovery.as_ref().unwrap().details["prdRejectionEvidence"];
            if archive_fails {
                assert!(summary["archiveError"].is_string());
                assert!(
                    error
                        .text
                        .as_str()
                        .contains("Private rejection evidence could not be saved"),
                    "exhausted quality rejection must name archive failure: {}",
                    error.text
                );
            } else {
                assert!(
                    error.recovery.as_ref().is_some_and(|recovery| {
                        recovery.details["prdRejectionEvidence"]["path"].is_string()
                    }),
                    "every rejected quality reply, including the exhausted attempt, needs private evidence"
                );
                let archive: serde_json::Value = serde_json::from_slice(
                    &std::fs::read(summary["path"].as_str().unwrap()).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    archive["body"], raw_reply,
                    "quality must preserve exact transport bytes rather than reserialize the object"
                );
                assert_eq!(archive["finishReason"], "length");
                assert_eq!(archive["attempt"], attempt);
                assert_eq!(archive["layer"], "quality");
                let findings =
                    crate::orchestrator::bass_ackwards_prd::quality_findings(&kind, &data, &body);
                assert_eq!(archive["rules"], findings.join("\n"));
            }
            assert!(
                summary.get("body").is_none(),
                "raw reply must never enter session events or exports"
            );
            assert!(
                error
                    .text
                    .as_str()
                    .contains("Original request terms missing"),
                "the current quality check remains visible even after all transport attempts: {}",
                error.text
            );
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
