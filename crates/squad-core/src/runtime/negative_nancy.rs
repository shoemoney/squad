//! Assemble one call from the frozen, capability-filtered step history.
use squad_agents::{agents::ExecutionError, openrouter::*};
use squad_protocol::*;
pub async fn execute(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    pack: &crate::prompts::PromptPack,
    _config: &SquadConfig,
    cancel: tokio_util::sync::CancellationToken,
) -> Result<(), ExecutionError> {
    let history = context.history.for_work(grant.work.work_id).await?;
    let frozen: serde_json::Value = serde_json::from_str(
        &history.last().ok_or(ReaderError::NotRunnable)?.content,
    )
    .map_err(|e| {
        tracing::warn!(error=?e,"Negative Nancy preparation failed");
        ReaderError::NotRunnable
    })?;
    let data = &frozen["data"];
    let repair = context
        .work
        .repair_for_attempt(grant.work.work_id, grant.work.attempt)
        .await?;
    let system = frozen["prompt"][if repair.is_some() {
        "repairSystem"
    } else {
        "system"
    }]
    .as_str()
    .ok_or(ReaderError::NotRunnable)?;
    let user = frozen["prompt"][if repair.is_some() {
        "repairUser"
    } else {
        "user"
    }]
    .as_str()
    .ok_or(ReaderError::NotRunnable)?;
    let inputs = crate::prompts::inputs_negative_nancy::frozen_inputs(
        &grant.work,
        data,
        repair.as_ref(),
        system,
        user,
    )
    .map_err(|e| {
        tracing::warn!(error=?e,"Negative Nancy preparation failed");
        ReaderError::NotRunnable
    })?;
    let name = squad_protocol::negative_nancy::composition(&grant.work.kind)
        .ok_or(ReaderError::NotRunnable)?;
    let rendered = pack
        .render_frozen_composition(name, system, user, &inputs)
        .map_err(|e| {
            tracing::warn!(error=?e,"Negative Nancy preparation failed");
            ReaderError::NotRunnable
        })?;
    let request = ChatRequest {
        model: grant.binding.model.to_string(),
        messages: vec![
            ChatMessage {
                role: "system".into(),
                name: None,
                content: rendered.system,
            },
            ChatMessage {
                role: "user".into(),
                name: Some("squad".into()),
                content: rendered.user,
            },
        ],
        visible_ceiling: validation::u32_field(&frozen, "visibleTokens", None)
            .map_err(|_| ReaderError::NotRunnable)?,
        published_output_limit: validation::u32_field(&frozen, "outputLimit", None)
            .map_err(|_| ReaderError::NotRunnable)?,
        supports_reasoning: frozen["supportsReasoning"].as_bool().unwrap_or(false),
        supports_structured_output: frozen["supportsStructuredOutput"]
            .as_bool()
            .unwrap_or(false),
        reasoning_effort: constants::effective_effort(&grant.work.kind, grant.binding.effort),
        reasoning_explicit: false,
        response_format: Some(
            serde_json::json!({"type":"json_schema","json_schema":{"name":"negative_nancy","strict":true,"schema":squad_protocol::negative_nancy::output_schema(&grant.work.kind)}}),
        ),
        // The shared executor enforces Nancy's 180-second member-turn cap.
        // Retain this policy's separately bounded model-cooldown credit.
        policy: ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry {
            visible_tokens: grant.work.max_output_tokens.unwrap_or(2048),
        }),
    };
    let reservation = request.body().map_err(ExecutionError::Transport)?["max_tokens"]
        .as_u64()
        .ok_or(ReaderError::NotRunnable)?;
    if squad_agents::context::estimate(&request.messages)
        > squad_agents::context::input_budget(
            frozen["contextLength"]
                .as_u64()
                .ok_or(ReaderError::NotRunnable)?,
            reservation,
        )
    {
        return squad_agents::agents::failed(context, grant, ErrorCode::CONTEXT_TOO_LARGE)
            .await
            .map_err(Into::into);
    }
    squad_agents::agents::negative_nancy::execute(
        context,
        grant,
        client,
        request,
        data,
        crate::router::negative_nancy::validate_output,
        repair.is_some(),
        cancel,
    )
    .await
    .map_err(Into::into)
}
