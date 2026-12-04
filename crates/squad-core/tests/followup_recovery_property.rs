//! Exhaustively generate offline failure menus and execute their Enter default.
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
fn every_fixture_failure_menu_enter_admits_or_changes_state_never_repeats_the_refusal() {
    let mut failures = 0;
    let mut summaries = 0;
    let mut disabled_minimums = 0;
    for mode in [
        FollowupMode::Prd,
        FollowupMode::NegativeNancy,
        FollowupMode::Forge,
        FollowupMode::BlowItUp,
    ] {
        for context in [128_000, 256_000, 512_000, 1_000_000] {
            for members in [2, 3, 4] {
                for budget in [0, 200_000_000] {
                    for large in [false, true] {
                        let (mut router, mut source, _root) =
                            fixture(context, members, budget, large);
                        source.mode = mode;
                        let result = router
                            .process(
                                Request::FollowupStart {
                                    request_id: EventId::new(),
                                    source: source.clone(),
                                },
                                None,
                            )
                            .unwrap()
                            .result;
                        let RequestResult::Rejected { error, .. } = result else {
                            continue;
                        };
                        failures += 1;
                        let recovery = error.recovery.expect("every followup refusal has a menu");
                        assert_eq!(recovery.options.iter().filter(|o| o.selected).count(), 1);
                        let selected = recovery
                            .options
                            .iter()
                            .enumerate()
                            .find(|(_, o)| o.selected)
                            .unwrap();
                        assert!(
                            recovery.details["disabled"]
                                .get(selected.0.to_string())
                                .is_none()
                        );
                        if mode == FollowupMode::Prd
                            && members == 3
                            && error.code == ErrorCode::CONTEXT_TOO_LARGE
                        {
                            assert!(
                                recovery.options.iter().enumerate().any(|(i, o)| o
                                    .label
                                    .starts_with("Run without")
                                    && recovery.details["disabled"].get(i.to_string()).is_some()),
                                "two seats cannot meet PRD's minimum"
                            );
                            disabled_minimums += 1;
                        }
                        if error.code == ErrorCode::CONTEXT_TOO_LARGE {
                            assert_ne!(
                                selected.1.action,
                                RecoveryAction::Cancel,
                                "context recovery must select a forward action"
                            );
                        }
                        match selected.1.action {
                            RecoveryAction::Submit => {
                                let candidate: SavedFollowup =
                                    serde_json::from_str(selected.1.draft.as_ref().unwrap())
                                        .unwrap();
                                assert_ne!(
                                    candidate, source,
                                    "Enter must change material or roster"
                                );
                                summaries += usize::from(candidate.summary);
                                let quote = router
                                    .process(
                                        Request::FollowupQuote {
                                            request_id: EventId::new(),
                                            source: candidate,
                                        },
                                        None,
                                    )
                                    .unwrap()
                                    .result;
                                let RequestResult::Internal(InternalResult::FollowupQuote {
                                    estimate,
                                    approval: Some(_),
                                }) = quote
                                else {
                                    panic!("Enter returned another refusal: {quote:?}")
                                };
                                assert!(estimate.reserved_usd <= estimate.remaining_usd);
                            }
                            RecoveryAction::Cancel
                            | RecoveryAction::Models
                            | RecoveryAction::Edit => {}
                            other => panic!("unapproved default {other:?}"),
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "property coverage: 192 fixture configurations; {failures} refusals, {summaries} working summary defaults, {disabled_minimums} disabled minimum violations"
    );
    assert!(
        failures > 100 && summaries > 0 && disabled_minimums > 0,
        "coverage: {failures} failures, {summaries} summaries, {disabled_minimums} minimums"
    );
}

#[test]
fn missing_material_names_the_loss_and_preselects_an_editable_fresh_brief() {
    let (mut router, mut source, _root) = fixture(1_000_000, 3, 200_000_000, false);
    source.plan = Some(EventId::new());
    let RequestResult::Rejected { error, .. } = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!()
    };
    assert!(
        error.text.as_str().contains("plan is unavailable"),
        "{error:?}"
    );
    let menu = error.recovery.unwrap();
    let selected = menu.options.iter().find(|o| o.selected).unwrap();
    assert_eq!(selected.action, RecoveryAction::Edit);
    assert_eq!(selected.draft.as_deref(), Some("@all $bass_ackwards_prd "));
    assert!(
        menu.options
            .iter()
            .any(|o| o.action == RecoveryAction::Cancel)
    );
    assert_eq!(menu.options.iter().filter(|o| o.selected).count(), 1);
}

#[test]
fn paid_small_context_prd_summarizes_the_whole_ledger_before_enter() {
    let (mut router, mut source, _root) = fixture(131_072, 3, 200_000_000, true);
    let finding = router.store.call(|db| {
        let tx = db.transaction()?;
        let mut g = squad_store::commit::CommitGroup::speculative(&tx)?;
        let event = squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], EnvelopePayload::ContestReport(ContestReport {
            contest_id: ContestId::new(), step_id: StepId::new(), artifact_event_ids: vec![], skipped_work_ids: vec![],
            data: serde_json::json!({"findings": (0..50).map(|i| serde_json::json!({"title": format!("Risk {i}"), "evidence": "Long synthetic evidence. ".repeat(200), "severity": "high"})).collect::<Vec<_>>()}),
        }));
        let id = event.base.id;
        g.push(&tx, event)?;
        tx.execute("UPDATE room_meta SET next_event_seq=4", [])?;
        tx.commit()?;
        Ok(id)
    }).unwrap();
    source.findings.push(finding);
    let RequestResult::Rejected { error, .. } = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("fixture must hit the context wall")
    };
    assert_eq!(error.code, ErrorCode::CONTEXT_TOO_LARGE);
    let menu = error.recovery.unwrap();
    let selected = menu.options.iter().find(|o| o.selected).unwrap();
    assert_eq!(selected.action, RecoveryAction::Submit, "{menu:?}");
    let candidate: SavedFollowup = serde_json::from_str(selected.draft.as_ref().unwrap()).unwrap();
    assert!(
        candidate.summary,
        "prefer the summary before dropping members"
    );
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: candidate,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
}

#[test]
fn small_judge_refuses_bounded_prd_stages_when_schema_framing_exceeds_its_context() {
    let (mut router, source, _root) = fixture(131_072, 3, 200_000_000, true);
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
    let RequestResult::Rejected { error, .. } = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("must hit context wall")
    };
    assert_eq!(error.code, ErrorCode::CONTEXT_TOO_LARGE);
    let menu = error.recovery.unwrap();
    // The separately emitted response schema adds 11,353 bytes. The same
    // summary/staged finalize inputs were 64,437/64,613 before that allowance;
    // the complete 75,790/75,966 bounds exceed the unchanged 65,536 context.
    // Do not promise a continuation that would fail at actual send admission.
    for (index, bound) in [("0", 75_790), ("1", 75_966)] {
        let reason = menu.details["disabled"][index]
            .as_str()
            .expect("checked unavailable option");
        assert!(
            reason.contains(&bound.to_string()) && reason.contains("65536"),
            "{reason}"
        );
    }
    let selected = menu.options.iter().find(|o| o.selected).unwrap();
    assert_eq!(selected.action, RecoveryAction::Models, "{menu:?}");
    assert!(selected.label.contains("Scan"));
    assert!(
        menu.options
            .iter()
            .any(|o| o.action == RecoveryAction::Cancel)
    );
    router
        .store
        .call(|db| {
            for table in [
                "work",
                "attempts",
                "reservations",
                "mode_repairs",
                "judge_repairs",
            ] {
                let count: i64 =
                    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
                assert_eq!(
                    count, 0,
                    "unavailable PRD options must not buy work or carry private proof"
                );
            }
            Ok(())
        })
        .unwrap();
}

