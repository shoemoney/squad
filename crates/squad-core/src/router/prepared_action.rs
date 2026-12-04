//! Read-only scratch preparation. This module deliberately grants no authority.
use super::Router;
mod funding;
use crate::{
    admission::{DispatchContract, DispatchSpec, JobContract, Quote},
    prompts::PromptPack,
};
pub use funding::PreparedOrdinaryDecision;
use rusqlite::{Connection, OptionalExtension, types::ValueRef};
use serde_json::{Value, json};
use squad_agents::openrouter::ChatRequest;
use squad_protocol::*;
use squad_store::{Result, Store, StoreError};
use std::collections::{BTreeMap, BTreeSet};

fn refuse(message: &'static str) -> StoreError {
    StoreError::Domain(ErrorCode::COST_UNKNOWN, message)
}
fn digest(value: &impl serde::Serialize) -> Result<String> {
    squad_store::commit::digest(value)
}

/// Coverage is explicit: exact first calls are not a complete repair/chain quote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationCoverage {
    FirstGenerationOnly,
    CanonicalPlanningOnly,
    NativePendingReview,
}

/// Fixed native facts produced by the real router on an isolated copy.
/// Fields stay private; these are neither permits nor caller-provided Work.
pub struct PreparedWork {
    work: Work,
    binding: ExecutorBinding,
    exact_first_request: ChatRequest,
    selected_price_class: crate::admission::PriceClassChoice,
}
impl PreparedWork {
    pub(crate) fn target(&self) -> &Target {
        &self.work.target
    }
    pub fn work_id(&self) -> WorkId {
        self.work.work_id
    }
    pub fn message_id(&self) -> MessageId {
        self.work.message_id
    }
    pub fn request(&self) -> &ChatRequest {
        &self.exact_first_request
    }
    pub fn binding(&self) -> &ExecutorBinding {
        &self.binding
    }
}

/// No Serialize, Deserialize, Clone or conversion to a funding/dispatch permit.
pub struct PreparedAction {
    action: Request,
    source_fingerprint: String,
    pack_fingerprint: String,
    config: SquadConfig,
    planned: Vec<PreparedWork>,
    deferred: BTreeMap<String, String>,
    native_events: Vec<CommittedEnvelope>,
    native_result: RequestResult,
    coverage: PreparationCoverage,
    // A replacement cannot obtain a new run merely by choosing new Work IDs.
    parent_financial_sources: Vec<(String, String)>,
}
impl PreparedAction {
    pub fn coverage(&self) -> PreparationCoverage {
        self.coverage
    }
    pub fn work(&self) -> &[PreparedWork] {
        &self.planned
    }
    pub(super) fn has_deferred_work(&self) -> bool {
        !self.deferred.is_empty()
    }
    pub(super) fn ordinary_has_no_work(&self) -> bool {
        self.planned.is_empty()
            && matches!(self.native_result, RequestResult::Accepted { .. })
            && matches!(
                self.action,
                Request::UserMessage { .. }
                    | Request::QuestionStart { .. }
                    | Request::FreshMessage { .. }
            )
    }
    pub fn canonical_planning_result(&self) -> &RequestResult {
        &self.native_result
    }
    pub fn canonical_planning_events(&self) -> &[CommittedEnvelope] {
        &self.native_events
    }
    pub fn parent_financial_sources(&self) -> &[(String, String)] {
        &self.parent_financial_sources
    }
    pub fn action(&self) -> &Request {
        &self.action
    }
    /// Quote the complete ordinary job, including every member and its
    /// bounded logical retry. This read-only view grants no funding.
    pub fn ordinary_job_quote(&self, db: &Connection, config: &SquadConfig) -> Result<Quote> {
        if self.has_deferred_work() {
            return Err(refuse(
                "A held reply cannot be quoted until its contest releases it. [r] Wait and request a new quote (recommended); [Esc] Cancel.",
            ));
        }
        self.ordinary_immediate_quote(db, config)
    }

    pub(in crate::router) fn ordinary_immediate_quote(
        &self,
        db: &Connection,
        config: &SquadConfig,
    ) -> Result<Quote> {
        self.ordinary_job(db, config).map(|job| job.quote().clone())
    }

