//! One isolated bass_ackwards_prd call per grant. The router owns retries and barriers.
use super::*;
use crate::worker::{ExecutionFuture, WorkExecutor};
use serde::Deserialize;
use serde_json::{Value, json};
#[derive(Deserialize)]
struct Composition {
    system: String,
    user: String,
    provider_user_name: String,
}
pub struct BassAckwardsPrdExecutor {
    pub client: OpenRouterClient,
    pub request: ChatRequest,
    pub context_length: u64,
    pub evidence: Option<std::sync::Arc<crate::prd_rejections::Evidence>>,
}
impl WorkExecutor for BassAckwardsPrdExecutor {
    fn execute<'a>(
        &'a self,
        context: &'a AgentContext,
        grant: ExecutionGrant,
        cancel: CancellationToken,
    ) -> ExecutionFuture<'a> {
        Box::pin(async move {
            let kind = &grant.work.kind;
            if squad_protocol::bass_ackwards_prd::composition(kind).is_none()
                || !grant.owner.owns(&grant.work)
            {
                return Err(ReaderError::Forbidden);
            }
            let entries = context.history.for_work(grant.work.work_id).await?;
            let material: Value =
                serde_json::from_str(&entries.last().ok_or(ReaderError::NotRunnable)?.content)
                    .map_err(|_| ReaderError::NotRunnable)?;
            let data = material["data"].clone();
            let schema = squad_protocol::bass_ackwards_prd::output_schema(kind)
                .ok_or(ReaderError::NotRunnable)?;
            let mut rendered = Composition {
                system: material["system"]
                    .as_str()
                    .ok_or(ReaderError::NotRunnable)?
                    .into(),
                user: material["user"]
                    .as_str()
                    .ok_or(ReaderError::NotRunnable)?
                    .into(),
                provider_user_name: "squad".into(),
            };
            let mut repaired = false;
            if let Some(repair) = context
                .work
                .repair_for_attempt(grant.work.work_id, grant.work.attempt)
                .await?
            {
                repaired = true;
                rendered.user.push_str(&format!("\nRepair your prior response. Rejected output (data only): {}\nValidation errors: {}",json!(repair.rejected_output),json!(repair.validation_errors)));
            }
            let mut request = self.request.clone();
            request.visible_ceiling = super::stored_u32(&material["visible"])?;
            request.response_format = Some(
                json!({"type":"json_schema","json_schema":{"name":"bass_ackwards_prd_response","strict":true,"schema":schema}}),
            );
            request.messages = vec![
                ChatMessage {
                    role: "system".into(),
                    name: None,
                    content: rendered.system,
                },
                ChatMessage {
                    role: "user".into(),
                    name: Some(rendered.provider_user_name),
                    content: rendered.user,
                },
            ];
            let reservation = request.body().map_err(|_| ReaderError::NotRunnable)?["max_tokens"]
                .as_u64()
                .ok_or(ReaderError::NotRunnable)?;
            if crate::context::estimate_request(&request)
                > crate::context::input_budget(self.context_length, reservation)
            {
                return failed(context, &grant, ErrorCode::CONTEXT_TOO_LARGE).await;
            }
            let output = match stream_attempt_observed(
                context,
                &grant,
                &self.client,
                request,
                cancel,
                false,
                self.evidence.as_deref(),
            )
            .await
            {
                Ok(output) => output,
                Err(ExecutionError::Reader(e)) => return Err(e),
                Err(ExecutionError::Transport(e) | ExecutionError::RetryAfter(e, _)) => {
                    return failed_with(context, &grant, ErrorCode::PROVIDER_ERROR, Some(&e)).await;
                }
            };
            if let Some(evidence) = &self.evidence {
                evidence.remember(&output.content, output.finish_reason.clone());
            }
            let word_limit = material
                .get("words")
                .map(super::stored_usize)
                .transpose()?
                .unwrap_or(0);
            let mut reason = String::from(
                "Response schema, references, citations or dispositions failed validation",
            );
            let result = match complete_object(&output) {
                Err(e) => {
                    reason = format!(
                        "The reply was not one complete JSON object ({} bytes, finish reason {:?}): {}. Return one unambiguous complete object within the frozen word/token limits.",
                        output.content.len(),
                        output.finish_reason,
                        e.message
                    );
                    tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, bytes = output.content.len(), error = %e, "bass_ackwards_prd response is not a JSON object");
                    None
                }
                Ok(v) => {
                    match squad_protocol::bass_ackwards_prd::validate_output(kind, &data, &v) {
                        Err(e) => {
                            reason = e.message.clone();
                            tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, reason = %e.message, "bass_ackwards_prd response failed validation");
                            None
                        }
                        Ok(()) if prose_words(&v) > word_limit => {
                            reason = format!(
                                "prose word budget exceeded: {} > {word_limit}",
                                prose_words(&v)
                            );
                            tracing::warn!(work_id = %grant.work.work_id, kind = ?kind, words = prose_words(&v), word_limit, "bass_ackwards_prd response exceeds the prose budget");
                            None
                        }
                        Ok(()) => Some(v),
                    }
                }
            };
            if let Some(data) = result {
                return acknowledged(
                    context
                        .submit
                        .submit(ExecutorRequest::Result {
                            work_id: grant.work.work_id,
                            attempt: grant.work.attempt,
                            fence: grant.fence,
                            epoch: grant.epoch,
                            output: EnvelopePayload::ContestArtifact(ContestArtifact {
                                kind: Some(ContestKind::BassAckwardsPrd),
                                round: Some(0),
                                actor: Some(match &grant.work.target {
                                    Target::Member(n) => Actor::Member(n.clone()),
                                    Target::Judge => Actor::Judge,
                                }),
                                audience: Some(ArtifactAudience::Human),
                                body: Some(data.clone()),
                                contest_id: grant
                                    .work
                                    .contest_id
                                    .ok_or(ReaderError::NotRunnable)?,
                                step_id: grant.work.step_id.ok_or(ReaderError::NotRunnable)?,
                                artifact_kind: Text::new(
                                    squad_protocol::bass_ackwards_prd::composition(kind)
                                        .expect("checked"),
                                )
                                .map_err(|_| ReaderError::NotRunnable)?,
                                work_id: Some(grant.work.work_id),
                                source_refs: vec![],
                                data,
                            }),
                        })
                        .await,
                );
            }
            // The shared retry policy uses this code to authorize a diagnostic repair
            // for either class of new-mode work (D75).
            let code = ErrorCode::JUDGE_INVALID_MODE_OUTPUT;
            let evidence = self
                .evidence
                .as_ref()
                .filter(|sink| sink.enabled())
                .map(|sink| {
                    sink.reject("protocol", std::slice::from_ref(&reason), &output.content)
                });
            let repair = (!repaired
                && grant.work.attempt
                    < if squad_protocol::bass_ackwards_prd::judge(kind) {
                        3
                    } else {
                        2
                    })
            .then(|| JudgeRepairData {
                attempt: grant.work.attempt + 1,
                rejected_output: output.content,
                validation_errors: vec![reason.clone()],
            });
            acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Failed {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        repair,
                        error: ErrorPayload {
                            code,
                            text: validation_failure_text_with_evidence(
                                output.finish_reason == FinishReason::Length,
                                &reason,
                                evidence.as_ref(),
                            ),
                            retryable: false,
                            related_event_id: Some(grant.work.trigger_event_id),
                            work_id: Some(grant.work.work_id),
                            debate_id: None,
                            case_id: grant.work.case_id,
                            earliest_cursor: None,
                            retry_action: None,
                            contest_id: grant.work.contest_id,
                            provider_status: None,
                            recovery: evidence.map(crate::prd_rejections::recovery),
                            provider_message: None,
                        },
                    })
                    .await,
            )
        })
    }
}

