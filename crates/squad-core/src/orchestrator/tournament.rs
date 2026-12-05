//! Elimination script over durable fanout, judge, tally, barrier and report moves.
use crate::{
    prompts::PromptPack,
    router::{Router, tournaments as gate},
};
use rusqlite::{OptionalExtension, Transaction, params};
use squad_protocol::*;
use squad_store::{
    Result, StoreError,
    commit::{CommitGroup, CommitOutcome},
};
use std::collections::BTreeMap;

// Same presence rule as schema 28 and squad_store::work::live_tournament_slot:
// malformed/SQL-null legacy metadata stays live; a present JSON-null marker does not.
pub(crate) const LIVE_WORK_SQL: &str = "(CASE WHEN json_valid(scheduling_meta) THEN json_type(scheduling_meta,'$.replacedBy') ELSE NULL END) IS NULL";

// Shared by automatic and explicitly requested recovery. Keep this selector
// deterministic even when reading a legacy store with more than one candidate.
pub(crate) fn live_reply_id(
    db: &rusqlite::Connection,
    contest: ContestId,
    round: u32,
    replay: u8,
    target: &MemberNick,
) -> Result<Option<String>> {
    Ok(db.query_row(
        &format!("SELECT work_id FROM work WHERE contest_id=? AND round=? AND replay=? AND target=? AND kind='reply' AND debate_id IS NULL AND {LIVE_WORK_SQL} ORDER BY rowid DESC LIMIT 1"),
        params![contest.to_string(), round, replay, target.as_str()], |r| r.get(0),
    ).optional()?)
}

