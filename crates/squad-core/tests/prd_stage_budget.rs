//! A schema-aware staged quote freezes the same executable work limits.
use squad_core::router::Router;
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
        let mut question=squad_core::router::envelope(EventId::new(),Actor::Me,vec![Recipient::Me],EnvelopePayload::UserMessage(UserMessage{input:UserMessageInput{message_id:MessageId::new(),text:Text::new("Synthetic offline service").unwrap(),quote:None,reply_to:None,tournament_entry_tokens:None},body:"Synthetic offline service".into(),resolved_quotes:vec![],contest_id:Some(ContestId::new()),case_id:None,debate_id:None}));
        if let EnvelopePayload::UserMessage(m)=&question.content { question.base.id=m.input.message_id.to_string().parse().unwrap(); }
        let q=question.base.id;
        g.push(&tx,question)?;
        let plan=squad_core::router::envelope(EventId::new(),Actor::System,vec![Recipient::Me],EnvelopePayload::ContestReport(ContestReport{contest_id:ContestId::new(),step_id:StepId::new(),artifact_event_ids:vec![],skipped_work_ids:vec![],data:serde_json::json!({"body":if large {"Bound demand. ".repeat(40_000)} else {"Bound demand. ".into()}})}));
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
fn schema_aware_prd_staging_freezes_smaller_limits_in_setup_and_provider_work() {
    for staged in [false, true] {
        let (mut router, mut source, _root) = fixture(131_072, 3, 200_000_000, true);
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
        source.summary = true;
        source.prd_staged = staged;
        let outcome = router
            .process(
                Request::FollowupStart {
                    request_id: EventId::new(),
                    source,
                },
                None,
            )
            .unwrap();
        assert!(
            !matches!(&outcome.result, RequestResult::Rejected { .. }),
            "{:?}",
            outcome.result
        );
        if let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } = outcome.result
        {
            let confirmed = router
                .process(
                    Request::ContestConfirm {
                        request_id: EventId::new(),
                        contest_id: plan.contest_id,
                        plan_id: plan.plan_id,
                    },
                    None,
                )
                .unwrap();
            assert!(
                matches!(confirmed.result, RequestResult::Accepted { .. }),
                "{:?}",
                confirmed.result
            );
        }
        router.drive_contests().unwrap();
        router
            .store
            .call(|db| {
                let contest_id = squad_store::events::page(db, None, usize::MAX)?
                    .into_iter()
                    .find_map(|event| match event.content {
                        EnvelopePayload::BassAckwardsPrdSetup(setup) => Some(setup.contest_id),
                        _ => None,
                    })
                    .expect("committed setup");
                let setup = squad_store::bass_ackwards_prd::setup(db, contest_id)?;
                assert!(
                    (150..=300).contains(&setup.prd_words),
                    "schema reserve must shrink the previous600-word stage budget"
                );
                assert!(setup.plan_words <= setup.prd_words);
                let persisted = squad_store::bass_ackwards_prd::setup(db, setup.contest_id)?;
                assert_eq!(persisted.prd_words, setup.prd_words);
                let pack = squad_core::prompts::PromptPack::embedded().unwrap();
                let steps = squad_core::router::bass_ackwards_prd::steps(&setup, &pack)?;
                // Full admission, including both schema copies, must fit unchanged contexts.
                squad_core::router::bounds::price(db, &setup.models, &steps)?;
                let mut q = db.prepare("SELECT work_id FROM work WHERE contest_id=?")?;
                let ids = q
                    .query_map([setup.contest_id.to_string()], |r| r.get::<_, String>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                assert!(
                    !ids.is_empty(),
                    "confirmation must allocate executable work"
                );
                for id in ids {
                    let (work, _) = squad_store::work::template(db, id.parse().unwrap())?.unwrap();
                    let visible = work
                        .max_output_tokens
                        .expect("frozen provider output limit");
                    assert!(
                        visible <= 1024,
                        "work must use the smaller quoted output budget"
                    );
                    let planned = steps
                        .iter()
                        .find(|step| {
                            step.kind == work.kind && step.target == work.target.to_string()
                        })
                        .unwrap();
                    assert_eq!(
                        visible, planned.visible,
                        "executable request and admission use the same persisted stage limit"
                    );
                }
                let judge_context: i64 = db.query_row(
                    "SELECT context_length FROM catalog WHERE slug='fixture/judge'",
                    [],
                    |r| r.get(0),
                )?;
                assert_eq!(judge_context, 65536);
                Ok(())
            })
            .unwrap();
    }
}
