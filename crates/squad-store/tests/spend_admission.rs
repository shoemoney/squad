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
