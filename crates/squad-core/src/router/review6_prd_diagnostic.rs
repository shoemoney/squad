//! Exhaustively generate offline failure menus and execute their Enter default.
use crate::router::Router;
use squad_protocol::*;
use std::collections::BTreeMap;

fn fixture(
    context: i64,
    members: usize,
    budget: i64,
    large: bool,
) -> (Router, SavedFollowup, tempfile::TempDir) {
    let root = tempfile::tempdir().unwrap();
    let config = SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: Some(root.path().join("data")),
            working_dir: root.path().into(),
            config_dir: None,
            default_data_dir: root.path().join("data"),
        },
        &BTreeMap::from([
            ("OPENROUTER_API_KEY".into(), "fixture-key".into()),
            (
                "SQUAD_DAILY_MAX_USD".into(),
                (budget as f64 / 1e6).to_string(),
            ),
        ]),
    )
    .unwrap();
    let store = squad_store::Store::open(":memory:").unwrap();
    let roster: Vec<MemberNick> = (0..members)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let bindings: BTreeMap<_, _> = roster
        .iter()
        .map(|n| {
            (
                n.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{n}")).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new("fixture/judge").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    let models = bindings.clone();
    let (question,plan)=store.call(move |db| {
        let tx=db.transaction()?;
        let mut g=squad_store::commit::CommitGroup::speculative(&tx)?;
        let mut question=crate::router::envelope(EventId::new(),Actor::Me,vec![Recipient::Me],EnvelopePayload::UserMessage(UserMessage{input:UserMessageInput{message_id:MessageId::new(),text:Text::new("Synthetic offline service").unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},body:"Synthetic offline service".into(),resolved_quotes:vec![],contest_id:Some(ContestId::new()),case_id:None,debate_id:None}));
        if let EnvelopePayload::UserMessage(m)=&question.content { question.base.id=m.input.message_id.to_string().parse().unwrap(); }
        let q=question.base.id;
        g.push(&tx,question)?;
        let plan=crate::router::envelope(EventId::new(),Actor::System,vec![Recipient::Me],EnvelopePayload::ContestReport(ContestReport{contest_id:ContestId::new(),step_id:StepId::new(),artifact_event_ids:vec![],skipped_work_ids:vec![],data:serde_json::json!({"body":if large {"Bound demand. ".repeat(40_000)} else {"Bound demand. ".into()}})}));
        let p=plan.base.id;
        g.push(&tx,plan)?;
        for (nick,binding) in models {
            let length=if nick=="member0" {context} else {2_000_000};
            tx.execute("INSERT INTO catalog VALUES (?, ?,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)",rusqlite::params![binding.model.as_str(),length,chrono::Utc::now().to_rfc3339()])?;
        }
        tx.execute("UPDATE room_meta SET next_event_seq=3",[])?;
        tx.execute("UPDATE events SET commit_size=2",[])?;
        tx.commit()?;
        Ok((q,p))
    }).unwrap();
    let mut router = Router::new(store, roster.clone(), bindings, budget).unwrap();
    router.engine_config = Some(config);
    (
        router,
        SavedFollowup {
            prd_staged: false,
            prd_free_roster: false,
            mode: FollowupMode::Prd,
            question,
            plan: Some(plan),
            final_entries: vec![],
            findings: vec![],
            participants: roster,
            leader: None,
            summary: false,
        },
        root,
    )
}

#[test]
fn diagnose_small_judge_prd_components() {
    use crate::router::{bass_ackwards_prd, bounds, followups};
    let (router, source, _root) = fixture(131_072, 3, 200_000_000, true);
    let roster: Vec<MemberNick> = (0..3)
        .map(|i| format!("member{i}").parse().unwrap())
        .collect();
    let bindings: BTreeMap<String, ExecutorBinding> = roster
        .iter()
        .map(|n| {
            (
                n.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{n}")).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new("fixture/judge").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    router
        .store
        .call(|db| {
            db.execute(
                "UPDATE catalog SET context_length=65536 WHERE slug='fixture/judge'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    router
        .store
        .call(|db| {
            for table in ["work", "mode_repairs", "judge_repairs", "attempts"] {
                let count: i64 =
                    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
                assert_eq!(count, 0, "fixture has no private work/attempt evidence");
            }
            Ok(())
        })
        .unwrap();
    for (summary, staged) in [(false, false), (true, false), (true, true)] {
        let pack = crate::prompts::PromptPack::embedded().unwrap();
        let bindings = bindings.clone();
        let roster = roster.clone();
        let mut source = source.clone();
        source.summary = summary;
        source.prd_staged = staged;
        router.store.call(move |db| {
            let resolved=followups::resolve(db,EventId::new(),source,&roster,&bindings)?;
            let ParsedInput::BassAckwardsPrd {end_result,today,..}=resolved.parsed.unwrap() else {panic!("PRD")};
            let words=squad_protocol::bass_ackwards_prd::context_word_limit(staged,if summary{65536}else{i64::MAX});
            let setup=squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup{contest_id:ContestId::new(),end_result,today,participants:roster.clone(),human_review:false,rotation:roster.clone(),models:bindings.clone(),prompt_refs:BTreeMap::new(),room_words:constants::ROOM_WORDS,plan_words:constants::PLAN_WORDS.min(words),prd_words:words,data_dir:String::new(),redaction_tokens:vec![]};
            let steps=bass_ackwards_prd::steps(&setup,&pack)?;
            eprintln!("DIAG summary={summary} staged={staged} words={words} end_raw={} end_json={} end_blinded={}",setup.end_result.len(),bounds::json_text(&setup.end_result),bounds::blinded(&setup.end_result));
            for s in steps.iter().filter(|s|s.target=="judge") {
                let wire=squad_agents::context::schema_wire_bound(s.schema);
                let repair=bounds::artifact(s.visible)+s.repair_extra.unwrap_or(0);
                let total=s.template+160+s.schema+wire+s.data+repair+u64::from(s.visible)+3277;
                eprintln!("DIAG {:?}: template={} frame=160 schema={} wire={} data={} repair={} visible={} reasoning=0 safety=3277 total={} pre_wire_total={}",s.kind,s.template,s.schema,wire,s.data,repair,s.visible,total,total-wire);
            }
            if let Err(squad_store::StoreError::Refusal(error))=bounds::price(db,&bindings,&steps){eprintln!("DIAG failures={}",error.recovery.unwrap().details);}
            Ok(())
        }).unwrap();
    }
}
