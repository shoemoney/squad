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
    let position: i64 = tx.query_row("SELECT COALESCE(MAX(pos),0)+1 FROM history", [], |r| {
        r.get(0)
    })?;
    tx.execute("INSERT INTO history(pos,context_id,event_seq,origin_event_id,projection_key,role,content,meta) VALUES (?,?,?,?,'fixture','user','EXACT_ADMITTED_PLAN_AND_FINDINGS','{}')",params![position,context.0,seq.get(),trigger.to_string()])?;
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
        history_through: HistoryPosition::new(position).unwrap(),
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
fn first_paid_patch_failover_uses_actual_frozen_input_and_never_recycles_or_changes_price_class() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let question_message_id = MessageId::new();
    let question_id: EventId = question_message_id.to_string().parse().unwrap();
    let plan_id = EventId::new();
    let seed_id = EventId::new();
    // Saved material belongs to an earlier, complete durable commit, as it does
    // in a real follow-up. Keep replay's complete-group validation enabled.
    store.commit(seed_id, "patch-fixture".into(), "canonical-plan".into(), move |tx, group| {
        let mut question = super::super::envelope(question_message_id.to_string().parse().unwrap(), Actor::Me, vec![Recipient::Me], EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput { message_id: question_message_id, text: Text::new("Build an offline queue").unwrap(), quote: None, reply_to: None, tournament_entry_tokens: None },
            body: "Build an offline queue".into(), resolved_quotes: vec![], debate_id: None, case_id: None, contest_id: Some(ContestId::new()),
        }));
        question.base.id = question_message_id.to_string().parse().unwrap();
        group.push(tx, question).expect("valid canonical question envelope");
        let mut plan = super::super::envelope(plan_id, Actor::System, vec![Recipient::Me], EnvelopePayload::ContestReport(ContestReport {
            contest_id: ContestId::new(), step_id: StepId::new(), artifact_event_ids: vec![], skipped_work_ids: vec![], data: serde_json::json!({"body":"Retain the canonical queue plan.","findings":[{"title":"Bound queue admission","evidence":"Admission can exceed capacity","severity":"high"}]}),
        }));
        plan.base.id = plan_id;
        group.push(tx, plan).expect("valid canonical plan envelope");
        for (nick, order, model) in [("eve",0,"fixture/free"),("alice",1,"fixture/alice"),("bob",2,"fixture/bob"),("carol",3,"fixture/carol")] {
            review_candidate(tx,nick,order,model)?;
        }
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}' WHERE slug!='fixture/free'",[])?;
        Ok(group.accepted(seed_id))
    }).unwrap();
    store.call(move |db| {
        let roster: Vec<MemberNick> = ["alice","bob","eve","carol"].into_iter().map(|n|n.parse().unwrap()).collect();
        let bindings: std::collections::BTreeMap<String,ExecutorBinding> = roster.iter().map(|nick|(nick.to_string(),ExecutorBinding {
            model: Text::new(format!("fixture/{}",if nick.as_str()=="eve" {"free"}else{nick.as_str()})).unwrap(), effort:ReasoningEffort::Low,
        })).collect();
        let source = SavedFollowup { mode:FollowupMode::Patch, question:question_id, plan:Some(plan_id), final_entries:vec![], findings:vec![plan_id], participants:vec![roster[0].clone()], leader:Some(roster[0].clone()), summary:false,prd_staged:false,prd_free_roster:false };
        let id = EventId::new();
        squad_store::commit::commit(db, id, "patch-fixture", "failed-authors", |tx, group| {
        let resolved = super::super::followups::resolve(tx,id,source.clone(),&roster,&bindings)?;
        super::super::ordinary_message_context(tx,group,id,resolved.input,resolved.parsed.unwrap(),&roster,&bindings,true).expect("valid resolved Patch admission");
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.patchValidation',json(?)) WHERE trigger_event_id=?",params![serde_json::to_string(&resolved.patch_validation.unwrap())?,id.to_string()])?;
        let work_id: String = tx.query_row("SELECT work_id FROM work",[],|r|r.get(0))?;
        tx.execute("UPDATE work SET status='running',attempt=1,history_through=COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=work.context_id)),lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member(roster[0].clone()))?,work_id])?;
        let (work,binding) = squad_store::work::template(tx,work_id.parse().unwrap())?.unwrap();
        let original_history = squad_store::history::read(tx,&work.context_id,work.history_through)?;
        assert!(original_history.iter().any(|entry|entry.content.contains("F1") && entry.content.contains("Bound queue admission")));
        let grant = ExecutionGrant { price_ceiling: None, work:work.clone(),binding,owner:ExecutorKey::Member(roster[0].clone()),fence:0,epoch:1,lease_until:chrono::Utc::now(),deadline:None };
        squad_store::accounting::start_priced(tx,&grant,chrono::Utc::now(),"2026-12-03",Some(4096),1_000_000)?;
        let settle_zero = |grant:&ExecutionGrant| squad_store::accounting::reconcile(tx,&UsageRecord {
            provider_metadata:Default::default(),work_id:grant.work.work_id,attempt:grant.work.attempt,target:grant.work.target.clone(),context_id:grant.work.context_id.clone(),provider_request_id:None,model:grant.binding.model.clone(),started_at:chrono::Utc::now(),ended_at:Some(chrono::Utc::now()),outcome:UsageOutcome::Failed,usage:Some(Usage {input_tokens:0,output_tokens:0,cost_usd:Some(0.)}),estimated_cost_usd:Some(0.),debate_id:grant.work.debate_id,case_id:grant.work.case_id,contest_id:grant.work.contest_id,response_model:None,day:"2026-12-03".into(),
        });
        settle_zero(&grant)?;
        let mut failure = super::super::error(ErrorCode::MODE_INVALID_OUTPUT,"fixture unusable first Patch");
        failure.work_id=Some(work.work_id);
        // A real admitted ceiling can stop automatic work while an author is untried.
        // Probe that existing budget rule without changing the successful fallback case.
        tx.execute_batch("SAVEPOINT patch_budget_probe")?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.fallbackBudgetMicros',0) WHERE work_id=?",[work.work_id.to_string()])?;
        assert!(!try_next(tx,group,id,&work,&failure)?);
        let stopped:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.patchAutomaticStop') FROM work WHERE work_id=?",[work.work_id.to_string()],|row|row.get(0))?;
        assert!(stopped.contains("admitted budget") && stopped.contains("untried explicit retry"));
        let work_count:i64=tx.query_row("SELECT COUNT(*) FROM work WHERE trigger_event_id=?",[id.to_string()],|row|row.get(0))?;
        assert_eq!(work_count,1,"a refused automatic replacement admits no extra work");
        tx.execute_batch("ROLLBACK TO patch_budget_probe; RELEASE patch_budget_probe")?;
        assert!(try_next(tx,group,id,&work,&failure)?,"small frozen paid prompt must fit the retained attempt ceiling");
        let durable_failure:String=tx.query_row("SELECT error_json FROM work WHERE work_id=?",[work.work_id.to_string()],|row|row.get(0))?;
        let durable_failure:serde_json::Value=serde_json::from_str(&durable_failure)?;
        assert_eq!(durable_failure["recovery"]["details"]["patchFailedModel"],"fixture/alice","the failed binding must survive even if no UsageRecord is emitted");
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let (replacement,binding) = squad_store::work::template(tx,next.parse().unwrap())?.unwrap();
        assert_eq!(binding.model.as_str(),"fixture/bob","free candidate cannot replace a paid Patch automatically");
        assert_eq!(replacement.attempt,1);
        let meta:String=tx.query_row("SELECT scheduling_meta FROM work WHERE work_id=?",[next],|r|r.get(0))?;
        let meta:serde_json::Value=serde_json::from_str(&meta)?;
        assert_eq!(meta["frozenInputBound"],4096);
        assert_eq!(meta["patchValidation"],serde_json::json!({"findingIds":["F1"],"sourceWords":5,"sourceSections":[]}));
        let history=squad_store::history::read(tx,&replacement.context_id,replacement.history_through)?;
        assert_eq!(history.len(),original_history.len());
        for (old,new) in original_history.iter().zip(&history) { assert_eq!(old.content,new.content); }
        tx.execute("UPDATE work SET status='running',attempt=1,history_through=COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=work.context_id)),lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member(roster[1].clone()))?,replacement.work_id.to_string()])?;
        let replacement_grant = ExecutionGrant { price_ceiling: None,work:replacement.clone(),binding:binding.clone(),owner:ExecutorKey::Member(roster[1].clone()),fence:0,epoch:1,lease_until:chrono::Utc::now(),deadline:None};
        // Dispatch's unknown-size first check must use the same retained bound.
        squad_store::accounting::start_priced(tx,&replacement_grant,chrono::Utc::now(),"2026-12-03",None,1_000_000)?;
        settle_zero(&replacement_grant)?;
        failure.work_id=Some(replacement.work_id);
        assert!(try_next(tx,group,id,&replacement,&failure)?,"an untried third paid author must remain eligible");
        let third: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[replacement.work_id.to_string()],|r|r.get(0))?;
        let (third,third_binding)=squad_store::work::template(tx,third.parse().unwrap())?.unwrap();
        assert_eq!(third_binding.model.as_str(),"fixture/carol");
        tx.execute("UPDATE work SET status='running',attempt=1,history_through=COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=work.context_id)),lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member(roster[3].clone()))?,third.work_id.to_string()])?;
        let third_grant = ExecutionGrant { price_ceiling: None,work:third.clone(),binding:third_binding,owner:ExecutorKey::Member(roster[3].clone()),fence:0,epoch:1,lease_until:chrono::Utc::now(),deadline:None};
        squad_store::accounting::start_priced(tx,&third_grant,chrono::Utc::now(),"2026-12-03",None,1_000_000)?;
        settle_zero(&third_grant)?;
        failure.work_id=Some(third.work_id);
        assert!(!try_next(tx,group,id,&third,&failure)?,"all paid physical authors exhausted; a free author cannot replace a paid work automatically");
        super::super::executor::terminal(tx,group,id,&third,failure)?;
        let terminal_failure:String=tx.query_row("SELECT error_json FROM work WHERE work_id=?",[third.work_id.to_string()],|row|row.get(0))?;
        let terminal_failure:serde_json::Value=serde_json::from_str(&terminal_failure)?;
        assert!(terminal_failure["recovery"]["details"]["patchAutomaticStop"].as_str().unwrap().contains("price class"),"the terminal stop must explain actual replacement eligibility");

            Ok(group.accepted(id))
        })?;
        // The next user action observes the complete preceding failure commit.
        let tx = db.transaction()?;
        // Explicit retry can choose an untried free author, but cannot recycle a failed paid binding.
        let retry=super::super::followups::resolve(&tx,EventId::new(),source.clone(),&roster,&bindings)?;
        let retained:SavedFollowup=serde_json::from_str(retry.input.text.as_str().strip_prefix(SAVED_FOLLOWUP_PREFIX).unwrap())?;
        assert_eq!(retained.leader.unwrap().as_str(),"eve");
        let mut repaired=bindings.clone();
        repaired.get_mut("alice").unwrap().model=Text::new("fixture/repaired_alice").unwrap();
        tx.execute("UPDATE models SET resolved_slug='fixture/repaired_alice' WHERE nick='alice'",[])?;
        let next=super::super::followups::resolve(&tx,EventId::new(),source.clone(),&roster,&repaired)?;
        let retained:SavedFollowup=serde_json::from_str(next.input.text.as_str().strip_prefix(SAVED_FOLLOWUP_PREFIX).unwrap())?;
        assert_eq!(retained.plan,source.plan);assert_eq!(retained.findings,source.findings);
        let failed=super::super::followups::failed_patch_models(&tx,&source)?;
        assert!(failed.contains("fixture/alice") && failed.contains("fixture/bob") && failed.contains("fixture/carol"));
        Ok(())
    }).unwrap();
}

#[test]
fn a_dearer_patch_replacement_is_funded_from_the_stage_pool_and_never_beyond_it() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let question_message_id = MessageId::new();
    let question_id: EventId = question_message_id.to_string().parse().unwrap();
    let plan_id = EventId::new();
    let seed_id = EventId::new();
    // Saved material belongs to an earlier, complete durable commit, as it does
    // in a real follow-up. Keep replay's complete-group validation enabled.
    store.commit(seed_id, "patch-fixture".into(), "canonical-plan".into(), move |tx, group| {
        let mut question = super::super::envelope(question_message_id.to_string().parse().unwrap(), Actor::Me, vec![Recipient::Me], EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput { message_id: question_message_id, text: Text::new("Build an offline queue").unwrap(), quote: None, reply_to: None, tournament_entry_tokens: None },
            body: "Build an offline queue".into(), resolved_quotes: vec![], debate_id: None, case_id: None, contest_id: Some(ContestId::new()),
        }));
        question.base.id = question_message_id.to_string().parse().unwrap();
        group.push(tx, question).expect("valid canonical question envelope");
        let mut plan = super::super::envelope(plan_id, Actor::System, vec![Recipient::Me], EnvelopePayload::ContestReport(ContestReport {
            contest_id: ContestId::new(), step_id: StepId::new(), artifact_event_ids: vec![], skipped_work_ids: vec![], data: serde_json::json!({"body":"Retain the canonical queue plan.","findings":[{"title":"Bound queue admission","evidence":"Admission can exceed capacity","severity":"high"}]}),
        }));
        plan.base.id = plan_id;
        group.push(tx, plan).expect("valid canonical plan envelope");
        for (nick, order, model) in [("eve",0,"fixture/free"),("alice",1,"fixture/alice"),("bob",2,"fixture/bob"),("carol",3,"fixture/carol")] {
            review_candidate(tx,nick,order,model)?;
        }
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}' WHERE slug!='fixture/free'",[])?;
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.0000001\",\"completion\":\"0.0000002\"}' WHERE slug='fixture/alice'",[])?;
        Ok(group.accepted(seed_id))
    }).unwrap();
    store.call(move |db| {
        let roster: Vec<MemberNick> = ["alice","bob","eve","carol"].into_iter().map(|n|n.parse().unwrap()).collect();
        let bindings: std::collections::BTreeMap<String,ExecutorBinding> = roster.iter().map(|nick|(nick.to_string(),ExecutorBinding {
            model: Text::new(format!("fixture/{}",if nick.as_str()=="eve" {"free"}else{nick.as_str()})).unwrap(), effort:ReasoningEffort::Low,
        })).collect();
        let source = SavedFollowup { mode:FollowupMode::Patch, question:question_id, plan:Some(plan_id), final_entries:vec![], findings:vec![plan_id], participants:vec![roster[0].clone()], leader:Some(roster[0].clone()), summary:false,prd_staged:false,prd_free_roster:false };
        let id = EventId::new();
        squad_store::commit::commit(db, id, "patch-fixture", "failed-authors", |tx, group| {
        let resolved = super::super::followups::resolve(tx,id,source.clone(),&roster,&bindings)?;
        super::super::ordinary_message_context(tx,group,id,resolved.input,resolved.parsed.unwrap(),&roster,&bindings,true).expect("valid resolved Patch admission");
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.patchValidation',json(?)) WHERE trigger_event_id=?",params![serde_json::to_string(&resolved.patch_validation.unwrap())?,id.to_string()])?;
        let work_id: String = tx.query_row("SELECT work_id FROM work",[],|r|r.get(0))?;
        tx.execute("UPDATE work SET status='running',attempt=1,history_through=COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=work.context_id)),lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member(roster[0].clone()))?,work_id])?;
        // A long Patch: every author is dearer than the failed one, which alone fixes a 2x ceiling.
        tx.execute("UPDATE work SET max_output_tokens=24832,scheduling_meta=json_set(scheduling_meta,'$.work.maxOutputTokens',24832) WHERE work_id=?",[&work_id])?;
        let (work,binding) = squad_store::work::template(tx,work_id.parse().unwrap())?.unwrap();
        let original_history = squad_store::history::read(tx,&work.context_id,work.history_through)?;
        assert!(original_history.iter().any(|entry|entry.content.contains("F1") && entry.content.contains("Bound queue admission")));
        let grant = ExecutionGrant { price_ceiling: None, work:work.clone(),binding,owner:ExecutorKey::Member(roster[0].clone()),fence:0,epoch:1,lease_until:chrono::Utc::now(),deadline:None };
        squad_store::accounting::start_priced(tx,&grant,chrono::Utc::now(),"2026-12-03",Some(4096),1_000_000)?;
        let settle_zero = |grant:&ExecutionGrant| squad_store::accounting::reconcile(tx,&UsageRecord {
            provider_metadata:Default::default(),work_id:grant.work.work_id,attempt:grant.work.attempt,target:grant.work.target.clone(),context_id:grant.work.context_id.clone(),provider_request_id:None,model:grant.binding.model.clone(),started_at:chrono::Utc::now(),ended_at:Some(chrono::Utc::now()),outcome:UsageOutcome::Failed,usage:Some(Usage {input_tokens:0,output_tokens:0,cost_usd:Some(0.)}),estimated_cost_usd:Some(0.),debate_id:grant.work.debate_id,case_id:grant.work.case_id,contest_id:grant.work.contest_id,response_model:None,day:"2026-12-03".into(),
        });
        settle_zero(&grant)?;
        let mut failure = super::super::error(ErrorCode::MODE_INVALID_OUTPUT,"fixture unusable Patch");
        failure.work_id=Some(work.work_id);
        let unit_of = |model:&str| squad_store::accounting::replacement_budget(tx,&work,&grant.binding,&ExecutorBinding{model:Text::new(model).unwrap(),effort:ReasoningEffort::Low},None,Some(i64::MAX));
        assert!(unit_of("fixture/bob")?.is_some());
        // Guard: a pool that cannot fund the replacement still stops, with no new work and no spend.
        tx.execute_batch("SAVEPOINT patch_pool_guard")?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.fallbackBudgetMicros',1000) WHERE work_id=?",[work.work_id.to_string()])?;
        assert!(!try_next(tx,group,id,&work,&failure)?);
        let stopped:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.patchAutomaticStop') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        assert!(stopped.contains("admitted budget"),"{stopped}");
        let works:i64=tx.query_row("SELECT COUNT(*) FROM work WHERE trigger_event_id=?",[id.to_string()],|r|r.get(0))?;
        assert_eq!(works,1,"a refused replacement admits no extra work");
        tx.execute_batch("ROLLBACK TO patch_pool_guard; RELEASE patch_pool_guard")?;
        // The unused Patch pool funds a dearer author than the one that failed.
        assert!(try_next(tx,group,id,&work,&failure)?,"a dearer replacement inside the stage pool must be tried");
        let next:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let (replacement,binding)=squad_store::work::template(tx,next.parse().unwrap())?.unwrap();
        assert_eq!(binding.model.as_str(),"fixture/bob");
        assert_eq!(binding.effort,ReasoningEffort::Low);
        let meta:String=tx.query_row("SELECT scheduling_meta FROM work WHERE work_id=?",[next],|r|r.get(0))?;
        let meta:serde_json::Value=serde_json::from_str(&meta)?;
        let pool=meta["fallbackBudgetMicros"].as_i64().unwrap();
        tx.execute("UPDATE work SET status='running',attempt=1,history_through=COALESCE(history_through,(SELECT MAX(pos) FROM history WHERE context_id=work.context_id)),lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member("bob".parse().unwrap()))?,replacement.work_id.to_string()])?;
        let grant = ExecutionGrant { price_ceiling: None,work:replacement.clone(),binding,owner:ExecutorKey::Member("bob".parse().unwrap()),fence:0,epoch:1,lease_until:chrono::Utc::now(),deadline:None };
        squad_store::accounting::start_priced(tx,&grant,chrono::Utc::now(),"2026-12-03",None,1_000_000)?;
        let reserved:i64=tx.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations WHERE work_id=?",[replacement.work_id.to_string()],|r|r.get(0))?;
        assert!(reserved>0 && reserved<=pool,"the replacement dispatches inside the pool: reserved {reserved}, pool {pool}");
        Ok(group.accepted(id))
        })?;
        Ok(())
    }).unwrap();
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

#[test]
fn quota_mid_mode_keeps_every_isolated_step_and_resumes_only_after_reset() {
    quota_mid_mode_cases(false);
}

#[test]
fn lowercase_daily_reset_persists_barrier_and_prevents_another_free_lease() {
    quota_mid_mode_cases(true);
}

fn quota_mid_mode_cases(lowercase_headers: bool) {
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
        {
            let code = ErrorCode::RATE_LIMITED;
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
                let reset = group.accepted_at + chrono::Duration::hours(12);
                failure.provider_status = Some(429);
                let metadata = if lowercase_headers {
                    serde_json::json!({"limit_source":"openrouter_free_tier_daily","quota_received_ms":group.accepted_at.timestamp_millis(),"headers":{"x-ratelimit-reset":reset.timestamp_millis().to_string()}})
                } else {
                    serde_json::json!({"limit_source":"openrouter_free_tier_daily","quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()})
                };
                failure.provider_message = Some(serde_json::json!({"error":{"code":429,"message":"Quota reached","metadata":metadata}}).to_string());
                failure.work_id=Some(work.work_id);
                failure.contest_id=Some(contest);
                failure.case_id=work.case_id;
                if kind == WorkKind::TuneExecute && code != ErrorCode::RATE_LIMITED {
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
                assert_eq!(binding.model.as_str(),"fixture/failed");
                tx.execute("INSERT INTO catalog VALUES ('fixture/failed',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
                assert!(squad_store::free_quota::blocked(&tx, "fixture/failed", group.accepted_at)?);
                assert!(!squad_store::free_quota::blocked(&tx, "fixture/failed", reset + chrono::Duration::seconds(1))?);
                assert!(!squad_store::leases::eligible_at(&tx, group.accepted_at)?.iter().any(|w| w.work_id == next));
                assert!(squad_store::leases::eligible_at(&tx, reset + chrono::Duration::seconds(1))?.iter().any(|w| w.work_id == next));
                let notices: i64 = tx.query_row("SELECT COUNT(*) FROM events WHERE json_extract(payload,'$.code')='MODEL_FAILOVER'", [], |r| r.get(0))?;
                assert_eq!(notices, 0);
                tx.execute("INSERT INTO catalog VALUES ('fixture/paid',1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
                assert!(!squad_store::free_quota::blocked(&tx, "fixture/paid", group.accepted_at)?);
                let grant = squad_store::leases::claim(&tx, next, &squad_store::work::owner(&replacement)?, reset + chrono::Duration::seconds(1), None)?.expect("saved step resumes after reset");
                assert_eq!(grant.work.work_id, next);
                assert_eq!(grant.work.target, work.target);
                assert_eq!(grant.work.history_through, work.history_through);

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
                let notice_count: i64 = tx.query_row("SELECT COUNT(*) FROM events WHERE json_extract(payload,'$.code')='FREE_QUOTA_EXHAUSTED'", [], |r| r.get(0))?;
                assert_eq!(notice_count, 1);
                Ok(())
            }).unwrap_or_else(|e|panic!("{name}/{code:?}: {e}"));
        }
    }
}

#[test]
fn quota_paid_switch_quotes_first_reserves_before_resume_and_preserves_role() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let (id, work) = review_work(&tx, &mut group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        let plan_id = PlanId::new();
        let now = group.accepted_at;
        let reset = now + chrono::Duration::hours(12);
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":now.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET error_json=?,scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?", params![serde_json::to_string(&failure)?,plan_id.to_string(),work.work_id.to_string()])?;
        for (model, pricing) in [("fixture/model:free", serde_json::json!({"prompt":"0","completion":"0"})), ("fixture/model", serde_json::json!({"prompt":"0.000001","completion":"0.000001"}))] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![model,pricing.to_string(),now.to_rfc3339()])?;
        }
        let plan = serde_json::json!({"planId":plan_id,"estimate":{"reservedUsd":0},"settings":{"reservedAttempts":4}});
        tx.execute("UPDATE contests SET plan_json=?,plan_id=?,active=1 WHERE contest_id=?", params![plan.to_string(),plan_id.to_string(),contest.to_string()])?;
        let day = now.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let pool = format!("plan:{plan_id}");
        squad_store::accounting::reserve(&tx,&pool,None,&day,0,1_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",params![contest.to_string(),plan_id.to_string(),pool])?;
        let work = held_work_after_nonheld_preview_refusal(&tx, &mut group, &work)?;
        super::super::free_quota::paid(&tx,&mut group,id,None,1_000_000)?;
        assert!(squad_store::free_quota::paid_binding(&tx, Some(contest), "fixture/model:free")?.is_none());
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,0);
        let code: String = tx.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' ORDER BY seq DESC LIMIT 1",[],|r| r.get(0))?;
        let quote_id: EventId = code.strip_prefix("FREE_QUOTA_PAID_QUOTE:").unwrap().parse().unwrap();
        let quote: i64 = tx.query_row("SELECT json_extract(map_json,'$.amountMicros') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{quote_id}")],|r|r.get(0))?;
        assert!(quote > 0);
        assert!(super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(EventId::new()),1_000_000).is_err());
        super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote_id),1_000_000)?;
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,quote);
        let owner = squad_store::work::owner(&work)?;
        let grant = squad_store::leases::claim(&tx,work.work_id,&owner,now,None)?.unwrap();
        assert_eq!(grant.binding.model.as_str(),"fixture/model");
        assert_eq!(grant.work.target,work.target);
        assert_eq!(grant.work.history_through,work.history_through);
        squad_store::accounting::start_priced(&tx,&grant,now,&day,Some(16),1_000_000)?;
        Ok(())
    }).unwrap();
}

