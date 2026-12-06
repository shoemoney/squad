//! Capability construction belongs to core; agent code cannot choose or replace its readers.
use crate::bus::InProcessBus;
use squad_protocol::*;
use squad_store::{Store, readers::ScopedReaders};
use std::sync::Arc;
pub fn agent_context(
    store: Store,
    bus: &InProcessBus,
    executor: ExecutorKey,
    epoch: u64,
    render: Arc<dyn PromptRenderer>,
    cancel: tokio_util::sync::CancellationToken,
) -> AgentContext {
    let readers = Arc::new(ScopedReaders::new(store.clone(), executor.clone(), epoch));
    AgentContext {
        mailbox: bus.register(executor.clone()),
        history: history_reader(store, executor.clone(), epoch),
        work: readers,
        submit: bus.executor_submit(executor.clone()),
        executor,
        render,
        cancel,
    }
}
/// M2 provides the executor implementation, while recovery can use a deterministic double.
pub trait CaseExecutorHook: Send + Sync {
    fn spawn(&self, case: CaseId, context: AgentContext) -> Result<(), ReaderError>;
    fn retire(&self, case: CaseId);
}

/// One-shot capability filter: a committed request runs only after explicit wake.
#[derive(Clone)]
pub(super) struct Scope {
    pub ids: Arc<std::sync::Mutex<Vec<WorkId>>>,
}
pub(super) fn scoped(mut context: AgentContext, store: Store, scope: Scope) -> AgentContext {
    context.work = Arc::new(ScopedWork {
        inner: context.work,
        scope: scope.clone(),
    });
    context.submit = Arc::new(ScopedSubmit {
        inner: context.submit,
        store,
        scope,
        owner: context.executor.clone(),
    });
    context
}
struct ScopedWork {
    inner: Arc<dyn WorkReader>,
    scope: Scope,
}
impl WorkReader for ScopedWork {
    fn final_write(&self, id: WorkId) -> ReaderFuture<'_, bool> {
        self.inner.final_write(id)
    }

    fn patch_validation(&self, id: WorkId) -> ReaderFuture<'_, Option<PatchValidation>> {
        self.inner.patch_validation(id)
    }

    fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>> {
        Box::pin(async {
            let mut work = self.inner.unfinished().await?;
            let ids = self
                .scope
                .ids
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            work.retain(|w| ids.contains(&w.work_id));
            Ok(work)
        })
    }
    fn get(&self, id: WorkId) -> ReaderFuture<'_, Option<WorkRecord>> {
        self.inner.get(id)
    }
    fn prompt_values_for_work(
        &self,
        id: WorkId,
    ) -> ReaderFuture<'_, std::collections::BTreeMap<String, String>> {
        self.inner.prompt_values_for_work(id)
    }
    fn repair_for_attempt(
        &self,
        id: WorkId,
        attempt: u32,
    ) -> ReaderFuture<'_, Option<JudgeRepairData>> {
        self.inner.repair_for_attempt(id, attempt)
    }
}
struct ScopedSubmit {
    inner: Arc<dyn ExecutorSubmit>,
    store: Store,
    scope: Scope,
    owner: ExecutorKey,
}
impl ExecutorSubmit for ScopedSubmit {
    fn submit(&self, request: ExecutorRequest) -> SubmitFuture<'_> {
        Box::pin(async move {
            if let ExecutorRequest::Claim { work_id } = request {
                let scope = self
                    .scope
                    .ids
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .clone();
                let owner = self.owner.clone();
                return match self.store.call(move |db| {
                    let tx =
                        db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                    let grant = crate::router::quota_limits::claim(
                        &tx,
                        work_id,
                        &owner,
                        chrono::Utc::now(),
                        Some(&scope),
                    )?;
                    tx.commit()?;
                    Ok(grant)
                }) {
                    Ok(grant) => RequestResult::Internal(
                        grant.map_or(InternalResult::NoWork, InternalResult::Claimed),
                    ),
                    Err(e) => crate::router::rejected(EventId::new(), e),
                };
            }
            self.inner.submit(request).await
        })
    }
}