    fn ordinary_job(&self, db: &Connection, config: &SquadConfig) -> Result<JobContract> {
        self.validate_current(db, config)?;
        if self.coverage != PreparationCoverage::FirstGenerationOnly {
            return Err(refuse(
                "A complete quote is unavailable for this work. [r] Get a new quote (recommended); [e] Edit; [Esc] Cancel.",
            ));
        }
        let mut calls = Vec::new();
        for planned in &self.planned {
            let Target::Member(nick) = &planned.work.target else {
                return Err(refuse("Ordinary quote requires a member target"));
            };
            calls.extend(self.scope_contracts(db, nick.as_str(), planned.request())?);
        }
        JobContract::build(calls).map_err(|reason| {
            StoreError::DomainOwned(ErrorCode::COST_UNKNOWN, reason.message().to_owned())
        })
    }

    fn scope_contracts(
        &self,
        db: &Connection,
        target: &str,
        request: &ChatRequest,
    ) -> Result<Vec<DispatchContract>> {
        let job_id = super::request_id(&self.action).to_string();
        // Ordinary retries use the same prompt and immutable history boundary.
        // Patch and tournament repair instructions are excluded.
        (1..=constants::REPLY_ATTEMPTS)
            .map(|attempt| {
                DispatchContract::build(
                    db,
                    DispatchSpec {
                        job_id: job_id.clone(),
                        scope: format!("member:{target}:attempt:{attempt}"),
                        request: request.clone(),
                    },
                )
                .map_err(|reason| {
                    StoreError::DomainOwned(ErrorCode::COST_UNKNOWN, reason.message().to_owned())
                })
            })
            .collect()
    }
    /// Acceptance must call this on its writer transaction before any source
    /// event, supersession, Work, approval consumption or cash move is written.
    pub fn validate_current(&self, db: &Connection, config: &SquadConfig) -> Result<()> {
        if config != &self.config
            || source_fingerprint(db)? != self.source_fingerprint
            || pack_fingerprint(config)? != self.pack_fingerprint
        {
            return Err(refuse(
                "The source, configuration or model facts changed. [r] Get a new quote (recommended); [e] Edit; [Esc] Cancel.",
            ));
        }
        Ok(())
    }
}