#[tokio::test]
async fn quota_paid_switch_frozen_forge_history_builds_paid_request() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let grant = store.call(|db| {
        let mut retained = None;
        let commit_id = EventId::new();
        squad_store::commit::commit(db,commit_id,"fixture","paid-forge-history",|tx,group| {
        let (id, work) = review_work(tx, group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        let frozen = serde_json::json!({"model":{"id":"fixture/model:free","context_length":10000,"output_limit":4096,"supported_parameters":[],"reasoning_efforts":[],"pricing":{"prompt":"0","completion":"0"}},"data":{"plan":"EXACT_ADMITTED_PLAN_AND_FINDINGS"},"prompt":{"system":"frozen system","user":"frozen user"}});
        let source = squad_store::events::by_id(tx,work.trigger_event_id)?.unwrap();
        let projection = squad_store::history::attributed(&source,work.context_id.clone(),"fixture",HistoryRole::User,None,frozen.to_string())?;
        tx.execute("UPDATE history SET content=?,meta=? WHERE context_id=?",params![frozen.to_string(),serde_json::to_string(&projection.meta)?,work.context_id.0])?;
        let plan_id = PlanId::new();
        let now = group.accepted_at;
        let reset = now + chrono::Duration::hours(12);
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET error_json=?,scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?", params![serde_json::to_string(&failure)?,plan_id.to_string(),work.work_id.to_string()])?;
        for (model, pricing) in [("fixture/model:free", serde_json::json!({"prompt":"0","completion":"0"})), ("fixture/model", serde_json::json!({"prompt":"0.000001","completion":"0.000001"}))] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![model,pricing.to_string(),now.to_rfc3339()])?;
        }
        tx.execute("UPDATE catalog SET context_length=20000,max_output=8192,supported_params_json='[\"reasoning\",\"response_format\",\"structured_outputs\"]' WHERE slug='fixture/model'",[])?;
        let plan = serde_json::json!({"contestId":contest,"kind":"forge","planId":plan_id,"expiresAt":now+chrono::Duration::minutes(5),"estimate":{"estimatedUsd":0,"reservedUsd":0,"remainingUsd":1,"modelCalls":2},"participants":["alice","bob"],"confirmationRequired":false,"settings":{"reservedAttempts":4}});
        tx.execute("UPDATE contests SET kind='forge',plan_json=?,plan_id=?,active=1 WHERE contest_id=?", params![plan.to_string(),plan_id.to_string(),contest.to_string()])?;
        assert!(try_next(tx,group,id,&work,&failure)?);
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let work = squad_store::work::template(tx,next.parse().unwrap())?.unwrap().0;
        let day = now.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let pool = format!("plan:{plan_id}");
        squad_store::accounting::reserve(tx,&pool,None,&day,0,1_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",params![contest.to_string(),plan_id.to_string(),pool])?;
        let work = held_work_after_nonheld_preview_refusal(tx, group, &work)?;
        super::super::free_quota::paid(tx,group,id,None,1_000_000)?;
        assert!(squad_store::free_quota::paid_binding(tx, Some(contest), "fixture/model:free")?.is_none());
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,0);
        let code: String = tx.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' ORDER BY seq DESC LIMIT 1",[],|r| r.get(0))?;
        let quote_id: EventId = code.strip_prefix("FREE_QUOTA_PAID_QUOTE:").unwrap().parse().unwrap();
        let quote: i64 = tx.query_row("SELECT json_extract(map_json,'$.amountMicros') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{quote_id}")],|r|r.get(0))?;
        assert!(quote > 0);
        assert!(super::super::free_quota::paid(tx,group,EventId::new(),Some(EventId::new()),1_000_000).is_err());
        super::super::free_quota::paid(tx,group,EventId::new(),Some(quote_id),1_000_000)?;
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,quote);
        let owner = squad_store::work::owner(&work)?;
        let grant = squad_store::leases::claim(tx,work.work_id,&owner,now,None)?.unwrap();
        assert_eq!(grant.binding.model.as_str(),"fixture/model");
        assert_eq!(grant.work.target,work.target);
        assert_eq!(grant.work.history_through,work.history_through);
        squad_store::accounting::start_priced(tx,&grant,now,&day,Some(16),1_000_000)?;
        retained = Some(grant);
        Ok(group.accepted(commit_id))
        })?;
        Ok(retained.unwrap())
    }).unwrap();
    let history =
        crate::runtime::contexts::history_reader(store.clone(), grant.owner.clone(), grant.epoch);
    let entries = history.for_work(grant.work.work_id).await.unwrap();
    let frozen: serde_json::Value = serde_json::from_str(&entries.last().unwrap().content).unwrap();
    let model: squad_agents::resolver::Model =
        serde_json::from_value(frozen["model"].clone()).unwrap();
    assert_eq!(frozen["data"]["plan"], "EXACT_ADMITTED_PLAN_AND_FINDINGS");
    let options = squad_protocol::config::LoadOptions {
        env_file: None,
        data_dir: None,
        working_dir: "/unused".into(),
        config_dir: None,
        default_data_dir: "/unused/data".into(),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture".into())]),
    )
    .unwrap();
    config.agents[0].nick = "alice".parse().unwrap();
    assert!(
        squad_agents::registry::Registry::new(&config)
            .unwrap()
            .work_request(Some(&config.agents[0]), &model, &grant)
            .is_ok()
    );

    assert_eq!(model.id, "fixture/model");
    assert_eq!(model.context_length, 20000);
    assert_eq!(model.output_limit, 8192);
    assert!(model.supports_reasoning());
    assert!(model.supports_structured_output());
    let work_id = grant.work.work_id;
    store.call(move |db| {
        db.execute("UPDATE history SET content=json_remove(content,'$.model') WHERE context_id=(SELECT context_id FROM work WHERE work_id=?)",[work_id.to_string()])?;
        Ok(())
    }).unwrap();
    let entries = history.for_work(work_id).await.unwrap();
    let frozen: serde_json::Value = serde_json::from_str(&entries.last().unwrap().content).unwrap();
    assert_eq!(
        frozen["contextLength"], 20000,
        "capability-only invocation follows the approved binding too"
    );
    assert_eq!(frozen["outputLimit"], 8192);
    assert_eq!(frozen["supportsStructuredOutput"], true);
    store.call(move |db| {
        db.execute("DELETE FROM contest_private_maps WHERE scope_key='quota.paid'",[])?;
        db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.fallbackData',json('{\"ruler\":\"retained participant\"}')) WHERE work_id=?",[work_id.to_string()])?;
        Ok(())
    }).unwrap();
    let entries = history.for_work(work_id).await.unwrap();
    let frozen: serde_json::Value = serde_json::from_str(&entries.last().unwrap().content).unwrap();
    assert_eq!(
        frozen["data"]["ruler"], "retained participant",
        "retained fallback material does not depend on failed model identities"
    );
    assert_eq!(
        frozen["contextLength"], 20000,
        "retained participant capabilities follow its binding even without a paid mapping"
    );
}

