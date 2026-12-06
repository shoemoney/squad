mod support;
use rusqlite::params;
use squad_protocol::*;
use squad_store::contest_steps;
use squad_store::{Store, negotiate};
#[test]
fn private_maps_are_immutable_and_clear_cascades_invocations() {
    let store = Store::open(":memory:").unwrap();
    let c = ContestId::new();
    store.call(move|db|{db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'negotiate',1,1,'{}',0)",[c.to_string()])?;negotiate::put(db,c,"ballot:a",&serde_json::json!({"D1":"b","D2":"c"}))?;assert!(negotiate::put(db,c,"ballot:a",&serde_json::json!({"D1":"c","D2":"b"})).is_err());assert_eq!(negotiate::get(db,c,"ballot:a")?["D1"],"b");assert!(negotiate::get(db,c,"ballot:b").is_err());let tx=db.transaction()?;squad_store::clear::content(&tx)?;tx.commit()?;assert!(negotiate::get(db,c,"ballot:a").is_err());Ok(())}).unwrap();
}

// Mode-owned coverage uses valid anonymous history metadata. The shared scaffold
// fixture still uses {}, which fails when a real Negotiate schema enables provenance.
fn visibility_fixture() -> (Store, Work, EventId) {
    let store = Store::open(":memory:").unwrap();
    let source = support::event(&store);
    let event = source.base.id;
    let contest = ContestId::new();
    let step = StepId::new();
    let nick: Nick = "a".parse().unwrap();
    let work = Work {
        work_id: WorkId::new(),
        message_id: MessageId::new(),
        in_reply_to_message_id: None,
        kind: WorkKind::NegotiateMap,
        target: Target::Member(nick.clone()),
        context_id: ContextId(format!("contest:{contest}:{step}:{nick}")),
        trigger_event_id: event,
        history_through: HistoryPosition::new(1).unwrap(),
        attempt: 1,
        debate_id: None,
        round: None,
        replay: None,
        case_id: None,
        prompt_ref: Some(PromptRef {
            template_id: Text::new("negotiate.map").unwrap(),
            pack_version: Text::new("1.0.0").unwrap(),
            template_hash: Text::new("fixture").unwrap(),
        }),
        max_output_tokens: None,
        contest_id: Some(contest),
        step_id: Some(step),
    };
    let w = work.clone();
    store.call(move|db|{
 db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES(?,'negotiate',1,1,'{}',0)",[contest.to_string()])?;
 let frozen=ContestStep{contest_id:contest,step_id:step,ordinal:1,script_version:Text::new("v1").unwrap(),move_name:ContestMove::Fanout,inputs:vec![event],assignments:vec![ContestAssignment{target:w.target.clone(),context_id:w.context_id.clone(),payload_refs:vec![event],work_id:Some(w.work_id)}]};
 contest_steps::insert(db,&frozen,source.commit.seq)?;
 db.execute("INSERT INTO history(pos,context_id,event_seq,origin_event_id,projection_key,role,content,meta) VALUES(1,?,1,?,'fixture','user','input','{\"anonymous\":true}')",params![w.context_id.0,event.to_string()])?;
 let plan=ContestPreflight{contest_id:contest,kind:ContestKind::Negotiate,plan_id:PlanId::new(),expires_at:chrono::Utc::now(),estimate:DebateEstimate{estimated_usd:1.0,reserved_usd:2.0,remaining_usd:10.0,model_calls:1},participants:vec!["a".parse().unwrap()],confirmation_required:false,warning:None,settings:serde_json::json!({"reservedAttempts":2,"attemptShares":{"negotiate.map":1_000_000}})};
 db.execute("UPDATE contests SET plan_json=? WHERE contest_id=?",params![serde_json::to_string(&plan)?,contest.to_string()])?;
 squad_store::work::insert(db,&w,&ExecutorBinding{model:Text::new("test/model").unwrap(),effort:ReasoningEffort::Low},None)?;
 contest_steps::attach_work(db,step,&w)?;
 db.execute("UPDATE work SET status='running',attempt=1,history_through=1,lease_owner=?,lease_until='2099-01-01T00:00:00Z' WHERE work_id=?",params![serde_json::to_string(&ExecutorKey::Member("a".parse().unwrap()))?,w.work_id.to_string()])?;
 assert_eq!(db.query_row("SELECT json_extract(scheduling_meta,'$.attemptReservationMicros') FROM work WHERE work_id=?",[w.work_id.to_string()],|r|r.get::<_,i64>(0))?,1_000_000);
 db.execute("INSERT INTO contest_artifacts VALUES(1,?,?,'negotiate','negotiate.map',0,'system','members','[\"a\"]','{\"body\":\"private\"}')",params![contest.to_string(),step.to_string()])?;
 Ok(())}).unwrap();
    (store, work, event)
}
#[test]
fn invocation_is_bound_to_assignment_not_caller_selected_recipient() {
    let (store, work, _) = visibility_fixture();
    let w = work.clone();
    store.call(move |db| {
        db.execute("INSERT INTO negotiate_inputs VALUES (?,?)",params![w.work_id.to_string(),serde_json::json!({"data":{"publicScenario":"Public","hiddenBrief":{"persona":"ONE_RECIPIENT_ONLY"}}}).to_string()])?;
        assert_eq!(negotiate::invocation_for(db,&w)?["data"]["hiddenBrief"]["persona"],"ONE_RECIPIENT_ONLY");
        let mut forged=w.clone();forged.target=Target::Member("b".parse().unwrap());
        assert!(negotiate::invocation_for(db,&forged).is_err());
        forged=w.clone();forged.context_id=ContextId("ordinary:a".into());assert!(negotiate::invocation_for(db,&forged).is_err());
        forged=w.clone();forged.step_id=Some(StepId::new());assert!(negotiate::invocation_for(db,&forged).is_err());
        Ok(())
    }).unwrap();
}

#[test]
fn private_table_journal_round_trips_and_clear_removes_it() {
    let store = Store::open(":memory:").unwrap();
    let c = ContestId::new();
    store.call(move|db|{
        db.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,active) VALUES (?,'negotiate',1,1,'{}',0)",[c.to_string()])?;
        let value=serde_json::json!([{"table":2,"round":3,"counterpart":"private","outcome":"no_deal"}]);
        negotiate::journal(db,c,"tables",&value)?;assert_eq!(negotiate::read_journal(db,c,"tables")?,value);
        let tx=db.transaction()?;squad_store::clear::content(&tx)?;tx.commit()?;
        assert!(negotiate::read_journal(db,c,"tables").is_err());Ok(())
    }).unwrap();
}
