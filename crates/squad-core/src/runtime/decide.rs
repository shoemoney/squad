//! One provider attempt using the last frozen, work-bound history projection.
use squad_agents::{
    agents::{ExecutionError, decide::DecideExecutor},
    openrouter::{ChatRequest, DeadlineClass, ExecutionPolicy},
    worker::WorkExecutor,
};
use squad_protocol::*;
pub async fn execute(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &squad_agents::openrouter::OpenRouterClient,
    _pack: &crate::prompts::PromptPack,
    _config: &SquadConfig,
    cancel: tokio_util::sync::CancellationToken,
) -> Result<(), ExecutionError> {
    let history = context.history.for_work(grant.work.work_id).await?;
    let frozen: serde_json::Value =
        serde_json::from_str(&history.last().ok_or(ReaderError::NotRunnable)?.content)
            .map_err(|_| ReaderError::NotRunnable)?;
    let request = prepare_request(grant, &frozen)?;
    let executor = DecideExecutor {
        client: client.clone(),
        request,
        context_length: frozen["contextLength"]
            .as_u64()
            .ok_or(ReaderError::NotRunnable)?,
    };
    executor
        .execute(context, grant.clone(), cancel)
        .await
        .map_err(|e| {
            tracing::warn!(work_id=%grant.work.work_id,error=?e,"decide executor failed");
            e.into()
        })
}

fn prepare_request(
    grant: &ExecutionGrant,
    frozen: &serde_json::Value,
) -> Result<ChatRequest, ReaderError> {
    Ok(ChatRequest {
        model: grant.binding.model.to_string(),
        messages: vec![],
        visible_ceiling: grant
            .work
            .max_output_tokens
            .or_else(|| grant.work.kind.new_mode_visible_tokens())
            .ok_or(ReaderError::NotRunnable)?,
        // Fallback readers overlay the replacement capabilities without
        // changing the original frozen projection's legacy field names.
        published_output_limit: validation::u32_field(
            frozen,
            if frozen.get("outputLimit").is_some() {
                "outputLimit"
            } else {
                "maxOutput"
            },
            None,
        )
        .map_err(|_| ReaderError::NotRunnable)?,
        supports_reasoning: frozen
            .get("supportsReasoning")
            .or_else(|| frozen.get("reasoning"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        supports_structured_output: frozen["supportsStructuredOutput"]
            .as_bool()
            .unwrap_or(false),
        reasoning_effort: grant.binding.effort,
        reasoning_explicit: false,
        response_format: None,
        policy: ExecutionPolicy::SingleAttempt(if grant.work.kind.new_mode_judge() {
            DeadlineClass::FinalJudge
        } else {
            DeadlineClass::DebateTurn
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decide_fallback_uses_replacement_output_and_reasoning_capabilities() {
        let case = CaseId::new();
        let grant = ExecutionGrant {
            price_ceiling: None,
            work: Work {
                work_id: WorkId::new(),
                message_id: MessageId::new(),
                in_reply_to_message_id: None,
                kind: WorkKind::DecideExplain,
                target: Target::Judge,
                context_id: ContextId(format!("judge:{case}")),
                trigger_event_id: EventId::new(),
                history_through: HistoryPosition::new(1).unwrap(),
                attempt: 1,
                debate_id: None,
                round: None,
                replay: None,
                case_id: Some(case),
                prompt_ref: None,
                max_output_tokens: Some(4096),
                contest_id: Some(ContestId::new()),
                step_id: Some(StepId::new()),
            },
            binding: ExecutorBinding {
                model: "fixture/replacement".parse().unwrap(),
                effort: ReasoningEffort::Low,
            },
            owner: ExecutorKey::Case(case),
            fence: 1,
            epoch: 1,
            lease_until: chrono::Utc::now(),
            deadline: None,
        };
        // ScopedReaders retains original fields and adds replacement capability
        // fields. The request must use the latter, including a false boolean.
        let fallback = json!({"maxOutput":65536,"reasoning":true,"outputLimit":2048,"supportsReasoning":false,"supportsStructuredOutput":true});
        let request = prepare_request(&grant, &fallback).unwrap();
        assert!(request.supports_structured_output);
        let body = request.body().unwrap();
        assert_eq!(body["max_tokens"], 2048);
        assert!(body.get("reasoning").is_none());
        assert_eq!(body["model"], "fixture/replacement");
        let fallback = json!({"maxOutput":1024,"reasoning":false,"outputLimit":65536,"supportsReasoning":true});
        let body = prepare_request(&grant, &fallback).unwrap().body().unwrap();
        assert!(body["max_tokens"].as_u64().unwrap() > 4096);
        assert!(body.get("reasoning").is_some());
        // Original admissions continue using their frozen field names.
        let original = json!({"maxOutput":2048,"reasoning":false});
        assert_eq!(
            prepare_request(&grant, &original).unwrap().body().unwrap()["max_tokens"],
            2048
        );
    }
}
