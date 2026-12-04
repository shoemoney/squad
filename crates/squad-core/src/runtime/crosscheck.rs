//! Prepare a fresh request from the owning work capability, never room history.
use super::*;
use squad_agents::{openrouter::ChatMessage, worker::WorkExecutor};
pub(super) async fn execute(
    context: &AgentContext,
    grant: ExecutionGrant,
    cancel: CancellationToken,
    client: &OpenRouterClient,
    config: &SquadConfig,
    pack: &PromptPack,
    models: &squad_agents::resolver::Catalog,
) -> Result<(), ReaderError> {
    match prepare(context, &grant, client, config, pack, models).await {
        Ok(executor) => executor.execute(context, grant, cancel).await,
        Err(ReaderError::StoreUnavailable { message })
            if message == "CROSSCHECK_PROMPT_SOURCE_MISSING" =>
        {
            missing_prompt(context, &grant).await
        }
        Err(error) => {
            squad_agents::agents::failed(context, &grant, ErrorCode::CONTEXT_TOO_LARGE).await?;
            Err(error)
        }
    }
}
async fn prepare(
    context: &AgentContext,
    grant: &ExecutionGrant,
    client: &OpenRouterClient,
    config: &SquadConfig,
    _current_pack: &PromptPack,
    models: &squad_agents::resolver::Catalog,
) -> Result<squad_agents::agents::crosscheck::CrosscheckExecutor, ReaderError> {
    let values = context
        .work
        .prompt_values_for_work(grant.work.work_id)
        .await?;
    let frozen: Option<serde_json::Value> = values
        .get("crosscheck_frozen_prompt")
        .map(|raw| serde_json::from_str(raw).map_err(|_| ReaderError::NotRunnable))
        .transpose()?;
    let saved_pack = if let Some(frozen) = &frozen {
        serde_json::from_value(frozen["pack"].clone()).map_err(|_| ReaderError::NotRunnable)?
    } else if let Some(saved) = values.get("crosscheck_prompt_pack") {
        PromptPack::crosscheck_replay_pack(Some(saved)).map_err(|_| ReaderError::NotRunnable)?
    } else if retained_override(config, &values) {
        PromptPack::from_override_dir(config.prompts.directory.as_deref())
            .map_err(|_| ReaderError::NotRunnable)?
    } else {
        return Err(ReaderError::StoreUnavailable {
            message: "CROSSCHECK_PROMPT_SOURCE_MISSING".into(),
        });
    };
    let pack = &saved_pack;
    let material: CrosscheckCaseMaterial = serde_json::from_str(
        values
            .get("crosscheck_material_json")
            .ok_or(ReaderError::Forbidden)?,
    )
    .map_err(|_| ReaderError::Forbidden)?;
    let repair = if grant.work.kind.is_crosscheck_judge() {
        context
            .work
            .repair_for_attempt(grant.work.work_id, grant.work.attempt)
            .await?
    } else {
        None
    };
    let mut inputs = pack
        .crosscheck_inputs(
            config,
            &grant.binding,
            &grant.work,
            &material,
            repair.as_ref(),
        )
        .map_err(|_| ReaderError::NotRunnable)?;
    if let Some(frozen) = frozen {
        inputs = serde_json::from_value(frozen["inputs"].clone())
            .map_err(|_| ReaderError::NotRunnable)?;
        if let Some(repair) = &repair {
            inputs.insert(
                "mode_step".into(),
                serde_json::json!(material.composition()),
            );
            inputs.insert(
                "invalid_output_json".into(),
                serde_json::json!(repair.rejected_output),
            );
            inputs.insert(
                "validation_errors_json".into(),
                serde_json::json!(repair.validation_errors),
            );
        }
    }
    let rendered = pack
        .render_composition(material.composition(), &inputs, repair.is_some())
        .map_err(|_| ReaderError::NotRunnable)?;
    let model = models
        .get(grant.binding.model.as_str())
        .ok_or(ReaderError::NotRunnable)?;
    let member = match &grant.work.target {
        Target::Member(n) => config.agents.iter().find(|a| a.nick == *n),
        _ => None,
    };
    let registry =
        squad_agents::registry::Registry::new(config).map_err(|_| ReaderError::NotRunnable)?;
    let mut request = registry
        .work_request(member, model, grant)
        .map_err(|_| ReaderError::NotRunnable)?;
    request.messages = vec![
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
    ];
    request.response_format = Some(
        serde_json::json!({"type":"json_schema","json_schema":{"name":"crosscheck","strict":true,"schema":material.response_schema()}}),
    );
    let reservation = request.body().map_err(|_| ReaderError::NotRunnable)?["max_tokens"]
        .as_u64()
        .ok_or(ReaderError::NotRunnable)?;
    if squad_agents::context::estimate(&request.messages)
        > squad_agents::context::input_budget(u64::from(model.context_length), reservation)
    {
        return Err(ReaderError::NotRunnable);
    }
    Ok(squad_agents::agents::crosscheck::CrosscheckExecutor {
        client: client.clone(),
        request,
        material,
    })
}

fn retained_override(
    config: &SquadConfig,
    values: &std::collections::BTreeMap<String, String>,
) -> bool {
    let Some(directory) = config.prompts.directory.as_deref() else {
        return false;
    };
    let Some(created) = values
        .get("crosscheck_prompt_created")
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
    else {
        return false;
    };
    // An unchanged, retained override file is evidence; an absent or newer file
    // cannot identify which historical default/custom text produced this work.
    let Ok(modified) =
        std::fs::metadata(directory.join("crosscheck.normalize.md")).and_then(|m| m.modified())
    else {
        return false;
    };
    chrono::DateTime::<chrono::Utc>::from(modified) <= created
}
async fn missing_prompt(context: &AgentContext, grant: &ExecutionGrant) -> Result<(), ReaderError> {
    let values = context
        .work
        .prompt_values_for_work(grant.work.work_id)
        .await?;
    let mut error = crate::router::error(
        ErrorCode::CONFIG_INVALID,
        "Original Crosscheck prompt text cannot be recovered. This assignment was not sent. 1. Rerun with current prompts (recommended). 2. Leave it; keep the saved work.",
    );
    error.work_id = Some(grant.work.work_id);
    error.case_id = grant.work.case_id;
    error.debate_id = grant.work.debate_id;
    error.contest_id = grant.work.contest_id;
    error.recovery = Some(RecoveryDecision {
        options: vec![
            RecoveryOption {
                entry_tokens: None,
                key: "1".into(),
                label: "Rerun with current prompts (recommended)".into(),
                selected: true,
                action: RecoveryAction::Submit,
                draft: values.get("crosscheck_original_command").cloned(),
            },
            RecoveryOption {
                entry_tokens: None,
                key: "2".into(),
                label: "Leave it; keep the saved work".into(),
                selected: false,
                action: RecoveryAction::Cancel,
                draft: None,
            },
        ],
        details: serde_json::json!({"promptRecovery":"original_source_unavailable","workId":grant.work.work_id}),
    });
    squad_agents::accounting::acknowledged(
        context
            .submit
            .submit(ExecutorRequest::Failed {
                work_id: grant.work.work_id,
                attempt: grant.work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                error,
                repair: None,
            })
            .await,
    )
}
