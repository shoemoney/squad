//! Executor capabilities bind ownership and the room epoch, never a caller-selected context.
use crate::{Store, StoreError};
use rusqlite::OptionalExtension;
use squad_protocol::*;
#[derive(Clone)]
pub struct ScopedReaders {
    store: Store,
    owner: ExecutorKey,
    epoch: u64,
}
impl ScopedReaders {
    pub fn artifact_for_work(
        &self,
        id: WorkId,
        event: EventId,
    ) -> Result<serde_json::Value, ReaderError> {
        self.read(move |db, owner| {
            let record = owned(db, owner, id)?;
            if record.status != WorkStatus::Running || !record.runnable {
                return Err(ReaderError::NotRunnable);
            }
            let (lease_owner, lease_until): (Option<String>, Option<String>) = db
                .query_row(
                    "SELECT lease_owner,lease_until FROM work WHERE work_id=?",
                    [id.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(|_| ReaderError::Forbidden)?;
            if lease_owner.as_deref()
                != Some(
                    serde_json::to_string(owner)
                        .map_err(|_| ReaderError::Forbidden)?
                        .as_str(),
                )
                || lease_until
                    .as_deref()
                    .is_none_or(|until| until <= chrono::Utc::now().to_rfc3339().as_str())
            {
                return Err(ReaderError::StaleWork);
            }
            crate::contest_steps::artifact_for_work(db, id, event)
                .map_err(|_| ReaderError::Forbidden)
        })
    }

    pub fn new(store: Store, owner: ExecutorKey, epoch: u64) -> Self {
        Self {
            store,
            owner,
            epoch,
        }
    }
    fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&rusqlite::Connection, &ExecutorKey) -> std::result::Result<T, ReaderError>
        + Send
        + 'static,
    ) -> std::result::Result<T, ReaderError> {
        let owner = self.owner.clone();
        let epoch = self.epoch;
        self.store
            .call(move |db| {
                let current: i64 = db.query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))?;
                if crate::error::sqlite_integer(epoch)? != current {
                    return Ok(Err(ReaderError::StaleWork));
                }
                Ok(job(db, &owner))
            })
            .map_err(map_error)?
    }
}
fn map_error(_: StoreError) -> ReaderError {
    ReaderError::StoreUnavailable {
        message: "Store unavailable".into(),
    }
}

