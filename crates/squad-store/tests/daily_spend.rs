use squad_protocol::*;
use squad_store::{Store, accounting as a};
fn grant() -> ExecutionGrant {
    let nick: MemberNick = serde_json::from_value(serde_json::json!("alice")).unwrap();
    let now = chrono::Utc::now();
    ExecutionGrant {
        price_ceiling: None,
        binding: ExecutorBinding {
            model: Text::new("test/model").unwrap(),
            effort: ReasoningEffort::Low,
        },
        work: Work {
            work_id: WorkId::new(),
            message_id: MessageId::new(),
            in_reply_to_message_id: Some(MessageId::new()),
            kind: WorkKind::Reply,
            target: Target::Member(nick.clone()),
            context_id: ContextId(nick.to_string()),
            trigger_event_id: EventId::new(),
            history_through: HistoryPosition::new(1).unwrap(),
            attempt: 1,
            debate_id: None,
            round: None,
            replay: None,
            case_id: None,
            prompt_ref: None,
            max_output_tokens: None,
            contest_id: None,
            step_id: None,
        },
        owner: ExecutorKey::Member(nick),
        fence: 1,
        epoch: 1,
        lease_until: now + chrono::Duration::seconds(30),
        deadline: None,
    }
}
fn usage(
    grant: &ExecutionGrant,
    day: &str,
    cost: Option<f64>,
    outcome: UsageOutcome,
) -> UsageRecord {
    UsageRecord {
        provider_metadata: Default::default(),
        work_id: grant.work.work_id,
        attempt: 1,
        target: grant.work.target.clone(),
        context_id: grant.work.context_id.clone(),
        provider_request_id: None,
        model: grant.binding.model.clone(),
        started_at: chrono::Utc::now(),
        ended_at: Some(chrono::Utc::now()),
        outcome,
        usage: Some(Usage {
            input_tokens: 20,
            output_tokens: 2,
            cost_usd: cost,
        }),
        estimated_cost_usd: None,
        debate_id: None,
        case_id: None,
        contest_id: None,
        response_model: None,
        day: day.into(),
    }
}
#[test]
fn unknown_billed_failure_correction_and_clear_preserve_the_ledger() {
    let store = Store::open(":memory:").unwrap();
    let grant = grant();
    store
        .call(move |db| {
            let tx = db.transaction()?;
            a::reserve(
                &tx,
                "reservation",
                Some(grant.work.work_id),
                "2026-11-23",
                500_000,
                20_000_000,
            )?;
            a::start(&tx, &grant, chrono::Utc::now(), "2026-11-23", 20_000_000)?;
            // A generation id exists but its cost lookup failed: stays unknown.
            let mut unknown = usage(&grant, "2026-11-23", None, UsageOutcome::Failed);
            unknown.provider_request_id = Some("gen-unknown".into());
            a::reconcile(&tx, &unknown)?;
            assert_eq!(
                a::daily(&tx, "2026-11-23")?,
                a::DailySpend {
                    day: "2026-11-23".into(),
                    spent_micros: 0,
                    reserved_micros: 500_000,
                    unknown_calls: 1
                }
            );
            let billed = usage(&grant, "2026-11-23", Some(0.1234567), UsageOutcome::Failed);
            a::reconcile(&tx, &billed)?;
            a::reconcile(&tx, &billed)?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.spent_micros, 123457);
            assert_eq!(a::daily(&tx, "2026-11-23")?.unknown_calls, 0);
            assert_eq!(a::daily(&tx, "2026-11-23")?.reserved_micros, 0);
            a::reconcile(
                &tx,
                &usage(&grant, "2026-11-23", Some(0.1), UsageOutcome::Cancelled),
            )?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.spent_micros, 100_000);
            squad_store::clear::content(&tx)?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.spent_micros, 100_000);
            a::reconcile(
                &tx,
                &usage(&grant, "2026-11-23", Some(0.2), UsageOutcome::Cancelled),
            )?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.spent_micros, 200_000);
            tx.commit()?;
            Ok(())
        })
        .unwrap();
}
#[test]
fn midnight_moves_only_unstarted_reservations_and_daily_admission_rolls_back() {
    let store = Store::open(":memory:").unwrap();
    let started = grant();
    let waiting = grant();
    store
        .call(move |db| {
            let tx = db.transaction()?;
            a::reserve(
                &tx,
                "started",
                Some(started.work.work_id),
                "2026-11-23",
                500_000,
                1_000_000,
            )?;
            a::start(&tx, &started, chrono::Utc::now(), "2026-11-23", 1_000_000)?;
            a::reserve(
                &tx,
                "waiting",
                Some(waiting.work.work_id),
                "2026-11-23",
                500_000,
                1_000_000,
            )?;
            a::transfer_unstarted(&tx, waiting.work.work_id, "2026-11-24")?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.reserved_micros, 500_000);
            assert_eq!(a::daily(&tx, "2026-11-24")?.reserved_micros, 500_000);
            a::transfer_unstarted(&tx, started.work.work_id, "2026-11-24")?;
            assert_eq!(a::daily(&tx, "2026-11-23")?.reserved_micros, 500_000);
            assert!(a::reserve(&tx, "too-big", None, "2026-11-24", 600_000, 1_000_000).is_err());
            a::reconcile(
                &tx,
                &usage(&started, "2026-11-23", Some(1.), UsageOutcome::Completed),
            )?;
            assert!(a::admit(&tx, "2026-11-23", 0, 1_000_000).is_err());
            assert!(a::admit(&tx, "2026-11-23", 0, 2_000_000).is_ok());
            assert_eq!(a::daily(&tx, "2026-11-24")?.spent_micros, 0);
            tx.rollback()?;
            assert_eq!(a::daily(db, "2026-11-23")?.spent_micros, 0);
            Ok(())
        })
        .unwrap();
}
#[test]
fn cost_conversion_rounds_once_and_reservations_round_up() {
    assert_eq!(a::reported_micros(0.0000004).unwrap(), 0);
    assert_eq!(a::reservation_micros(0.0000004).unwrap(), 1);
    for invalid in [-1., f64::INFINITY, f64::NAN, f64::MAX] {
        assert!(a::reported_micros(invalid).is_err());
    }
}

