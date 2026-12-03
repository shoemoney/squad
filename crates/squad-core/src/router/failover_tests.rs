//! Exercise the shared replacement transaction for every isolated work kind.
use super::*;
use rusqlite::params;

#[test]
fn every_isolated_single_seat_preserves_material_and_replaces_each_failure_class() {
    let names = validation::schema::<WorkKind>()["enum"]
        .as_array()
        .unwrap()
        .clone();
    for name in names {
        let kind: WorkKind = serde_json::from_value(name.clone()).unwrap();
        // These have dedicated native fixtures (ordinary Patch, debate/tournament
        // judges, and Blow it up's special participant-ruler input projection).
        if matches!(
            kind,
            WorkKind::Reply
                | WorkKind::DebateTurn
                | WorkKind::Judge
                | WorkKind::JudgeRound
                | WorkKind::JudgeTournament
                | WorkKind::BlowItUpRule
        ) {
            continue;
        }
        for code in [
            ErrorCode::PROVIDER_ERROR,
            ErrorCode::PROVIDER_TIMEOUT,
            ErrorCode::MODE_INVALID_OUTPUT,
            ErrorCode::CONTEXT_TOO_LARGE,
        ] {
            let store = squad_store::Store::open(":memory:").unwrap();
            let kind = kind.clone();
            store.call(move |db| {
                let tx = db.transaction()?;
                let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
                let id = EventId::new();
                let event = super::super::envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice {code:Text::new("FIXTURE").unwrap(),text:Text::new("fixture").unwrap(),work_id:None,debate_id:None,case_id:None,contest_id:None}));
                let trigger = event.base.id;
                let seq = group.push(&tx,event)?;
                let contest = ContestId::new();
                let step = StepId::new();
                let case = CaseId::new();
                let judge = kind.new_mode_judge() || kind.census_judge() || kind.is_crosscheck_judge() || matches!(kind,WorkKind::SurveyExtract|WorkKind::SurveyReport|WorkKind::ProbeReport);
                let target = if judge { Target::Judge } else { Target::Member("alice".parse().unwrap()) };
                let context = ContextId(if judge {format!("judge:{case}")} else {format!("contest:{contest}:{step}:alice")});
                tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'rank',1,1,'{}',0)",[contest.to_string()])?;
                tx.execute("INSERT INTO history(pos,context_id,event_seq,origin_event_id,projection_key,role,content,meta) VALUES (1,?,?,?,'fixture','user','EXACT_ADMITTED_PLAN_AND_FINDINGS','{}')",params![context.0,seq.get(),trigger.to_string()])?;
                let composition = kind.new_mode_composition().or_else(||kind.grill_composition()).or_else(||kind.census_composition()).or_else(||kind.probe_composition());
                let work = Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:None,kind:kind.clone(),target:target.clone(),context_id:context.clone(),trigger_event_id:trigger,history_through:HistoryPosition::new(1).unwrap(),attempt:1,debate_id:None,round:kind.grill_composition().is_some().then_some(1),replay:None,case_id:judge.then_some(case),prompt_ref:composition.map(|c|PromptRef {template_id:Text::new(c).unwrap(),pack_version:Text::new("1.0.0").unwrap(),template_hash:Text::new("frozen").unwrap()}),max_output_tokens:Some(if kind==WorkKind::TuneExecute {1024}else{2048}),contest_id:Some(contest),step_id:Some(step)};
                let assignment = ContestAssignment {target:target.clone(),context_id:context,payload_refs:vec![],work_id:Some(work.work_id)};
                squad_store::contest_steps::insert(&tx,&ContestStep {contest_id:contest,step_id:step,ordinal:1,script_version:Text::new("fixture").unwrap(),move_name:ContestMove::Fanout,inputs:vec![],assignments:vec![assignment]},seq)?;
                let binding = ExecutorBinding {model:Text::new("fixture/failed").unwrap(),effort:ReasoningEffort::Low};
                if judge {tx.execute("INSERT INTO cases(case_id,context_id,epoch,contest_id,judge_model,material_json,opened_event_seq,state_json) VALUES (?,?,1,?,'fixture/failed','{}',?,'{}')",params![case.to_string(),work.context_id.0,contest.to_string(),seq.get()])?;}
                squad_store::work::insert(&tx,&work,&binding,None)?;
                squad_store::contest_steps::attach_work(&tx,step,&work)?;
                tx.execute("INSERT INTO models VALUES ('bob','member',0,'fixture/alternate','fixture/alternate',1000000,'{\"prompt\":\"0\",\"completion\":\"0\"}',?)",[chrono::Utc::now().to_rfc3339()])?;
                tx.execute("INSERT INTO catalog VALUES ('fixture/alternate',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[chrono::Utc::now().to_rfc3339()])?;
                if kind.new_mode_kind()==Some(ContestKind::BassAckwardsPrd) {squad_store::bass_ackwards_prd::put(&tx,contest,&format!("work:{}",work.work_id),&serde_json::json!({"data":"EXACT_ADMITTED_PLAN_AND_FINDINGS"}))?;}
                for prefix in ["grill.work:","crosscheck.input:","survey.work:"] {
                    tx.execute("INSERT INTO contest_private_maps VALUES (?,?,'{\"material\":\"EXACT_ADMITTED_PLAN_AND_FINDINGS\"}')",params![contest.to_string(),format!("{prefix}{}",work.work_id)])?;
                }
                tx.execute("INSERT INTO census_work_inputs VALUES (?,'{\"material\":\"EXACT_ADMITTED_PLAN_AND_FINDINGS\"}')",[work.work_id.to_string()])?;
                for table in ["forge_inputs","forecast_work_inputs","negotiate_inputs"] {
                    tx.execute(&format!("INSERT INTO {table} VALUES (?,'{{\"material\":\"EXACT_ADMITTED_PLAN_AND_FINDINGS\"}}')"),[work.work_id.to_string()])?;
                }
                if kind.new_mode_kind()==Some(ContestKind::Tune) {
                    tx.execute("INSERT INTO tune_runs VALUES (?,?)",params![contest.to_string(),serde_json::json!({"jobs":[{"workId":work.work_id}]}).to_string()])?;
                }
                if kind.census_composition().is_some() {
                    let state=CensusState{contest_id:contest,state_version:1,status:CensusStatus::Merging,pass:1,plan_version:1,step_id:Some(step),artifact_event_ids:vec![],unfinished_work_ids:vec![work.work_id],terminal_reason:None};
                    tx.execute("UPDATE contests SET kind='census',state_json=? WHERE contest_id=?",params![serde_json::to_string(&state)?,contest.to_string()])?;
                }
                if kind.new_mode_kind()==Some(ContestKind::Decide) {
                    squad_store::decide::put(&tx,contest,&format!("input:{}",work.work_id),&serde_json::json!({"data":"EXACT_ADMITTED_PLAN_AND_FINDINGS"}))?;
                }
                let mut failure = super::super::error(code,"fixture exhausted repair or cut-off");
                failure.work_id=Some(work.work_id);
                failure.contest_id=Some(contest);
                failure.case_id=work.case_id;
                if kind == WorkKind::TuneExecute {
                    assert!(!try_next(&tx,&mut group,id,&work,&failure)?);
                    let unchanged: String = tx.query_row("SELECT work_id FROM contest_assignments WHERE step_id=?", [step.to_string()], |r|r.get(0))?;
                    assert_eq!(unchanged, work.work_id.to_string());
                    let count: i64 = tx.query_row("SELECT COUNT(*) FROM work WHERE contest_id=?", [contest.to_string()], |r|r.get(0))?;
                    assert_eq!(count, 1, "fixed executor cannot acquire replacement work");
                    return Ok(());
                }
                assert!(try_next(&tx,&mut group,id,&work,&failure)?,"{kind:?}/{code:?}");
                let next:String = tx.query_row("SELECT work_id FROM contest_assignments WHERE step_id=?",[step.to_string()],|r|r.get(0))?;
                let next:WorkId = next.parse().unwrap();
                assert_ne!(next,work.work_id);
                let (replacement,binding)=squad_store::work::template(&tx,next)?.unwrap();
                assert_eq!(replacement.target,work.target);
                assert_eq!(replacement.context_id,work.context_id);
                assert_eq!(replacement.history_through,work.history_through);
                assert_eq!(binding.model.as_str(),"fixture/alternate");
                assert_eq!(squad_store::work::record(&tx,work.work_id)?.unwrap().status,WorkStatus::Failed);
                for prefix in ["grill.work:","crosscheck.input:","survey.work:"] {
                    let material:String=tx.query_row("SELECT map_json FROM contest_private_maps WHERE contest_id=? AND scope_key=?",params![contest.to_string(),format!("{prefix}{next}")],|r|r.get(0))?;
                    assert!(material.contains("EXACT_ADMITTED_PLAN_AND_FINDINGS"));
                }
                assert!(squad_store::census::input(&tx,next)?["material"].contains("EXACT_ADMITTED_PLAN_AND_FINDINGS"));
                for table in ["forge_inputs","forecast_work_inputs","negotiate_inputs"] {
                    let material:String=tx.query_row(&format!("SELECT input_json FROM {table} WHERE work_id=?"),[next.to_string()],|r|r.get(0))?;
                    assert!(material.contains("EXACT_ADMITTED_PLAN_AND_FINDINGS"));
                }
                if kind.new_mode_kind()==Some(ContestKind::Tune) {
                    let raw:String=tx.query_row("SELECT run_json FROM tune_runs WHERE contest_id=?",[contest.to_string()],|r|r.get(0))?;
                    let run:serde_json::Value=serde_json::from_str(&raw)?;
                    assert_eq!(run["jobs"][0]["workId"],next.to_string());
                }
                if kind.census_composition().is_some() {
                    assert_eq!(squad_store::census::state(&tx,contest)?.unfinished_work_ids,vec![next]);
                }
                if kind.new_mode_kind()==Some(ContestKind::Decide) {
                    let input:serde_json::Value=squad_store::decide::get(&tx,contest,&format!("input:{next}"))?;
                    assert_eq!(input["data"],"EXACT_ADMITTED_PLAN_AND_FINDINGS");
                }
                // Exhaustion is bounded by models tried, even when the failure
                // was a cut-off/format error and a fresh work ID was allocated.
                assert!(!try_next(&tx,&mut group,id,&replacement,&failure)?);
                Ok(())
            }).unwrap_or_else(|e|panic!("{name}/{code:?}: {e}"));
        }
    }
}