/// Physical recovery executions share the original logical elimination stage.
struct TournamentRounds {
    contest: ContestId,
    rounds: std::collections::BTreeMap<u32, u32>,
}
impl TournamentRounds {
    fn load(db: &rusqlite::Connection, contest: ContestId) -> Result<Self, ReaderError> {
        let raw: Option<String> = db.query_row(
            "SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.recovery.rounds'",
            [contest.to_string()], |row| row.get(0),
        ).optional().map_err(|error| map_error(error.into()))?;
        let rounds: std::collections::BTreeMap<u32, u32> = raw
            .map(|raw| serde_json::from_str(&raw))
            .transpose()
            .map_err(|_| ReaderError::Forbidden)?
            .unwrap_or_default();
        if rounds
            .iter()
            .any(|(physical, logical)| *physical == 0 || *logical == 0)
        {
            return Err(ReaderError::Forbidden);
        }
        Ok(Self { contest, rounds })
    }
    fn follows(&self, contest: ContestId, source: u32, target: u32) -> bool {
        let logical = |round| self.rounds.get(&round).copied().unwrap_or(round);
        self.contest == contest && logical(source).checked_add(1) == Some(logical(target))
    }
}
fn owned(
    db: &rusqlite::Connection,
    owner: &ExecutorKey,
    id: WorkId,
) -> std::result::Result<WorkRecord, ReaderError> {
    let (work, _) = crate::work::template(db, id)
        .map_err(map_error)?
        .ok_or(ReaderError::NotFound)?;
    if !owner.owns(&work) {
        return Err(ReaderError::Forbidden);
    }
    if let Some(step) = work.step_id {
        let assignment = db
            .query_row(
                "SELECT assignment_json FROM contest_assignments WHERE step_id=? AND target=?",
                rusqlite::params![step.to_string(), work.target.to_string()],
                |r| r.get::<_, String>(0),
            )
            .map_err(|_| ReaderError::Forbidden)?;
        let assignment = serde_json::from_str(&assignment).map_err(|_| ReaderError::Forbidden)?;
        work.validate_assignment(owner, &assignment)
            .map_err(|_| ReaderError::Forbidden)?;
    }
    let record = crate::work::record(db, id)
        .map_err(map_error)?
        .ok_or(ReaderError::NotFound)?;
    if let Some(work) = &record.executable {
        work.validate().map_err(|_| ReaderError::StoreUnavailable {
            message:
                "Saved executable work is incomplete; return to the room and retry with a new run"
                    .into(),
        })?;
    }
    Ok(record)
}
impl HistoryReader for ScopedReaders {
    fn for_work(&self, id: WorkId) -> ReaderFuture<'_, Vec<HistoryEntry>> {
        Box::pin(async move {
            self.read(move |db, owner| {
                let record = owned(db, owner, id)?;
                if record.status != WorkStatus::Running || !record.runnable {
                    return Err(ReaderError::NotRunnable);
                }
                let (epoch, lease_owner, lease_until): (i64, String, String) = db
                    .query_row(
                        "SELECT epoch,lease_owner,lease_until FROM work WHERE work_id=?",
                        [id.to_string()],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .map_err(|_| ReaderError::StaleWork)?;
                let current: i64 = db
                    .query_row("SELECT epoch FROM room_meta", [], |r| r.get(0))
                    .map_err(|_| ReaderError::StaleWork)?;
                if epoch != current
                    || lease_owner
                        != serde_json::to_string(owner).map_err(|_| ReaderError::Forbidden)?
                    || lease_until <= chrono::Utc::now().to_rfc3339()
                {
                    return Err(ReaderError::StaleWork);
                }
                let work = record.executable.ok_or(ReaderError::NotRunnable)?;
                let mut history = crate::history::read(db, &work.context_id, work.history_through)
                    .map_err(map_error)?;
                if work.kind == WorkKind::DebateTurn {
                    let setup = history.iter().rev().find_map(|entry| {
                        let HistoryMetadata::Attributed { projection_key, .. } = &entry.meta else {
                            return None;
                        };
                        if projection_key.as_str() != "debate.setup" {
                            return None;
                        }
                        serde_json::from_str::<DebateSetup>(&entry.content)
                            .ok()
                            .filter(|setup| Some(setup.debate_id) == work.debate_id)
                    });
                    if let Some(setup) = setup {
                        // Setup carries both frozen solutions. Suppress their
                        // original projections only for this work, retaining
                        // ordinary replies in the member's durable history.
                        let mut query = db.prepare("SELECT id FROM events WHERE kind IN ('message.final','debate.turn') AND json_extract(payload,'$.messageId') IN (?,?)").map_err(|error| map_error(error.into()))?;
                        let sources = query.query_map(
                            [setup.solutions[0].message_id.to_string(), setup.solutions[1].message_id.to_string()],
                            |row| row.get::<_, String>(0),
                        ).map_err(|error| map_error(error.into()))?.collect::<Result<std::collections::HashSet<_>, _>>().map_err(|error| map_error(error.into()))?;
                        history.retain(|entry| !matches!(&entry.meta,
                            HistoryMetadata::Attributed { origin_event_id, .. }
                            if sources.contains(&origin_event_id.to_string())));
                    }
                }
                if work.kind == WorkKind::Reply && work.round.is_some() {
                    // New admissions freeze ordinary history before waiting for
                    // busy entrants. Legacy plans retain their original scope.
                    let frozen: Option<i64> = db.query_row(
                        "SELECT json_extract(map_json,'$.through') FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.history'",
                        [work.contest_id.ok_or(ReaderError::Forbidden)?.to_string()], |r| r.get(0),
                    ).optional().map_err(|e| map_error(e.into()))?;
                    let frozen = match frozen {
                        Some(p) if p >= 0 => p,
                        Some(_) => return Err(ReaderError::Forbidden),
                        None => i64::MAX,
                    };
                    let rounds = TournamentRounds::load(db, work.contest_id.ok_or(ReaderError::Forbidden)?)?;
                    let round = work.round.ok_or(ReaderError::Forbidden)?;
                    history.retain(|entry| {
                        let HistoryMetadata::Attributed {
                            origin_event_id,
                            projection_key,
                            ..
                        } = &entry.meta
                        else {
                            return entry.position.get() <= frozen;
                        };
                        if !projection_key.as_str().starts_with("tournament.") {
                            return entry.position.get() <= frozen;
                        }
                        let Ok(Some(source)) = crate::events::by_id(db, *origin_event_id) else {
                            return false;
                        };
                        match source.content {
                            EnvelopePayload::TournamentResult(r) => {
                                rounds.follows(r.contest_id, r.round, round)
                            }
                            EnvelopePayload::TournamentEntry(e) => {
                                Some(e.contest_id) == work.contest_id
                            }
                            EnvelopePayload::TournamentState(s) => {
                                Some(s.contest_id) == work.contest_id
                            }
                            _ => false,
                        }
                    });
                }
                let fallback: bool = db.query_row("SELECT json_extract(scheduling_meta,'$.failedModels') IS NOT NULL FROM work WHERE work_id=?", [id.to_string()], |r|r.get(0)).map_err(|e|map_error(e.into()))?;
                if fallback && work.kind.new_mode_kind().is_some() {
                    let (_, binding) = crate::work::template(db, id).map_err(map_error)?.ok_or(ReaderError::NotFound)?;
                    let (length, output, supported, prices): (u32, Option<u32>, String, String) = db.query_row("SELECT context_length,max_output,supported_params_json,pricing_json FROM catalog WHERE slug=?", [binding.model.as_str()], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|e|map_error(e.into()))?;
                    let supported: Vec<String> = serde_json::from_str(&supported).map_err(|_|ReaderError::NotRunnable)?;
                    if let Some(entry) = history.last_mut() {
                        let mut frozen: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&entry.content).map_err(|_|ReaderError::StoreUnavailable { message: "Saved fallback projection must be one JSON object".into() })?;
                        let data: Option<String> = db.query_row("SELECT json_extract(scheduling_meta,'$.fallbackData') FROM work WHERE work_id=?",[id.to_string()],|r|r.get(0)).map_err(|e|map_error(e.into()))?;
                        if let Some(data) = data { frozen.insert("data".into(), serde_json::from_str(&data).map_err(|_|ReaderError::NotRunnable)?); }
                        frozen.insert("contextLength".into(), length.into());
                        frozen.insert("outputLimit".into(), output.unwrap_or(length).into());
                        frozen.insert("supportsReasoning".into(), supported.iter().any(|p|p=="reasoning").into());
                        if frozen.get("model").is_some() {
                            frozen.insert("model".into(), serde_json::json!({"id":binding.model,"context_length":length,"output_limit":output.unwrap_or(length),"supported_parameters":supported,"reasoning_efforts":[],"pricing":serde_json::from_str::<serde_json::Value>(&prices).map_err(|_|ReaderError::NotRunnable)?}));
                        }
                        entry.content = serde_json::to_string(&frozen).map_err(|_|ReaderError::NotRunnable)?;
                    }
                }
                Ok(history)
            })
        })
    }
}
impl WorkReader for ScopedReaders {
    fn final_write(&self, id: WorkId) -> ReaderFuture<'_, bool> {
        Box::pin(async move {
            self.read(move |db, owner| {
                owned(db, owner, id)?;
                let flag: Option<bool> = db
                    .query_row(
                        "SELECT json_extract(scheduling_meta,'$.finalWrite') FROM work WHERE work_id=?",
                        [id.to_string()],
                        |r| r.get(0),
                    )
                    .map_err(|_| ReaderError::NotFound)?;
                Ok(flag.unwrap_or(false))
            })
        })
    }
    fn patch_validation(&self, id: WorkId) -> ReaderFuture<'_, Option<PatchValidation>> {
        Box::pin(async move {
            self.read(move |db, owner| {
            owned(db, owner, id)?;
            let raw: Option<String> = db.query_row("SELECT json_extract(scheduling_meta,'$.patchValidation') FROM work WHERE work_id=?", [id.to_string()], |r|r.get(0)).map_err(|_|ReaderError::NotFound)?;
            raw.map(|raw| serde_json::from_str(&raw).map_err(|_|ReaderError::NotRunnable)).transpose()
        })
        })
    }

    fn prompt_values_for_work(
        &self,
        id: WorkId,
    ) -> ReaderFuture<'_, std::collections::BTreeMap<String, String>> {
        Box::pin(async move {
            self.read(move |db, owner| {
            let record = owned(db, owner, id)?;
            if record.status != WorkStatus::Running || !record.runnable { return Err(ReaderError::NotRunnable); }
            let work = record.executable.ok_or(ReaderError::NotRunnable)?;
            if work.kind.census_composition().is_some() {
                let (fence,epoch):(i64,i64)=db.query_row("SELECT lease_fence,epoch FROM work WHERE work_id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|ReaderError::StaleWork)?;
                crate::work::check_fence(db,id,owner,work.attempt,u64::try_from(fence).map_err(|_| ReaderError::StaleWork)?,u64::try_from(epoch).map_err(|_| ReaderError::StaleWork)?,chrono::Utc::now()).map_err(|_|ReaderError::StaleWork)?;
                return crate::census::input(db,id).map_err(map_error);
            }
            let mut values = std::collections::BTreeMap::new();
            if work.kind.grill_composition().is_some(){
                let (fence,epoch):(i64,i64)=db.query_row("SELECT lease_fence,epoch FROM work WHERE work_id=?",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|ReaderError::StaleWork)?;
                crate::work::check_fence(db,id,owner,work.attempt,u64::try_from(fence).map_err(|_| ReaderError::StaleWork)?,u64::try_from(epoch).map_err(|_| ReaderError::StaleWork)?,chrono::Utc::now()).map_err(|_|ReaderError::StaleWork)?;
                let contest=work.contest_id.ok_or(ReaderError::Forbidden)?;
                let state=crate::grill::state(db,contest).map_err(map_error)?;
                if state.state.is_terminal(){return Err(ReaderError::StaleWork);}
                let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",rusqlite::params![contest.to_string(),format!("grill.work:{id}")],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                let material:serde_json::Value=serde_json::from_str(&raw).map_err(|_|ReaderError::NotRunnable)?;
                values.insert("grill_rendered".into(),material["rendered"].to_string());
                values.insert("grill_input".into(),material["input"].to_string());
                return Ok(values);
            }
            if matches!(work.kind, WorkKind::CrosscheckInventory | WorkKind::CrosscheckCell | WorkKind::CrosscheckAudit | WorkKind::CrosscheckGoal | WorkKind::CrosscheckNormalize | WorkKind::CrosscheckRule) {
                let state=crate::crosscheck::state(db,work.contest_id.ok_or(ReaderError::Forbidden)?).map_err(map_error)?;
                let valid:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM work WHERE work_id=? AND lease_owner=? AND lease_until>?)",rusqlite::params![id.to_string(),serde_json::to_string(owner).map_err(|_|ReaderError::Forbidden)?,chrono::Utc::now().to_rfc3339()],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                if state.status.is_terminal() || state.step_id!=work.step_id || !valid {return Err(ReaderError::StaleWork);}

                let material: String = db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",rusqlite::params![work.contest_id.ok_or(ReaderError::Forbidden)?.to_string(),format!("crosscheck.input:{}",id)],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                let material:serde_json::Value=serde_json::from_str(&material).map_err(|_|ReaderError::Forbidden)?;
                values.insert("crosscheck_material_json".into(),material["value"].to_string());
                return Ok(values);
            }
            if let Some(contest)=work.contest_id
                && matches!(work.kind, WorkKind::SurveyExtract | WorkKind::SurveyVote | WorkKind::SurveyRevote | WorkKind::SurveyReport) {
                    let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",rusqlite::params![contest.to_string(),format!("survey.work:{}",work.work_id)],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                    return serde_json::from_str(&raw).map_err(|_|ReaderError::Forbidden);
            }
            if work.kind.is_probe() {
                values.insert("mode_data_json".into(), crate::probe::input(db,&work).map_err(map_error)?.to_string());
                let raw:String=db.query_row("SELECT plan_json FROM contests WHERE contest_id=?",[work.contest_id.ok_or(ReaderError::NotRunnable)?.to_string()],|r|r.get(0)).map_err(|_|ReaderError::NotFound)?;
                let plan:ProbePreflight=serde_json::from_str(&raw).map_err(|_|ReaderError::NotRunnable)?;
                // Only the selected composition and public word limits cross the capability.
                let id=work.kind.probe_composition().ok_or(ReaderError::NotRunnable)?;
                values.insert("probe_prompt_json".into(),plan.base.settings["prompts"][id].to_string());
                values.insert("room_words".into(),plan.base.settings["roomWords"].to_string());
                values.insert("plan_words".into(),plan.base.settings["planWords"].to_string());
                return Ok(values);
            }
            if let Some(case) = work.case_id {
                if !matches!(owner, ExecutorKey::Case(owned) if *owned == case) { return Err(ReaderError::Forbidden); }
                let (material, state): (String, String) = db.query_row("SELECT material_json,state_json FROM cases WHERE case_id=? AND epoch=(SELECT epoch FROM room_meta)", [case.to_string()], |r| Ok((r.get(0)?,r.get(1)?))).map_err(|_|ReaderError::NotFound)?;
                values.insert("case_material_json".into(), material);
                values.insert("case_state_json".into(), state);
                // A follow-up carries its own frozen invocation, distinct from the case's original one.
                let followup: Option<String> = db.query_row("SELECT json_extract(e.payload,'$.judgeInvocationId') FROM case_events c JOIN events e ON c.event_seq=e.seq WHERE c.case_id=? AND e.kind='case.followup' AND json_extract(e.payload,'$.workId')=?",rusqlite::params![case.to_string(),work.work_id.to_string()],|r|r.get(0)).map(Some).or_else(|e| if matches!(e, rusqlite::Error::QueryReturnedNoRows) { Ok(None) } else { Err(e) }).map_err(|_|ReaderError::NotRunnable)?;
                if let Some(invocation) = followup {
                    values.insert("case_followup_invocation".into(), invocation);
                }
            }
            if work.kind==WorkKind::Reply && work.round.is_some() {
                let s=crate::tournaments::validate_execution(db,&work).map_err(map_error)?;
                values.insert("contest_id".into(),s.contest_id.to_string());
                values.insert("round".into(),s.round.to_string());
                values.insert("entrants_remaining".into(),s.survivors.len().to_string());
            }
            if work.kind==WorkKind::Reply && let Some(round)=work.round {
                let raw:String=db.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.member_prompts'",[work.contest_id.ok_or(ReaderError::Forbidden)?.to_string()],|r|r.get(0)).map_err(|_|ReaderError::NotFound)?;
                let frozen:serde_json::Value=serde_json::from_str(&raw).map_err(|_|ReaderError::Forbidden)?;
                values.insert("tournament_frozen_system".into(),frozen["systems"][work.target.to_string()].as_str().ok_or(ReaderError::Forbidden)?.into());
                values.insert("tournament_frozen_instruction".into(),frozen["instructions"][round.to_string()].as_str().ok_or(ReaderError::Forbidden)?.into());
                // A paid rejection is durable even if the process stops between
                // authorizing its smaller second attempt and sending it.
                let compact:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='usage.record' AND json_extract(payload,'$.workId')=? AND json_extract(payload,'$.attempt')<? AND json_extract(payload,'$.providerMetadata.provider_error.sizeRejected')=1)",rusqlite::params![work.work_id.to_string(),work.attempt],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                if compact { values.insert("tournament_feedback_cap".into(), "256".into()); }

            }
            if work.kind==WorkKind::JudgeTournament {
                crate::tournaments::validate_execution(db,&work).map_err(map_error)?;
                let raw:String=db.query_row("SELECT state_json FROM tournament_rounds WHERE contest_id=? AND round=? AND replay=? AND judge_work_id=?",rusqlite::params![work.contest_id.ok_or(ReaderError::Forbidden)?.to_string(),work.round,work.replay,work.work_id.to_string()],|r|r.get(0)).map_err(|_|ReaderError::Forbidden)?;
                values.insert("tournament_frozen_judge".into(),raw);
            }
            if let Some(debate) = work.debate_id {
                let state = crate::contests::debate(db, debate).map_err(map_error)?;
                if let Target::Member(nick) = &work.target {
                    let opponent = state.debaters.iter().find(|n| *n != nick).ok_or(ReaderError::Forbidden)?;
                    if !state.debaters.contains(nick) { return Err(ReaderError::Forbidden); }
                    values.insert("opponent".into(), opponent.to_string());
                }
                values.insert("debate_id".into(), debate.to_string());
                let (_, binding)=crate::work::template(db,id).map_err(map_error)?.ok_or(ReaderError::NotFound)?;
                values.insert("model_slug".into(),binding.model.to_string());
                if let Target::Member(nick) = &work.target {
                    values.insert("nick".into(), nick.to_string());
                    values.insert("round_data_json".into(), serde_json::json!({"debate_id":debate,"round":work.round,"rounds":state.total_rounds,"self":nick,"opponent":values.get("opponent"),"closing_required":work.round.is_some_and(|r|r>0 && r==state.total_rounds)}).to_string());
                }
                if work.kind == WorkKind::DebateTurn {
                    let limit: Option<u32> = db.query_row("SELECT json_extract(map_json, CASE WHEN ?>0 AND ?=? THEN '$.prompts.final_turn_words' ELSE '$.prompts.turn_words' END) FROM contest_private_maps WHERE contest_id=? AND scope_key='engine.plan'", rusqlite::params![work.round,work.round,state.total_rounds,debate.to_string()], |r| r.get(0)).optional().map_err(|_| ReaderError::NotRunnable)?.flatten();
                    if let Some(limit) = limit { values.insert("turn_word_limit".into(), limit.to_string()); }
                }
                values.insert("rounds".into(), state.total_rounds.to_string());
                if let Some(round) = work.round { values.insert("round".into(), round.to_string()); }
            }
            Ok(values)
        })
        })
    }

    fn unfinished(&self) -> ReaderFuture<'_, Vec<WorkRecord>> {
        Box::pin(async move {
            self.read(|db,owner| {
            let mut query=db.prepare("SELECT work_id FROM work WHERE status IN ('queued','running') AND epoch=(SELECT epoch FROM room_meta) ORDER BY trigger_event_seq,rowid").map_err(|_|ReaderError::StoreUnavailable {message:"Store unavailable".into()})?;
            let ids=query.query_map([],|r|r.get::<_,String>(0)).map_err(|_|ReaderError::StaleWork)?.collect::<std::result::Result<Vec<_>,_>>().map_err(|_|ReaderError::StaleWork)?;
            let mut records=Vec::new();for id in ids {let id=id.parse().map_err(|_|ReaderError::StaleWork)?;match owned(db,owner,id) {Ok(record)=>records.push(record),Err(ReaderError::Forbidden)=>{},Err(e)=>return Err(e)}}Ok(records)
        })
        })
    }
    fn get(&self, id: WorkId) -> ReaderFuture<'_, Option<WorkRecord>> {
        Box::pin(async move {
            self.read(move |db, owner| match owned(db, owner, id) {
                Ok(record) => Ok(Some(record)),
                Err(ReaderError::NotFound) => Ok(None),
                Err(e) => Err(e),
            })
        })
    }
    fn repair_for_attempt(
        &self,
        id: WorkId,
        attempt: u32,
    ) -> ReaderFuture<'_, Option<JudgeRepairData>> {
        Box::pin(async move {
            self.read(move |db, owner| {
                let record = owned(db, owner, id)?;
                if let Some((work, _)) = crate::work::template(db, id).map_err(map_error)?
                    && work.kind.new_mode_kind().is_some()
                {
                    if attempt == 0 || attempt > record.attempt {
                        return Err(ReaderError::Forbidden);
                    }
                    return crate::judge_repairs::get_mode(db, id, attempt).map_err(map_error);
                }
                let ExecutorKey::Case(case) = owner else {
                    return Err(ReaderError::Forbidden);
                };
                if attempt == 0 || attempt > record.attempt {
                    return Err(ReaderError::Forbidden);
                }
                crate::judge_repairs::get(db, id, attempt, *case).map_err(map_error)
            })
        })
    }
}

