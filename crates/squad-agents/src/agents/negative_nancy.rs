//! Nancy uses the tournament's durable completed-answer reminder admission path.
use super::*;
use serde_json::{Value, json};
pub fn enabled() -> bool {
    squad_protocol::negative_nancy::ENABLED
}
/// Conservative guard over attack prose. Structured offTask also explicitly signals a non-answer.
pub fn off_task(body: &Value) -> bool {
    if body["offTask"]
        .as_str()
        .is_some_and(|s| !s.trim().is_empty())
    {
        return true;
    }
    let prose = body["reasons"].to_string().to_lowercase();
    [
        "great plan",
        "excellent plan",
        "solid plan",
        "well designed",
        "will succeed",
        "should work",
        "i recommend",
        "you should",
        "to fix",
        "fix this by",
        "instead, use",
        "add authentication",
        "the plan is sound",
    ]
    .iter()
    .any(|p| prose.contains(p))
}
#[allow(clippy::too_many_arguments)]
pub async fn execute(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    mut request: ChatRequest,
    data: &Value,
    validate: fn(&WorkKind, &Value, &Value) -> validation::ValidationResult,
    _already_repaired: bool,
    cancel: CancellationToken,
) -> Result<(), ReaderError> {
    let mut grant = grant.clone();
    let mut fallback = None;
    loop {
        let output = match stream_attempt(
            context,
            &grant,
            client,
            request.clone(),
            cancel.clone(),
            false,
        )
        .await
        {
            Ok(o) => o,
            Err(ExecutionError::Reader(e)) => return Err(e),
            Err(ExecutionError::Transport(e) | ExecutionError::RetryAfter(e, _)) => {
                if let Some(body) = fallback.take() {
                    return submit_body(context, &grant, label(body)).await;
                }
                return failed_with(context, &grant, ErrorCode::PROVIDER_ERROR, Some(&e)).await;
            }
        };
        let cut_off = output.finish_reason == FinishReason::Length;
        let decoded = complete_object(&output);
        let non_answer = !cut_off
            && grant.work.kind == WorkKind::NegativeNancyAttack
            && decoded.as_ref().map_or(true, |body| {
                off_task(body) || validate_shape(&grant.work.kind, body).is_err()
            });
        if non_answer && grant.work.attempt == 1 {
            let reminder_reason = match &decoded {
                Err(_) => "the reply was not complete JSON",
                Ok(body) if off_task(body) => "the reply included praise, defence or fixes",
                Ok(_) => "the reply did not match the critique structure",
            };
            let original = decoded
                .ok()
                .unwrap_or_else(|| json!({"reasons":[],"offTask":output.content}));
            fallback = Some(original.clone());
            request.messages.push(ChatMessage {
                role: "assistant".into(),
                name: None,
                content: output.content,
            });
            request.messages.push(ChatMessage{role:"user".into(),name:Some("squad".into()),content:format!("Reminder: give only concrete reasons this plan will fail. No praise, defence or fixes. Return JSON within 700 words. Required schema: {}. Filled example (use evidence from the actual target): {{\"reasons\":[{{\"title\":\"Unauthenticated requests\",\"severity\":\"high\",\"evidence\":\"All requests are accepted without authentication.\",\"duplicateOf\":null}}],\"offTask\":null}}", squad_protocol::negative_nancy::output_schema(&grant.work.kind).ok_or(ReaderError::NotRunnable)?)});
            match super::tournament::remind_completed_answer(
                context,
                &grant,
                Some(crate::context::estimate(&request.messages)),
            )
            .await
            {
                Ok(next) => {
                    grant = next;
                    provider_status(
                        context,
                        &grant,
                        false,
                        format!("Nancy critique {}: attempt 1 failed because {reminder_reason}; reminder attempt 2 requests only concrete failure reasons. /stop cancels.", grant.work.target),
                    ).await?;
                    continue;
                }
                Err(_) => return submit_body(context, &grant, label(original)).await,
            }
        }
        let mut body = decoded.unwrap_or_else(|_| json!({"reasons":[],"offTask":output.content}));
        if non_answer {
            body = label(body);
        }
        let valid = if cut_off {
            Err(validation::ValidationError {
                message: "The answer was cut off; return a shorter complete object".into(),
            })
        } else {
            validate_shape(&grant.work.kind, &body)
                .and_then(|()| validate(&grant.work.kind, data, &body))
        };
        match valid {
            Ok(()) => return submit_body(context, &grant, body).await,
            Err(reason) => {
                let repair = (grant.work.attempt < 2).then(|| JudgeRepairData {
                    attempt: grant.work.attempt + 1,
                    rejected_output: output.content,
                    validation_errors: vec![reason.message],
                });
                return acknowledged(context.submit.submit(ExecutorRequest::Failed{work_id:grant.work.work_id,attempt:grant.work.attempt,fence:grant.fence,epoch:grant.epoch,repair,error:ErrorPayload{recovery:None,code:ErrorCode::MODE_INVALID_OUTPUT,text:Text::new("This member could not supply valid Nancy output. Completed critiques are retained; /save keeps evidence; /stop leaves.").map_err(|_| ReaderError::NotRunnable)?,retryable:false,related_event_id:Some(grant.work.trigger_event_id),work_id:Some(grant.work.work_id),debate_id:None,case_id:None,earliest_cursor:None,retry_action:None,contest_id:grant.work.contest_id,provider_status:None,provider_message:None}}).await);
            }
        }
    }
}
fn label(body: Value) -> Value {
    // Keep the complete reply for the human, but never feed off-task reasons to the author.
    let text = body.to_string();
    json!({"reasons":[],"offTask":format!("Did not supply only failure reasons after reminder: {text}")})
}
async fn submit_body(
    context: &AgentContext,
    grant: &ExecutionGrant,
    body: Value,
) -> Result<(), ReaderError> {
    let actor = match &grant.work.target {
        Target::Member(n) => Actor::Member(n.clone()),
        _ => return Err(ReaderError::Forbidden),
    };
    let a = ContestArtifact {
        kind: Some(ContestKind::NegativeNancy),
        round: grant.work.round,
        actor: Some(actor),
        audience: Some(ArtifactAudience::Human),
        body: Some(body),
        contest_id: grant.work.contest_id.ok_or(ReaderError::NotRunnable)?,
        step_id: grant.work.step_id.ok_or(ReaderError::NotRunnable)?,
        artifact_kind: Text::new(
            squad_protocol::negative_nancy::composition(&grant.work.kind)
                .ok_or(ReaderError::NotRunnable)?,
        )
        .map_err(|_| ReaderError::NotRunnable)?,
        work_id: Some(grant.work.work_id),
        source_refs: vec![],
        data: json!({}),
    };
    acknowledged(
        context
            .submit
            .submit(ExecutorRequest::Result {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                output: EnvelopePayload::ContestArtifact(a),
            })
            .await,
    )
}
pub fn validate_shape(kind: &WorkKind, output: &Value) -> validation::ValidationResult {
    squad_protocol::negative_nancy::validate_artifact(
        squad_protocol::negative_nancy::composition(kind).unwrap_or(""),
        output,
    )
}