fn review_work(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    kind: WorkKind,
) -> Result<(EventId, Work)> {
    let id = EventId::new();
    let event = super::super::envelope(
        id,
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::SystemNotice(SystemNotice {
            code: Text::new("FIXTURE").unwrap(),
            text: Text::new("fixture").unwrap(),
            work_id: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
    let trigger = event.base.id;
    let seq = group.push(tx, event)?;
    let contest = ContestId::new();
    let step = StepId::new();
    let case = CaseId::new();
    let judge = kind.new_mode_judge()
        || kind.census_judge()
        || kind.is_crosscheck_judge()
        || matches!(
            kind,
            WorkKind::SurveyExtract | WorkKind::SurveyReport | WorkKind::ProbeReport
        );
    let target = if judge {
        Target::Judge
    } else {
        Target::Member("alice".parse().unwrap())
    };
    let context = ContextId(if judge {
        format!("judge:{case}")
    } else {
        format!("contest:{contest}:{step}:alice")
    });
    tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'rank',1,1,'{}',0)",[contest.to_string()])?;
    tx.execute("INSERT INTO history(pos,context_id,event_seq,origin_event_id,projection_key,role,content,meta) VALUES (1,?,?,?,'fixture','user','EXACT_ADMITTED_PLAN_AND_FINDINGS','{}')",params![context.0,seq.get(),trigger.to_string()])?;
    let composition = kind
        .new_mode_composition()
        .or_else(|| kind.grill_composition())
        .or_else(|| kind.census_composition())
        .or_else(|| kind.probe_composition());
    let work = Work {
        work_id: WorkId::new(),
        message_id: MessageId::new(),
        in_reply_to_message_id: None,
        kind: kind.clone(),
        target: target.clone(),
        context_id: context.clone(),
        trigger_event_id: trigger,
        history_through: HistoryPosition::new(1).unwrap(),
        attempt: 1,
        debate_id: None,
        round: kind.grill_composition().is_some().then_some(1),
        replay: None,
        case_id: judge.then_some(case),
        prompt_ref: composition.map(|c| PromptRef {
            template_id: Text::new(c).unwrap(),
            pack_version: Text::new("1.0.0").unwrap(),
            template_hash: Text::new("frozen").unwrap(),
        }),
        max_output_tokens: Some(if kind == WorkKind::TuneExecute {
            1024
        } else {
            2048
        }),
        contest_id: Some(contest),
        step_id: Some(step),
    };
    let assignment = ContestAssignment {
        target: target.clone(),
        context_id: context,
        payload_refs: vec![],
        work_id: Some(work.work_id),
    };
    squad_store::contest_steps::insert(
        tx,
        &ContestStep {
            contest_id: contest,
            step_id: step,
            ordinal: 1,
            script_version: Text::new("fixture").unwrap(),
            move_name: ContestMove::Fanout,
            inputs: vec![],
            assignments: vec![assignment],
        },
        seq,
    )?;
    let binding = ExecutorBinding {
        model: Text::new("fixture/failed").unwrap(),
        effort: ReasoningEffort::Low,
    };
    if judge {
        tx.execute("INSERT INTO cases(case_id,context_id,epoch,contest_id,judge_model,material_json,opened_event_seq,state_json) VALUES (?,?,1,?,'fixture/failed','{}',?,'{}')",params![case.to_string(),work.context_id.0,contest.to_string(),seq.get()])?;
    }
    squad_store::work::insert(tx, &work, &binding, None)?;
    squad_store::contest_steps::attach_work(tx, step, &work)?;
    Ok((id, work))
}
fn review_candidate(
    tx: &rusqlite::Transaction<'_>,
    nick: &str,
    order: i64,
    model: &str,
) -> Result<()> {
    tx.execute("INSERT INTO models VALUES (?,'member',?,?,?,1000000,'{\"prompt\":\"0\",\"completion\":\"0\"}',?)",params![nick,order,model,model,chrono::Utc::now().to_rfc3339()])?;
    tx.execute("INSERT INTO catalog VALUES (?,1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",params![model,chrono::Utc::now().to_rfc3339()])?;
    Ok(())
}
#[test]
fn recently_failed_models_are_skipped_when_a_fresh_eligible_model_exists_and_disclosed_otherwise() {
    for fresh in [None, Some(true), Some(false)] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store.call(move |db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let (id, work) = review_work(&tx, &mut group, WorkKind::RankExplain)?;
            review_candidate(&tx,"bob",0,"fixture/recent")?;
            if let Some(priced) = fresh {
                review_candidate(&tx,"carol",1,"fixture/fresh")?;
                if !priced { tx.execute("DELETE FROM catalog WHERE slug='fixture/fresh'",[])?; }
            }
            let now = chrono::Utc::now();
            tx.execute("INSERT INTO attempts(work_id,attempt,epoch,target,context_id,model,day,started_at,ended_at,outcome,unresolved) VALUES (?,1,1,'member:bob','fixture','fixture/recent',?,?,?,'failed',0)",params![WorkId::new().to_string(),now.date_naive().to_string(),now.to_rfc3339(),now.to_rfc3339()])?;
            let mut failure = super::super::error(ErrorCode::RATE_LIMITED,"fixture rate limit");
            failure.work_id = Some(work.work_id);
            assert!(try_next(&tx,&mut group,id,&work,&failure)?);
            let model:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE work_id != ?",[work.work_id.to_string()],|r|r.get(0))?;
            assert_eq!(model,if fresh==Some(true) {"fixture/fresh"} else {"fixture/recent"});
            let notice:String=tx.query_row("SELECT payload FROM events WHERE json_extract(payload,'$.code')='MODEL_FAILOVER'",[],|r|r.get(0))?;
            assert_eq!(notice.contains("last resort"),fresh!=Some(true));
            Ok(())
        }).unwrap();
    }
}
#[test]
fn corrupted_tune_saved_state_returns_a_recoverable_error_without_panicking() {
    for raw in [
        "null",
        "[]",
        "true",
        "{}",
        "{\"jobs\":[null]}",
        "{\"jobs\":[4]}",
    ] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store
            .call(move |db| {
                let tx = db.transaction()?;
                let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
                let (id, work) = review_work(&tx, &mut group, WorkKind::TuneFreeze)?;
                review_candidate(&tx, "bob", 0, "fixture/alternate")?;
                tx.execute(
                    "INSERT INTO tune_runs VALUES (?,?)",
                    params![work.contest_id.unwrap().to_string(), raw],
                )?;
                let failure = super::super::error(ErrorCode::PROVIDER_TIMEOUT, "fixture timeout");
                let error = try_next(&tx, &mut group, id, &work, &failure).unwrap_err();
                assert!(matches!(
                    error,
                    StoreError::Domain(ErrorCode::INVALID_REFERENCE, _)
                ));
                assert!(error.to_string().contains("Saved Tune state is damaged"));
                assert_eq!(
                    squad_store::work::record(&tx, work.work_id)?
                        .unwrap()
                        .status,
                    WorkStatus::Queued
                );
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn unpriceable_candidate_does_not_block_a_later_eligible_replacement() {
    for has_eligible in [true, false] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store.call(move |db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let (id, work) = review_work(&tx, &mut group, WorkKind::RankExplain)?;
            review_candidate(&tx, "bob", 0, "fixture/unpriceable")?;
            tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\"}' WHERE slug='fixture/unpriceable'", [])?;
            tx.execute("INSERT INTO catalog VALUES ('fixture/failed',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)", [chrono::Utc::now().to_rfc3339()])?;
            if has_eligible {
                review_candidate(&tx, "carol", 1, "fixture/eligible")?;
            }
            let failure = super::super::error(ErrorCode::PROVIDER_TIMEOUT, "fixture timeout");
            assert_eq!(try_next(&tx, &mut group, id, &work, &failure)?, has_eligible);
            if has_eligible {
                let model: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE work_id != ?", [work.work_id.to_string()], |r|r.get(0))?;
                assert_eq!(model, "fixture/eligible");
            }
            Ok(())
        }).unwrap();
    }
}