#[cfg(test)]
mod tournament_recovery_round_tests {
    use super::*;
    use rusqlite::params;

    fn saved(map: Option<serde_json::Value>, foreign: bool) -> (Store, ContestId, ContestId) {
        let store = Store::open(":memory:").unwrap();
        let contest = ContestId::new();
        let other = ContestId::new();
        let id = EventId::new();
        store.commit(id, "fixture".into(), id.to_string(), move |tx, group| {
            for contest in [contest, other] {
                tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'tournament',1,1,'{}',0)", [contest.to_string()])?;
            }
            if let Some(map) = map {
                tx.execute("INSERT INTO contest_private_maps(contest_id,scope_key,map_json) VALUES (?,'tournament.recovery.rounds',?)", params![if foreign { other } else { contest }.to_string(), map.to_string()])?;
            }
            group.push(tx, ProducerEnvelope {
                base: EnvelopeBase { version: 1, id, room_id: MainRoom::Main, correlation_id: id, causation_id: None, sender: Actor::System, recipients: vec![Recipient::Me], created_at: group.accepted_at },
                content: EnvelopePayload::SystemNotice(SystemNotice { code: Text::new("FIXTURE").unwrap(), text: Text::new("Saved round mapping").unwrap(), work_id: None, debate_id: None, case_id: None, contest_id: Some(contest) }),
            })?;
            Ok(group.accepted(id))
        }).unwrap();
        (store, contest, other)
    }

    #[test]
    fn no_map_preserves_old_round_feedback_scope() {
        let (store, contest, other) = saved(None, false);
        store
            .call(move |db| {
                let rounds = TournamentRounds::load(db, contest).unwrap();
                assert!(rounds.follows(contest, 1, 2));
                assert!(!rounds.follows(contest, 1, 3));
                assert!(!rounds.follows(other, 1, 2));
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn one_recovery_jump_retains_original_prior_feedback() {
        let (store, contest, _) = saved(Some(serde_json::json!({"3":2})), false);
        store
            .call(move |db| {
                let rounds = TournamentRounds::load(db, contest).unwrap();
                assert!(rounds.follows(contest, 1, 3));
                assert!(!rounds.follows(contest, 2, 3));
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn two_recovery_jumps_retain_recovered_prior_feedback() {
        let (store, contest, _) = saved(Some(serde_json::json!({"3":1,"4":2,"5":2})), false);
        store
            .call(move |db| {
                let rounds = TournamentRounds::load(db, contest).unwrap();
                assert!(rounds.follows(contest, 3, 5));
                assert!(!rounds.follows(contest, 4, 5));
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn another_contests_mapping_cannot_expand_feedback_scope() {
        let (store, contest, other) = saved(Some(serde_json::json!({"3":2})), true);
        store
            .call(move |db| {
                let rounds = TournamentRounds::load(db, contest).unwrap();
                assert!(!rounds.follows(contest, 1, 3));
                assert!(!rounds.follows(other, 1, 3));
                assert!(rounds.follows(contest, 1, 2));
                Ok(())
            })
            .unwrap();
    }
}

#[cfg(test)]
mod damaged_dispatch_tests {
    use super::*;
    #[test]
    fn recovery_can_inspect_damaged_work_but_dispatch_returns_a_useful_error() {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE work(work_id TEXT,scheduling_meta TEXT,status TEXT,attempt INTEGER,runnable INTEGER,history_through INTEGER,lease_until TEXT,execution_deadline TEXT,error_json TEXT)").unwrap();
        let id = WorkId::new();
        let nick: MemberNick = "a".parse().unwrap();
        // Missing inReplyToMessageId is structurally readable but never executable.
        let meta = serde_json::json!({"work":{
            "workId":id,"messageId":MessageId::new(),"kind":"reply","target":nick,
            "contextId":"a","triggerEventId":EventId::new(),"historyThrough":"1","attempt":1
        },"binding":{"model":"fixture/model","effort":"low"}});
        db.execute(
            "INSERT INTO work VALUES (?,?,'running',1,1,1,NULL,NULL,NULL)",
            rusqlite::params![id.to_string(), meta.to_string()],
        )
        .unwrap();
        assert!(
            crate::work::record(&db, id).unwrap().is_some(),
            "watchdog cleanup must retain access"
        );
        let error = owned(&db, &ExecutorKey::Member(nick), id).unwrap_err();
        assert!(
            matches!(error,ReaderError::StoreUnavailable{message} if message.contains("Saved executable work"))
        );
    }
}