#[test]
fn unexpected_search_receipt_is_charged_even_when_search_was_not_reserved() {
    use serde_json::json;
    let pricing =
        json!({"prompt":"0.000003","completion":"0.000015","request":"0.002","web_search":"0.018"});
    let search = vec!["web_search_options".into()];
    let prices = a::CatalogPrices::for_model("openai/flagship", &pricing, &search).unwrap();
    assert!((prices.cost(100, 200) - 0.0053).abs() < 1e-12);
    for key in ["prompt", "completion", "request", "internal_reasoning"] {
        for bad in [json!(null), json!("bad"), json!("NaN"), json!("-1")] {
            let mut broken = pricing.clone();
            broken[key] = bad;
            assert!(matches!(
                a::CatalogPrices::parse(&broken, &search),
                Err(squad_store::StoreError::Domain(ErrorCode::COST_UNKNOWN, _))
            ));
        }
    }
    let mut missing = pricing.clone();
    missing.as_object_mut().unwrap().remove("web_search");
    assert!(a::CatalogPrices::parse(&missing, &search).is_ok());
    assert!(a::CatalogPrices::for_model("perplexity/sonar-pro-search", &missing, &search).is_err());
    assert_eq!(
        a::CatalogPrices::parse(&json!({"prompt":"0","completion":"0"}), &[])
            .unwrap()
            .fixed,
        0.0
    );
    let store = Store::open(":memory:").unwrap();
    store
        .call(move |db| {
            let grant = grant();
            let day = "2026-11-29";
            a::reserve(
                db,
                "search",
                Some(grant.work.work_id),
                day,
                a::reservation_micros(prices.cost(100, 200)).unwrap(),
                1_000_000,
            )?;
            a::start(db, &grant, chrono::Utc::now(), day, 1_000_000)?;
            // Unexpected search fees are part of the provider total, even above the
            // reservation. Never clamp the receipt to the token-only estimate.
            a::reconcile(
                db,
                &usage(&grant, day, Some(0.0413), UsageOutcome::Completed),
            )?;
            let spend = a::daily(db, day)?;
            assert_eq!(spend.spent_micros, 41_300);
            assert_eq!(spend.reserved_micros, 0);
            assert_eq!(spend.unknown_calls, 0);
            assert!(a::admit(db, day, 10_000, 50_000).is_err());
            let raw: String = db.query_row(
                "SELECT usage_json FROM attempts WHERE work_id=?",
                [grant.work.work_id.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&raw)?["costUsd"],
                0.0413
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn unbounded_search_charges_cannot_be_admitted_as_one_search() {
    let pricing = serde_json::json!({"prompt":"0","completion":"0","web_search":"0.018"});
    let supported = vec!["web_search_options".into()];
    for model in [
        "fixture/agentic-search",
        "openai/flagship:online",
        "perplexity/sonar",
    ] {
        let error = a::CatalogPrices::for_model(model, &pricing, &supported)
            .unwrap_err()
            .to_string();
        assert!(error.contains(model), "{error}");
        assert!(
            error.contains("Remove it with /models or pick the non-search version."),
            "{error}"
        );
    }
    assert_eq!(
        a::CatalogPrices::for_model("openai/flagship", &pricing, &supported)
            .unwrap()
            .fixed,
        0.0
    );
    let prices =
        a::CatalogPrices::for_model("perplexity/sonar-pro-search", &pricing, &supported).unwrap();
    assert_eq!(prices.fixed, 0.018);
}

mod support;
#[test]
fn rolling_plan_topups_fail_atomically_and_preserve_unknown_shares_across_days_and_clear() {
    use rusqlite::params;
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut first = grant();
    first.work.trigger_event_id = event.base.id;
    let mut second = first.clone();
    second.work.work_id = WorkId::new();
    second.work.message_id = MessageId::new();
    let contest = ContestId::new();
    let plan = PlanId::new();
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/model',1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[\"reasoning\"]','2026-11-24T00:00:00Z')",[])?;
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'tournament',1,1,'{}',0,'{\"base\":{\"settings\":{\"rollingReservation\":true}}}')",[contest.to_string()])?;
        for g in [&mut first,&mut second] {
            squad_store::work::insert(&tx,&g.work,&g.binding,None)?;
            g.work.contest_id=Some(contest);
            tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',9000) WHERE work_id=?",params![contest.to_string(),plan.to_string(),g.work.work_id.to_string()])?;
        }
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-11-24",1000,10000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        a::start_priced(&tx,&first,chrono::Utc::now(),"2026-11-24",Some(20),10000)?;
        let unit=a::daily(&tx,"2026-11-24")?.reserved_micros;
        assert!(unit>1000 && unit<9000,"exact dispatch reserve: {unit}");
        let before=a::daily(&tx,"2026-11-24")?;
        assert!(matches!(a::start_priced(&tx,&second,chrono::Utc::now(),"2026-11-24",Some(20),10000),Err(squad_store::StoreError::DomainOwned(ErrorCode::DAILY_MAX_REACHED,_))));
        assert_eq!(a::daily(&tx,"2026-11-24")?,before,"failed topup leaked a hold");
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,1);
        assert!(a::start_priced(&tx,&second,chrono::Utc::now(),"2026-11-25",Some(20),unit-1).is_err());
        assert_eq!(a::daily(&tx,"2026-11-24")?,before);
        a::start_priced(&tx,&second,chrono::Utc::now(),"2026-11-25",Some(20),10000)?;
        assert_eq!(a::daily(&tx,"2026-11-24")?.reserved_micros,unit);
        assert_eq!(a::daily(&tx,"2026-11-25")?.reserved_micros,unit);
        squad_store::clear::content(&tx)?;
        assert_eq!(a::daily(&tx,"2026-11-24")?.reserved_micros,unit,"unknown started calls survive clear");
        for (g,day,cost) in [(&first,"2026-11-24",0.0001),(&second,"2026-11-25",0.00015)] {
            let mut billed=usage(g,day,Some(cost),UsageOutcome::Completed);
            billed.contest_id=Some(contest);
            a::reconcile(&tx,&billed)?;
            a::reconcile(&tx,&billed)?;
            let balance=a::daily(&tx,day)?;
            assert_eq!((balance.spent_micros,balance.reserved_micros,balance.unknown_calls),(a::reported_micros(cost).unwrap(),0,0));
        }
        tx.commit()?;
        Ok(())
    }).unwrap();
}

