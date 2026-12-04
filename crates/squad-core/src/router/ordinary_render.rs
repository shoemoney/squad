//! Exact existing ordinary request renderer, without review or accounting writes.
use crate::{admission::Refusal, prompts::PromptPack};
use rusqlite::Connection;
use squad_agents::{
    context::{OrdinaryReplyRenderInput, ordinary_reply_messages},
    openrouter::{ChatRequest, DeadlineClass, ExecutionPolicy},
    registry::{Registry, TaskKind},
    resolver::Model,
};
use squad_protocol::*;
use squad_store::{Result, StoreError};
fn failure(reason: Refusal) -> StoreError {
    StoreError::DomainOwned(ErrorCode::COST_UNKNOWN, reason.message().into())
}
pub(crate) fn render(
    db: &Connection,
    config: &SquadConfig,
    work_id: WorkId,
) -> Result<ChatRequest> {
    let (mut work, binding) =
        squad_store::work::template(db, work_id)?.ok_or(StoreError::Unavailable)?;
    let boundary: i64 = db.query_row(
        "SELECT history_through FROM work WHERE work_id=?",
        [work_id.to_string()],
        |r| r.get(0),
    )?;
    work.history_through =
        HistoryPosition::new(boundary).map_err(|_| failure(Refusal::InvalidQuote))?;
    let Target::Member(nick) = &work.target else {
        return Err(failure(Refusal::InvalidQuote));
    };
    if work.kind != WorkKind::Reply
        || work.contest_id.is_some()
        || work.prompt_ref.is_some()
        || work.context_id.0.starts_with("followup:")
    {
        return Err(failure(Refusal::InvalidQuote));
    }
    let member = config
        .agents
        .iter()
        .find(|m| m.nick == *nick)
        .ok_or(StoreError::Unavailable)?;
    let (context, output, supported, pricing): (i64, Option<i64>, String, String) = db.query_row(
        "SELECT context_length,max_output,supported_params_json,pricing_json FROM catalog WHERE slug=?", [binding.model.as_str()],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
    let context_length = super::bounds::catalog_limit(context)?;
    let model = Model {
        id: binding.model.to_string(),
        context_length,
        output_limit: super::bounds::catalog_limit(output.unwrap_or(context).min(context))?,
        supported_parameters: serde_json::from_str(&supported)?,
        reasoning_efforts: vec![],
        pricing: serde_json::from_str(&pricing)?,
    };
    let registry = Registry::new(config).map_err(|_| failure(Refusal::InvalidQuote))?;
    let mut request = registry
        .request(Some(member), &model, TaskKind::Reply)
        .map_err(|_| failure(Refusal::InvalidQuote))?;
    request.reasoning_effort = binding.effort;
    request.visible_ceiling = work
        .max_output_tokens
        .unwrap_or(constants::REPLY_VISIBLE_TOKENS);
    request.policy = ExecutionPolicy::SingleAttempt(DeadlineClass::Ordinary);
    let output_reservation =
        request.body().map_err(|_| failure(Refusal::InvalidQuote))?["max_tokens"]
            .as_u64()
            .ok_or(StoreError::Unavailable)?;
    let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| failure(Refusal::InvalidQuote))?;
    let system =
        crate::runtime::render_member_system(&pack, config, member, binding.model.as_str())
            .map_err(|_| failure(Refusal::InvalidQuote))?;
    request.messages=ordinary_reply_messages(OrdinaryReplyRenderInput {history:squad_store::history::read(db,&work.context_id,work.history_through)?,system,nick:nick.clone(),context_limit:u64::from(context_length),output_reservation}).map_err(|_|StoreError::Domain(ErrorCode::CONTEXT_TOO_LARGE,"This question does not fit. [e] Edit the question (recommended); [m] Choose a larger model; [Esc] Cancel"))?;
    Ok(request)
}
