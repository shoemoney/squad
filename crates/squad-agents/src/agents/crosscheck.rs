//! Structured crosscheck calls. Each invocation uses only one authorized step payload.
use super::*;
use crate::accounting::acknowledged;
use crate::worker::{ExecutionFuture, WorkExecutor};
pub struct CrosscheckExecutor {
    pub client: OpenRouterClient,
    pub request: ChatRequest,
    pub material: CrosscheckCaseMaterial,
}
impl WorkExecutor for CrosscheckExecutor {
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            if !grant.work.kind.is_crosscheck() || grant.work.kind != self.material.work_kind() {
                return Err(ReaderError::Forbidden);
            }
            let output = match stream_attempt(
                context,
                &grant,
                &self.client,
                self.request.clone(),
                cancel,
                false,
            )
            .await
            {
                Ok(o) => o,
                Err(ExecutionError::Reader(e)) => return Err(e),
                Err(ExecutionError::Transport(e) | ExecutionError::RetryAfter(e, _)) => {
                    failed_with(context, &grant, ErrorCode::PROVIDER_ERROR, Some(&e)).await?;
                    return Err(ReaderError::NotRunnable);
                }
            };
            let data = complete_json(&output).ok();
            let mut reason = String::from("Response does not match the assigned crosscheck task");
            let valid = match &data {
                None => {
                    reason = format!(
                        "The reply was not one complete JSON object ({} bytes, finish reason {:?}); it was probably cut off. Shorten every reason and return the whole object.{}",
                        output.content.len(),
                        output.finish_reason,
                        if grant.work.kind == WorkKind::CrosscheckRule {
                            " In a ruling, cells lists only challenged or changed cells; leave every other cell out, and use [] when there are none."
                        } else {
                            ""
                        }
                    );
                    tracing::warn!(work_id = %grant.work.work_id, kind = ?grant.work.kind, bytes = output.content.len(), "crosscheck response is not JSON");
                    false
                }
                Some(data) => match validate_response(&self.material, data.clone()) {
                    Ok(()) => true,
                    Err(e) => {
                        reason = e.message.clone();
                        tracing::warn!(work_id = %grant.work.work_id, kind = ?grant.work.kind, reason = %e.message, "crosscheck response failed validation");
                        false
                    }
                },
            };
            if !valid {
                let mut error = ErrorPayload {
                    code: ErrorCode::JUDGE_INVALID_MODE_OUTPUT,
                    text: Text::public(squad_protocol::PublicCause::InvalidOutput {
                        format: squad_protocol::OutputFormat::Crosscheck,
                        cut_off: false,
                    }),
                    retryable: false,
                    related_event_id: Some(grant.work.trigger_event_id),
                    work_id: Some(grant.work.work_id),
                    debate_id: None,
                    case_id: grant.work.case_id,
                    earliest_cursor: None,
                    retry_action: None,
                    contest_id: grant.work.contest_id,
                    provider_status: None,
                    recovery: None,
                    provider_message: None,
                };
                let repair = (grant.work.kind.is_crosscheck_judge() && grant.work.attempt == 1)
                    .then(|| JudgeRepairData {
                        attempt: grant.work.attempt + 1,
                        rejected_output: output.content,
                        validation_errors: vec![reason.clone()],
                    });
                if grant.work.kind.is_crosscheck_member() {
                    error.code = ErrorCode::MODE_INVALID_OUTPUT;
                }
                return acknowledged(
                    context
                        .submit
                        .submit(ExecutorRequest::Failed {
                            work_id: grant.work.work_id,
                            attempt: grant.work.attempt,
                            fence: grant.fence,
                            epoch: grant.epoch,
                            error,
                            repair,
                        })
                        .await,
                );
            }
            // valid was false for None; that branch returned a failure above.
            // composition is a fixed nonempty string for every material variant.
            acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Result {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        output: EnvelopePayload::ContestArtifact(ContestArtifact {
                            kind: None,
                            round: None,
                            actor: None,
                            audience: None,
                            body: None,
                            contest_id: grant.work.contest_id.ok_or(ReaderError::Forbidden)?,
                            step_id: grant.work.step_id.ok_or(ReaderError::Forbidden)?,
                            artifact_kind: Text::new(self.material.composition())
                                .expect("composition"),
                            work_id: Some(grant.work.work_id),
                            source_refs: vec![],
                            data: data.expect("validated"),
                        }),
                    })
                    .await,
            )
        })
    }
}
pub fn validate_response(
    material: &CrosscheckCaseMaterial,
    value: serde_json::Value,
) -> validation::ValidationResult {
    match material {
        CrosscheckCaseMaterial::ExtractGoal { .. } => {
            validation::decode::<CrosscheckGoal>(&value)?;
        }
        CrosscheckCaseMaterial::Inventory { .. } => {
            validation::decode::<CrosscheckInventoryResponse>(&value)?.validate()?
        }
        CrosscheckCaseMaterial::NormalizeInventory { inventories, .. } => {
            validation::decode::<CrosscheckNormalization>(&value)?.validate(inventories)?;
        }
        CrosscheckCaseMaterial::Review { plan, cells } => {
            validation::decode::<CrosscheckReviewResponse>(&value)?.validate(
                &cells.iter().map(|c| c.cell_id).collect::<Vec<_>>(),
                plan.as_str(),
            )?
        }
        CrosscheckCaseMaterial::Audit { samples, .. } => {
            validation::decode::<CrosscheckAuditResponse>(&value)?
                .validate(&samples.iter().map(|c| c.cell_id).collect::<Vec<_>>())?
        }
        CrosscheckCaseMaterial::Rule {
            plan,
            grid,
            audits,
            reviews,
        } => {
            let ruling = validation::decode::<CrosscheckRuling>(&value)?;
            ruling.validate(grid, audits, plan.as_str())?;
            validation::ensure(
                ruling.cells.iter().all(|cell| {
                    cell.status == CrosscheckDisposition::Gap
                        || reviews
                            .iter()
                            .flat_map(|r| &r.response.cells)
                            .any(|review| review.cell_id == cell.cell_id)
                }),
                "failed review cells remain gaps",
            )?;
        }
    }
    Ok(())
}