#[test]
fn unsafe_parameter_retry_fails_over_without_changing_the_catalog() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store
        .call(|db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let (id, work) = review_work(&tx, &mut group, WorkKind::ForgeRank)?;
            review_candidate(&tx, "bob", 0, "fixture/alternate")?;
            let mut failure = super::super::error(
                ErrorCode::PROVIDER_ERROR,
                "This model cannot take this kind of request right now. Choose another model.",
            );
            failure.provider_status = Some(404);
            failure.work_id = Some(work.work_id);
            failure.contest_id = work.contest_id;
            assert!(try_next(&tx, &mut group, id, &work, &failure)?);
            let catalog: i64 = tx.query_row(
                "SELECT COUNT(*) FROM catalog WHERE slug='fixture/alternate'",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(catalog, 1);
            let next: String = tx.query_row(
                "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
                [work.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                squad_store::work::template(&tx, next.parse().unwrap())?
                    .unwrap()
                    .1
                    .model
                    .as_str(),
                "fixture/alternate"
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_free_quota_replacement_keeps_the_final_write_flag() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        // Any admitted work carries the saved flag the same way; the copy is kind-agnostic.
        let (id, work) = review_work(&tx, &mut group, WorkKind::ForgeRank)?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.finalWrite',json('true')) WHERE work_id=?",[work.work_id.to_string()])?;
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED,"Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
        assert!(try_next(&tx,&mut group,id,&work,&failure)?);
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let flag: Option<bool> = tx.query_row("SELECT json_extract(scheduling_meta,'$.finalWrite') FROM work WHERE work_id=?",[next.clone()],|r|r.get(0))?;
        assert_eq!(flag, Some(true), "the replacement must run as the closing write");
        let (replacement,binding) = squad_store::work::template(&tx,next.parse().unwrap())?.unwrap();
        assert_eq!(replacement.max_output_tokens, work.max_output_tokens);
        assert_eq!(binding.effort, ReasoningEffort::Low);
        Ok(())
    }).unwrap();
}

#[test]
fn quota_can_resume_a_debate_turn_without_allocating_a_duplicate_live_slot() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let (id, mut work) = review_work(&tx, &mut group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        work.kind = WorkKind::DebateTurn;
        work.debate_id = Some(contest);
        work.step_id = None;
        work.round = Some(1);
        work.prompt_ref = None;
        work.context_id = ContextId("alice".into());
        let state = DebateState { debate_id: contest, state: DebateStatus::RoundRunning, debaters: ["alice".parse().unwrap(),"bob".parse().unwrap()], round:1,total_rounds:1,judge_model:"fixture/judge".into(),judge_requested:false,state_version:1,terminal_reason:None,case_id:None,case_ids:vec![] };
        tx.execute("UPDATE contests SET kind='debate',state_json=? WHERE contest_id=?",params![serde_json::to_string(&state)?,contest.to_string()])?;
        tx.execute("UPDATE history SET context_id='alice'",[])?;
        tx.execute("UPDATE work SET kind='debate.turn',debate_id=?,round=1,step_id=NULL,context_id='alice',scheduling_meta=json_set(scheduling_meta,'$.work',json(?)) WHERE work_id=?",params![contest.to_string(),serde_json::to_string(&work)?,work.work_id.to_string()])?;
        let binding = squad_store::work::template(&tx,work.work_id)?.unwrap().1;
        let mut duplicate = work.clone(); duplicate.work_id = WorkId::new(); duplicate.message_id = MessageId::new();
        assert!(squad_store::work::insert(&tx,&duplicate,&binding,None).is_err());
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED,"Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
        assert!(try_next(&tx,&mut group,id,&work,&failure)?);
        let live: i64 = tx.query_row("SELECT COUNT(*) FROM work WHERE kind='debate.turn' AND json_type(scheduling_meta,'$.replacedBy') IS NULL",[],|r|r.get(0))?;
        assert_eq!(live,1);
        Ok(())
    }).unwrap();
}