#[test]
fn prd_swaps_undersized_members_with_same_class_room_alternatives() {
    let (mut router, mut source, _root) = fixture(8192, 4, 200_000_000, true);
    source.participants.truncate(3);
    let RequestResult::Rejected { error, .. } = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result
    else {
        panic!("must hit context wall")
    };
    let menu = error.recovery.unwrap();
    let selected = menu.options.iter().find(|o| o.selected).unwrap();
    assert_eq!(selected.action, RecoveryAction::Submit, "{menu:?}");
    let source: SavedFollowup = serde_json::from_str(selected.draft.as_ref().unwrap()).unwrap();
    assert_eq!(source.participants.len(), 3);
    assert!(source.participants.iter().any(|n| n.as_str() == "member3"));
    assert!(!source.participants.iter().any(|n| n.as_str() == "member0"));
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
}

#[test]
fn every_chain_stage_refusal_preselects_an_enabled_forward_action() {
    for mode in [
        FollowupMode::BlowItUp,
        FollowupMode::Patch,
        FollowupMode::NegativeNancy,
        FollowupMode::Prd,
    ] {
        let mut refusals = 0;
        for (context, missing_source) in [
            (8192, false),
            (128000, false),
            (1_000_000, false),
            (1_000_000, true),
        ] {
            for budget in [0, 200_000_000] {
                let (mut router, mut source, _root) = fixture(context, 4, budget, true);
                source.mode = mode;
                if missing_source {
                    source.plan = Some(EventId::new());
                }
                let result = router
                    .process(
                        Request::FollowupStart {
                            request_id: EventId::new(),
                            source,
                        },
                        None,
                    )
                    .unwrap()
                    .result;
                if let RequestResult::Rejected { error, .. } = result {
                    refusals += 1;
                    let decision = error
                        .recovery
                        .expect("every stage refusal supplies a recovery menu");
                    let selected: Vec<_> = decision
                        .options
                        .iter()
                        .enumerate()
                        .filter(|(_, option)| option.selected)
                        .collect();
                    assert_eq!(
                        selected.len(),
                        1,
                        "{mode:?}/{context}/{budget}: {decision:?}"
                    );
                    let (index, option) = selected[0];
                    assert_ne!(
                        option.action,
                        RecoveryAction::Cancel,
                        "{mode:?}/{context}/{budget}: {decision:?}"
                    );
                    assert!(
                        decision.details["disabled"]
                            .get(index.to_string())
                            .is_none(),
                        "{mode:?}/{context}/{budget}: {decision:?}"
                    );
                }
            }
        }
        assert!(refusals > 0, "the matrix must actually refuse {mode:?}");
    }
}