#[test]
fn text_prices_bound_reasoning_and_reachable_tiers_but_ignore_other_modalities() {
    use serde_json::json;
    let pricing = json!({"prompt":"0.000001", "completion":"0.000002", "internal_reasoning":"0.000003", "request":"0.001", "web_search":"bad", "image":"bad", "audio":"bad", "overrides":[
        {"min_prompt_tokens":1000, "prompt":"0.000004", "completion":"0.000005", "request":"0.002"},
        {"min_prompt_tokens":2000, "internal_reasoning":"0.000006"}
    ]});
    let prices = a::CatalogPrices::for_model("google/flagship", &pricing, &[]).unwrap();
    assert!((prices.cost(999, 100) - 0.002299).abs() < 1e-12);
    assert!((prices.cost(1000, 100) - 0.0023).abs() < 1e-12);
    assert!((prices.cost(1001, 100) - 0.006504).abs() < 1e-12);
    assert!((prices.cost(2001, 100) - 0.010604).abs() < 1e-12);
    for key in ["prompt", "completion", "request", "internal_reasoning"] {
        let mut bad = pricing.clone();
        bad["overrides"][0][key] = json!("NaN");
        assert!(a::CatalogPrices::for_model("google/flagship", &bad, &[]).is_err());
    }
}

#[test]
fn rolling_rounds_at_forty_percent_of_daily_cap_stop_before_third_call() {
    use rusqlite::params;
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let contest = ContestId::new();
    let plan = PlanId::new();
    store.call(move |db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/model',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\",\"request\":\"0.4\"}','[]','2026-11-24T00:00:00Z')",[])?;
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'tournament',1,1,'{}',0,'{\"base\":{\"settings\":{\"rollingReservation\":true}}}')",[contest.to_string()])?;
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-11-24",400_000,1_000_000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        for round in 1..=3 {
            let mut g=grant();
            g.work.trigger_event_id=event.base.id;
            squad_store::work::insert(&tx,&g.work,&g.binding,None)?;
            g.work.contest_id=Some(contest);
            g.work.round=Some(round);
            g.work.replay=Some(0);
            tx.execute("UPDATE work SET attempt=1,contest_id=?3,round=?4,replay=0,scheduling_meta=json_set(scheduling_meta,'$.planId',?1,'$.attemptReservationMicros',400000) WHERE work_id=?2",params![plan.to_string(),g.work.work_id.to_string(),contest.to_string(),round])?;
            let before=a::daily(&tx,"2026-11-24")?;
            let started=a::start_priced(&tx,&g,chrono::Utc::now(),"2026-11-24",Some(20),1_000_000);
            if round==3 {
                assert!(matches!(started,Err(squad_store::StoreError::DomainOwned(ErrorCode::DAILY_MAX_REACHED,_))));
                assert_eq!(a::daily(&tx,"2026-11-24")?,before);
                assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,2);
            } else {
                started?;
                let mut billed=usage(&g,"2026-11-24",Some(0.4),UsageOutcome::Completed);
                billed.contest_id=Some(contest);
                a::reconcile(&tx,&billed)?;
                assert_eq!(a::daily(&tx,"2026-11-24")?.spent_micros,400_000*i64::from(round));
            }
        }
        tx.commit()?;
        Ok(())
    }).unwrap();
}