#[test]
fn quota_paid_switch_after_local_midnight_transfers_the_reservation_day() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let (id, work) = review_work(&tx, &mut group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        let plan_id = PlanId::new();
        let now = group.accepted_at;
        let reset = now + chrono::Duration::hours(12);
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":now.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET error_json=?,scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?", params![serde_json::to_string(&failure)?,plan_id.to_string(),work.work_id.to_string()])?;
        for (model, pricing) in [("fixture/model:free", serde_json::json!({"prompt":"0","completion":"0"})), ("fixture/model", serde_json::json!({"prompt":"0.000001","completion":"0.000001"}))] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![model,pricing.to_string(),now.to_rfc3339()])?;
        }
        let plan = serde_json::json!({"planId":plan_id,"estimate":{"reservedUsd":0},"settings":{"reservedAttempts":4}});
        tx.execute("UPDATE contests SET plan_json=?,plan_id=?,active=1 WHERE contest_id=?", params![plan.to_string(),plan_id.to_string(),contest.to_string()])?;
        let day = now.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let pool = format!("plan:{plan_id}");
        let old_day = (now - chrono::Duration::days(1)).with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let old_hold = 80_000;
        squad_store::accounting::reserve(&tx,&pool,None,&old_day,old_hold,1_000_000)?;
        assert_eq!(squad_store::accounting::daily(&tx,&old_day)?.reserved_micros,old_hold);
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",params![contest.to_string(),plan_id.to_string(),pool])?;
        let work = held_work_after_nonheld_preview_refusal(&tx, &mut group, &work)?;
        super::super::free_quota::paid(&tx,&mut group,id,None,1_000_000)?;
        assert!(squad_store::free_quota::paid_binding(&tx, Some(contest), "fixture/model:free")?.is_none());
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,0);
        let code: String = tx.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' ORDER BY seq DESC LIMIT 1",[],|r| r.get(0))?;
        let quote_id: EventId = code.strip_prefix("FREE_QUOTA_PAID_QUOTE:").unwrap().parse().unwrap();
        let quote: i64 = tx.query_row("SELECT json_extract(map_json,'$.amountMicros') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{quote_id}")],|r|r.get(0))?;
        assert!(quote > 0);
        assert!(super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(EventId::new()),1_000_000).is_err());
        super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote_id),1_000_000)?;
        assert_eq!(old_hold, quote);
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,old_hold);
        assert!(super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote_id),1_000_000).is_err());
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,old_hold);
        assert_eq!(squad_store::accounting::daily(&tx,&old_day)?.reserved_micros,0);
        assert_eq!(tx.query_row("SELECT day FROM reservations WHERE reservation_id=?",[&pool],|r|r.get::<_,String>(0))?,day);
        let owner = squad_store::work::owner(&work)?;
        let grant = squad_store::leases::claim(&tx,work.work_id,&owner,now,None)?.unwrap();
        assert_eq!(grant.binding.model.as_str(),"fixture/model");
        assert_eq!(grant.work.target,work.target);
        assert_eq!(grant.work.history_through,work.history_through);
        squad_store::accounting::start_priced(&tx,&grant,now,&day,Some(16),1_000_000)?;
        Ok(())
    }).unwrap();
}