#[test]
fn patch_summary_cannot_quote_material_that_omits_required_finding_ids() {
    let (mut router, mut source, _root) = fixture(8192, 4, 200_000_000, false);
    let finding = router.store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let event = squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], EnvelopePayload::ContestReport(ContestReport {
            contest_id: ContestId::new(), step_id: StepId::new(), artifact_event_ids: vec![], skipped_work_ids: vec![],
            data: serde_json::json!({"findings":[{"title":"Bound the queue", "evidence":"Unbounded admission", "severity":"high"}]}),
        }));
        let id = event.base.id;
        group.push(&tx, event)?;
        tx.commit()?;
        Ok(id)
    }).unwrap();
    source.mode = FollowupMode::Patch;
    source.summary = true;
    source.findings.push(finding);
    let result = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(&result, RequestResult::Rejected { error, .. } if error.code == ErrorCode::CONTEXT_TOO_LARGE),
        "summary must not promise an impossible validated patch: {result:?}"
    );
}

#[test]
fn forge_summary_keeps_every_requested_final_entry_in_the_admitted_material() {
    let (mut router, mut source, _root) = fixture(2_000_000, 4, 200_000_000, false);
    let other = router.store.call(|db| {
        let tx = db.transaction()?;
        let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
        let event = squad_core::router::envelope(EventId::new(), Actor::System, vec![Recipient::Me], EnvelopePayload::ContestReport(ContestReport {
            contest_id: ContestId::new(), step_id: StepId::new(), artifact_event_ids: vec![], skipped_work_ids: vec![],
            data: serde_json::json!({"body":"FORGE_KEEP_SECOND_ENTRY: retain the independent retry plan."}),
        }));
        let id = event.base.id;
        group.push(&tx, event)?;
        tx.execute("UPDATE room_meta SET next_event_seq=4", [])?;
        tx.commit()?;
        Ok(id)
    }).unwrap();
    source.mode = FollowupMode::Forge;
    source.summary = true;
    source.final_entries = vec![source.plan.unwrap(), other];
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(&result, RequestResult::Rejected { .. }),
        "{result:?}"
    );
    if let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    {
        let result = router
            .process(
                Request::ContestConfirm {
                    request_id: EventId::new(),
                    contest_id: plan.contest_id,
                    plan_id: plan.plan_id,
                },
                None,
            )
            .unwrap()
            .result;
        assert!(!matches!(result, RequestResult::Rejected { .. }));
    }
    let preserved = router.store.call(|db| {
        Ok(squad_store::events::page(db, None, usize::MAX)?.iter().any(|event| {
            matches!(&event.content, EnvelopePayload::ForgeSetup(setup) if setup.settings.to_string().contains("FORGE_KEEP_SECOND_ENTRY") && setup.settings.to_string().contains("Bound demand"))
        }))
    }).unwrap();
    assert!(
        preserved,
        "a summary must retain material from each requested final entry"
    );
}

