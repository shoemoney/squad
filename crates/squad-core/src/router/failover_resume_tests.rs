//! Native committed quota-pause regressions.
use super::*;
use serde_json::json;
use squad_store::Store;

fn binding() -> ExecutorBinding {
    ExecutorBinding {
        model: Text::new("fixture/model:free").unwrap(),
        effort: ReasoningEffort::Low,
    }
}

fn quota_failure(work: &Work) -> ErrorPayload {
    let mut error = super::super::error(ErrorCode::RATE_LIMITED, "Daily free quota exhausted");
    error.work_id = Some(work.work_id);
    error.contest_id = work.contest_id;
    error.case_id = work.case_id;
    error.provider_status = Some(429);
    error.provider_message = Some(json!({"error":{"message":"Daily free quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":(chrono::Utc::now()+chrono::Duration::hours(12)).timestamp_millis()}}}).to_string());
    error
}

fn pause(store: &Store, grant: ExecutionGrant) -> Result<squad_store::commit::CommitOutcome> {
    super::super::executor::failed(
        store,
        grant.owner,
        grant.work.work_id,
        grant.work.attempt,
        grant.fence,
        grant.epoch,
        quota_failure(&grant.work),
        None,
    )
}

fn complete_answer(router: &mut super::super::Router, grant: ExecutionGrant, text: &str) {
    let work = &grant.work;
    let output = EnvelopePayload::AgentReply(Completion {
        completed: CompletedGeneration {
            generation: GenerationIdentity {
                message_id: work.message_id,
                work_id: work.work_id,
                trigger_event_id: work.trigger_event_id,
                attempt: work.attempt,
            },
            model: grant.binding.model.clone(),
            finish_reason: FinishReason::Stop,
            usage: None,
        },
        in_reply_to_message_id: work.in_reply_to_message_id.unwrap(),
        content: text.into(),
    });
    router
        .process(
            Request::Internal(InternalRequest::Executor(ExecutorRequest::Result {
                work_id: work.work_id,
                attempt: work.attempt,
                fence: grant.fence,
                epoch: grant.epoch,
                output,
            })),
            Some(grant.owner),
        )
        .unwrap();
}

#[test]
fn quota_replacement_keeps_question_first_collecting_until_resumed_answer() {
    let store = Store::open(":memory:").unwrap();
    let bindings = BTreeMap::from([("alice".into(), binding()), ("bob".into(), binding())]);
    let collection_bindings = bindings.clone();
    let (alice,bob) = store.call(move |db| {
        let mut fixture = None;
        let fixture_id = EventId::new();
        squad_store::commit::commit(db, fixture_id, "fixture", "collection", |tx, group| {
        tx.execute("INSERT INTO catalog VALUES ('fixture/model:free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
        let question = "Which design is more reliable?";
        let request_id = EventId::new();
        super::super::picks::collect(tx,group,request_id,UserMessageInput {tournament_entry_tokens:None,message_id:request_id.to_string().parse().unwrap(),text:Text::new(question).unwrap(),quote:None,reply_to:None},ParsedInput::QuestionFirst {input:parser::ConversationalInput {raw:question.into(),quote:vec![],variable_updates:vec![]},mode:parser::QuestionFirstMode::Debate,candidates:vec!["alice".parse().unwrap(),"bob".parse().unwrap()],question:question.into(),rounds:1,judge_requested:true},&collection_bindings,false)?;
        let mut grants = vec![];
        for nick in ["alice","bob"] {
            let id:String=tx.query_row("SELECT work_id FROM contest_answers WHERE nick=?",[nick],|r|r.get(0))?;
            let id=id.parse().unwrap();
            let owner=ExecutorKey::Member(nick.parse().unwrap());
            let grant=squad_store::leases::claim(&tx,id,&owner,group.accepted_at,None)?.unwrap();
            grants.push(grant);
        }
        fixture = Some((grants.remove(0),grants.remove(0)));
        Ok(group.accepted(fixture_id))
        })?;
        Ok(fixture.unwrap())
    }).unwrap();
    // Both calls started before Alice exhausts the account's daily quota.
    for grant in [&alice, &bob] {
        super::super::executor::start(
            &store,
            grant.owner.clone(),
            grant.work.work_id,
            grant.work.attempt,
            grant.fence,
            Some(32),
            1_000_000,
        )
        .unwrap();
    }
    let old_id = alice.work.work_id;
    let contest = alice.work.contest_id.unwrap();
    pause(&store, alice).unwrap();
    let mut router = super::super::Router::new(
        store.clone(),
        vec!["alice".parse().unwrap(), "bob".parse().unwrap()],
        bindings,
        1_000_000,
    )
    .unwrap();
    complete_answer(&mut router, bob, "Bob's retained answer");
    let replacement = store
        .call(move |db| {
            let state: String = db.query_row(
                "SELECT json_extract(state_json,'$.state') FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                state, "COLLECTING_ANSWERS",
                "Bob finishing must not settle Alice's superseded quota failure"
            );
            let (next, outcome): (String, String) = db.query_row(
                "SELECT work_id,outcome FROM contest_answers WHERE contest_id=? AND nick='alice'",
                [contest.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            assert_ne!(next, old_id.to_string());
            assert_eq!(outcome, "pending");
            Ok(next.parse::<WorkId>().unwrap())
        })
        .unwrap();
    // Expire the persisted reset while retaining the exact queued replacement.
    let resumed=store.call(move |db| {
        let tx=db.transaction()?;
        let past=(chrono::Utc::now()-chrono::Duration::hours(1)).timestamp_millis();
        tx.execute("UPDATE work SET error_json=json_set(error_json,'$.providerMessage',?) WHERE work_id=?",params![json!({"error":{"message":"Daily free quota exhausted","metadata":{"limit_source":"openrouter_free_tier_daily","quota_reset_ms":past}}}).to_string(),old_id.to_string()])?;
        let owner=ExecutorKey::Member("alice".parse().unwrap());
        let grant=squad_store::leases::claim(&tx,replacement,&owner,chrono::Utc::now(),None)?.expect("replacement must be claimable after reset");
        tx.commit()?;
        Ok(grant)
    }).unwrap();
    super::super::executor::start(
        &store,
        resumed.owner.clone(),
        resumed.work.work_id,
        resumed.work.attempt,
        resumed.fence,
        Some(32),
        1_000_000,
    )
    .unwrap();
    let resumed_message = resumed.work.message_id;
    complete_answer(&mut router, resumed, "Alice's resumed answer");
    store
        .call(move |db| {
            let raw: String = db.query_row(
                "SELECT state_json FROM contests WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            let state: ContestSelectionState = serde_json::from_str(&raw)?;
            assert_eq!(state.state, ContestSelectionStatus::AwaitingPick);
            assert_eq!(state.answers.len(), 2);
            let alice = state
                .answers
                .iter()
                .find(|answer| answer.nick.as_str() == "alice")
                .unwrap();
            assert_eq!(alice.message_id, resumed_message);
            assert_eq!(alice.text, "Alice's resumed answer");
            assert_eq!(
                state
                    .answers
                    .iter()
                    .find(|answer| answer.nick.as_str() == "bob")
                    .unwrap()
                    .text,
                "Bob's retained answer"
            );
            let eligible: String = db.query_row(
                "SELECT eligible_json FROM contest_picks WHERE contest_id=?",
                [contest.to_string()],
                |r| r.get(0),
            )?;
            assert_eq!(
                serde_json::from_str::<Vec<String>>(&eligible)?,
                vec!["alice", "bob"]
            );
            Ok(())
        })
        .unwrap();
}