#[test]
fn durable_allowance_hold_approved_after_midnight_moves_the_exact_reservation() {
    use chrono::{Local, TimeZone, Utc};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("held-after-midnight.sqlite");
    let day = Local::now().date_naive();
    let midnight = Local
        .from_local_datetime(&day.and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .with_timezone(&Utc);
    let held_at = midnight - chrono::Duration::seconds(1);
    let approved_at = midnight + chrono::Duration::seconds(1);
    let store = squad_store::Store::open(&path).unwrap();
    let id = EventId::new();
    store.commit(id, "midnight-fixture".into(), id.to_string(), move |tx, group| {
        group.accepted_at = held_at;
        let (_, work) = review_work(tx, group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        let plan_id = PlanId::new();
        let now = group.accepted_at;
        let reset = now + chrono::Duration::hours(12);
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":now.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET error_json=?,scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?", params![serde_json::to_string(&failure)?,plan_id.to_string(),work.work_id.to_string()])?;
        for (model, pricing) in [("fixture/model:free", serde_json::json!({"prompt":"0","completion":"0"})), ("fixture/model", serde_json::json!({"prompt":"0.000001","completion":"0.000001"}))] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![model,pricing.to_string(),now.to_rfc3339()])?;
        }
        let plan = serde_json::json!({"planId":plan_id,"estimate":{"reservedUsd":0},"settings":{"reservedAttempts":4}});
        tx.execute("UPDATE contests SET plan_json=?,plan_id=?,active=1 WHERE contest_id=?", params![plan.to_string(),plan_id.to_string(),contest.to_string()])?;

        let pool = format!("plan:{plan_id}");
        let old_day = now.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let old_hold = 80_000;
        squad_store::accounting::reserve(tx,&pool,None,&old_day,old_hold,1_000_000)?;
        assert_eq!(squad_store::accounting::daily(tx,&old_day)?.reserved_micros,old_hold);
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",params![contest.to_string(),plan_id.to_string(),pool])?;
        let _work = held_work_after_nonheld_preview_refusal(tx, group, &work)?;
        Ok(group.accepted(id))
    }).unwrap();
    drop(store);
    let store = squad_store::Store::open(&path).unwrap();
    let id = EventId::new();
    store.commit(id, "midnight-approval".into(), id.to_string(), move |tx, group| {
        group.accepted_at = approved_at;
        let (work, contest): (String, String) = tx.query_row(
            "SELECT work_id,contest_id FROM work WHERE json_extract(scheduling_meta,'$.quotaAutomaticHold')=true AND status='queued'",
            [], |row| Ok((row.get(0)?,row.get(1)?)),
        )?;
        let contest: ContestId = contest.parse().unwrap();
        let work_id: WorkId = work.parse().unwrap();
        let old_day = held_at.with_timezone(&Local).format("%Y-%m-%d").to_string();
        let day = approved_at.with_timezone(&Local).format("%Y-%m-%d").to_string();
        assert_ne!(old_day, day);
        assert_eq!(squad_store::accounting::daily(tx,&old_day)?.reserved_micros,80_000);
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,0);
        super::super::free_quota::paid(tx,group,id,None,1_000_000)?;
        let (quote,amount): (String,i64) = tx.query_row(
            "SELECT json_extract(map_json,'$.quoteId'),json_extract(map_json,'$.amountMicros')
             FROM contest_private_maps WHERE scope_key LIKE 'quota.paid.quote:%'",
            [], |row| Ok((row.get(0)?,row.get(1)?)),
        )?;
        assert_eq!(amount, 80_000);
        super::super::free_quota::paid(tx,group,EventId::new(),Some(quote.parse().unwrap()),1_000_000)?;
        assert_eq!(squad_store::accounting::daily(tx,&old_day)?.reserved_micros,0);
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,amount);
        assert!(super::super::free_quota::paid(tx,group,EventId::new(),Some(quote.parse().unwrap()),1_000_000).is_err());
        let paid = squad_store::free_quota::approved_paid_binding(tx,contest,"fixture/model:free")?.expect("used receipt");
        let (work, _) = squad_store::work::template(tx, work_id)?.unwrap();
        let owner = squad_store::work::owner(&work)?;
        let grant = squad_store::leases::claim(tx,work_id,&owner,approved_at,None)?.unwrap();
        assert_eq!(grant.binding.model.as_str(),"fixture/model");
        assert_eq!(paid.receipt_id.to_string(),quote);
        Ok(group.accepted(id))
    }).unwrap();
}

#[test]
fn approved_paid_variants_remain_eligible_for_parameter_failover() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let (id, work) = review_work(&tx,&mut group,WorkKind::ForgeRank)?;
        let mut barrier = work.clone();
        barrier.work_id = WorkId::new();
        barrier.message_id = MessageId::new();
        barrier.kind = WorkKind::Reply;
        barrier.in_reply_to_message_id = Some(MessageId::new());
        barrier.max_output_tokens = None;
        barrier.context_id = ContextId("alice".into());
        barrier.contest_id = None;
        barrier.step_id = None;
        barrier.prompt_ref = None;
        squad_store::work::insert(&tx,&barrier,&ExecutorBinding {model:Text::diagnostic("fixture/free-source"),effort:ReasoningEffort::Low},None)?;
        let mut quota = super::super::error(ErrorCode::RATE_LIMITED,"Daily free quota exhausted");
        quota.provider_status = Some(429);
        quota.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
        quota.work_id = Some(barrier.work_id);
        tx.execute("UPDATE work SET error_json=?,status='failed',runnable=0 WHERE work_id=?",params![serde_json::to_string(&quota)?,barrier.work_id.to_string()])?;
        review_candidate(&tx,"bob",0,"fixture/free-b")?;
        for model in ["fixture/paid-a","fixture/paid-b"] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}','[]',?)",params![model,group.accepted_at.to_rfc3339()])?;
        }
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/paid-a','$.attemptReservationMicros',1000000) WHERE work_id=?",[work.work_id.to_string()])?;
        tx.execute("INSERT INTO contest_private_maps VALUES (?,'quota.paid','{\"fixture/free-b\":\"fixture/paid-b\"}')",[work.contest_id.unwrap().to_string()])?;
        let mut rejected = super::super::error(ErrorCode::PROVIDER_ERROR,"Required parameters cannot be removed for this role");
        rejected.provider_status = Some(404);
        rejected.work_id = Some(work.work_id);
        rejected.contest_id = work.contest_id;
        rejected.case_id = work.case_id;
        assert!(try_next(&tx,&mut group,id,&work,&rejected)?);
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let (replacement,binding) = squad_store::work::template(&tx,next.parse().unwrap())?.unwrap();
        assert_eq!(binding.model.as_str(),"fixture/paid-b");
        assert_eq!(replacement.target,work.target);
        assert_eq!(replacement.history_through,work.history_through);
        Ok(())
    }).unwrap();
}

// Each original first preview is genuinely nonheld and must refuse. Exercise
// that refusal first, then enter a separate positive phase through the real
// quota replacement path. Re-quoting never calls this fixture helper.
fn held_work_after_nonheld_preview_refusal(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
    work: &Work,
) -> Result<Work> {
    let contest = work.contest_id.unwrap();
    assert_eq!(tx.query_row("SELECT COUNT(*) FROM contest_private_maps WHERE contest_id=? AND scope_key='quota.paid'", [contest.to_string()], |r|r.get::<_,i64>(0))?, 0, "this is the first paid preview, not an already approved stage");
    assert!(tx.query_row("SELECT status='queued' AND runnable=1 AND COALESCE(json_extract(scheduling_meta,'$.quotaAutomaticHold'),0)=0 FROM work WHERE work_id=?", [work.work_id.to_string()], |r|r.get::<_,bool>(0))?, "the original preview is for genuinely nonheld work");
    let nonheld = paid_preview_protected_rows(tx)?;
    let refusal = super::super::free_quota::paid(tx, group, EventId::new(), None, 1_000_000);
    assert!(
        matches!(refusal, Err(StoreError::Domain(ErrorCode::INVALID_COMMAND, reason))
            if reason.contains("Wait for the reset") && reason.contains("or quit")),
        "the original nonheld preview must refuse with wait and quit choices: {refusal:?}"
    );
    assert_eq!(
        paid_preview_protected_rows(tx)?,
        nonheld,
        "nonheld refusal changes no quote, reservation, binding, money, work or event"
    );

    // Older quote fixtures initialized this row with placeholder metadata.
    // Give the replacement path a typed origin without changing frozen content.
    let incomplete: bool = tx.query_row(
        "SELECT meta='{}' FROM history WHERE context_id=?",
        [&work.context_id.0],
        |r| r.get(0),
    )?;
    if incomplete {
        let source = squad_store::events::by_id(tx, work.trigger_event_id)?.unwrap();
        let projection = squad_store::history::attributed(
            &source,
            work.context_id.clone(),
            "fixture",
            HistoryRole::User,
            None,
            "EXACT_ADMITTED_PLAN_AND_FINDINGS".into(),
        )?;
        tx.execute(
            "UPDATE history SET meta=? WHERE context_id=? AND meta='{}'",
            params![serde_json::to_string(&projection.meta)?, work.context_id.0],
        )?;
    }
    // Reuse the original typed quota refusal, receipt and reset. The real
    // replacement path copies the episode and calls park_if_expired itself.
    let raw_error: String = tx.query_row("SELECT error_json FROM work WHERE contest_id=? AND json_extract(error_json,'$.providerStatus')=429 ORDER BY rowid DESC LIMIT 1", [contest.to_string()], |r|r.get(0))?;
    let failure: ErrorPayload = serde_json::from_str(&raw_error)?;
    let (_, original_binding) = squad_store::work::template(tx, work.work_id)?.unwrap();
    let mut current = work.clone();
    for _ in 0..super::super::quota_limits::MAX_AUTOMATIC_REPLACEMENTS {
        let mut current_failure = failure.clone();
        current_failure.work_id = Some(current.work_id);
        current_failure.contest_id = current.contest_id;
        current_failure.case_id = current.case_id;
        current_failure.debate_id = current.debate_id;
        if let Some(action) = &mut current_failure.retry_action {
            action.work_id = current.work_id;
        }
        assert!(
            try_next(tx, group, EventId::new(), &current, &current_failure)?,
            "the real quota replacement path must retain this supported seat"
        );
        let stored: String = tx.query_row(
            "SELECT error_json FROM work WHERE work_id=?",
            [current.work_id.to_string()],
            |r| r.get(0),
        )?;
        let stored: ErrorPayload = serde_json::from_str(&stored)?;
        assert_eq!(stored.work_id, Some(current.work_id));
        assert_eq!(stored.contest_id, current.contest_id);
        assert_eq!(stored.case_id, current.case_id);
        assert_eq!(stored.debate_id, current.debate_id);
        let next: String = tx.query_row(
            "SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",
            [current.work_id.to_string()],
            |r| r.get(0),
        )?;
        let (replacement, binding) =
            squad_store::work::template(tx, next.parse().unwrap())?.unwrap();
        assert_eq!(binding, original_binding);
        assert_eq!(replacement.kind, work.kind);
        assert_eq!(replacement.target, work.target);
        assert_eq!(replacement.context_id, work.context_id);
        assert_eq!(replacement.history_through, work.history_through);
        assert_eq!(replacement.contest_id, work.contest_id);
        assert_eq!(replacement.step_id, work.step_id);
        current = replacement;
        let held: bool = tx.query_row("SELECT status='queued' AND runnable=0 AND json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 FROM work WHERE work_id=?", [current.work_id.to_string()], |r|r.get::<_,Option<bool>>(0))?.unwrap_or(false);
        if held {
            break;
        }
    }
    assert!(tx.query_row("SELECT status='queued' AND runnable=0 AND json_extract(scheduling_meta,'$.quotaAutomaticHold')=1 AND json_extract(scheduling_meta,'$.quotaAutomaticReplacements')=? FROM work WHERE work_id=?", params![i64::try_from(super::super::quota_limits::MAX_AUTOMATIC_REPLACEMENTS).unwrap(),current.work_id.to_string()], |r|r.get::<_,bool>(0))?);
    let marker: i64 = tx.query_row("SELECT seq FROM events WHERE kind='system.notice' AND sender='system' AND json_extract(payload,'$.code')='FREE_QUOTA_AUTOMATIC_LIMIT' AND json_extract(payload,'$.workId')=? ORDER BY seq DESC LIMIT 1", [current.work_id.to_string()], |r|r.get(0))?;
    assert!(tx.query_row("SELECT EXISTS(SELECT 1 FROM events WHERE kind='error' AND json_extract(payload,'$.recovery.details.freeQuotaHold.workId')=? AND json_extract(payload,'$.recovery.details.freeQuotaHold.state')='held')", [current.work_id.to_string()], |r|r.get::<_,bool>(0))?);

    // The same first preview still refuses if its real current marker is
    // absent. A savepoint restores exactly the production-created hold.
    let original = paid_preview_protected_rows(tx)?;
    tx.execute_batch("SAVEPOINT paid_fixture_without_marker")?;
    assert_eq!(tx.execute("UPDATE events SET payload=json_set(payload,'$.code','FIXTURE_NO_HELD_MARKER') WHERE seq=?", [marker])?, 1);
    let without_marker = paid_preview_protected_rows(tx)?;
    assert!(
        super::super::free_quota::paid(tx, group, EventId::new(), None, 1_000_000).is_err(),
        "removing the actual held marker must refuse the unchanged paid preview"
    );
    assert_eq!(
        paid_preview_protected_rows(tx)?,
        without_marker,
        "missing-marker refusal changes no durable state"
    );
    tx.execute_batch(
        "ROLLBACK TO paid_fixture_without_marker; RELEASE paid_fixture_without_marker",
    )?;
    assert_eq!(
        paid_preview_protected_rows(tx)?,
        original,
        "restore the exact original held state"
    );
    Ok(current)
}

