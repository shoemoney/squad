mod support;
use rusqlite::params;
use serde_json::json;
use squad_protocol::*;
use squad_store::{Store, accounting as a};

fn grant(event: EventId) -> ExecutionGrant {
    let nick: MemberNick = "alice".parse().unwrap();
    ExecutionGrant {
        price_ceiling: None,
        binding: ExecutorBinding {
            model: Text::new("test/price").unwrap(),
            effort: ReasoningEffort::Low,
        },
        work: Work {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            in_reply_to_message_id: Some(MessageId::new()),
            kind: WorkKind::Reply,
            target: Target::Member(nick.clone()),
            context_id: ContextId("alice".into()),
            trigger_event_id: event,
            history_through: HistoryPosition::new(1).unwrap(),
            attempt: 1,
            debate_id: None,
            round: None,
            replay: None,
            case_id: None,
            prompt_ref: None,
            max_output_tokens: Some(100),
            contest_id: None,
            step_id: None,
        },
        owner: ExecutorKey::Member(nick),
        fence: 1,
        epoch: 1,
        lease_until: chrono::Utc::now() + chrono::Duration::seconds(30),
        deadline: None,
    }
}

#[test]
fn fixed_plan_refuses_current_price_above_its_saved_share_before_start() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut grant = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![
            json!({"prompt":"0.000001","completion":"0.000001"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
        let contest=ContestId::new();let plan=PlanId::new();grant.work.contest_id=Some(contest);
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'probe',1,1,'{}',0,'{}')",[contest.to_string()])?;
        tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',1000) WHERE work_id=?",params![contest.to_string(),plan.to_string(),grant.work.work_id.to_string()])?;
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-12-04",1000,20000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        tx.execute("UPDATE catalog SET pricing_json=? WHERE slug='test/price'",[json!({"prompt":"0.0001","completion":"0.0001"}).to_string()])?;
        let before=a::daily(&tx,"2026-12-04")?;
        let error=a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",Some(20),20000)
            .expect_err("12000-micro current call must not start from a saved1000-micro share");
        assert!(error.to_string().contains("fresh quote"),"{error:?}");
        assert_eq!(a::daily(&tx,"2026-12-04")?,before);
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(tx.query_row("SELECT amount_micros FROM reservations WHERE reservation_id=?",[pool],|r|r.get::<_,i64>(0))?,1000);
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn saved_free_work_refuses_a_paid_catalog_at_start_including_rolling_plans() {
    for rolling in [false, true] {
        let store = Store::open(":memory:").unwrap();
        let event = support::event(&store);
        let mut grant = grant(event.base.id);
        store.call(move |db| {
            let tx=db.transaction()?;
            tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
            squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
            tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[grant.work.work_id.to_string()])?;
            if rolling {
                let contest=ContestId::new();let plan=PlanId::new();grant.work.contest_id=Some(contest);
                tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'tournament',1,1,'{}',0,?)",params![contest.to_string(),json!({"base":{"settings":{"rollingReservation":true}}}).to_string()])?;
                tx.execute("UPDATE work SET contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',0) WHERE work_id=?",params![contest.to_string(),plan.to_string(),grant.work.work_id.to_string()])?;
                let pool=format!("plan:{plan}");a::reserve(&tx,&pool,None,"2026-12-04",0,1000000)?;
                tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
            }
            tx.execute("UPDATE catalog SET pricing_json=? WHERE slug='test/price'",[json!({"prompt":"0.000001","completion":"0.000002"}).to_string()])?;
            let before=a::daily(&tx,"2026-12-04")?;
            let error=a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",Some(20),1000000)
                .expect_err("a nonzero daily budget must not turn selected-free work into a paid request");
            assert!(error.to_string().contains("free"),"{error:?}");
            assert_eq!(a::daily(&tx,"2026-12-04")?,before);
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|row|row.get::<_,i64>(0))?,0);
            let class:String=tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|row|row.get(0))?;
            assert_eq!(class,"free");
            tx.commit()?;Ok(())
        }).unwrap();
    }
}