#[test]
fn refused_prd_publishes_durable_rejection_and_keeps_invalid_cancel_guard() {
    let (mut router, source, _root) = fixture(2_000_000, 5, 0, false);
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(result, RequestResult::Rejected { ref error, .. } if error.code == ErrorCode::DAILY_MAX_REACHED)
    );
    let (contest, plan) = router.store.call(|db| {
        let raw: String = db.query_row("SELECT payload FROM events WHERE kind='contest.preflight' ORDER BY seq LIMIT 1", [], |r| r.get(0))?;
        let plan: ContestPreflight = serde_json::from_str(&raw)?;
        let raw: String = db.query_row("SELECT payload FROM events WHERE kind='contest.preflight.result' ORDER BY seq LIMIT 1", [], |r| r.get(0))?;
        let result: ContestPreflightResult = serde_json::from_str(&raw)?;
        assert_eq!(result.contest_id, plan.contest_id);
        assert_eq!(result.plan_id, plan.plan_id);
        assert_eq!(result.status, PreflightStatus::Rejected);
        assert!(result.confirmation.is_none());
        assert_eq!(result.error.unwrap().code, ErrorCode::DAILY_MAX_REACHED);
        assert_eq!(squad_store::bass_ackwards_prd::state(db, plan.contest_id)?.state, BassAckwardsPrdStatus::Failed);
        let active: i64 = db.query_row("SELECT active FROM contests WHERE contest_id=?", [plan.contest_id.to_string()], |r| r.get(0))?;
        assert_eq!(active, 0);
        Ok((plan.contest_id, plan.plan_id))
    }).unwrap();
    let cancel = router.process(
        Request::ContestCancel {
            request_id: EventId::new(),
            contest_id: contest,
            plan_id: plan,
        },
        None,
    );
    assert!(matches!(
        cancel,
        Err(squad_store::StoreError::Domain(
            ErrorCode::INVALID_STATE_TRANSITION,
            _
        ))
    ));
}