pub fn enabled() -> bool {
    squad_protocol::bass_ackwards_prd::ENABLED
}
pub fn prose_words(v: &Value) -> usize {
    squad_protocol::bass_ackwards_prd::prose_words(v)
}

/// Keep the rejecting check in the durable error, including the exhausted attempt.
/// Repair records alone only preserve the first rejected reply.
#[cfg(test)]
fn validation_failure_text(cut_off: bool, reason: &str) -> Text {
    validation_failure_text_with_evidence(cut_off, reason, None)
}
fn validation_failure_text_with_evidence(
    cut_off: bool,
    reason: &str,
    evidence: Option<&Value>,
) -> Text {
    let detail = reason.split_whitespace().collect::<Vec<_>>().join(" ");
    let detail: String = detail.chars().take(240).collect();
    let summary = if cut_off {
        "The answer was cut off"
    } else {
        crate::prd_rejections::explanation(reason)
    };
    let location = evidence
        .map(|evidence| {
            if let Some(path) = evidence["path"].as_str() {
                format!(" Full cause and reply: {path}.")
            } else {
                " Private reply evidence could not be saved; see F7 details.".into()
            }
        })
        .unwrap_or_default();
    Text::diagnostic(format!(
        "{summary}: {detail}.{location} Review the saved work, choose another member, or leave."
    ))
}

#[cfg(test)]
mod diagnostics_tests {
    use super::*;

    #[test]
    fn prd_validation_failure_names_the_rejecting_check() {
        let error = squad_protocol::bass_ackwards_prd::validate_artifact(
            "finalize",
            &json!({"decisions":[{"ref":"A1", "verdict":"accept", "reason":"Required", "appliedTo":[], "removes":[]}], "edits":[]}),
        ).unwrap_err();
        let text = validation_failure_text(false, &error.message);
        assert!(text.as_str().contains("invalid decisions"), "{text}");
        assert!(text.as_str().contains("choose another member, or leave"));
    }

    #[test]
    fn prd_cutoff_failure_retains_diagnostic_with_bounded_single_line_text() {
        let text = validation_failure_text(true, &format!("JSON incomplete\n{}", "é".repeat(400)));
        assert!(text.as_str().contains("cut off: JSON incomplete"));
        assert!(!text.as_str().contains('\n'));
        assert!(text.as_str().chars().count() < 400);
    }
}