fn paid_preview_protected_rows(tx: &rusqlite::Transaction<'_>) -> Result<Vec<String>> {
    let mut saved = Vec::new();
    for table in [
        "work",
        "reservations",
        "contest_private_maps",
        "attempts",
        "spend_daily",
        "events",
        "contests",
    ] {
        let mut query = tx.prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))?;
        let width = query.column_count();
        let rows = query
            .query_map([], |row| {
                let values = (0..width)
                    .map(|i| row.get::<_, rusqlite::types::Value>(i))
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(format!("{values:?}"))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        saved.extend(rows.into_iter().map(|row| format!("{table}:{row}")));
    }
    Ok(saved)
}

fn paid_review_fixture(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
) -> Result<Work> {
    let (_, work) = review_work(tx, group, WorkKind::ForgeRank)?;
    let contest = work.contest_id.unwrap();
    let plan = PlanId::new();
    let mut error = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
    error.provider_status = Some(429);
    error.work_id = Some(work.work_id);
    error.contest_id = Some(contest);
    error.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_received_ms":group.accepted_at.timestamp_millis(),"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
    tx.execute("UPDATE work SET error_json=?,scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?",params![serde_json::to_string(&error)?,plan.to_string(),work.work_id.to_string()])?;
    for (model, pricing) in [
        (
            "fixture/model:free",
            serde_json::json!({"prompt":"0","completion":"0"}),
        ),
        (
            "fixture/model",
            serde_json::json!({"prompt":"0.000001","completion":"0.000001"}),
        ),
    ] {
        tx.execute(
            "INSERT OR IGNORE INTO catalog VALUES (?,10000,4096,?,'[]',?)",
            params![model, pricing.to_string(), group.accepted_at.to_rfc3339()],
        )?;
    }
    tx.execute("UPDATE contests SET active=1,plan_json=?,plan_id=? WHERE contest_id=?",params![serde_json::json!({"planId":plan,"estimate":{"reservedUsd":0},"settings":{"reservedAttempts":4}}).to_string(),plan.to_string(),contest.to_string()])?;
    let day = group
        .accepted_at
        .with_timezone(&chrono::Local)
        .format("%Y-%m-%d")
        .to_string();
    let pool = format!("plan:{plan}");
    squad_store::accounting::reserve(tx, &pool, None, &day, 0, 1_000_000)?;
    tx.execute(
        "UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",
        params![contest.to_string(), plan.to_string(), pool],
    )?;
    Ok(work)
}
fn paid_review(
    tx: &rusqlite::Transaction<'_>,
    group: &mut squad_store::commit::CommitGroup,
) -> Result<(EventId, i64, String)> {
    super::super::free_quota::paid(tx, group, EventId::new(), None, 1_000_000)?;
    let code: String = tx.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
    let id: EventId = code
        .strip_prefix("FREE_QUOTA_PAID_QUOTE:")
        .unwrap()
        .parse()
        .unwrap();
    let (amount,mapping) = tx.query_row("SELECT json_extract(map_json,'$.amountMicros'),json_extract(map_json,'$.mapping') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{id}")],|r|Ok((r.get(0)?,r.get(1)?)))?;
    Ok((id, amount, mapping))
}
#[test]
fn paid_quote_for_stopped_a_cannot_switch_unreviewed_b_with_identical_price_and_members() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store
        .call(|db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let a = paid_review_fixture(&tx, &mut group)?;
            let a = held_work_after_nonheld_preview_refusal(&tx, &mut group, &a)?;
            let (quote_a, amount_a, mapping_a) = paid_review(&tx, &mut group)?;
            tx.execute(
                "UPDATE contests SET active=0,state_version=state_version+1 WHERE contest_id=?",
                [a.contest_id.unwrap().to_string()],
            )?;
            tx.execute(
                "UPDATE work SET status='cancelled',runnable=0 WHERE contest_id=? AND status='queued'",
                [a.contest_id.unwrap().to_string()],
            )?;
            let b = paid_review_fixture(&tx, &mut group)?;
            let b = held_work_after_nonheld_preview_refusal(&tx, &mut group, &b)?;
            let before: String = tx.query_row(
                "SELECT scheduling_meta FROM work WHERE work_id=?",
                [b.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert!(
                super::super::free_quota::paid(
                    &tx,
                    &mut group,
                    EventId::new(),
                    Some(quote_a),
                    1_000_000
                )
                .is_err()
            );
            assert_eq!(
                tx.query_row(
                    "SELECT scheduling_meta FROM work WHERE work_id=?",
                    [b.work_id.to_string()],
                    |r| r.get::<_, String>(0)
                )?,
                before
            );
            assert!(
                squad_store::free_quota::paid_binding(&tx, b.contest_id, "fixture/model:free")?
                    .is_none()
            );
            assert_eq!(
                tx.query_row(
                    "SELECT COALESCE(SUM(amount_micros),0) FROM reservations",
                    [],
                    |r| r.get::<_, i64>(0)
                )?,
                0
            );
            assert_eq!(
                tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                0
            );
            let day = group
                .accepted_at
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d")
                .to_string();
            assert_eq!(squad_store::accounting::daily(&tx, &day)?.spent_micros, 0);
            let (quote_b, amount_b, mapping_b) = paid_review(&tx, &mut group)?;
            assert_ne!(quote_a, quote_b);
            assert_eq!(amount_a, amount_b);
            assert_eq!(mapping_a, mapping_b);
            super::super::free_quota::paid(
                &tx,
                &mut group,
                EventId::new(),
                Some(quote_b),
                1_000_000,
            )?;
            assert!(
                squad_store::free_quota::paid_binding(&tx, a.contest_id, "fixture/model:free")?
                    .is_none()
            );
            assert_eq!(
                squad_store::free_quota::paid_binding(&tx, b.contest_id, "fixture/model:free")?
                    .as_deref(),
                Some("fixture/model")
            );
            Ok(())
        })
        .unwrap();
}
#[test]
fn paid_quote_is_consumed_once_without_a_second_reservation_or_dispatch() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let work = paid_review_fixture(&tx,&mut group)?;
        held_work_after_nonheld_preview_refusal(&tx, &mut group, &work)?;
        let (quote,amount,_) = paid_review(&tx,&mut group)?;
        super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote),1_000_000)?;
        let day = group.accepted_at.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,amount);
        assert!(super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote),1_000_000).is_err());
        assert_eq!(squad_store::accounting::daily(&tx,&day)?.reserved_micros,amount);
        assert_eq!(tx.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations",[],|r|r.get::<_,i64>(0))?,amount);
        assert_eq!(tx.query_row("SELECT json_extract(map_json,'$.used') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{quote}")],|r|r.get::<_,i64>(0))?,1);
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0);
        Ok(())
    }).unwrap();
}
#[test]
fn paid_quote_refuses_changed_plan_material_mapping_or_price_before_spending() {
    for change in ["plan", "material", "mapping", "price"] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store.call(move |db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let work = paid_review_fixture(&tx,&mut group)?;
            let work = held_work_after_nonheld_preview_refusal(&tx, &mut group, &work)?;
            let (quote,amount,_) = paid_review(&tx,&mut group)?;
            match change {
                "plan" => {tx.execute("UPDATE contests SET plan_json=json_set(plan_json,'$.reviewedBrief','A revised plan') WHERE contest_id=?",[work.contest_id.unwrap().to_string()])?;},
                "material" => {tx.execute("UPDATE history SET content='Revised authorized material' WHERE context_id=?",[&work.context_id.0])?;},
                "mapping" => {
                    review_candidate(&tx,"bob",0,"fixture/other:free")?;
                    tx.execute("INSERT INTO catalog VALUES ('fixture/other',10000,4096,'{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
                },
                _ => {tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000002\",\"completion\":\"0.000002\"}' WHERE slug='fixture/model'",[])?;},
            }
            assert!(super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(quote),1_000_000).is_err(),"{change}");
            assert!(squad_store::free_quota::paid_binding(&tx,work.contest_id,"fixture/model:free")?.is_none());
            assert_eq!(tx.query_row("SELECT COALESCE(SUM(amount_micros),0) FROM reservations",[],|r|r.get::<_,i64>(0))?,0);
            let (fresh,fresh_amount,_) = paid_review(&tx,&mut group)?;
            assert_ne!(quote,fresh);
            if change != "price" { assert_eq!(amount,fresh_amount); }
            super::super::free_quota::paid(&tx,&mut group,EventId::new(),Some(fresh),1_000_000)?;
            Ok(())
        }).unwrap();
    }
}