pub fn call_counts(k: u32) -> (u32, u32) {
    if k < 2 {
        return (0, 0);
    }
    let k = u128::from(k);
    let answers = k * (k + 1) / 2 - 1;
    super::bounded_calls(answers + k - 1, 4 * answers + 6 * (k - 1))
}
/// Tokens are captured from the frozen startup configuration and resolved model
/// bindings. Longer phrases win; Unicode word boundaries retain punctuation.
/// Numeric/version-only aliases are not identities: old frozen maps may contain
/// fragments such as `3` from model slugs, which must not alter entry evidence.
pub fn redact(text: &str, tokens: &[String]) -> String {
    let mut tokens = tokens
        .iter()
        .filter(|s| s.chars().any(char::is_alphabetic))
        .cloned()
        .collect::<Vec<_>>();
    tokens.sort_by_key(|s| std::cmp::Reverse(s.len()));
    tokens.dedup();
    if tokens.is_empty() {
        return text.into();
    }
    let pattern = format!(
        "(?iu)\\b(?:{})\\b",
        tokens
            .iter()
            .map(|s| regex::escape(s))
            .collect::<Vec<_>>()
            .join("|")
    );
    crate::orchestrator::blind::identity_pattern(&pattern)
        .replace_all(text, "[redacted]")
        .into_owned()
}
#[allow(clippy::unwrap_used)] // The script version is the nonempty literal tournament-v1.
pub(crate) fn step(
    tx: &Transaction<'_>,
    group: &mut CommitGroup,
    id: EventId,
    state: &TournamentState,
    m: ContestMove,
) -> Result<StepId> {
    let ordinal: u32 = tx.query_row(
        "SELECT COALESCE(MAX(ordinal),0)+1 FROM contest_steps WHERE contest_id=?",
        [state.contest_id.to_string()],
        |r| r.get(0),
    )?;
    let step = ContestStep {
        contest_id: state.contest_id,
        step_id: StepId::new(),
        ordinal,
        script_version: Text::new("tournament-v1").unwrap(),
        move_name: m,
        inputs: vec![],
        assignments: vec![],
    };
    let e = gate::emit(
        tx,
        group,
        id,
        state.contest_id,
        EnvelopePayload::ContestStep(step.clone()),
    )?;
    squad_store::contest_steps::insert(tx, &step, e.commit.seq)?;
    Ok(step.step_id)
}
#[allow(clippy::unwrap_used)] // Position 1 is positive; template names are fixed literals and PromptPack validates nonempty version and hashes.
pub(crate) fn work(
    state: &TournamentState,
    setup: &TournamentSetup,
    trigger: EventId,
    target: Target,
    case: Option<CaseId>,
    pack: &PromptPack,
) -> Work {
    let judge = target == Target::Judge;
    let template = if judge {
        "tournament.judge.md"
    } else {
        "tournament.entrant.md"
    };
    Work {
        work_id: WorkId::new(),
        message_id: MessageId::new(),
        in_reply_to_message_id: (!judge).then_some(setup.prompt_message_id),
        kind: if judge {
            WorkKind::JudgeTournament
        } else {
            WorkKind::Reply
        },
        context_id: ContextId(if let Some(c) = case {
            format!("judge:{c}")
        } else {
            target.to_string()
        }),
        target,
        trigger_event_id: trigger,
        history_through: HistoryPosition::new(1).unwrap(),
        attempt: 1,
        debate_id: None,
        round: Some(state.round),
        replay: Some(state.replay),
        case_id: case,
        prompt_ref: Some(PromptRef {
            template_id: Text::new(template).unwrap(),
            pack_version: Text::new(pack.version()).unwrap(),
            template_hash: Text::new(
                squad_store::commit::digest(&(
                    pack.composition_source(
                        if judge {
                            "judge.tournament"
                        } else {
                            "tournament.entry"
                        },
                        false,
                    )
                    .expect("validated composition"),
                    pack.overrides(),
                ))
                .expect("prompt digest"),
            )
            .unwrap(),
        }),
        max_output_tokens: Some(if judge {
            constants::FINAL_JUDGE_VISIBLE_TOKENS
        } else {
            setup
                .entry_tokens
                .unwrap_or(constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS)
        }),
        contest_id: Some(state.contest_id),
        step_id: None,
    }
}
impl Router {
    pub(crate) fn drive_tournaments(&mut self) -> Result<Vec<CommitOutcome>> {
        if self.engine_config.is_none() {
            return Ok(vec![]);
        }
        let scope = self.engine_scope.clone();
        let ids = self.store.call(move |db| {
            let mut q =
                db.prepare("SELECT contest_id FROM contests WHERE kind='tournament' AND active=1")?;
            Ok(q.query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?)
        })?;
        let mut outcomes = Vec::new();
        for raw in ids {
            let contest: ContestId = raw.parse().map_err(|_| StoreError::Unavailable)?;
            if scope.as_ref().is_some_and(|s| !s.contains(&contest)) {
                continue;
            }
            outcomes.extend(super::contests::drive_script(|| -> Result<Option<CommitOutcome>> {
                let id=EventId::new();
                // Determine readiness before allocating a receipt. A no-op never
                // schedules a timer or invents new execution identities.
                let ready=self.store.call(move|db|{
                    let s=squad_store::tournaments::state(db,contest)?;
                    Ok(match s.state {
                        TournamentStatus::Preflight=>db.query_row("SELECT expires_at<=? FROM contests WHERE contest_id=?",params![chrono::Utc::now().to_rfc3339(),contest.to_string()],|r|r.get(0))?,
                        TournamentStatus::WaitingForEntrants=>!s.survivors.iter().any(|n|db.query_row(&format!("SELECT EXISTS(SELECT 1 FROM work WHERE target=? AND kind='reply' AND contest_id IS NULL AND status IN ('queued','running') AND held_by_contest_id IS NULL AND {LIVE_WORK_SQL})"),[n.as_str()],|r|r.get::<_,bool>(0)).unwrap_or(true)),
                        TournamentStatus::Answering|TournamentStatus::Judging=>{
                            let pending:bool=db.query_row(&format!("SELECT EXISTS(SELECT 1 FROM work WHERE contest_id=? AND round=? AND replay=? AND {LIVE_WORK_SQL} AND (status='running' OR (status='queued' AND attempt<CASE kind WHEN 'judge.tournament' THEN 3 ELSE 2 END)) AND (execution_deadline IS NULL OR execution_deadline>?))"),params![contest.to_string(),s.round,s.replay,chrono::Utc::now().to_rfc3339()],|r|r.get(0))?;
                            !pending
                        },_=>false
                    })
                })?;
                if !ready{return Ok(None);}
                let out=self.store.commit(id,"contest-engine".into(),squad_store::commit::digest(&(contest,id))?,move|tx,group|{
                    let mut s=squad_store::tournaments::state(tx,contest)?;
                    let cap_reason: Option<String> = tx.query_row(&format!(
                        "SELECT json_extract(error_json,'$.code') FROM work WHERE contest_id=?
                         AND round=? AND replay=? AND {LIVE_WORK_SQL}
                         AND json_extract(error_json,'$.code') IN ('COST_EXCEEDED_APPROVAL','DAILY_MAX_REACHED')
                         ORDER BY json_extract(error_json,'$.code'),rowid LIMIT 1"
                    ), params![contest.to_string(),s.round,s.replay], |r| r.get(0)).optional()?;
                    if let Some(reason) = cap_reason {
                        let old = s.state_version;
                        s.state_version += 1;
                        s.state = TournamentStatus::Failed;
                        s.terminal_reason = Some(reason);
                        crate::router::stop::cancel_contest_work(tx, group, id, contest)?;
                        gate::save(tx, group, id, &s, Some(old))?;
                        return Ok(group.accepted(id));
                    }
                    if s.state==TournamentStatus::Preflight {let raw:String=tx.query_row("SELECT plan_json FROM contests WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;let p:TournamentPreflight=serde_json::from_str(&raw)?;return gate::expire(tx,group,id,contest,p.base.plan_id);}
                    let frozen:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.prompts'",[contest.to_string()],|r|r.get(0))?;
                    let pack:PromptPack=serde_json::from_str(&frozen)?;
                    let setup=squad_store::tournaments::setup(tx,contest)?;
                    let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.bindings'",[contest.to_string()],|r|r.get(0))?;
                    let bindings:BTreeMap<String,ExecutorBinding>=serde_json::from_str(&raw)?;
                    if s.state==TournamentStatus::WaitingForEntrants {let old=s.state_version;s.state_version+=1;s.state=TournamentStatus::Answering;gate::save(tx,group,id,&s,Some(old))?;}
                    if s.state==TournamentStatus::Answering {
                        let count:u32=tx.query_row("SELECT COUNT(*) FROM tournament_rounds WHERE contest_id=? AND round=? AND replay=?",params![contest.to_string(),s.round,s.replay],|r|r.get(0))?;
                        if count==0 {
                            step(tx,group,id,&s,if s.round==1{ContestMove::Collect}else{ContestMove::Fanout})?;
                            tx.execute("INSERT INTO tournament_rounds(contest_id,round,replay,state_json) VALUES (?,?,?,'{}')",params![contest.to_string(),s.round,s.replay])?;
                            let e=gate::emit(tx,group,id,contest,EnvelopePayload::TournamentState(s.clone()))?;
                            let copied=crate::router::tournament_recovery::carry(tx,group,id,&s)?;
                            for nick in &s.survivors {
                                if copied.contains(nick) { continue; }
                                // The setup is delivered only once. Existing member history
                                // remains private and all later ordinary work stays held.
                                if s.round==1 && s.replay==0 { squad_store::history::project(tx,&squad_store::history::attributed(&e,crate::router::fresh::context(tx,contest,nick)?,"tournament.setup",HistoryRole::User,Some("squad".into()),setup.prompt.clone())?)?; }
                                let mut w=work(&s,&setup,e.base.id,Target::Member(nick.clone()),None,&pack);
                                w.context_id=crate::router::fresh::context(tx,contest,nick)?;
                                let boundary:i64=tx.query_row("SELECT MAX(pos) FROM history WHERE context_id=?",[&w.context_id.0],|r|r.get(0))?;w.history_through=HistoryPosition::new(boundary).map_err(|_|gate::invalid())?;
                                squad_store::work::insert(tx,&w,bindings.get(nick.as_str()).ok_or_else(|| squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Saved run references missing model, prompt, or score data; start a new run"))?,None)?;
                                crate::router::contests::queued(tx,group,&w)?;
                            }
                        }else{
                            let entries=squad_store::tournaments::entries(tx,contest,s.round,s.replay)?;
                            for nick in &s.survivors {
                                if entries.iter().any(|(_,e)|&e.entrant==nick){continue;}
                                let work_id=live_reply_id(tx,contest,s.round,s.replay,nick)?.ok_or_else(gate::invalid)?;
                                let mut w=squad_store::work::template(tx,work_id.parse().map_err(|_|gate::invalid())?)?.ok_or_else(gate::invalid)?.0;
                                w.attempt=tx.query_row("SELECT MAX(attempt,1) FROM work WHERE work_id=?",[work_id],|r|r.get(0))?;
                                let entry=TournamentEntry{generation:GenerationIdentity{work_id:w.work_id,message_id:w.message_id,trigger_event_id:w.trigger_event_id,attempt:w.attempt},contest_id:contest,round:s.round,replay:s.replay,entrant:nick.clone(),outcome:gate::entry_forfeit(tx,&w,group.accepted_at)?};
                                let event=gate::emit(tx,group,id,contest,EnvelopePayload::TournamentEntry(entry))?;
                                tx.execute("UPDATE work SET status='failed',runnable=0,lease_fence=lease_fence+1,completed_event_seq=? WHERE work_id=? AND status IN ('queued','running')",params![event.commit.seq.get(),w.work_id.to_string()])?;
                                squad_store::accounting::release_unstarted_work(tx,w.work_id)?;
                            }
                            if !entries.iter().any(|(_,e)|matches!(e.outcome,DebateTurnOutcome::Completed{..})) {
                                let old=s.state_version;s.state_version+=1;s.state=TournamentStatus::Failed;s.terminal_reason=Some("No usable entrant answers".into());
                                gate::save(tx,group,id,&s,Some(old))?;
                                return Ok(group.accepted(id));
                            }
                            let old=s.state_version;s.state_version+=1;s.state=TournamentStatus::Judging;gate::save(tx,group,id,&s,Some(old))?;
                            step(tx,group,id,&s,ContestMove::Judge)?;
                            if setup.jury == TournamentJury::Peers {
                                crate::router::tournament_jury::advance(tx,group,id,&s,&setup,&pack,&bindings,None)?;
                                return Ok(group.accepted(id));
                            }

                            let mut shuffled=s.survivors.iter().map(|n|Ok((squad_store::commit::digest(&EventId::new())?,n.clone()))).collect::<Result<Vec<_>>>()?;shuffled.sort_by(|a,b|a.0.cmp(&b.0));
                            let entries=squad_store::tournaments::entries(tx,contest,s.round,s.replay)?;
                            let raw:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key='tournament.identities'",[contest.to_string()],|r|r.get(0))?;
                            let identity:serde_json::Value=serde_json::from_str(&raw)?;
                            let tokens:Vec<String>=serde_json::from_value(identity["tokens"].clone())?;
                            let mut blind=Vec::new();
                            for (i,(_,nick)) in shuffled.iter().enumerate(){let label=((b'A'+i as u8) as char).to_string();tx.execute("INSERT INTO tournament_labels VALUES (?,?,?,?,?)",params![contest.to_string(),s.round,s.replay,label,nick.as_str()])?;
                                let answer=entries.iter().find(|(_,e)|&e.entrant==nick).and_then(|(_,e)|if let DebateTurnOutcome::Completed{content,..}=&e.outcome{Some(redact(content,&tokens))}else{None});blind.push(TournamentBlindEntry{label,answer});}
                            let material=TournamentCaseMaterial{prompt:redact(&setup.prompt,&tokens),round:s.round,entries:blind};
                            let rendered=pack.render_composition("judge.tournament",&pack.tournament_judge_inputs(&material).map_err(|_|gate::invalid())?,false).map_err(|_|gate::invalid())?;
                            tx.execute("UPDATE tournament_rounds SET state_json=? WHERE contest_id=? AND round=? AND replay=?",params![serde_json::json!({"prompt":rendered,"repair":pack.template("tournament.repair").map_err(|_|gate::invalid())?}).to_string(),contest.to_string(),s.round,s.replay])?;
                            let case=CaseId::new();let invocation=EventId::new();
                            let opened=CaseOpened{case_id:case,judge_invocation_id:invocation,work_id:None,judge_model:Text::new(&setup.judge_model).map_err(|_|gate::invalid())?,material:CaseMaterial::Tournament{material:material.clone()},debate_id:None,contest_id:Some(contest)};
                            // The human case carrier also contains only blind material.
                            let e=gate::emit(tx,group,id,contest,EnvelopePayload::CaseOpened(opened.clone()))?;squad_store::cases::open(tx,&opened,e.commit.seq)?;
                            squad_store::history::project(tx,&squad_store::history::attributed(&e,ContextId(format!("judge:{case}")),"tournament.blind",HistoryRole::User,None,serde_json::to_string(&material)?)?)?;
                            let mut w=work(&s,&setup,e.base.id,Target::Judge,Some(case),&pack);let boundary:i64=tx.query_row("SELECT MAX(pos) FROM history WHERE context_id=?",[&w.context_id.0],|r|r.get(0))?;w.history_through=HistoryPosition::new(boundary).map_err(|_|gate::invalid())?;
                            let mut binding=(*bindings.get("judge").ok_or_else(|| squad_store::StoreError::Domain(ErrorCode::INVALID_REFERENCE, "Saved run references missing model, prompt, or score data; start a new run"))?).clone();binding.effort=ReasoningEffort::High;
                            squad_store::work::insert(tx,&w,&binding,None)?;crate::router::contests::queued(tx,group,&w)?;
                            tx.execute("UPDATE tournament_rounds SET judge_work_id=? WHERE contest_id=? AND round=? AND replay=?",params![w.work_id.to_string(),contest.to_string(),s.round,s.replay])?;
                        }
                    }else if s.state==TournamentStatus::Judging {
                        if setup.jury == TournamentJury::Peers {
                            crate::router::tournament_jury::exhausted(tx,group,id,&s,&setup,&pack,&bindings)?;
                            return Ok(group.accepted(id));
                        }

                        let old=s.state_version;s.state_version+=1;
                        if s.replay==0{s.replay=1;s.state=TournamentStatus::Answering;}else{s.state=TournamentStatus::Failed;s.terminal_reason=Some("JUDGE_INVALID_VERDICT".into());let mut error=crate::router::error(ErrorCode::JUDGE_INVALID_VERDICT,"Tournament judging failed after replay");error.contest_id=Some(contest);gate::emit(tx,group,id,contest,EnvelopePayload::Error(error))?;}
                        // Fence all abandoned work before creating the replay.
                        tx.execute("UPDATE work SET status='failed',runnable=0,lease_fence=lease_fence+1 WHERE contest_id=? AND status IN ('queued','running')",[contest.to_string()])?;
                        gate::save(tx,group,id,&s,Some(old))?;
                    }
                    Ok(group.accepted(id))
                })?;Ok(Some(out))
            })?);
        }
        Ok(outcomes)
    }
}

#[cfg(test)]
mod live_seat_tests {
    use super::*;

    fn database() -> rusqlite::Connection {
        let db = rusqlite::Connection::open_in_memory().unwrap();
        // Match the store owner's relaxed legacy-metadata fixture. Stock schema
        // constraints disallow malformed JSON, but the live predicate is guarded.
        db.execute_batch("CREATE TABLE work(work_id TEXT,contest_id TEXT,round INTEGER,replay INTEGER,target TEXT,kind TEXT,debate_id TEXT,scheduling_meta TEXT);").unwrap();
        db
    }

    #[test]
    fn live_seat_predicate_matches_store_for_legacy_metadata() {
        let db = database();
        let contest = ContestId::new();
        let nick: MemberNick = "alice".parse().unwrap();
        for metadata in [
            None,
            Some("{}"),
            Some("[]"),
            Some(r#"{"replacedBy":null}"#),
            Some(r#"{"replacedBy":"retired"}"#),
            Some(r#"{"replacedBy":false}"#),
            Some(""),
            Some("{malformed"),
        ] {
            db.execute("DELETE FROM work", []).unwrap();
            db.execute(
                "INSERT INTO work VALUES ('candidate',?,1,0,'alice','reply',NULL,?)",
                params![contest.to_string(), metadata],
            )
            .unwrap();
            let expected = squad_store::work::live_tournament_slot(
                &db,
                contest,
                1,
                0,
                &Target::Member(nick.clone()),
            )
            .unwrap();
            let actual = live_reply_id(&db, contest, 1, 0, &nick)
                .expect("legacy metadata must follow the guarded store definition");
            assert_eq!(actual.is_some(), expected, "metadata {metadata:?}");
        }
    }

    #[test]
    fn live_seat_selection_matches_store_kind_and_debate_scope() {
        let db = database();
        let contest = ContestId::new();
        let nick: MemberNick = "alice".parse().unwrap();
        for (kind, debate) in [
            ("judge.tournament", None),
            ("reply", Some("a-debate")),
            ("reply", None),
        ] {
            db.execute("DELETE FROM work", []).unwrap();
            db.execute(
                "INSERT INTO work VALUES ('candidate',?,1,0,'alice',?,?, '{}')",
                params![contest.to_string(), kind, debate],
            )
            .unwrap();
            let expected = squad_store::work::live_tournament_slot(
                &db,
                contest,
                1,
                0,
                &Target::Member(nick.clone()),
            )
            .unwrap();
            assert_eq!(
                live_reply_id(&db, contest, 1, 0, &nick).unwrap().is_some(),
                expected,
                "kind {kind}, debate {debate:?}"
            );
        }
    }

    #[test]
    fn unit_review4_live_seat_selection_ignores_legacy_queued_nonrunnable_predecessor() {
        // Query-only legacy control: current schema forbids marking a queued row
        // replaced and forbids moving a replaced row back out of failed.
        let db = database();
        db.execute_batch("ALTER TABLE work ADD COLUMN status TEXT; ALTER TABLE work ADD COLUMN runnable INTEGER;").unwrap();
        let contest = ContestId::new();
        for (id, metadata) in [("old", r#"{"replacedBy":"new"}"#), ("new", "{}")] {
            db.execute("INSERT INTO work(work_id,contest_id,round,replay,target,kind,debate_id,scheduling_meta,status,runnable) VALUES (?,?,1,0,'alice','reply',NULL,?,'queued',0)",params![id,contest.to_string(),metadata]).unwrap();
        }
        assert_eq!(
            live_reply_id(&db, contest, 1, 0, &"alice".parse().unwrap())
                .unwrap()
                .as_deref(),
            Some("new")
        );
    }

    #[test]
    fn live_seat_selection_uses_latest_live_reply_deterministically() {
        let db = database();
        let contest = ContestId::new();
        let nick: MemberNick = "alice".parse().unwrap();
        for (id, kind, meta) in [
            ("retired", "reply", r#"{"replacedBy":null}"#),
            ("earlier", "reply", "{}"),
            ("latest", "reply", "{}"),
            ("not-an-entrant", "judge.tournament", "{}"),
        ] {
            db.execute(
                "INSERT INTO work VALUES (?,?,1,0,'alice',?,NULL,?)",
                params![id, contest.to_string(), kind, meta],
            )
            .unwrap();
        }
        assert_eq!(
            live_reply_id(&db, contest, 1, 0, &nick).unwrap().as_deref(),
            Some("latest")
        );
    }
}
