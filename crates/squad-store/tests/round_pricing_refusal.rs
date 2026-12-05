mod support;
use rusqlite::params;
use squad_protocol::*;
use squad_store::{Store, StoreError};

#[test]
fn pricing_refusal_preserves_original_recovery_and_cannot_score_or_advance_round() {
    for attempt in [1, u32::from(constants::ROUND_JUDGE_ATTEMPTS)] {
        let store = Store::open(":memory:").unwrap();
        let source = support::event(&store);
        store.call(move |db| {
            let contest = ContestId::new();
            let case = CaseId::new();
            let state = DebateState { debate_id: contest, state: DebateStatus::RoundRunning,
                debaters: ["alice".parse().unwrap(), "bob".parse().unwrap()], round: 1,
                total_rounds: 2, judge_model: "test/judge".into(), judge_requested: true,
                state_version: 1, terminal_reason: None, case_id: Some(case), case_ids: vec![case] };
            squad_store::contests::save_debate(db, &state, None, source.commit.seq)?;
            db.execute("INSERT INTO cases VALUES (?1,?2,1,?3,'test/judge','{}',1,NULL,'{}')",
                params![case.to_string(), format!("judge:{case}"), contest.to_string()])?;
            let context = ContextId(format!("judge:{case}"));
            let boundary = squad_store::history::project(db, &squad_store::history::attributed(&source,context.clone(),"case.material",HistoryRole::User,None,"retained case material".into()).unwrap())?.unwrap();
            let work = Work { work_id: WorkId::new(), message_id: MessageId::new(),
                in_reply_to_message_id: None, kind: WorkKind::JudgeRound, target: Target::Judge,
                context_id: context, trigger_event_id: source.base.id,
                history_through: boundary, attempt,
                debate_id: Some(contest), round: Some(1), replay: None, case_id: Some(case),
                prompt_ref: Some(PromptRef {template_id: Text::new("judge.round.md").unwrap(),
                    pack_version: Text::new("fixture").unwrap(), template_hash: Text::new("hash").unwrap()}),
                max_output_tokens: Some(512), contest_id: Some(contest), step_id: None };
            squad_store::work::insert(db, &work, &ExecutorBinding {
                model: Text::new("test/judge").unwrap(), effort: ReasoningEffort::Low }, None)?;
            let refusal: ErrorPayload = serde_json::from_value(serde_json::json!({
                "code":"COST_UNKNOWN", "text":"Saved step is above its approved share; no provider call was started.",
                "retryable":false,"workId":work.work_id,"caseId":case,"debateId":contest,
                "recovery":{"options":[
                    {"key":"1","label":"Review a fresh quote","selected":true,"action":"edit"},
                    {"key":"2","label":"Choose different models","selected":false,"action":"models"},
                    {"key":"Esc","label":"Cancel; keep the draft","selected":false,"action":"cancel"}],"details":null}
            }))?;
            db.execute("UPDATE work SET status='failed',runnable=0,attempt=?,error_json=? WHERE work_id=?",
                params![attempt, serde_json::to_string(&refusal)?, work.work_id.to_string()])?;
            let score = DebateRoundScore {debate_id: contest, case_id: case, round: 1, scores: None,
                tally: state.debaters.iter().cloned().map(|nick| (nick,0)).collect(),
                reason: Some(Text::new("unscored").unwrap())};
            let error = squad_store::round_scores::insert(db,&work,&score,source.commit.seq)
                .expect_err("a pricing refusal cannot become an unscored round");
            assert_eq!(error.domain_code(),Some(ErrorCode::COST_UNKNOWN),"attempt {attempt}");
            let StoreError::Refusal(original) = error else {panic!("preserve the complete original recovery payload")};
            assert_eq!(serde_json::to_value(*original)?,serde_json::to_value(&refusal)?);
            assert_eq!(db.query_row("SELECT COUNT(*) FROM round_scores",[],|r|r.get::<_,i64>(0))?,0);
            assert_eq!(squad_store::contests::debate(db,contest)?,state,"the round must not advance");
            let saved=squad_store::work::record(db,work.work_id)?.unwrap();
            assert_eq!(saved.status,WorkStatus::Failed);
            assert_eq!(db.query_row("SELECT completed_event_seq FROM work WHERE work_id=?",[work.work_id.to_string()],|r|r.get::<_,Option<i64>>(0))?,None,"no unscored completion receipt may be attached");
            Ok(())
        }).unwrap();
    }
}