#[test]
fn quota_replaced_reply_cannot_allocate_a_second_manual_retry() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let id = EventId::new();
    store.commit(id,"fixture".into(),"quota-retry".into(),move |tx,group| {
        let (_, mut work) = review_work(tx,group,WorkKind::ForgeRank)?;
        work.work_id = WorkId::new();
        work.message_id = MessageId::new();
        work.kind = WorkKind::Reply;
        work.contest_id = None;
        work.step_id = None;
        work.prompt_ref = None;
        work.max_output_tokens = None;
        work.context_id = ContextId("alice".into());
        work.in_reply_to_message_id = Some(MessageId::new());
        let binding = ExecutorBinding {model:Text::new("fixture/model:free").unwrap(),effort:ReasoningEffort::Low};
        squad_store::work::insert(tx,&work,&binding,None)?;
        let original = work.work_id;
        work.work_id = WorkId::new();
        work.message_id = MessageId::new();
        squad_store::work::insert(tx,&work,&binding,None)?;
        tx.execute("UPDATE work SET status='failed',runnable=0 WHERE work_id=?",[original.to_string()])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",params![work.work_id.to_string(),original.to_string()])?;
        assert!(super::super::retry::apply(tx,group,EventId::new(),original).is_err(),"a retained replacement already owns this logical reply");
        Ok(group.accepted(id))
    }).unwrap();
}

#[test]
fn quota_pause_does_not_mark_a_patch_author_exhausted() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let id = EventId::new();
    store.commit(id,"fixture".into(),"quota-patch-author".into(),move |tx,group| {
        let source = SavedFollowup {mode:FollowupMode::Patch,question:EventId::new(),plan:Some(EventId::new()),final_entries:vec![],findings:vec![EventId::new()],participants:vec!["alice".parse().unwrap()],leader:Some("alice".parse().unwrap()),summary:false,prd_staged:false,prd_free_roster:false};
        let text = format!("{SAVED_FOLLOWUP_PREFIX}{}",serde_json::to_string(&source)?);
        let message_id = MessageId::new();
        let mut event = super::super::envelope(id,Actor::Me,vec![Recipient::Me],EnvelopePayload::UserMessage(UserMessage {input:UserMessageInput {message_id,text:Text::new(text.clone()).unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},body:text,resolved_quotes:vec![],debate_id:None,case_id:None,contest_id:None}));
        event.base.id = message_id.to_string().parse().unwrap();
        let trigger = event.base.id;
        group.push(tx,event)?;
        let (_, mut work) = review_work(tx,group,WorkKind::ForgeRank)?;
        work.work_id = WorkId::new();
        work.message_id = MessageId::new();
        work.trigger_event_id = trigger;
        work.kind = WorkKind::Reply;
        work.context_id = ContextId("alice".into());
        work.contest_id = None;
        work.step_id = None;
        work.prompt_ref = None;
        work.max_output_tokens = None;
        work.in_reply_to_message_id = Some(message_id);
        let binding = ExecutorBinding {model:Text::new("fixture/model:free").unwrap(),effort:ReasoningEffort::Low};
        squad_store::work::insert(tx,&work,&binding,None)?;
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED,"Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_reset_ms":(group.accepted_at+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET status='failed',error_json=?,scheduling_meta=json_set(scheduling_meta,'$.patchValidation',json('{\"findingIds\":[\"F1\"]}')) WHERE work_id=?",params![serde_json::to_string(&failure)?,work.work_id.to_string()])?;
        assert!(super::super::followups::failed_patch_models(tx,&source)?.is_empty(),"account quota does not exhaust a physical Patch author");
        Ok(group.accepted(id))
    }).unwrap();
}

async fn quota_chained_substitution(paid: bool) {
    let store = squad_store::Store::open(":memory:").unwrap();
    let grant = store.call(move |db| {
        let mut retained = None;
        let commit_id = EventId::new();
        squad_store::commit::commit(db,commit_id,"fixture","paid-forge-history",|tx,group| {
        let (id, work) = review_work(tx, group, WorkKind::ForgeRank)?;
        let contest = work.contest_id.unwrap();
        let frozen = serde_json::json!({"model":{"id":"fixture/model:free","context_length":10000,"output_limit":4096,"supported_parameters":[],"reasoning_efforts":[],"pricing":{"prompt":"0","completion":"0"}},"data":{"plan":"EXACT_ADMITTED_PLAN_AND_FINDINGS"},"prompt":{"system":"frozen system","user":"frozen user"}});
        let source = squad_store::events::by_id(tx,work.trigger_event_id)?.unwrap();
        let projection = squad_store::history::attributed(&source,work.context_id.clone(),"fixture",HistoryRole::User,None,frozen.to_string())?;
        tx.execute("UPDATE history SET content=?,meta=? WHERE context_id=?",params![frozen.to_string(),serde_json::to_string(&projection.meta)?,work.context_id.0])?;
        let plan_id = PlanId::new();
        let now = group.accepted_at;
        let reset = now + chrono::Duration::hours(12);
        let mut failure = super::super::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.binding.model','fixture/model:free','$.planId',?) WHERE work_id=?", params![plan_id.to_string(),work.work_id.to_string()])?;
        for (model, pricing) in [("fixture/model:free", serde_json::json!({"prompt":"0","completion":"0"})), ("fixture/model", serde_json::json!({"prompt":"0.000001","completion":"0.000001"}))] {
            tx.execute("INSERT INTO catalog VALUES (?,10000,4096,?,'[]',?)", params![model,pricing.to_string(),now.to_rfc3339()])?;
        }
        tx.execute("UPDATE catalog SET context_length=20000,max_output=8192,supported_params_json='[\"reasoning\",\"response_format\",\"structured_outputs\"]' WHERE slug='fixture/model'",[])?;
        let plan = serde_json::json!({"contestId":contest,"kind":"forge","planId":plan_id,"expiresAt":now+chrono::Duration::minutes(5),"estimate":{"estimatedUsd":0,"reservedUsd":0,"remainingUsd":1,"modelCalls":2},"participants":["alice","bob"],"confirmationRequired":false,"settings":{"reservedAttempts":4}});
        tx.execute("UPDATE contests SET kind='forge',plan_json=?,plan_id=?,active=1 WHERE contest_id=?", params![plan.to_string(),plan_id.to_string(),contest.to_string()])?;
        review_candidate(tx,"bob",0,"fixture/alternate:free")?;
        tx.execute("INSERT INTO catalog VALUES ('fixture/alternate',30000,8192,'{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}','[]',?)",[now.to_rfc3339()])?;
        let owner = squad_store::work::owner(&work)?;
        let original = squad_store::leases::claim(tx,work.work_id,&owner,now,None)?.unwrap();
        let mut ordinary = super::super::error(ErrorCode::PROVIDER_ERROR,"Original model unavailable");
        ordinary.provider_status = Some(503);
        assert!(try_next(tx,group,id,&original.work,&ordinary)?);
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let next = next.parse().unwrap();
        let fallback = squad_store::leases::claim(tx,next,&owner,now,None)?.unwrap();
        assert_eq!(fallback.binding.model.as_str(),"fixture/alternate:free");
        let work = fallback.work;
        assert!(try_next(tx,group,id,&work,&failure)?);
        let next: String = tx.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get(0))?;
        let mut work = squad_store::work::template(tx,next.parse().unwrap())?.unwrap().0;
        let day = now.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let pool = format!("plan:{plan_id}");
        squad_store::accounting::reserve(tx,&pool,None,&day,0,1_000_000)?;
        tx.execute("UPDATE reservations SET contest_id=?,plan_id=? WHERE reservation_id=?",params![contest.to_string(),plan_id.to_string(),pool])?;
        if paid {
        work = held_work_after_nonheld_preview_refusal(tx, group, &work)?;
        super::super::free_quota::paid(tx,group,id,None,1_000_000)?;
        assert!(squad_store::free_quota::paid_binding(tx, Some(contest), "fixture/model:free")?.is_none());
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,0);
        let code: String = tx.query_row("SELECT json_extract(payload,'$.code') FROM events WHERE kind='system.notice' ORDER BY seq DESC LIMIT 1",[],|r| r.get(0))?;
        let quote_id: EventId = code.strip_prefix("FREE_QUOTA_PAID_QUOTE:").unwrap().parse().unwrap();
        let quote: i64 = tx.query_row("SELECT json_extract(map_json,'$.amountMicros') FROM contest_private_maps WHERE scope_key=?",[format!("quota.paid.quote:{quote_id}")],|r|r.get(0))?;
        assert!(quote > 0);
        assert!(super::super::free_quota::paid(tx,group,EventId::new(),Some(EventId::new()),1_000_000).is_err());
        super::super::free_quota::paid(tx,group,EventId::new(),Some(quote_id),1_000_000)?;
        assert_eq!(squad_store::accounting::daily(tx,&day)?.reserved_micros,quote);
        }
        let owner = squad_store::work::owner(&work)?;
        let grant = squad_store::leases::claim(tx,work.work_id,&owner,if paid {now} else {reset+chrono::Duration::seconds(1)},None)?.unwrap();
        assert_eq!(grant.binding.model.as_str(),if paid {"fixture/alternate"} else {"fixture/alternate:free"});
        assert_eq!(grant.work.target,work.target);
        assert_eq!(grant.work.history_through,work.history_through);
        if paid { squad_store::accounting::start_priced(tx,&grant,now,&day,Some(16),1_000_000)?; }
        retained = Some(grant);
        Ok(group.accepted(commit_id))
        })?;
        Ok(retained.unwrap())
    }).unwrap();
    let history =
        crate::runtime::contexts::history_reader(store.clone(), grant.owner.clone(), grant.epoch);
    let entries = history.for_work(grant.work.work_id).await.unwrap();
    let frozen: serde_json::Value = serde_json::from_str(&entries.last().unwrap().content).unwrap();
    let model: squad_agents::resolver::Model =
        serde_json::from_value(frozen["model"].clone()).unwrap();
    assert_eq!(frozen["data"]["plan"], "EXACT_ADMITTED_PLAN_AND_FINDINGS");
    let options = squad_protocol::config::LoadOptions {
        env_file: None,
        data_dir: None,
        working_dir: "/unused".into(),
        config_dir: None,
        default_data_dir: "/unused/data".into(),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture".into())]),
    )
    .unwrap();
    config.agents[0].nick = "alice".parse().unwrap();
    assert!(
        squad_agents::registry::Registry::new(&config)
            .unwrap()
            .work_request(Some(&config.agents[0]), &model, &grant)
            .is_ok()
    );

    assert_eq!(
        model.id,
        if paid {
            "fixture/alternate"
        } else {
            "fixture/alternate:free"
        }
    );
    assert_eq!(model.context_length, if paid { 30000 } else { 1000000 });
    assert_eq!(frozen["prompt"]["system"], "frozen system");
    let work_id = grant.work.work_id;
    store.call(move |db| {
        db.execute("UPDATE work SET scheduling_meta=json_remove(scheduling_meta,'$.failedModels') WHERE work_id=?",[work_id.to_string()])?;
        Ok(())
    }).unwrap();
    let entries = history.for_work(work_id).await.unwrap();
    let frozen: serde_json::Value = serde_json::from_str(&entries.last().unwrap().content).unwrap();
    assert_eq!(
        frozen["model"]["id"],
        grant.binding.model.as_str(),
        "capability substitution is independent of the exhausted-model list"
    );
}

