use squad_core::{orchestrator::watchdog, router::Router};
use squad_protocol::*;
use std::collections::BTreeMap;

#[test]
fn every_work_kind_settles_when_abandoned_exhausted_or_expired() {
    // Enumerating the protocol schema makes newly added steps join this invariant.
    let schema = validation::schema::<WorkKind>();
    let names = schema["enum"].as_array().unwrap();
    for name in names {
        for state in [
            "expired",
            "abandoned",
            "exhausted",
            "retry",
            "delayed_retry",
        ] {
            let kind: WorkKind = serde_json::from_value(name.clone()).unwrap();
            let store = squad_store::Store::open(":memory:").unwrap();
            let mut router = Router::new(
                store.clone(),
                vec!["alice".parse().unwrap()],
                BTreeMap::from([
                    (
                        "alice".into(),
                        ExecutorBinding {
                            model: "fixture/model".parse().unwrap(),
                            effort: ReasoningEffort::Low,
                        },
                    ),
                    (
                        "judge".into(),
                        ExecutorBinding {
                            model: "fixture/model".parse().unwrap(),
                            effort: ReasoningEffort::Low,
                        },
                    ),
                ]),
                1_000_000,
            )
            .unwrap();
            let work_id = WorkId::new();
            let now = chrono::Utc::now();
            let kind_name = name.as_str().unwrap().to_owned();
            let limit = match name.as_str().unwrap() {
                "judge"
                | "judge.tournament"
                | "census.merge"
                | "census.final"
                | "crosscheck.goal"
                | "crosscheck.normalize"
                | "crosscheck.rule"
                | "survey.extract"
                | "survey.report"
                | "probe.report"
                | "forge.judge"
                | "forecast.frame"
                | "forecast.cruxes"
                | "decide.shortlist"
                | "decide.freeze"
                | "decide.explain"
                | "negotiate.brief"
                | "negotiate.playbook"
                | "blow_it_up.rule"
                | "readback.diff"
                | "readback.rewrite"
                | "debug.merge"
                | "debug.select"
                | "debug.report"
                | "trace.merge"
                | "trace.assemble"
                | "rank.explain"
                | "tune.freeze"
                | "tune.score"
                | "bass_ackwards_prd.freeze"
                | "bass_ackwards_prd.merge"
                | "bass_ackwards_prd.revise"
                | "bass_ackwards_prd.finalize"
                | "bass_ackwards_prd.apply" => 3,
                _ => 2,
            };
            store.call(move |db| {
                let trigger = EventId::new();
                db.execute("INSERT INTO events(id,kind,payload,sender,recipients,created_at,accepted_at,epoch,correlation_id,room_id,version,commit_start_seq,commit_index,commit_size) VALUES (?,'system.notice','{}','system','[\"me\"]',?2,?2,1,?1,'main',1,1,0,1)", rusqlite::params![trigger.to_string(),now.to_rfc3339()])?;
                let seq = db.last_insert_rowid();
                db.execute("UPDATE room_meta SET next_event_seq=?",[seq+1])?;
                let contest = ContestId::new();
                let step = StepId::new();
                let case = CaseId::new();
                db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'rank',1,1,'{}',0)", [contest.to_string()])?;
                db.execute("INSERT INTO contest_steps(step_id,contest_id,ordinal,script_version,move,state_json,inputs_json) VALUES (?,?,1,'fixture','fanout','{}','[]')", rusqlite::params![step.to_string(),contest.to_string()])?;
                let judge = kind.new_mode_judge() || kind.census_judge() || kind.is_crosscheck_judge() || matches!(kind, WorkKind::Judge|WorkKind::JudgeRound|WorkKind::JudgeTournament|WorkKind::SurveyExtract|WorkKind::SurveyReport|WorkKind::ProbeReport);
                let target = if judge {Target::Judge}else{Target::Member("alice".parse().unwrap())};
                let context = ContextId(if judge {format!("judge:{case}")}else if kind==WorkKind::DebateTurn {"alice".into()}else{format!("contest:{contest}:{step}:alice")});
                if judge {db.execute("INSERT INTO cases(case_id,context_id,epoch,contest_id,judge_model,material_json,opened_event_seq,state_json) VALUES (?,?,1,?,'fixture/model','{}',?,'{}')",rusqlite::params![case.to_string(),context.0,contest.to_string(),seq])?;}
                let round = if matches!(kind,WorkKind::JudgeRound|WorkKind::JudgeTournament|WorkKind::DebateTurn|WorkKind::GrillQuestion|WorkKind::GrillAnswer|WorkKind::GrillRebuild) {Some(1)}else{None};
                let debate = matches!(kind,WorkKind::JudgeRound|WorkKind::DebateTurn).then_some(contest);
                let reply_to = (kind==WorkKind::Reply).then(MessageId::new);
                let visible = if kind==WorkKind::JudgeRound{Some(512)}else if kind==WorkKind::JudgeTournament{Some(4096)}else if kind==WorkKind::TuneExecute{Some(1024)}else{None};
                let work = Work {work_id, message_id:MessageId::new(), in_reply_to_message_id:reply_to, kind, target:target.clone(), context_id:context.clone(), trigger_event_id:trigger, history_through:HistoryPosition::new(1).unwrap(), attempt:1, debate_id:debate, round, replay:None, case_id:judge.then_some(case), prompt_ref:None, max_output_tokens:visible, contest_id:Some(contest), step_id:Some(step)};
                let meta = serde_json::json!({"work":work,"binding":{"model":"fixture/model","effort":"low"}});
                db.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,history_through,attempt,status,epoch,lease_fence,runnable,scheduling_meta,execution_deadline,lease_until,lease_owner,contest_id,step_id,case_id,round,debate_id,max_output_tokens,replay,in_reply_to_message_id) VALUES (?,?,?,?,?,?,?,1,?,?,1,1,1,?,?,?,?,?,?,?,?,?,?,0,?)", rusqlite::params![work_id.to_string(), kind_name,target.to_string(),context.0,seq,trigger.to_string(),work.message_id.to_string(), if state=="exhausted"{limit}else if state.ends_with("retry"){limit-1}else{1}, if state=="exhausted" || state.ends_with("retry"){"queued"}else{"running"}, meta.to_string(), if state=="expired"{Some((now-chrono::Duration::seconds(1)).to_rfc3339())}else{None}, (if state=="abandoned"{now-chrono::Duration::seconds(1)}else{now+chrono::Duration::minutes(1)}).to_rfc3339(),serde_json::to_string(&if judge{ExecutorKey::Case(case)}else{ExecutorKey::Member("alice".parse().unwrap())})?,contest.to_string(),step.to_string(),judge.then(||case.to_string()),round,debate.map(|id|id.to_string()),visible,reply_to.map(|id|id.to_string())])?;
                Ok(())
            }).unwrap_or_else(|e|panic!("{name}/{state}: {e}"));
            // Retry waits live in the executor, while durable work remains queued.
            // Observe it during that wait as well as immediately after admission.
            let sweep_at = if state == "delayed_retry" {
                now + chrono::Duration::seconds(20)
            } else {
                now
            };
            let outcomes = watchdog::sweep(&mut router, sweep_at).unwrap();
            assert_eq!(
                outcomes.len(),
                usize::from(!state.ends_with("retry")),
                "{name}: {state}"
            );
            let record = store
                .call(move |db| squad_store::work::record(db, work_id))
                .unwrap()
                .unwrap();
            assert_eq!(
                record.status,
                if state.ends_with("retry") {
                    WorkStatus::Queued
                } else {
                    WorkStatus::Failed
                },
                "{name}: {state}"
            );
            assert_eq!(record.runnable, state.ends_with("retry"));
            let eligible = store
                .call(move |db| squad_store::leases::eligible_at(db, sweep_at))
                .unwrap();
            assert_eq!(
                eligible.iter().any(|w| w.work_id == work_id),
                state.ends_with("retry"),
                "{name}: lease eligibility after {state}"
            );
            assert!(watchdog::sweep(&mut router, now).unwrap().is_empty());
        }
    }
}