#[test]
fn plan_free_choice_survives_catalog_refresh_before_later_work_is_allocated() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut grant = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        let contest=ContestId::new();let plan=PlanId::new();
        let preflight=DebatePreflight {judge_only:false,debate_id:contest.to_string().parse().unwrap(),plan_id:plan,
            expires_at:chrono::Utc::now()+chrono::Duration::hours(1),estimate:DebateEstimate {estimated_usd:0.0,reserved_usd:0.0,remaining_usd:1.0,model_calls:4},
            judge_model:None,warning:None,confirmation_required:false,debaters:["alice".parse().unwrap(),"bob".parse().unwrap()],
            rounds:1,judge_requested:false,opening_round_required:false};
        let mut quoted=serde_json::to_value(&preflight)?;
        quoted["settings"]=json!({"selectedPriceClasses":{"test/price":"free"}});
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES (?,'debate',1,1,'{}',0,?,?)",params![contest.to_string(),plan.to_string(),quoted.to_string()])?;
        // The quoted class must survive even a refresh between preview and confirmation.
        tx.execute("UPDATE catalog SET pricing_json=? WHERE slug='test/price'",[json!({"prompt":"0.000001","completion":"0.000002"}).to_string()])?;
        a::reserve(&tx,&format!("plan:{plan}"),None,"2026-12-04",0,1000000)?;
        grant.work.contest_id=Some(contest);
        squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
        tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[grant.work.work_id.to_string()])?;
        assert_eq!(tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|r|r.get::<_,String>(0))?,"free");
        let error=a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",Some(20),1000000).unwrap_err();
        assert!(error.to_string().contains("selected as free"),"{error:?}");
        assert_eq!(tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|r|r.get::<_,String>(0))?,"free");
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn automatic_replacement_keeps_the_original_free_choice() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let original = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        squad_store::work::insert(&tx,&original.work,&original.binding,None)?;
        let mut replacement=original.clone();replacement.work.work_id=WorkId::new();replacement.work.message_id=MessageId::new();
        replacement.binding.model=Text::new("test/paid").unwrap();
        tx.execute("INSERT INTO catalog VALUES ('test/paid',4096,512,?,'[]',?)",params![json!({"prompt":"0.000001","completion":"0.000002"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        tx.execute("UPDATE work SET status='failed' WHERE work_id=?",[original.work.work_id.to_string()])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",params![replacement.work.work_id.to_string(),original.work.work_id.to_string()])?;
        squad_store::work::insert(&tx,&replacement.work,&replacement.binding,None)?;
        tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[replacement.work.work_id.to_string()])?;
        let error=a::start_priced(&tx,&replacement,chrono::Utc::now(),"2026-12-04",Some(20),1000000).unwrap_err();
        assert!(error.to_string().contains("selected as free"),"{error:?}");
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|row|row.get::<_,i64>(0))?,0);
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn legacy_replacement_never_manufactures_paid_choice() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let original = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        squad_store::work::insert(&tx,&original.work,&original.binding,None)?;
        tx.execute("UPDATE work SET scheduling_meta=json_remove(scheduling_meta,'$.selectedPriceClass','$.selectedPriceModel') WHERE work_id=?",[original.work.work_id.to_string()])?;
        let mut replacement=original.clone();replacement.work.work_id=WorkId::new();replacement.work.message_id=MessageId::new();
        replacement.binding.model=Text::new("test/paid").unwrap();
        tx.execute("INSERT INTO catalog VALUES ('test/paid',4096,512,?,'[]',?)",params![json!({"prompt":"0.000001","completion":"0.000002"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        tx.execute("UPDATE work SET status='failed' WHERE work_id=?",[original.work.work_id.to_string()])?;
        tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.replacedBy',?) WHERE work_id=?",params![replacement.work.work_id.to_string(),original.work.work_id.to_string()])?;
        squad_store::work::insert(&tx,&replacement.work,&replacement.binding,None)?;
        tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[replacement.work.work_id.to_string()])?;
        let error=a::start_priced(&tx,&replacement,chrono::Utc::now(),"2026-12-04",Some(20),1000000).unwrap_err();
        assert!(error.to_string().contains("fresh quote"),"{error:?}");
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|row|row.get::<_,i64>(0))?,0);
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn legacy_free_or_recorded_paid_queued_work_remains_compatible() {
    for (rate, retain_paid_fact) in [("0", false), ("0.000001", true)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("squad.db");
        let store = Store::open(&path).unwrap();
        let event = support::event(&store);
        let grant = grant(event.base.id);
        let saved = grant.clone();
        store.call(move |db| {
            let tx=db.transaction()?;
            tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":rate,"completion":rate}).to_string(),chrono::Utc::now().to_rfc3339()])?;
            squad_store::work::insert(&tx,&saved.work,&saved.binding,None)?;
            tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[saved.work.work_id.to_string()])?;
            if !retain_paid_fact {
                tx.execute("UPDATE work SET scheduling_meta=json_remove(scheduling_meta,'$.selectedPriceClass','$.selectedPriceModel') WHERE work_id=?",[saved.work.work_id.to_string()])?;
            }
            tx.commit()?;Ok(())
        }).unwrap();
        drop(store);
        let reopened = Store::open(&path).unwrap();
        reopened
            .call(move |db| {
                let tx = db.transaction()?;
                a::start_priced(
                    &tx,
                    &grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1000000,
                )
                .expect("free legacy work and a recorded paid choice must remain compatible");
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    1
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn legacy_free_plan_class_survives_refresh_before_later_allocation() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut grant = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        let contest=ContestId::new();let plan=PlanId::new();
        let preflight=DebatePreflight {judge_only:false,debate_id:contest.to_string().parse().unwrap(),plan_id:plan,
            expires_at:chrono::Utc::now()+chrono::Duration::hours(1),estimate:DebateEstimate {estimated_usd:0.0,reserved_usd:0.0,remaining_usd:1.0,model_calls:4},
            judge_model:None,warning:None,confirmation_required:false,debaters:["alice".parse().unwrap(),"bob".parse().unwrap()],
            rounds:1,judge_requested:false,opening_round_required:false};
        let quoted=serde_json::to_value(&preflight)?;

        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_id,plan_json) VALUES (?,'debate',1,1,'{}',0,?,?)",params![contest.to_string(),plan.to_string(),quoted.to_string()])?;
        // The quoted class must survive even a refresh between preview and confirmation.
        tx.execute("UPDATE catalog SET pricing_json=? WHERE slug='test/price'",[json!({"prompt":"0.000001","completion":"0.000002"}).to_string()])?;

        grant.work.contest_id=Some(contest);
        squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
        tx.execute("UPDATE work SET attempt=1 WHERE work_id=?",[grant.work.work_id.to_string()])?;
        assert_eq!(tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|r|r.get::<_,String>(0))?,"free");
        let error=a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",Some(20),1000000).unwrap_err();
        assert!(error.to_string().contains("selected as free"),"{error:?}");
        assert_eq!(tx.query_row("SELECT json_extract(scheduling_meta,'$.selectedPriceClass') FROM work WHERE work_id=?",[grant.work.work_id.to_string()],|r|r.get::<_,String>(0))?,"free");
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn fixed_share_uses_its_frozen_prompt_bound_when_not_yet_rendered() {
    for rate in ["0.000001", "0.0000005"] {
        let store = Store::open(":memory:").unwrap();
        let event = support::event(&store);
        let mut grant = grant(event.base.id);
        store.call(move |db| {
            let tx=db.transaction()?;
            tx.execute("INSERT INTO catalog VALUES ('test/price',128000,4096,?,'[]',?)",params![json!({"prompt":rate,"completion":rate}).to_string(),chrono::Utc::now().to_rfc3339()])?;
            squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
            let contest=ContestId::new();let plan=PlanId::new();grant.work.contest_id=Some(contest);
            let kind=serde_json::to_value(&grant.work.kind)?;
            tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'probe',1,1,'{}',0,?)",params![contest.to_string(),json!({"settings":{"stepInputBounds":{kind.as_str().unwrap():1000}}}).to_string()])?;
            tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',1100) WHERE work_id=?",params![contest.to_string(),plan.to_string(),grant.work.work_id.to_string()])?;
            let pool=format!("plan:{plan}");a::reserve(&tx,&pool,None,"2026-12-04",1100,1000000)?;
            tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
            a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",None,1000000)
                .expect("unchanged or cheaper native bounded prompt must fit its approved share");
            assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,1);
            tx.commit()?;Ok(())
        }).unwrap();
    }
}

#[test]
fn oversized_completed_prompt_is_refused_instead_of_clamped_for_admission() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let grant = grant(event.base.id);
    store
        .call(move |db| {
            let tx = db.transaction()?;
            tx.execute(
                "INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",
                params![
                    json!({"prompt":"0.000001","completion":"0.000001"}).to_string(),
                    chrono::Utc::now().to_rfc3339()
                ],
            )?;
            squad_store::work::insert(&tx, &grant.work, &grant.binding, None)?;
            tx.execute(
                "UPDATE work SET attempt=1 WHERE work_id=?",
                [grant.work.work_id.to_string()],
            )?;
            let error = a::start_priced(
                &tx,
                &grant,
                chrono::Utc::now(),
                "2026-12-04",
                Some(4000),
                1000000,
            )
            .expect_err("a prompt above the context input bound must not receive a smaller hold");
            assert_eq!(error.domain_code(), Some(ErrorCode::CONTEXT_TOO_LARGE));
            assert_eq!(a::daily(&tx, "2026-12-04")?.reserved_micros, 0);
            assert_eq!(
                tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                0
            );
            tx.commit()?;
            Ok(())
        })
        .unwrap();
}