#[tokio::test]
async fn quota_chained_free_resume_keeps_the_substituted_executor() {
    quota_chained_substitution(false).await;
}
#[tokio::test]
async fn quota_chained_paid_resume_keeps_the_substituted_executor() {
    quota_chained_substitution(true).await;
}

#[test]
fn quota_missing_control_pauses_original_binding_with_stated_fallback() {
    for shape in 0..4 {
        let store = squad_store::Store::open(":memory:").unwrap();
        let id = EventId::new();
        store.commit(id,"quota-fixture".into(),id.to_string(),move |tx,group| {
            let (_,work)=review_work(tx,group,WorkKind::ForgeRank)?;
            review_candidate(tx,"alice",0,"fixture/failed")?;
            review_candidate(tx,"bob",1,"fixture/alternate")?;
            let mut failure=super::super::error(ErrorCode::RATE_LIMITED,"free-models-per-day allowance refused");
            failure.work_id=Some(work.work_id);
            failure.contest_id=work.contest_id;
            failure.case_id=work.case_id;
            failure.provider_status=Some(429);
            failure.provider_message=match shape {
                0=>Some(serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily"}}}).to_string()),
                1=>Some(serde_json::json!({"error":{"message":"free-models-per-day exhausted"}}).to_string()),
                2=>Some(serde_json::json!({"error":{"metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":"not a timestamp"}}}).to_string()),
                _=>None,
            };
            assert!(try_next(tx,group,id,&work,&failure)?);
            let next:String=tx.query_row("SELECT work_id FROM contest_assignments WHERE step_id=?",[work.step_id.unwrap().to_string()],|r|r.get(0))?;
            let(next,binding)=squad_store::work::template(tx,next.parse().unwrap())?.unwrap();
            assert_eq!(binding.model.as_str(),"fixture/failed","an allowance refusal cannot exhaust or replace the chosen model (shape {shape})");
            let reset=squad_store::free_quota::active(tx,group.accepted_at)?.expect("missing reset must still install durable pause");
            assert!(reset>group.accepted_at && reset<=group.accepted_at+chrono::Duration::hours(25));
            assert!(squad_store::leases::claim(tx,next.work_id,&squad_store::work::owner(&next)?,group.accepted_at,None)?.is_none());
            let text:String=tx.query_row("SELECT json_extract(payload,'$.text') FROM events WHERE kind='system.notice' AND json_extract(payload,'$.code')='FREE_QUOTA_EXHAUSTED' ORDER BY seq DESC LIMIT 1",[],|r|r.get(0))?;
            assert!(text.to_ascii_lowercase().contains("fallback"),"the user must know the provider supplied no usable reset");
            assert!(text.contains("[Enter]")&&text.contains("[p]")&&text.contains("[q]"),"pause must state labelled wait, quote and quit choices");
            Ok(group.accepted(id))
        }).unwrap();
    }
}

#[test]
fn quota_header_only_control_without_remaining_preserves_known_reset() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let id = EventId::new();
    store.commit(id,"quota-fixture".into(),id.to_string(),move |tx,group| {
        let(_,work)=review_work(tx,group,WorkKind::ForgeRank)?;
        review_candidate(tx,"alice",0,"fixture/failed")?;
        let mut failure=super::super::error(ErrorCode::RATE_LIMITED,"Daily free allowance exhausted");
        failure.work_id=Some(work.work_id);failure.contest_id=work.contest_id;failure.case_id=work.case_id;
        failure.provider_status=Some(429);
        let reset=group.accepted_at+chrono::Duration::hours(12);
        failure.provider_message=Some(serde_json::json!({"error":{"message":"free-models-per-day","metadata":{"headers":{"x-ratelimit-reset":reset.timestamp_millis()}}}}).to_string());
        assert!(try_next(tx,group,id,&work,&failure)?);
        assert_eq!(squad_store::free_quota::active(tx,group.accepted_at)?.unwrap().timestamp_millis(),reset.timestamp_millis());
        Ok(group.accepted(id))
    }).unwrap();
}

#[test]
fn failover_inherits_missing_choice_and_exact_accepted_share() {
    let store = squad_store::Store::open(":memory:").unwrap();
    store.call(move |db| {
        let tx=db.transaction()?;
        let mut group=squad_store::commit::CommitGroup::speculative(&tx)?;
        let (id,work)=review_work(&tx,&mut group,WorkKind::RankExplain)?;
        review_candidate(&tx,"bob",0,"fixture/paid")?;
        tx.execute("UPDATE catalog SET pricing_json='{\"prompt\":\"0.000001\",\"completion\":\"0.000001\"}'",[])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(json_remove(scheduling_meta,'$.selectedPriceClass'),'$.attemptReservationMicros',7000000)",[])?;
        let failure=super::super::error(ErrorCode::RATE_LIMITED,"upstream busy");
        assert!(try_next(&tx,&mut group,id,&work,&failure)?);
        let (class,share):(String,i64)=tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass'),COALESCE(json_extract(scheduling_meta,'$.attemptReservationMicros'),-1) FROM work WHERE work_id<>?",[work.work_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;
        assert_ne!(class,"paid","failover cannot manufacture paid consent");
        assert_eq!(share,7000000,"original quote survives new identity exactly");
        Ok(())
    }).unwrap();
}

#[test]
fn work_selected_as_free_never_fails_over_to_a_paid_model() {
    // A free-selected judge that fails over to a paid roster member would be
    // refused at dispatch with INVALID_STATE_TRANSITION, hiding the real error.
    for with_free_candidate in [false, true] {
        let store = squad_store::Store::open(":memory:").unwrap();
        store.call(move |db| {
            let tx = db.transaction()?;
            let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
            let (id, work) = review_work(&tx, &mut group, WorkKind::RankExplain)?;
            tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.selectedPriceClass','free','$.fallbackBudgetMicros',1000000000000) WHERE work_id=?",[work.work_id.to_string()])?;
            let paid = "{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}";
            tx.execute("INSERT INTO models VALUES ('bob','member',0,'fixture/paid','fixture/paid',1000000,?,?)",params![paid,chrono::Utc::now().to_rfc3339()])?;
            tx.execute("INSERT INTO catalog VALUES ('fixture/paid',1000000,65536,?,'[]',?)",params![paid,chrono::Utc::now().to_rfc3339()])?;
            tx.execute("INSERT INTO catalog VALUES ('fixture/failed',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[chrono::Utc::now().to_rfc3339()])?;
            if with_free_candidate {
                review_candidate(&tx,"carol",1,"fixture/free")?;
            }
            let mut failure = super::super::error(ErrorCode::PROVIDER_ERROR,"fixture provider error");
            failure.work_id = Some(work.work_id);
            let replaced = try_next(&tx,&mut group,id,&work,&failure)?;
            assert_eq!(replaced, with_free_candidate, "only a free replacement may take free-selected work");
            if replaced {
                let model:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE work_id != ?",[work.work_id.to_string()],|r|r.get(0))?;
                assert_eq!(model,"fixture/free");
            }
            Ok(())
        }).unwrap();
    }
}