#[test]
fn paid_fallback_keeps_known_and_unknown_charges_inside_the_original_quote() {
    let store = Store::open(":memory:").unwrap();
    let grant = grant();
    store.call(move |db| {
        db.execute("INSERT INTO catalog VALUES ('test/replacement',100000,8192,'{\"prompt\":\"0.000002\",\"completion\":\"0.000002\"}','[]','2026-12-02T00:00:00Z')", [])?;
        let tx = db.transaction()?;
        a::reserve(&tx,"original",Some(grant.work.work_id),"2026-12-02",500_000,6_000_000)?;
        a::start(&tx,&grant,chrono::Utc::now(),"2026-12-02",6_000_000)?;
        let replacement = ExecutorBinding {model:Text::new("test/replacement").unwrap(),effort:ReasoningEffort::Low};
        assert_eq!(a::replacement_budget(&tx,&grant.work,&grant.binding,&replacement,Some(500_000),None)?,Some(500_000),"an unknown prior call consumes its full quoted share");
        a::reconcile(&tx,&usage(&grant,"2026-12-02",Some(0.9),UsageOutcome::Failed))?;
        assert_eq!(a::replacement_budget(&tx,&grant.work,&grant.binding,&replacement,Some(500_000),None)?,None,"a replacement cannot exceed the remaining original maximum");
        a::reconcile(&tx,&usage(&grant,"2026-12-02",Some(0.0),UsageOutcome::Failed))?;
        assert_eq!(a::replacement_budget(&tx,&grant.work,&grant.binding,&replacement,Some(500_000),None)?,Some(1_000_000),"a confirmed unbilled rejection leaves the quoted budget available");
        Ok(())
    }).unwrap();
}