fn pack_fingerprint(config: &SquadConfig) -> Result<String> {
    let pack = PromptPack::from_override_dir(config.prompts.directory.as_deref())
        .map_err(|_| refuse("The prompt pack cannot be read for preparation"))?;
    digest(&pack)
}
fn source_fingerprint(db: &Connection) -> Result<String> {
    // Conservative first slice: hash native source tables, not just epoch.
    // Missing model/source rows, changed history exclusions, policies, lineage,
    // and changes in the same epoch must all invalidate preparation.
    // Review/receipt/ledger rows are intentionally separate: saving this very
    // review must not invalidate its source witness. Actual policy, cash and
    // source-run ownership are rechecked by admission, never copied as credit.
    let mut names = db.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE 'admission_%' AND name NOT IN ('spend_daily','attempts','reservations','receipts','room_questions','upgrade_notice_pending','retired_billing_evidence') ORDER BY name")?;
    let names = names
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut tables = BTreeMap::new();
    for name in names {
        let escaped = name.replace('"', "\"\"");
        let mut query = db.prepare(&format!("SELECT * FROM \"{escaped}\" ORDER BY rowid"))?;
        let columns = query.column_count();
        let rows = query
            .query_map([], |row| {
                (0..columns)
                    .map(|i| {
                        Ok(match row.get_ref(i)? {
                            ValueRef::Null => json!(["null"]),
                            ValueRef::Integer(n) => json!(["integer", n]),
                            ValueRef::Real(n) => json!(["real", n.to_bits()]),
                            ValueRef::Text(bytes) => json!(["text", bytes]),
                            ValueRef::Blob(bytes) => json!(["blob", bytes]),
                        })
                    })
                    .collect::<rusqlite::Result<Vec<Value>>>()
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        tables.insert(name, rows);
    }
    let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    digest(&(version, tables))
}

struct Scratch {
    store: Store,
    _directory: tempfile::TempDir,
}
impl Drop for Scratch {
    fn drop(&mut self) {
        self.store.close();
    }
}
fn scratch(source: &Connection) -> Result<Scratch> {
    let directory = tempfile::tempdir().map_err(|_| StoreError::Unavailable)?;
    let private =
        tempfile::NamedTempFile::new_in(directory.path()).map_err(|_| StoreError::Unavailable)?;
    let path = private.into_temp_path();
    let mut destination = Connection::open(&path)?;
    rusqlite::backup::Backup::new(source, &mut destination)?.run_to_completion(
        128,
        std::time::Duration::from_millis(1),
        None,
    )?;
    drop(destination);
    let path = path.keep().map_err(|_| StoreError::Unavailable)?;
    Ok(Scratch {
        store: Store::open(path)?,
        _directory: directory,
    })
}
fn bindings(db: &Connection, config: &SquadConfig) -> Result<BTreeMap<String, ExecutorBinding>> {
    let mut result = BTreeMap::new();
    for (nick, requested, effort, role) in config
        .agents
        .iter()
        .map(|agent| {
            (
                agent.nick.to_string(),
                agent.model.as_str(),
                agent
                    .reasoning_effort
                    .unwrap_or(config.defaults.reasoning_effort),
                "member",
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            config.judge.model.as_str(),
            config.judge.reasoning_effort,
            "judge",
        )))
    {
        let saved: Option<(String, String)> = db
            .query_row(
                "SELECT requested_slug,resolved_slug FROM models WHERE nick=? AND role=?",
                [nick.as_str(), role],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((original, resolved)) = saved else {
            continue;
        };
        if original != requested {
            continue;
        }
        result.insert(
            nick,
            ExecutorBinding {
                model: Text::new(resolved).map_err(|_| StoreError::Unavailable)?,
                effort,
            },
        );
    }
    Ok(result)
}
fn ordinary_action(action: &Request) -> bool {
    match action {
        Request::UserMessage { parsed, .. }
        | Request::QuestionStart { parsed, .. }
        | Request::FreshMessage { parsed, .. } => matches!(parsed, ParsedInput::Message { .. }),
        Request::Retry { .. } | Request::Regen { .. } => true,
        _ => false,
    }
}
fn supported(action: &Request) -> bool {
    ordinary_action(action)
        || super::contest_quote::supports(action)
        || match action {
            Request::UserMessage { parsed, .. } | Request::ContestPreview { parsed, .. } => {
                matches!(
                    parsed,
                    ParsedInput::Probe { .. } | ParsedInput::Tournament { .. }
                )
            }
            _ => false,
        }
}

/// Public factory: original database must be current, autocommit and READ_ONLY.
/// Only the private copy is mutated; there is no transport client or executor.
pub fn prepare_action(
    source: &Connection,
    config: &SquadConfig,
    action: Request,
) -> Result<PreparedAction> {
    if !source.is_readonly("main")? || !source.is_autocommit() {
        return Err(refuse(
            "Preparation requires an idle read-only source connection",
        ));
    }
    if !supported(&action) {
        return Err(refuse("This action has no exported preparation recipe"));
    }
    let snapshot = source.unchecked_transaction()?;
    let version: i64 = snapshot.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version != squad_store::schema::CURRENT_VERSION {
        return Err(refuse("Upgrade the source before read-only preparation"));
    }
    let source_fingerprint = source_fingerprint(&snapshot)?;
    let mut existing = snapshot.prepare("SELECT work_id FROM work")?;
    let original_work = existing
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    drop(existing);
    let pack_fingerprint = pack_fingerprint(config)?;
    let scratch = scratch(&snapshot)?;
    snapshot.commit()?;
    let action_id = super::request_id(&action);
    let cfg = config.clone();
    let bindings = scratch.store.call(move |db| {
        // Re-render an outstanding Question instead of replaying its cached
        // PendingConfirmation. This removes only the private copy's receipt.
        db.execute(
            "DELETE FROM receipts WHERE request_id=?1 AND producer_identity='me'
             AND EXISTS(SELECT 1 FROM room_questions WHERE run_id=?1
                        AND status='pending_confirmation' AND json_type(request_json,'$.review')='object')",
            [action_id.to_string()],
        )?;
        bindings(db, &cfg)
    })?;
    let maximum = squad_store::accounting::reported_micros(config.budget.daily_max_usd)
        .map_err(|_| refuse("Invalid configured daily budget"))?;
    let mut router = Router::new(
        scratch.store.clone(),
        config.agents.iter().map(|a| a.nick.clone()).collect(),
        bindings,
        maximum,
    )?;
    router.engine_config = Some(config.clone());
    router.prepared_question_entry = false;
    router.confirmation_threshold = config.budget.debate_confirm_usd;
    // Retain the exact request and every preconfirmed bit. No fee waiver,
    // threshold sentinel, fabricated approval or confirm request is introduced.
    let planner_action = match action.clone() {
        Request::QuestionStart { input, parsed, .. } => Request::UserMessage {
            input,
            parsed,
            preconfirmed: false,
        },
        action => action,
    };
    let outcome = router.process(planner_action, None)?;
    let action = match action {
        Request::Regen {
            request_id,
            message_id: None,
        } => {
            let message_id = outcome
                .events
                .iter()
                .find_map(|event| match &event.content {
                    EnvelopePayload::MessageSuperseded(marker) => {
                        Some(marker.superseded_message_id)
                    }
                    _ => None,
                });
            Request::Regen {
                request_id,
                message_id,
            }
        }
        action => action,
    };
    if let RequestResult::Rejected { error, .. } = &outcome.result {
        return Err(StoreError::Refusal(Box::new(error.clone())));
    }
    let ordinary = ordinary_action(&action);
    let cfg = config.clone();
    let (planned,deferred,parent_financial_sources)=scratch.store.call(move|db| {
        let mut query=db.prepare("SELECT work_id FROM work WHERE kind='reply' AND contest_id IS NULL ORDER BY rowid")?;
        let ids=query.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?
            .into_iter().filter(|id|!original_work.contains(id)).collect::<Vec<_>>();
        drop(query);
        let mut planned=Vec::new();
        let mut deferred=BTreeMap::new();
        let mut parents=BTreeSet::new();
        if ordinary {
            for id in ids {
                let id:WorkId=id.parse().map_err(|_|StoreError::Unavailable)?;
                let (target,held): (String,Option<String>) = db.query_row(
                    "SELECT target,held_by_contest_id FROM work WHERE work_id=?",
                    [id.to_string()], |r| Ok((r.get(0)?,r.get(1)?)),
                )?;
                if let Some(contest) = held {
                    deferred.insert(target, contest);
                    continue;
                }
                // Freeze a real current-history boundary on the COPY only.
                    let boundary:i64=db.query_row("SELECT COALESCE(history_through,(SELECT COALESCE(MAX(pos),0) FROM history WHERE context_id=work.context_id AND excluded=0)) FROM work WHERE work_id=?",[id.to_string()],|r|r.get(0))?;
                    db.execute("UPDATE work SET history_through=?,scheduling_meta=json_set(scheduling_meta,'$.work.historyThrough',?) WHERE work_id=?",rusqlite::params![boundary,boundary.to_string(),id.to_string()])?;
                let exact_first_request=super::ordinary_render::render(db,&cfg,id)?;
                let (work,binding)=squad_store::work::template(db,id)?.ok_or(StoreError::Unavailable)?;
                let predecessor:Option<String>=db.query_row("SELECT work_id FROM work WHERE json_extract(scheduling_meta,'$.replacedBy')=?1 OR json_extract(scheduling_meta,'$.regeneratedBy')=?1",[id.to_string()],|r|r.get(0)).optional()?;
                if let Some(predecessor)=predecessor {
                    let predecessor=predecessor.parse().map_err(|_|StoreError::Unavailable)?;
                    parents.extend(sources(db,Some(predecessor))?);
                }
                let selected: Option<String> = db.query_row(
                    "SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",
                    [id.to_string()], |row| row.get(0),
                )?;
                let selected_price_class = match selected.as_deref() {
                    Some("free") => crate::admission::PriceClassChoice::Free,
                    Some("paid") => crate::admission::PriceClassChoice::Paid,
                    _ => crate::admission::PriceClassChoice::Unknown,
                };
                planned.push(PreparedWork {work,binding,exact_first_request,selected_price_class});
            }
        }
        Ok((planned,deferred,parents.into_iter().collect()))
    })?;
    // Pending Question/Probe/chain outcomes are preserved, never confirmed by
    // the planner merely to manufacture work or a misleading exact quote.
    let coverage = if ordinary && planned.is_empty() && deferred.is_empty() {
        PreparationCoverage::NativePendingReview
    } else if ordinary && !planned.is_empty() {
        PreparationCoverage::FirstGenerationOnly
    } else {
        PreparationCoverage::CanonicalPlanningOnly
    };
    Ok(PreparedAction {
        action,
        source_fingerprint,
        pack_fingerprint,
        config: config.clone(),
        planned,
        deferred,
        native_events: outcome.events,
        native_result: outcome.result,
        coverage,
        parent_financial_sources,
    })
}
fn sources(db: &Connection, work: Option<WorkId>) -> Result<Vec<(String, String)>> {
    let Some(work) = work else {
        return Ok(Vec::new());
    };
    let mut query = db.prepare(
        "SELECT run_id,job_id FROM admission_starts WHERE generation_work_id=?1 OR work_id=?1
         UNION
         SELECT json_extract(scheduling_meta,'$.nativeJob.runId'),
                json_extract(scheduling_meta,'$.nativeJob.jobId')
         FROM work WHERE work_id=?1 AND json_type(scheduling_meta,'$.nativeJob')='object'
         ORDER BY run_id,job_id",
    )?;
    Ok(query
        .query_map([work.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?)
}