#[test]
fn missing_or_legacy_choice_cannot_authorize_a_free_to_paid_upgrade() {
    for class in [None, Some("unknown"), Some("legacy")] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("squad.db");
        let store = Store::open(&path).unwrap();
        let event = support::event(&store);
        let grant = grant(event.base.id);
        let saved = grant.clone();
        store.call(move |db| {
            db.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![json!({"prompt":"0","completion":"0"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
            squad_store::work::insert(db,&saved.work,&saved.binding,None)?;
            db.execute("UPDATE work SET attempt=1,scheduling_meta=json_remove(scheduling_meta,'$.selectedPriceClass','$.selectedPriceModel') WHERE work_id=?",[saved.work.work_id.to_string()])?;
            if let Some(class)=class {db.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.selectedPriceClass',?) WHERE work_id=?",params![class,saved.work.work_id.to_string()])?;}
            Ok(())
        }).unwrap();
        drop(store);
        Store::open(&path)
            .unwrap()
            .call(move |db| {
                let tx = db.transaction()?;
                tx.execute(
                    "UPDATE catalog SET pricing_json=? WHERE slug='test/price'",
                    [json!({"prompt":"0.000001","completion":"0.000002"}).to_string()],
                )?;
                let error = a::start_priced(
                    &tx,
                    &grant,
                    chrono::Utc::now(),
                    "2026-12-04",
                    Some(20),
                    1000000,
                )
                .expect_err("missing historical evidence must not authorize a paid request");
                assert_eq!(
                    error.domain_code(),
                    Some(ErrorCode::INVALID_STATE_TRANSITION)
                );
                assert!(error.to_string().contains("fresh quote"));
                assert!(error.to_string().contains("free model"));
                assert!(error.to_string().contains("cancel"));
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get::<_, i64>(0))?,
                    0
                );
                tx.commit()?;
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn paid_debate_final_judge_uses_its_own_first_and_repair_quotes_without_growing_total() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut final_judge = grant(event.base.id);
    let mut round_judge = grant(event.base.id);
    store.call(move |db| {
        let tx = db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',1000000,65536,?,'[]',?)",params![json!({"prompt":"0.000001","completion":"0.000001"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        for g in [&final_judge,&round_judge] { squad_store::work::insert(&tx,&g.work,&g.binding,None)?; }
        let contest = ContestId::new(); let plan = PlanId::new(); let case = CaseId::new();
        let approved = 23837;
        let preflight = json!({"judgeOnly":true,"debateId":contest,"planId":plan,"expiresAt":chrono::Utc::now()+chrono::Duration::hours(1),"estimate":{"estimatedUsd":0.011612,"reservedUsd":0.023837,"remainingUsd":1.0,"modelCalls":2},"judgeModel":"test/price","confirmationRequired":false,"debaters":["alice","bob"],"rounds":1,"judgeRequested":true,"openingRoundRequired":false});
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'debate',1,1,'{}',1,?)",params![contest.to_string(),preflight.to_string()])?;
        tx.execute("INSERT INTO cases VALUES (?1,?2,1,?3,'test/price','{}',?4,NULL,'{}')",params![case.to_string(),format!("judge:{case}"),contest.to_string(),event.commit.seq.get()])?;
        let engine = json!({"preflight":preflight,"members":[],"judge":{"nick":null,"input_usd_per_million":1.0,"output_usd_per_million":1.0},"calls":[
            {"kind":"judge.round","round":1,"actor":"judge","input_tokens":1000,"visible_tokens":512,"reasoning_tokens":0,"attempts":2,"estimated_usd":0.001512},
            {"kind":"judge","round":null,"actor":"judge","input_tokens":10000,"visible_tokens":100,"reasoning_tokens":0,"attempts":2,"estimated_usd":0.0101}]});
        tx.execute("INSERT INTO contest_private_maps VALUES (?,'engine.plan',?)",params![contest.to_string(),engine.to_string()])?;
        for (g,kind,round) in [(&mut final_judge,WorkKind::Judge,None),(&mut round_judge,WorkKind::JudgeRound,Some(1))] {
            g.work.max_output_tokens=Some(if kind==WorkKind::JudgeRound {512}else{100});g.work.kind=kind.clone(); g.work.round=round; g.work.contest_id=Some(contest);g.work.debate_id=Some(contest);g.work.case_id=Some(case);g.work.target=Target::Judge;g.work.context_id=ContextId(format!("judge:{case}"));g.owner=ExecutorKey::Case(case);
            let metadata=json!({"work":g.work,"binding":g.binding,"planId":plan,"attemptReservationMicros":approved/4,"selectedPriceClass":"paid"});
            tx.execute("UPDATE work SET kind=?,max_output_tokens=?,target='judge',context_id=?,contest_id=?,debate_id=?,case_id=?,round=?,scheduling_meta=? WHERE work_id=?",params![serde_json::to_value(kind)?.as_str(),g.work.max_output_tokens,g.work.context_id.0,contest.to_string(),contest.to_string(),case.to_string(),round,metadata.to_string(),g.work.work_id.to_string()])?;
        }
        let pool=format!("plan:{plan}");a::reserve(&tx,&pool,None,"2026-12-04",approved,1000000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        tx.execute("UPDATE contests SET plan_json=json_set(plan_json,'$.estimate.reservedUsd',0.023836)",[])?;
        let refusal=a::start_priced(&tx,&final_judge,chrono::Utc::now(),"2026-12-04",Some(10000),1000000).expect_err("an old aggregate quote cannot authorize a larger sum of rounded attempt shares");
        assert_eq!(refusal.domain_code(),Some(ErrorCode::COST_UNKNOWN));
        assert!(refusal.to_string().contains("fresh quote"));
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(a::daily(&tx,"2026-12-04")?.reserved_micros,approved);
        tx.execute("UPDATE contests SET plan_json=json_set(plan_json,'$.estimate.reservedUsd',0.023837)",[])?;
        let oversize=a::start_priced(&tx,&final_judge,chrono::Utc::now(),"2026-12-04",Some(10001),1000000).expect_err("an actual rendered request above this invocation's own quote must not start");
        assert_eq!(oversize.domain_code(),Some(ErrorCode::COST_EXCEEDED_APPROVAL));
        assert!(oversize.to_string().contains("fresh quote"));
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,0);
        assert_eq!(a::daily(&tx,"2026-12-04")?.reserved_micros,approved);
        let mut expected_remaining=approved;
        for (mut g,input,amount) in [(final_judge.clone(),10000,10100),(final_judge.clone(),10100,10200),(round_judge.clone(),1000,1512),(round_judge.clone(),1512,2025)] {
            if input==10100 || input==1512 { g.work.attempt=2; }
            tx.execute("UPDATE work SET attempt=? WHERE work_id=?",params![g.work.attempt,g.work.work_id.to_string()])?;
            a::start_priced(&tx,&g,chrono::Utc::now(),"2026-12-04",Some(input),1000000)?;
            let held:i64=tx.query_row("SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=?",params![g.work.work_id.to_string(),g.work.attempt],|r|r.get(0))?;
            assert_eq!(held,amount);
            expected_remaining-=amount;
            assert_eq!(tx.query_row("SELECT amount_micros FROM reservations WHERE reservation_id=?",[&pool],|r|r.get::<_,i64>(0))?,expected_remaining);
        }
        assert_eq!(expected_remaining,0);
        assert_eq!(a::daily(&tx,"2026-12-04")?.reserved_micros,approved);
        tx.commit()?;Ok(())
    }).unwrap();
}

/// A fail-over replacement (carries `fallbackBudgetMicros`) draws on the stage pool
/// instead of the failed model's frozen per-step share, never past the pool.
fn failover_share(pool_micros: i64) -> (bool, i64) {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut grant = grant(event.base.id);
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/price',4096,512,?,'[]',?)",params![
            json!({"prompt":"0.000001","completion":"0.000001"}).to_string(),chrono::Utc::now().to_rfc3339()])?;
        squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
        let contest=ContestId::new();let plan=PlanId::new();grant.work.contest_id=Some(contest);
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'probe',1,1,'{}',0,'{}')",[contest.to_string()])?;
        tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',1000,'$.fallbackBudgetMicros',100000) WHERE work_id=?",params![contest.to_string(),plan.to_string(),grant.work.work_id.to_string()])?;
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-12-04",pool_micros,1000000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        tx.execute("UPDATE catalog SET pricing_json=? WHERE slug='test/price'",[json!({"prompt":"0.0001","completion":"0.0001"}).to_string()])?;
        let started=a::start_priced(&tx,&grant,chrono::Utc::now(),"2026-12-04",Some(20),1000000).is_ok();
        let attempts=tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?;
        Ok((started,attempts))
    }).unwrap()
}
#[test]
fn failover_replacement_dearer_than_its_share_fits_the_stage_pool() {
    assert_eq!(failover_share(50000), (true, 1));
}
#[test]
fn failover_replacement_beyond_the_stage_pool_is_refused_before_any_call() {
    assert_eq!(failover_share(5000), (false, 0));
}