/// Build the same history capability used by every executor.
pub(crate) fn history_reader(
    store: Store,
    owner: ExecutorKey,
    epoch: u64,
) -> Arc<dyn HistoryReader> {
    Arc::new(BoundHistory {
        inner: ScopedReaders::new(store.clone(), owner, epoch),
        store,
    })
}

/// Project approved binding capabilities and retained fallback material over
/// the invocation. Scoped ownership, epoch and lease checks still come first.
struct BoundHistory {
    inner: ScopedReaders,
    store: Store,
}
impl HistoryReader for BoundHistory {
    fn for_work(&self, id: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async move {
            let mut history = self.inner.for_work(id).await?;
            let Some(entry) = history.last_mut() else {
                return Ok(history);
            };
            // Only isolated modes carry a capability bundle in the final entry.
            let paid = self.store.call(move |db| {
                let Some((work, binding)) = squad_store::work::template(db, id)? else { return Ok(None); };
                if work.kind.new_mode_kind().is_none() { return Ok(None); }
                let (fallback, substituted): (Option<String>,Option<String>) = db.query_row("SELECT json_extract(scheduling_meta,'$.fallbackData'),json_extract(scheduling_meta,'$.substitutedModel') FROM work WHERE work_id=?",[id.to_string()],|row|Ok((row.get(0)?,row.get(1)?)))?;
                Ok(Some((work.contest_id, binding, fallback, substituted)))
            }).map_err(|_| ReaderError::NotRunnable)?;
            let Some((contest, binding, fallback, substituted)) = paid else {
                return Ok(history);
            };
            let Ok(mut frozen) = serde_json::from_str::<serde_json::Value>(&entry.content) else {
                return Ok(history);
            };
            if !frozen.is_object() {
                return Err(ReaderError::NotRunnable);
            }
            let retained_fallback = fallback.is_some();
            let mut changed = retained_fallback;
            if let Some(fallback) = fallback {
                frozen["data"] =
                    serde_json::from_str(&fallback).map_err(|_| ReaderError::NotRunnable)?;
            }
            let original = frozen
                .get("model")
                .and_then(|m| m.get("id"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned);
            let has_model = frozen.get("model").is_some();
            let admitted_substitution = substituted.is_some();
            let source_model = substituted.or(original);
            let model = self.store.call(move |db| {
                use rusqlite::OptionalExtension;
                let Some(contest) = contest else { return Ok(None); };
                let mapping: Option<String> = db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'",[contest.to_string()],|row|row.get(0)).optional()?;
                let mapping: std::collections::BTreeMap<String,String> = mapping.map(|raw|serde_json::from_str(&raw)).transpose()?.unwrap_or_default();
                let approved = retained_fallback || match source_model {
                    Some(source) => (admitted_substitution && source == binding.model.as_str()) || mapping.get(&source).is_some_and(|paid| paid == binding.model.as_str()),
                    None => mapping.values().any(|paid| paid == binding.model.as_str()),
                };
                if !approved { return Ok(None); }
                let (length, output, supported, pricing): (u32, Option<u32>, String, String) = db.query_row("SELECT context_length,max_output,supported_params_json,pricing_json FROM catalog WHERE slug=?", [binding.model.as_str()], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?;
                Ok(Some(squad_agents::resolver::Model {
                    id: binding.model.to_string(), context_length: length, output_limit: output.unwrap_or(length),
                    supported_parameters: serde_json::from_str(&supported)?, reasoning_efforts: vec![], pricing: serde_json::from_str(&pricing)?,
                }))
            }).map_err(|_| ReaderError::NotRunnable)?;
            if let Some(model) = model {
                changed = true;
                frozen["contextLength"] = model.context_length.into();
                frozen["outputLimit"] = model.output_limit.into();
                frozen["supportsReasoning"] = model.supports_reasoning().into();
                frozen["supportsStructuredOutput"] = model.supports_structured_output().into();
                if has_model {
                    frozen["model"] =
                        serde_json::to_value(model).map_err(|_| ReaderError::NotRunnable)?;
                }
            }
            if changed {
                entry.content =
                    serde_json::to_string(&frozen).map_err(|_| ReaderError::NotRunnable)?;
            }
            Ok(history)
        })
    }
}