#[test]
fn quota_wait_preserves_unstarted_crosscheck_and_resumes_with_fresh_deadline() {
    use rusqlite::params;
    let store = squad_store::Store::open(":memory:").unwrap();
    let binding = ExecutorBinding {
        model: Text::new("fixture/free").unwrap(),
        effort: ReasoningEffort::Low,
    };
    let mut router = Router::new(
        store.clone(),
        vec!["bob".parse().unwrap()],
        BTreeMap::from([("bob".into(), binding.clone())]),
        1_000_000,
    )
    .unwrap();
    // Begin in the past so pause, claim, provider start and sweeps move forward.
    let now = chrono::Utc::now() - chrono::Duration::minutes(5);
    let reset = now + chrono::Duration::hours(12);
    let work_id = WorkId::new();
    let id = EventId::new();
    store.commit(id, "fixture".into(), "quota-crosscheck".into(), move |tx, group| {
        let event = squad_core::router::envelope(id, Actor::System, vec![Recipient::Me], EnvelopePayload::SystemNotice(SystemNotice { code: Text::new("FIXTURE").unwrap(), text: Text::new("Committed Crosscheck input").unwrap(), work_id: None, debate_id: None, case_id: None, contest_id: None }));
        let trigger = event.base.id;
        let seq = group.push(tx, event)?;
        let contest = ContestId::new();
        let step = StepId::new();
        let target = Target::Member("bob".parse().unwrap());
        let context = ContextId(format!("contest:{contest}:{step}:bob"));
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'crosscheck',1,1,'{}',0)", [contest.to_string()])?;
        tx.execute("INSERT INTO history(pos,context_id,event_seq,origin_event_id,projection_key,role,content,meta) VALUES (1,?,?,?,'fixture','user','retained plan','{}')", params![context.0,seq.get(),trigger.to_string()])?;
        let work = Work { work_id, message_id: MessageId::new(), in_reply_to_message_id: None, kind: WorkKind::CrosscheckInventory, target: target.clone(), context_id: context.clone(), trigger_event_id: trigger, history_through: HistoryPosition::new(1).unwrap(), attempt: 1, debate_id: None, round: None, replay: None, case_id: None, prompt_ref: None, max_output_tokens: Some(2048), contest_id: Some(contest), step_id: Some(step) };
        squad_store::contest_steps::insert(tx, &ContestStep { contest_id: contest, step_id: step, ordinal: 1, script_version: Text::new("fixture").unwrap(), move_name: ContestMove::Fanout, inputs: vec![], assignments: vec![ContestAssignment {target, context_id:context, payload_refs:vec![], work_id:Some(work_id)}] }, seq)?;
        squad_store::work::insert(tx, &work, &binding, None)?;
        tx.execute("UPDATE work SET execution_deadline=? WHERE work_id=?", params![(now+chrono::Duration::seconds(180)).to_rfc3339(),work_id.to_string()])?;
        tx.execute("INSERT INTO catalog VALUES ('fixture/free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[now.to_rfc3339()])?;
        // A committed failed sibling is the durable account-wide quota barrier.
        let mut failure = squad_core::router::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
        failure.provider_status = Some(429);
        failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"limit_source":"openrouter_free_tier_daily","quota_received_ms":now.timestamp_millis(),"quota_reset_ms":reset.timestamp_millis()}}}).to_string());
        let failed = Work { work_id:WorkId::new(),message_id:MessageId::new(),kind:WorkKind::Reply,target:Target::Member("alice".parse().unwrap()),context_id:ContextId("alice".into()),in_reply_to_message_id:Some(MessageId::new()),contest_id:None,step_id:None,..work.clone() };
        squad_store::work::insert(tx,&failed,&binding,None)?;
        tx.execute("UPDATE work SET status='failed',runnable=0,error_json=? WHERE work_id=?",params![serde_json::to_string(&failure)?,failed.work_id.to_string()])?;
        Ok(group.accepted(id))
    }).unwrap();
    watchdog::sweep(&mut router, now + chrono::Duration::seconds(181)).unwrap();
    let record = store
        .call(move |db| squad_store::work::record(db, work_id))
        .unwrap()
        .unwrap();
    assert_eq!(
        record.status,
        WorkStatus::Queued,
        "quota wait must not forfeit an unstarted sibling"
    );
    assert!(
        record.deadline.is_none(),
        "quota waiting time must not consume execution time"
    );
    assert!(record.runnable, "paused work must remain resumable");
    let claim_at = chrono::Utc::now();
    let grant = store
        .call(move |db| {
            assert!(
                !squad_store::leases::eligible_at(db, now + chrono::Duration::seconds(182))?
                    .iter()
                    .any(|w| w.work_id == work_id)
            );
            // Model elapsed quota waiting by expiring the persisted barrier,
            // rather than claiming in the future relative to executor::start.
            let expired_reset = claim_at - chrono::Duration::seconds(1);
            let mut failure = squad_core::router::error(ErrorCode::RATE_LIMITED, "Daily quota exhausted");
            failure.provider_status = Some(429);
            failure.provider_message = Some(serde_json::json!({"error":{"message":"free-models-per-day-high-balance","metadata":{"limit_source":"openrouter_free_tier_daily","quota_received_ms":now.timestamp_millis(),"quota_reset_ms":expired_reset.timestamp_millis()}}}).to_string());
            assert_eq!(db.execute("UPDATE work SET error_json=? WHERE status='failed' AND kind='reply'", [serde_json::to_string(&failure)?])?, 1);
            assert!(squad_store::free_quota::active(db, claim_at)?.is_none());
            // Resume the final admitted attempt, so deadline expiry is terminal
            // rather than correctly scheduling an automatic retry.
            db.execute("UPDATE work SET attempt=? WHERE work_id=?", params![constants::attempt_limit(&WorkKind::CrosscheckInventory) - 1, work_id.to_string()])?;
            assert!(
                squad_store::leases::eligible_at(db, claim_at)?
                    .iter()
                    .any(|w| w.work_id == work_id)
            );
            squad_store::leases::claim(
                db,
                work_id,
                &ExecutorKey::Member("bob".parse().unwrap()),
                claim_at,
                None,
            )
        })
        .unwrap()
        .unwrap();
    assert_eq!(
        grant.work.attempt,
        u32::from(constants::attempt_limit(&WorkKind::CrosscheckInventory))
    );
    let started_at = chrono::Utc::now();
    let started = squad_core::router::executor::start(
        &store,
        grant.owner,
        work_id,
        grant.work.attempt,
        grant.fence,
        Some(10),
        1_000_000,
    )
    .unwrap();
    let RequestResult::Internal(InternalResult::Started(started)) = started.result else {
        panic!("expected provider start")
    };
    assert!(
        started_at >= claim_at,
        "provider start must not precede the lease claim: start={started_at}, claim={claim_at}"
    );
    let deadline = started
        .deadline
        .expect("resumed Crosscheck execution deadline");
    assert!(deadline >= claim_at + chrono::Duration::seconds(180));
    assert!(deadline >= started_at + chrono::Duration::seconds(180));
    assert!(deadline <= chrono::Utc::now() + chrono::Duration::seconds(180));
    // Simulate lease renewals so only execution expiry can settle this call.
    store
        .call(move |db| {
            db.execute(
                "UPDATE work SET lease_until=? WHERE work_id=?",
                params![
                    (deadline + chrono::Duration::minutes(1)).to_rfc3339(),
                    work_id.to_string()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(
        watchdog::sweep(&mut router, deadline - chrono::Duration::milliseconds(1))
            .unwrap()
            .is_empty()
    );
    let running = store
        .call(move |db| squad_store::work::record(db, work_id))
        .unwrap()
        .unwrap();
    assert_eq!(
        running.status,
        WorkStatus::Running,
        "fresh allowance must not expire early"
    );
    assert_eq!(running.deadline, Some(deadline));
    // Even a renewed lease cannot keep a provider running past its deadline.
    watchdog::sweep(&mut router, deadline + chrono::Duration::milliseconds(1)).unwrap();
    let expired = store
        .call(move |db| squad_store::work::record(db, work_id))
        .unwrap()
        .unwrap();
    assert_eq!(expired.status, WorkStatus::Failed);
    assert_eq!(expired.error.unwrap().code, ErrorCode::PROVIDER_TIMEOUT);
    assert!(!expired.runnable);
}