#[test]
fn patch_retries_exhaust_bindings_for_identical_material_then_accept_a_current_rebind() {
    let (mut router, mut source, _root) = fixture(2_000_000, 3, 200_000_000, false);
    source.mode = FollowupMode::Patch;
    source.leader = Some("member0".parse().unwrap());
    let finding = source.plan.unwrap();
    router.store.call(move |db| {
        db.execute("UPDATE events SET payload=json_set(payload,'$.data.findings',json('[{\"title\":\"Bound queue admission\",\"evidence\":\"Capacity can be exceeded\",\"severity\":\"high\"}]')) WHERE id=?", [finding.to_string()])?;
        Ok(())
    }).unwrap();
    source.findings = vec![finding];
    let original = source.clone();
    let mut seen = std::collections::BTreeSet::new();
    let mut admitted_body = None;
    for _ in 0..3 {
        let result = router
            .process(
                Request::FollowupStart {
                    request_id: EventId::new(),
                    source: source.clone(),
                },
                None,
            )
            .unwrap()
            .result;
        assert!(
            matches!(result, RequestResult::Accepted { .. }),
            "{result:?}"
        );
        let (model, body) = router.store.call(|db| {
            let (work, meta, body): (String, String, String) = db.query_row(
                "SELECT w.work_id,w.scheduling_meta,json_extract(e.payload,'$.body') FROM work w JOIN events e ON e.id=w.trigger_event_id WHERE w.status='queued' ORDER BY w.rowid DESC LIMIT 1", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            let meta: serde_json::Value = serde_json::from_str(&meta)?;
            db.execute("UPDATE work SET status='failed' WHERE work_id=?", [work])?;
            Ok((meta["binding"]["model"].as_str().unwrap().to_owned(), body))
        }).unwrap();
        assert!(
            seen.insert(model),
            "an exhausted binding was dispatched again"
        );
        if let Some(previous) = &admitted_body {
            assert_eq!(previous, &body);
        }
        admitted_body = Some(body);
    }
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: source.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("{result:?}");
    };
    assert_eq!(error.code, ErrorCode::MODEL_UNAVAILABLE);
    assert_eq!(
        error
            .recovery
            .unwrap()
            .options
            .iter()
            .find(|o| o.selected)
            .unwrap()
            .action,
        RecoveryAction::Models
    );
    assert_eq!(
        source, original,
        "canonical references never rotate with the executor"
    );
    // Reconstruct the router, as on resume, with a new binding under the old nick.
    let store = router.store.clone();
    let config = router.engine_config.clone();
    drop(router);
    let roster = source.participants.clone();
    let bindings = roster
        .iter()
        .map(|nick| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new(if nick.as_str() == "member0" {
                        "fixture/repaired".into()
                    } else {
                        format!("fixture/{nick}")
                    })
                    .unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .collect();
    let mut router = Router::new(store, roster, bindings, 200_000_000).unwrap();
    router.engine_config = config;
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    router.store.call(|db| {
        let model: String = db.query_row("SELECT json_extract(scheduling_meta,'$.binding.model') FROM work WHERE status='queued'", [], |r|r.get(0))?;
        assert_eq!(model, "fixture/repaired");
        Ok(())
    }).unwrap();
}

#[test]
fn prd_quality_three_requests_retain_checked_small_paid_context_admission() {
    let captured: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/prd-quality/captured-task-tracker.json"
    ))
    .unwrap();
    let large: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/captured-c-costs.json")).unwrap();
    let requests = [
        ("evidence", captured["setup"]["endResult"].as_str().unwrap().to_owned()),
        ("tiny", "Original question:\nBuild a counter. It must increment offline.\n\nCurrent best version:\nA local counter with an increment button and persisted count.".into()),
        ("large", large["goal"].as_str().unwrap().to_owned()),
    ];
    for (name, material) in requests {
        let (mut router, mut source, _root) = fixture(131_072, 3, 200_000_000, false);
        let (question, plan) = material.split_once("\n\nCurrent best version:\n").unwrap();
        let question = question
            .strip_prefix("Original question:\n")
            .unwrap()
            .to_owned();
        let plan = plan.to_owned();
        let qid = source.question.to_string();
        let pid = source.plan.unwrap().to_string();
        router.store.call(move |db| {
            db.execute("UPDATE events SET payload=json_set(payload,'$.input.text',?1,'$.body',?1) WHERE id=?2", rusqlite::params![question,qid])?;
            db.execute("UPDATE events SET payload=json_set(payload,'$.data.body',?1) WHERE id=?2", rusqlite::params![plan,pid])?;
            Ok(())
        }).unwrap();
        let mut admitted = false;
        for _ in 0..3 {
            let result = router
                .process(
                    Request::FollowupStart {
                        request_id: EventId::new(),
                        source: source.clone(),
                    },
                    None,
                )
                .unwrap()
                .result;
            match result {
                RequestResult::Accepted { .. } | RequestResult::PendingConfirmation { .. } => {
                    admitted = true;
                    break;
                }
                RequestResult::Rejected { error, .. } => {
                    assert_eq!(
                        error.code,
                        ErrorCode::CONTEXT_TOO_LARGE,
                        "{name}: {error:?}"
                    );
                    let menu = error.recovery.expect("checked context choices");
                    let chosen = menu
                        .options
                        .iter()
                        .find(|o| o.selected && o.action == RecoveryAction::Submit)
                        .unwrap_or_else(|| panic!("{name}: no checked start {menu:?}"));
                    source = serde_json::from_str(chosen.draft.as_deref().unwrap()).unwrap();
                }
                other => panic!("{name}: {other:?}"),
            }
        }
        assert!(
            admitted,
            "{name} must fit through the existing summary/staging choices"
        );
        // Starts and quotes use the same byte-based limits, including template,
        // schema, output, reasoning, safety and the already reserved repair.
        router
            .store
            .call(move |db| {
                let attempts: i64 =
                    db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))?;
                assert_eq!(attempts, 0, "admission proof never calls a provider");
                Ok(())
            })
            .unwrap();
    }
}
