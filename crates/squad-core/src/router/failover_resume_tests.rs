//! Native committed quota-pause regressions.
use super::*;
use serde_json::json;
use squad_store::{Store, commit::CommitGroup};

pub(super) fn binding() -> ExecutorBinding {
    ExecutorBinding {
        model: Text::new("fixture/model:free").unwrap(),
        effort: ReasoningEffort::Low,
    }
}

pub(super) fn source(
    tx: &rusqlite::Transaction<'_>,
    group: &mut CommitGroup,
) -> Result<(EventId, Cursor)> {
    let id = EventId::new();
    let mut event = super::super::envelope(
        id,
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::SystemNotice(SystemNotice {
            code: Text::new("FIXTURE").unwrap(),
            text: Text::new("Frozen admitted material").unwrap(),
            work_id: None,
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    );
    event.base.id = id;
    let seq = group.push(tx, event)?;
    Ok((id, seq))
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

#[test]
fn quota_pause_commits_native_blow_it_up_ruling_without_inventing_fallback() {
    for participant_fallback in [false, true] {
        let store = Store::open(":memory:").unwrap();
        let (grant, original_input) = store.call(move |db| {
            let mut fixture = None;
            let fixture_id = EventId::new();
            squad_store::commit::commit(db, fixture_id, "fixture", "ruling", |tx, group| {
            let (trigger, seq) = source(tx, group)?;
            let contest = ContestId::new();
            let step = StepId::new();
            let case = CaseId::new();
            let state = BlowItUpState { contest_id: contest, state_version: 1, state: BlowItUpStatus::Ruling, step_id: Some(step), round: 0, artifact_event_ids: vec![], terminal_reason: None };
            let plan = json!({"contestId":contest,"kind":"blow_it_up","planId":PlanId::new(),"expiresAt":group.accepted_at,"estimate":{"estimatedUsd":0,"reservedUsd":0,"remainingUsd":10,"modelCalls":7},"participants":["alice","bob","carol"],"confirmationRequired":false,"settings":{"planWords":1200,"tokens":[],"reservedAttempts":15}});
            tx.execute("INSERT INTO contests(contest_id,kind,epoch,state_version,state_json,plan_json,active) VALUES (?,'blow_it_up',1,1,?,?,1)", params![contest.to_string(), serde_json::to_string(&state)?,plan.to_string()])?;
            let setup = json!({"contestId":contest,"target":"All requests are accepted without authentication.","scope":"Access control","participants":["alice","bob","carol"],"lenses":{"alice":"outside attacker","bob":"operator error and operations failure","carol":"dependency and supply-chain failure"},"sourceEventIds":[trigger]});
            tx.execute("INSERT INTO blow_it_up_runs(contest_id,setup_json,pool_json,tally_json) VALUES (?,?,?,?)",params![contest.to_string(),setup.to_string(),json!({"vectors":[{"vectorId":"v1","title":"Unauthenticated access","targetQuote":"All requests are accepted without authentication.","exploit":"An outsider submits requests","severity":"high","likelihood":"likely","blastRadius":"Stored data","addition":false}],"provenance":[{"vectorId":"v1","attacker":"bob","localId":"a","addition":false}]}).to_string(),json!({"vectors":[{"vectorId":"v1","accepted":1,"falsePositive":0,"weak":0,"status":"standing"}]}).to_string()])?;
            squad_store::blow_it_up::ballot(tx,contest,"carol","challenge",&json!({"verdicts":[{"vectorId":"v1","verdict":"holds","reason":"Authentication is absent","duplicateOf":null,"defeatingQuote":null}],"additions":[]}),seq)?;
            if participant_fallback {
                tx.execute("INSERT INTO contest_private_maps VALUES (?,'blow_it_up.fallback',?)",params![contest.to_string(),json!({"member":"alice","binding":binding()}).to_string()])?;
            }
            squad_store::blow_it_up::setup(tx,contest)?.validate().unwrap();
            state.validate().unwrap();
            let data = super::super::blow_it_up::stage_input(tx,&state,&Target::Judge)?;
            let context = ContextId(format!("judge:{case}"));
            tx.execute("INSERT INTO cases(case_id,context_id,epoch,contest_id,judge_model,material_json,opened_event_seq,state_json) VALUES (?,?,1,?,'fixture/model:free','{}',?,'{}')",params![case.to_string(),context.0,contest.to_string(),seq.get()])?;
            let work = Work {work_id:WorkId::new(),message_id:MessageId::new(),in_reply_to_message_id:None,kind:WorkKind::BlowItUpRule,target:Target::Judge,context_id:context.clone(),trigger_event_id:trigger,history_through:HistoryPosition::new(1).unwrap(),attempt:1,debate_id:None,round:None,replay:None,case_id:Some(case),prompt_ref:Some(PromptRef {template_id:Text::new("blow_it_up.rule").unwrap(),pack_version:Text::new("1.0.0").unwrap(),template_hash:Text::new("frozen").unwrap()}),max_output_tokens:Some(2048),contest_id:Some(contest),step_id:Some(step)};
            let event = squad_store::events::at(tx,seq.get())?;
            squad_store::history::project(tx,&squad_store::history::attributed(&event,context.clone(),"fixture",HistoryRole::User,None,data.to_string())?)?;
            squad_store::contest_steps::insert(tx,&ContestStep {contest_id:contest,step_id:step,ordinal:3,script_version:Text::new("fixture").unwrap(),move_name:ContestMove::Judge,inputs:vec![],assignments:vec![ContestAssignment {target:Target::Judge,context_id:context,payload_refs:vec![],work_id:Some(work.work_id)}]},seq)?;
            tx.execute("INSERT INTO catalog VALUES ('fixture/model:free',1000000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",[group.accepted_at.to_rfc3339()])?;
            squad_store::work::insert(tx,&work,&binding(),None)?;
            squad_store::contest_steps::attach_work(tx,step,&work)?;
            if participant_fallback {
                tx.execute("UPDATE work SET scheduling_meta=json_set(scheduling_meta,'$.fallbackData',json(?)) WHERE work_id=?",params![data.to_string(),work.work_id.to_string()])?;
            }
            let grant = squad_store::leases::claim(tx,work.work_id,&squad_store::work::owner(&work)?,group.accepted_at,None)?.unwrap();
            fixture = Some((grant, data));
            Ok(group.accepted(fixture_id))
            })?;
            Ok(fixture.unwrap())
        }).unwrap();
        let old = grant.work.clone();
        pause(&store, grant)
            .expect("quota pause must commit through the real executor failure path");
        store.call(move |db| {
            let next:String = db.query_row("SELECT json_extract(scheduling_meta,'$.replacedBy') FROM work WHERE work_id=?",[old.work_id.to_string()],|r|r.get(0))?;
            let (replacement, resumed_binding)=squad_store::work::template(db,next.parse().unwrap())?.unwrap();
            assert_eq!(resumed_binding,binding());
            assert_eq!(replacement.target,old.target);
            assert_eq!(replacement.history_through,old.history_through);
            let frozen:Option<String>=db.query_row("SELECT json_extract(scheduling_meta,'$.fallbackData') FROM work WHERE work_id=?",[replacement.work_id.to_string()],|r|r.get(0))?;
            assert_eq!(frozen.map(|raw|serde_json::from_str::<serde_json::Value>(&raw).unwrap()),participant_fallback.then(||original_input.clone()));
            assert_eq!(squad_store::work::record(db,replacement.work_id)?.unwrap().status,WorkStatus::Queued);
            assert!(squad_store::free_quota::active(db,chrono::Utc::now())?.is_some());
            assert!(squad_store::free_quota::blocked(db,binding().model.as_str(),chrono::Utc::now())?);
            assert_eq!(db.query_row("SELECT COUNT(*) FROM work WHERE status='queued' AND contest_id=?",[old.contest_id.unwrap().to_string()],|r|r.get::<_,i64>(0))?,1);
            assert_eq!(squad_store::work::record(db,old.work_id)?.unwrap().status,WorkStatus::Failed);
            let fallback:Option<String> = db.query_row("SELECT json_extract(map_json,'$.member') FROM contest_private_maps WHERE contest_id=? AND scope_key='blow_it_up.fallback'",[old.contest_id.unwrap().to_string()],|r|r.get(0)).optional()?;
            assert_eq!(fallback,participant_fallback.then(||"alice".to_owned()));
            let state=super::super::blow_it_up::load_state(db,old.contest_id.unwrap())?;
            assert_eq!(super::super::blow_it_up::stage_input(db,&state,&Target::Judge)?,original_input);
            let reset = squad_store::free_quota::active(db,chrono::Utc::now())?.unwrap();
            assert!(squad_store::leases::eligible_at(db,reset+chrono::Duration::seconds(1))?.iter().any(|work|work.work_id==replacement.work_id));
            Ok(())
        }).unwrap();
    }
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
            let grant=squad_store::leases::claim(tx,id,&owner,group.accepted_at,None)?.unwrap();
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
