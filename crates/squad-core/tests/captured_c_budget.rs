//! Session C's retained source, exact public prices and numeric billing receipts.
use squad_protocol::*;
use squad_store::Store;
use std::collections::BTreeMap;
#[test]
fn captured_c_likely_affordable_prd_is_admitted_with_a_hard_remaining_cap() {
    let captured: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/captured-c-costs.json")).unwrap();
    assert_eq!(captured["goal"].as_str().unwrap().len(), 83238);
    assert_eq!(captured["observedPrdAttemptCostMicros"], 95054);
    assert_eq!(captured["quoted"]["reservedUsd"], 36.657474);
    assert_eq!(captured["quoted"]["remainingUsd"], 4.318447);
    let dir = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(dir.path().join("data")),
        working_dir: dir.path().into(),
        config_dir: Some(dir.path().join("config")),
        default_data_dir: dir.path().join("data"),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fixture-key".into())]),
    )
    .unwrap();
    let bindings: BTreeMap<String, ExecutorBinding> =
        serde_json::from_value(captured["bindings"].clone()).unwrap();
    let roster: Vec<MemberNick> = serde_json::from_value(captured["participants"].clone()).unwrap();
    config.agents = roster
        .iter()
        .map(|nick| config::AgentConfig {
            nick: nick.clone(),
            model: bindings[nick.as_str()].model.to_string(),
            persona: String::new(),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = bindings["judge"].model.to_string();
    config.budget.daily_max_usd = 5.;
    let store = Store::open(dir.path().join("state.db")).unwrap();
    let source_event = EventId::new();
    let request = EventId::new();
    let fixture = captured.clone();
    let source_roster = roster.clone();
    store.commit(request,"captured-c-fixture".into(),request.to_string(),move |tx,group| {
        for model in fixture["catalog"].as_array().unwrap() {
            tx.execute("INSERT INTO catalog VALUES(?,?,?,?,?,?)",rusqlite::params![model["id"].as_str().unwrap(),model["context"].as_i64().unwrap(),model["outputLimit"].as_i64().unwrap(),model["pricing"].to_string(),model["supported"].to_string(),"2026-12-03T00:00:00Z"])?;
        }
        let day=chrono::Local::now().format("%Y-%m-%d").to_string();
        tx.execute("INSERT INTO spend_daily VALUES(?,681553,0,0)",[day])?;
        group.push(tx,ProducerEnvelope{base:EnvelopeBase{version:1,id:source_event,room_id:MainRoom::Main,correlation_id:request,causation_id:None,sender:Actor::System,recipients:vec![Recipient::Me],created_at:group.accepted_at},content:EnvelopePayload::BassAckwardsPrdSetup(ContestSetup{contest_id:ContestId::new(),kind:ContestKind::BassAckwardsPrd,script_version:Text::new("captured-c").unwrap(),participants:source_roster,source_event_ids:vec![],settings:serde_json::json!({"endResult":fixture["goal"],"today":fixture["today"],"variableUpdates":[]})})})?;
        Ok(group.accepted(request))
    }).unwrap();
    let mut router =
        squad_core::router::Router::new(store.clone(), roster.clone(), bindings, 5_000_000)
            .unwrap();
    router.engine_config = Some(config);
    let source = SavedFollowup {
        mode: FollowupMode::Prd,
        question: source_event,
        plan: None,
        final_entries: vec![],
        findings: vec![],
        participants: roster.clone(),
        leader: Some(roster[0].clone()),
        summary: false,
        prd_staged: false,
        prd_free_roster: false,
    };
    let outcome = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap();
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = outcome.result
    else {
        panic!(
            "captured affordable source must receive a capped quote before any provider call: {:?}",
            outcome.result
        )
    };
    assert!(
        plan.estimate.estimated_usd < 4.318447,
        "likely cost must use a calibrated forecast, not label the byte/output ceiling as likely"
    );
    assert_eq!(plan.settings["remainingBudgetCapMicros"], 4318447);
    assert!(
        plan.settings["worstCaseUsd"].as_f64().unwrap() > plan.estimate.reserved_usd,
        "uncapped worst case must remain disclosed"
    );
    assert!((plan.estimate.reserved_usd - 4.318447).abs() < 0.000001);
    assert!(
        plan.warning
            .as_ref()
            .is_some_and(|warning| warning.as_str().to_lowercase().contains("cap"))
    );
    store
        .call(|db| {
            for table in ["work", "attempts", "reservations"] {
                let count: i64 =
                    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                        row.get(0)
                    })?;
                assert_eq!(count, 0, "capped quote still needs explicit admission");
            }
            Ok(())
        })
        .unwrap();
}