#[test]
fn remaining_budget_cap_prices_actual_calls_and_recycles_only_its_own_refunds() {
    use rusqlite::params;
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let contest = ContestId::new();
    let plan = PlanId::new();
    let mut first = grant();
    first.work.trigger_event_id = event.base.id;
    first.work.max_output_tokens = Some(100);
    let mut second = first.clone();
    second.work.work_id = WorkId::new();
    second.work.message_id = MessageId::new();
    let mut third = first.clone();
    third.work.work_id = WorkId::new();
    third.work.message_id = MessageId::new();
    store.call(move|db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/model',1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\",\"request\":\"0.0001\"}','[\"reasoning\"]','2026-12-03T00:00:00Z')",[])?;
        let settings=serde_json::json!({"settings":{"remainingBudgetCapMicros":4000,"worstCaseUsd":0.027}});
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'bass_ackwards_prd',1,1,'{}',0,?)",params![contest.to_string(),settings.to_string()])?;
        for grant in [&mut first,&mut second,&mut third] {
            squad_store::work::insert(&tx,&grant.work,&grant.binding,None)?;
            grant.work.contest_id=Some(contest);
            tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',9000) WHERE work_id=?",params![contest.to_string(),plan.to_string(),grant.work.work_id.to_string()])?;
        }
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-12-03",4000,20000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        a::start_priced(&tx,&first,chrono::Utc::now(),"2026-12-03",Some(20),20000).expect("likely-affordable capped work must price the actual call, rather than reject its9000-micro uncapped share");
        let share:i64=tx.query_row("SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=1",[first.work.work_id.to_string()],|row|row.get(0))?;
        assert_eq!(share,2368,"include the complete1024-token reasoning allowance and100-micro fixed fee");
        let before=a::daily(&tx,"2026-12-03")?;
        assert!(a::start_priced(&tx,&second,chrono::Utc::now(),"2026-12-03",Some(20),20000).is_err(),"a second concurrent call cannot borrow beyond the immutable4000-micro plan cap");
        assert_eq!(a::daily(&tx,"2026-12-03")?,before,"failed concurrent start must be atomic");
        let mut billed=usage(&first,"2026-12-03",Some(0.0005),UsageOutcome::Completed);billed.contest_id=Some(contest);a::reconcile(&tx,&billed)?;
        a::start_priced(&tx,&second,chrono::Utc::now(),"2026-12-03",Some(20),20000)?;
        let after=a::daily(&tx,"2026-12-03")?;
        assert_eq!(after.spent_micros,500);assert!(after.spent_micros+after.reserved_micros<=4000);
        assert!(a::start_priced(&tx,&third,chrono::Utc::now(),"2026-12-03",Some(20),20000).is_err(),"global daily headroom cannot raise this stage's cap");
        assert_eq!(a::daily(&tx,"2026-12-03")?,after);
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|row|row.get::<_,i64>(0))?,2);
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn capped_plan_rollover_uses_only_the_new_days_available_headroom() {
    use rusqlite::params;
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let contest = ContestId::new();
    let plan = PlanId::new();
    let mut next = grant();
    next.work.trigger_event_id = event.base.id;
    next.work.max_output_tokens = Some(100);
    store.call(move|db| {
        let tx=db.transaction()?;
        tx.execute("INSERT INTO catalog VALUES ('test/model',1000000,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\",\"request\":\"0.0001\"}','[\"reasoning\"]','2026-12-03T00:00:00Z')",[])?;
        let settings=serde_json::json!({"settings":{"remainingBudgetCapMicros":4000}});
        tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active,plan_json) VALUES (?,'bass_ackwards_prd',1,1,'{}',0,?)",params![contest.to_string(),settings.to_string()])?;
        squad_store::work::insert(&tx,&next.work,&next.binding,None)?;
        next.work.contest_id=Some(contest);
        tx.execute("UPDATE work SET attempt=1,contest_id=?,scheduling_meta=json_set(scheduling_meta,'$.planId',?,'$.attemptReservationMicros',9000) WHERE work_id=?",params![contest.to_string(),plan.to_string(),next.work.work_id.to_string()])?;
        let pool=format!("plan:{plan}");
        a::reserve(&tx,&pool,None,"2026-12-03",4000,20000)?;
        tx.execute("UPDATE reservations SET plan_id=?,contest_id=? WHERE reservation_id=?",params![plan.to_string(),contest.to_string(),pool])?;
        // A different stage already used most of the next day's limit.
        tx.execute("INSERT INTO spend_daily VALUES ('2026-12-04',17000,0,0)",[])?;
        a::start_budgeted(&tx,&mut next,chrono::Utc::now(),"2026-12-04",Some(20),20000)?;
        assert_eq!(a::daily(&tx,"2026-12-03")?.reserved_micros,0);
        let balance=a::daily(&tx,"2026-12-04")?;
        assert_eq!(balance.reserved_micros,3000,"the old4000-micro pool must shrink to the new3000-micro headroom");
        assert_eq!(balance.spent_micros+balance.reserved_micros,20000);
        let share:i64=tx.query_row("SELECT amount_micros FROM reservations WHERE work_id=? AND attempt=1",[next.work.work_id.to_string()],|row|row.get(0))?;
        assert_eq!(share,2368,"the affordable call must not be refused just because the entire old pool cannot transfer");
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn ended_no_id_failures_keep_unknown_hold_until_an_authoritative_receipt() {
    for outcome in [UsageOutcome::Failed, UsageOutcome::Cancelled] {
        let store = Store::open(":memory:").unwrap();
        let grant = grant();
        store.call(move |db| {
            let tx = db.transaction()?;
            let day = "2026-12-04";
            a::reserve(&tx, "ambiguous-call", Some(grant.work.work_id), day, 500_000, 1_000_000)?;
            a::start(&tx, &grant, chrono::Utc::now(), day, 1_000_000)?;
            let record = usage(&grant, day, None, outcome.clone());
            a::reconcile(&tx, &record)?;
            a::reconcile(&tx, &record)?;
            let spend = a::daily(&tx, day)?;
            assert_eq!((spend.spent_micros, spend.reserved_micros, spend.unknown_calls),
                (0, 500_000, 1), "an absent generation ID is not a zero-cost receipt");
            let attempt: (Option<i64>, bool, bool) = tx.query_row(
                "SELECT reported_cost_micros,unresolved,ended_at IS NOT NULL FROM attempts WHERE work_id=? AND attempt=1",
                [grant.work.work_id.to_string()], |row|Ok((row.get(0)?,row.get(1)?,row.get(2)?)))?;
            assert_eq!(attempt, (None,true,true));
            assert!(a::admit(&tx,day,500_001,1_000_000).is_err(),"unknown paid work cannot fund another request");
            let receipt=usage(&grant,day,Some(0.125),outcome.clone());
            a::reconcile(&tx,&receipt)?;
            a::reconcile(&tx,&receipt)?;
            let spend=a::daily(&tx,day)?;
            assert_eq!((spend.spent_micros,spend.reserved_micros,spend.unknown_calls),(125_000,0,0));
            // An authoritative zero remains a valid idempotent correction.
            a::reconcile(&tx,&usage(&grant,day,Some(0.0),outcome))?;
            let spend=a::daily(&tx,day)?;
            assert_eq!((spend.spent_micros,spend.reserved_micros,spend.unknown_calls),(0,0,0));
            tx.commit()?; Ok(())
        }).unwrap();
    }
}

#[test]
fn lost_id_finalization_is_bounded_conservative_and_correctable() {
    let store = Store::open(":memory:").unwrap();
    let grant = grant();
    store.call(move |db| {
        let tx = db.transaction()?;
        let day = "2026-12-04";
        let now = chrono::Utc::now();
        a::reserve(&tx,"lost-id",Some(grant.work.work_id),day,500_000,1_000_000)?;
        a::start(&tx,&grant,now,day,1_000_000)?;
        let record=usage(&grant,day,None,UsageOutcome::Failed);
        a::reconcile(&tx,&record)?;
        assert!(a::finalize_lost_ids(&tx, now)?.is_empty(),"allow delayed receipts five minutes");
        let final_at=now+chrono::Duration::minutes(6);
        assert_eq!(a::finalize_lost_ids(&tx,final_at)?,vec![(grant.work.work_id,500_000)]);
        assert!(a::finalize_lost_ids(&tx,final_at)?.is_empty(),"finalization is idempotent");
        let spend=a::daily(&tx,day)?;
        assert_eq!((spend.spent_micros,spend.reserved_micros,spend.unknown_calls),(500_000,0,0));
        let evidence:(Option<i64>,Option<f64>,Option<f64>)=tx.query_row(
            "SELECT reported_cost_micros,estimated_cost_usd,json_extract(usage_json,'$.costUsd') FROM attempts WHERE work_id=?",
            [grant.work.work_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        assert_eq!(evidence,(None,Some(0.5),None),"a conservative charge is not a provider receipt");
        assert_eq!(a::budget(&tx,day,1_000_000)?.estimated_usd,0.5,"budget events disclose conservative spend estimates");
        let mut late_id = usage(&grant,day,None,UsageOutcome::Failed);
        late_id.provider_request_id=Some("late-generation".into());
        late_id.ended_at=None; // A pending account snapshot must not erase the terminal state.
        a::reconcile(&tx,&late_id)?;
        a::reconcile(&tx,&late_id)?;
        assert!(a::finalize_lost_ids(&tx,final_at)?.is_empty(),"a late ID cannot replace an existing estimate with zero");
        let resumed:(bool,Option<String>,bool)=tx.query_row("SELECT unresolved,provider_request_id,ended_at IS NOT NULL FROM attempts WHERE work_id=?",[grant.work.work_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
        assert_eq!(resumed,(false,Some("late-generation".into()),true),"late IDs are recoverable through estimated rows without reopening a settled hold");
        let spend=a::daily(&tx,day)?;
        assert_eq!((spend.spent_micros,spend.reserved_micros,spend.unknown_calls),(500_000,0,0));
        a::reconcile(&tx,&usage(&grant,day,Some(0.125),UsageOutcome::Failed))?;
        a::reconcile(&tx,&usage(&grant,day,Some(0.125),UsageOutcome::Failed))?;
        let spend=a::daily(&tx,day)?;
        assert_eq!((spend.spent_micros,spend.reserved_micros,spend.unknown_calls),(125_000,0,0));
        assert_eq!(a::budget(&tx,day,1_000_000)?.estimated_usd,0.,"an actual receipt removes the estimate marker");
        a::reconcile(&tx,&late_id)?;
        assert_eq!(a::daily(&tx,day)?.unknown_calls,0,"a stale ID cannot reopen an authoritative receipt");
        a::reconcile(&tx,&usage(&grant,day,Some(1.25),UsageOutcome::Failed))?;
        a::reconcile(&tx,&usage(&grant,day,Some(1.25),UsageOutcome::Failed))?;
        assert_eq!(a::daily(&tx,day)?.spent_micros,1_250_000,"higher corrections record reality, even beyond the daily limit");
        assert!(a::admit(&tx,day,1,1_000_000).is_err());
        tx.commit()?;Ok(())
    }).unwrap();
}

#[test]
fn conservative_settlement_retains_integer_microdollars_above_float_precision() {
    let store = Store::open(":memory:").unwrap();
    let grant = grant();
    store
        .call(move |db| {
            let day = "2026-12-04";
            let now = chrono::Utc::now();
            let amount = 9_007_199_254_740_993_i64;
            a::reserve(
                db,
                "large-lost-id",
                Some(grant.work.work_id),
                day,
                amount,
                amount,
            )?;
            a::start(db, &grant, now, day, amount)?;
            a::reconcile(db, &usage(&grant, day, None, UsageOutcome::Failed))?;
            assert_eq!(
                a::finalize_lost_ids(db, now + chrono::Duration::minutes(6))?,
                vec![(grant.work.work_id, amount)]
            );
            let settled: i64 = db.query_row(
                "SELECT settled_cost_micros FROM attempts WHERE work_id=?",
                [grant.work.work_id.to_string()],
                |row| row.get(0),
            )?;
            assert_eq!(
                settled, amount,
                "the display float is never the accounting authority"
            );
            assert_eq!(a::daily(db, day)?.spent_micros, amount);
            Ok(())
        })
        .unwrap();
}

#[test]
fn completed_and_known_id_missing_receipts_finalize_and_partial_cost_settles() {
    for known_id in [true, false] {
        let store = Store::open(":memory:").unwrap();
        let grant = grant();
        store
            .call(move |db| {
                let day = "2026-12-04";
                let now = chrono::Utc::now();
                a::reserve(
                    db,
                    "missing",
                    Some(grant.work.work_id),
                    day,
                    500_000,
                    1_000_000,
                )?;
                a::start(db, &grant, now, day, 1_000_000)?;
                let mut record = usage(&grant, day, None, UsageOutcome::Completed);
                record.usage = None;
                record.provider_request_id = known_id.then(|| "gen-missing".into());
                a::reconcile(db, &record)?;
                assert_eq!(
                    a::finalize_lost_ids(db, now + chrono::Duration::minutes(6))?,
                    vec![(grant.work.work_id, 500_000)]
                );
                assert!(a::finalize_lost_ids(db, now + chrono::Duration::minutes(7))?.is_empty());
                record
                    .provider_metadata
                    .insert("authoritative_cost_usd".into(), serde_json::json!(0.125));
                a::reconcile(db, &record)?;
                a::reconcile(db, &record)?;
                let spend = a::daily(db, day)?;
                assert_eq!(
                    (
                        spend.spent_micros,
                        spend.reserved_micros,
                        spend.unknown_calls
                    ),
                    (125_000, 0, 0)
                );
                let reported: i64 =
                    db.query_row("SELECT reported_cost_micros FROM attempts", [], |r| {
                        r.get(0)
                    })?;
                assert_eq!(reported, 125_000);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn crashed_running_attempt_finalizes_only_after_its_live_lease_expires() {
    let store = Store::open(":memory:").unwrap();
    let event = support::event(&store);
    let mut grant = grant();
    grant.work.trigger_event_id = event.base.id;
    store.call(move |db| {
        let day="2026-12-04";
        let now=chrono::Utc::now();
        squad_store::work::insert(db,&grant.work,&grant.binding,None)?;
        db.execute("UPDATE work SET status='running',attempt=1,history_through=1,lease_owner=?,lease_until=? WHERE work_id=?",rusqlite::params![serde_json::to_string(&grant.owner)?,(now+chrono::Duration::minutes(10)).to_rfc3339(),grant.work.work_id.to_string()])?;
        a::reserve(db,"crash",Some(grant.work.work_id),day,500_000,1_000_000)?;
        a::start(db,&grant,now,day,1_000_000)?;
        assert!(a::finalize_lost_ids(db,now+chrono::Duration::minutes(6))?.is_empty(),"future lease protects genuinely running work");
        assert_eq!(a::finalize_lost_ids(db,now+chrono::Duration::minutes(11))?,vec![(grant.work.work_id,500_000)],"stale running status cannot strand a hold after a crash");
        assert_eq!(a::daily(db,day)?.spent_micros,500_000);
        Ok(())
    }).unwrap();
}
