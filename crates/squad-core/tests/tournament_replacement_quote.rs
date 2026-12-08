//! The core caller inherits the remaining quote across physical replacement IDs.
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
fn replacement_chain_keeps_known_and_unknown_charges_inside_the_original_quote() {
    let store = Store::open(":memory:").unwrap();
    let mut first = grant();
    first.work.max_output_tokens = Some(128);
    let mut second = first.clone();
    second.work.work_id = WorkId::new();
    second.work.message_id = MessageId::new();
    second.binding.model = Text::new("test/second").unwrap();
    let third = ExecutorBinding {
        model: Text::new("test/third").unwrap(),
        effort: ReasoningEffort::Low,
    };
    store.call(move|db|{
        let tx=db.transaction()?;
        for model in ["test/second","test/third"] {
            tx.execute("INSERT INTO catalog VALUES (?,100000,8192,'{\"prompt\":\"0\",\"completion\":\"0\",\"request\":\"0.5\"}','[]','2026-12-04T00:00:00Z')",[model])?;
        }
        // The accepted two-call fallback maximum is 2 * 500000 micros. A
        // fresh physical ID does not constitute another accepted quote.
        let day="2026-12-04";let unit=500_000;let accepted=2*unit;
        a::reserve(&tx,"first",Some(first.work.work_id),day,unit,20_000_000)?;
        a::start(&tx,&first,chrono::Utc::now(),day,20_000_000)?;
        a::reconcile(&tx,&usage(&first,day,Some(0.1),UsageOutcome::Failed))?;
        let inherited=a::replacement_budget(&tx,&first.work,&first.binding,&second.binding,Some(unit),None)?.expect("the first replacement fits the accepted remaining balance");
        assert_eq!(inherited,900_000);
        a::reserve(&tx,"second",Some(second.work.work_id),day,inherited,20_000_000)?;
        a::start(&tx,&second,chrono::Utc::now(),day,20_000_000)?;
        assert_eq!(a::replacement_budget(&tx,&second.work,&second.binding,&third,Some(unit),Some(inherited))?,None,"an unknown started replacement cannot mint fresh quote authority");
        a::reconcile(&tx,&usage(&second,day,Some(0.4),UsageOutcome::Failed))?;
        assert_eq!(a::replacement_budget(&tx,&second.work,&second.binding,&third,Some(unit),Some(inherited))?,Some(500_000),"a next call may fit exactly inside the original maximum");
        a::reconcile(&tx,&usage(&second,day,Some(0.400001),UsageOutcome::Failed))?;
        assert_eq!(a::replacement_budget(&tx,&second.work,&second.binding,&third,Some(unit),Some(inherited))?,None,"known earlier charges leave too little for the next bounded call");
        assert_eq!(a::daily(&tx,day)?.spent_micros,500_001);
        assert!(a::daily(&tx,day)?.spent_micros+a::daily(&tx,day)?.reserved_micros<=accepted);
        assert_eq!(tx.query_row("SELECT COUNT(*) FROM attempts",[],|r|r.get::<_,i64>(0))?,2,"no third provider start was authorized");
        Ok(())
    }).unwrap();
}
