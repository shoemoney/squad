//! One provider attempt; repair and retry scheduling remain router-owned.
//! The shared failure classifier currently recognizes JUDGE_INVALID_MODE_OUTPUT for
//! every structured repair, including member work; use it until the integrator
//! adds MODE_INVALID_OUTPUT to that classifier.
use super::*;
use serde_json::Value;
pub fn enabled() -> bool {
    squad_protocol::negotiate::ENABLED
}
pub async fn execute(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    request: ChatRequest,
    data: &Value,
    cancel: CancellationToken,
) -> Result<(), ExecutionError> {
    let output = match stream_attempt(context, grant, client, request, cancel, false).await {
        Ok(o) => o,
        Err(ExecutionError::Reader(e)) => return Err(e.into()),
        Err(ExecutionError::Transport(e) | ExecutionError::RetryAfter(e, _)) => {
            return failed_with(context, grant, ErrorCode::PROVIDER_ERROR, Some(&e))
                .await
                .map_err(Into::into);
        }
    };
    let validated = validate_response(&grant.work.kind, data, &output);
    match validated {
        Ok(body) => {
            let actor = match &grant.work.target {
                Target::Judge => Actor::Judge,
                Target::Member(n) => Actor::Member(n.clone()),
            };
            let name = match grant.work.kind {
                WorkKind::NegotiateMap => "negotiate.map",
                WorkKind::NegotiateBrief => "negotiate.brief",
                WorkKind::NegotiatePackage => "negotiate.package",
                WorkKind::NegotiateMove => "negotiate.move",
                WorkKind::NegotiateCounter => "negotiate.counter",
                WorkKind::NegotiatePlaybook => "negotiate.playbook",
                _ => return Err(ReaderError::Forbidden.into()),
            };
            acknowledged(
                context
                    .submit
                    .submit(ExecutorRequest::Result {
                        work_id: grant.work.work_id,
                        attempt: grant.work.attempt,
                        fence: grant.fence,
                        epoch: grant.epoch,
                        output: EnvelopePayload::ContestArtifact(ContestArtifact {
                            kind: Some(ContestKind::Negotiate),
                            round: Some(
                                data.get("round")
                                    .map(super::stored_u32)
                                    .transpose()?
                                    .unwrap_or(0),
                            ),
                            actor: Some(actor),
                            audience: Some(ArtifactAudience::Human),
                            body: Some(body.clone()),
                            contest_id: grant.work.contest_id.ok_or(ReaderError::NotRunnable)?,
                            step_id: grant.work.step_id.ok_or(ReaderError::NotRunnable)?,
                            artifact_kind: name.parse().map_err(|_| ReaderError::NotRunnable)?,
                            work_id: Some(grant.work.work_id),
                            source_refs: vec![],
                            data: body,
                        }),
                    })
                    .await,
            )
            .map_err(Into::into)
        }
        Err(reason) => {
            let judge = matches!(
                grant.work.kind,
                WorkKind::NegotiateBrief | WorkKind::NegotiatePlaybook
            );
            let prior = context
                .work
                .repair_for_attempt(grant.work.work_id, grant.work.attempt)
                .await?;
            let repair =
                (grant.work.attempt < if judge { 3 } else { 2 } && prior.is_none()).then(|| {
                    JudgeRepairData {
                        attempt: grant.work.attempt + 1,
                        rejected_output: output.content,
                        validation_errors: vec![reason],
                    }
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
                            code: ErrorCode::JUDGE_INVALID_MODE_OUTPUT,
                            text: Text::public(squad_protocol::PublicCause::InvalidOutput {
                                format: squad_protocol::OutputFormat::Negotiate,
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
                        },
                    })
                    .await,
            )
            .map_err(Into::into)
        }
    }
}

fn validate_response(
    kind: &WorkKind,
    data: &Value,
    output: &StreamOutput,
) -> Result<Value, String> {
    complete_json(output)
        .map_err(|e| e.to_string())
        .and_then(|body| {
            squad_protocol::negotiate::validate_output(kind, data, &body)
                .map(|()| body)
                .map_err(|e| e.message)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negotiate_rejects_closed_valid_map_when_provider_reports_cutoff() {
        let map = serde_json::json!({
            "ourInterests": ["Keep delivery predictable"],
            "ourBatna": "Use another vendor",
            "counterpartInterests": [],
            "counterpartBatna": "Use another buyer",
            "zopa": [],
            "tactics": []
        });
        let data = serde_json::json!({"wordLimit": 200});
        let mut output = StreamOutput {
            content: map.to_string(),
            finish_reason: FinishReason::Stop,
            usage: None,
        };
        assert_eq!(
            validate_response(&WorkKind::NegotiateMap, &data, &output).unwrap(),
            map
        );
        output.finish_reason = FinishReason::Length;
        assert!(
            validate_response(&WorkKind::NegotiateMap, &data, &output)
                .unwrap_err()
                .contains("cut off")
        );
    }
}
