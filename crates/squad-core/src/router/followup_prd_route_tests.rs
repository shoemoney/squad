//! Every saved PRD route must apply the same explicit material choices.
use super::{envelope, followups};
use squad_protocol::*;
use std::collections::BTreeMap;

fn saved(
    question: EventId,
    roster: &[MemberNick],
    mode: FollowupMode,
    summary: bool,
) -> SavedFollowup {
    serde_json::from_value(serde_json::json!({"mode":mode,"question":question,"plan":null,"finalEntries":[],"findings":[],"participants":roster,"leader":null,"summary":summary})).unwrap()
}
fn message(text: String) -> ProducerEnvelope {
    let message_id = MessageId::new();
    let mut event = envelope(
        message_id.to_string().parse().unwrap(),
        Actor::Me,
        vec![Recipient::Me],
        EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id,
                text: Text::new(text.clone()).unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            },
            body: text,
            resolved_quotes: vec![],
            contest_id: Some(ContestId::new()),
            case_id: None,
            debate_id: None,
        }),
    );
    event.base.id = message_id.to_string().parse().unwrap();
    event
}
#[test]
fn every_prd_route_applies_summary_and_preserves_today_and_originals() {
    for route in [
        "repeat_setup",
        "typed_setup",
        "repeat_raw_message",
        "repeat_admitted_followup",
        "repeat_refused_setup",
        "repeat_legacy_old_nicks",
        "repeat_admitted_old_nicks",
    ] {
        for (summary, staged) in [(true, false), (false, false), (false, true), (true, true)] {
            let store = squad_store::Store::open(":memory:").unwrap();
            let roster: Vec<MemberNick> = (0..3)
                .map(|n| format!("member{n}").parse().unwrap())
                .collect();
            let bindings: BTreeMap<String, ExecutorBinding> = roster
                .iter()
                .map(|nick| {
                    (
                        nick.to_string(),
                        ExecutorBinding {
                            model: Text::new(format!("fixture/{nick}")).unwrap(),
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
            let goal = "Retain durable requirements and bounded rollout. ".repeat(500);
            let today = "One working service and a tested backup.";
            let setup = envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                    contest_id: ContestId::new(),
                    kind: ContestKind::BassAckwardsPrd,
                    script_version: Text::new("fixture").unwrap(),
                    participants: roster.clone(),
                    source_event_ids: vec![],
                    settings: serde_json::json!({"endResult":goal,"today":today}),
                }),
            );
            let setup_id = setup.base.id;
            let raw = message(format!("@all $bass_ackwards_prd {goal}\n--\n{today}"));
            let raw_id = raw.base.id;
            let admitted = message(format!(
                "{}{}",
                followup::SAVED_FOLLOWUP_PREFIX,
                serde_json::to_string(&saved(setup_id, &roster, FollowupMode::Prd, false)).unwrap()
            ));
            let admitted_id = admitted.base.id;
            let refused = envelope(
                EventId::new(),
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
                    contest_id: ContestId::new(),
                    kind: ContestKind::BassAckwardsPrd,
                    script_version: Text::new("fixture").unwrap(),
                    participants: roster.clone(),
                    source_event_ids: vec![setup_id],
                    settings: serde_json::json!({"endResult":goal,"today":today,"savedFollowup":saved(setup_id,&roster,FollowupMode::Prd,false)}),
                }),
            );
            let refused_id = refused.base.id;
            let legacy = message(format!(
                "@old0 @old1 @old2 $bass_ackwards_prd {goal}\n--\n{today}"
            ));
            let legacy_id = legacy.base.id;
            let mut old_admitted=message("@old0 @old1 @old2 $bass_ackwards_prd Native material placeholder\n--\nPlaceholder starting point".into());
            if let EnvelopePayload::UserMessage(message) = &mut old_admitted.content {
                let EnvelopePayload::BassAckwardsPrdSetup(setup) = &setup.content else {
                    unreachable!()
                };
                message.contest_id = Some(setup.contest_id);
            }
            let old_admitted_id = old_admitted.base.id;
            let models = bindings.clone();
            store.call(move |db| {
                let tx=db.transaction()?;
                let mut group=squad_store::commit::CommitGroup::speculative(&tx)?;
                for event in [setup,raw,admitted,refused,legacy,old_admitted] { group.push(&tx,event)?; }
                for binding in models.values() {
                    tx.execute("INSERT INTO catalog VALUES (?,64000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",rusqlite::params![binding.model.as_str(),chrono::Utc::now().to_rfc3339()])?;
                }
                tx.execute("UPDATE room_meta SET next_event_seq=7",[])?;
                tx.execute("UPDATE events SET commit_size=6",[])?;
                tx.commit()?;
                Ok(())
            }).unwrap();
            let (question, mode) = match route {
                "typed_setup" => (setup_id, FollowupMode::Prd),
                "repeat_setup" => (setup_id, FollowupMode::RepeatOriginal),
                "repeat_raw_message" => (raw_id, FollowupMode::RepeatOriginal),
                "repeat_admitted_followup" => (admitted_id, FollowupMode::RepeatOriginal),
                "repeat_refused_setup" => (refused_id, FollowupMode::RepeatOriginal),
                "repeat_legacy_old_nicks" => (legacy_id, FollowupMode::RepeatOriginal),
                _ => (old_admitted_id, FollowupMode::RepeatOriginal),
            };
            let mut source = saved(question, &roster, mode, summary);
            source.prd_staged = staged;
            source.prd_free_roster = true;
            let expected_goal = goal.clone();
            store
                .call(move |db| {
                    let resolved =
                        followups::resolve(db, EventId::new(), source, &roster, &bindings)?;
                    let ParsedInput::BassAckwardsPrd {
                        end_result,
                        participants,
                        today: actual_today,
                        ..
                    } = resolved.parsed.unwrap()
                    else {
                        panic!("{route} did not resolve to PRD")
                    };
                    assert_eq!(
                        participants, roster,
                        "{route}: historical nicks must never be dispatched"
                    );
                    assert_eq!(actual_today.as_deref(), Some(today), "{route}");
                    let admitted: SavedFollowup = serde_json::from_str(
                        resolved
                            .input
                            .text
                            .as_str()
                            .strip_prefix(followup::SAVED_FOLLOWUP_PREFIX)
                            .unwrap(),
                    )
                    .unwrap();
                    assert_eq!(
                        admitted.prd_staged, staged,
                        "{route}: staged choice survives normalization"
                    );
                    assert!(
                        admitted.prd_free_roster,
                        "{route}: free-roster choice survives normalization"
                    );
                    assert_eq!(end_result.contains("[Staged PRD:"), staged, "{route}");
                    if summary || staged {
                        assert!(
                            end_result.contains("[Context-sized extractive summary:"),
                            "{route}: summary was ignored"
                        );
                        assert!(
                            end_result.len() <= 2000,
                            "{route}: summary exceeds smallest-context byte budget"
                        );
                    } else {
                        assert!(
                            end_result.contains(expected_goal.trim_end()),
                            "{route}: full material was shortened"
                        );
                    }
                    let original = squad_store::events::by_id(db, setup_id)?.unwrap();
                    let EnvelopePayload::BassAckwardsPrdSetup(setup) = original.content else {
                        unreachable!()
                    };
                    assert_eq!(
                        setup.settings["endResult"], expected_goal,
                        "original source remains intact"
                    );
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn direct_prd_entry_routes_retain_checked_recovery_on_context_and_budget_refusal() {
    direct_prd_entry_routes_case(false);
}
#[test]
fn native_prd_refusal_preserves_inline_human_review_on_checked_recovery() {
    direct_prd_entry_routes_case(true);
}
fn direct_prd_entry_routes_case(human_review: bool) {
    for route in ["user_message", "fresh_message"] {
        for (context, budget) in [(128_000_i64, 200_000_000_i64), (1_000_000, 1_000_000)] {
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
            let roster: Vec<MemberNick> = (0..3)
                .map(|n| format!("member{n}").parse().unwrap())
                .collect();
            let bindings: BTreeMap<String, ExecutorBinding> = roster
                .iter()
                .map(|nick| {
                    (
                        nick.to_string(),
                        ExecutorBinding {
                            model: Text::new(format!("fixture/{nick}")).unwrap(),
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
            store
                .call(move |db| {
                    let pricing = if budget == 1_000_000 {
                        r#"{"prompt":"0.000005","completion":"0.000002"}"#
                    } else {
                        r#"{"prompt":"0.000001","completion":"0.000002"}"#
                    };
                    for binding in models.values() {
                        db.execute(
                            "INSERT INTO catalog VALUES (?,?,65536,?,'[]',?)",
                            rusqlite::params![
                                binding.model.as_str(),
                                context,
                                pricing,
                                chrono::Utc::now().to_rfc3339()
                            ],
                        )?;
                    }
                    Ok(())
                })
                .unwrap();
            let mut router = super::Router::new(store, roster.clone(), bindings, budget).unwrap();
            router.engine_config = Some(config);
            let text = format!(
                "@all {}$bass_ackwards_prd {}\n--\nOne working service and a tested backup.",
                if human_review {
                    "$PRD_HUMAN_REVIEW=1 "
                } else {
                    ""
                },
                // The budget case must exceed the likely forecast, not merely
                // its hard worst case: a likely-affordable original is correctly
                // admitted with a remaining-budget cap. At 31,200 goal bytes
                // and $5/M synthetic input price, the blinded-input-bound
                // contribution to the cold likely forecast exceeds $1.24 across
                // 16 calls. This is not actual usage or a charge. The checked
                // 8,192-byte summary with smaller stages remains affordable.
                "Retain requirements and bound rollout. ".repeat(if budget == 1_000_000 {
                    800
                } else {
                    100
                })
            );
            assert!(
                text.len() <= constants::MAX_MESSAGE_BYTES,
                "direct PRD fixture must fit the native input limit"
            );
            let meta = parser::SubmissionMeta::default();
            let parsed = parse(
                &text,
                &meta,
                &parser::ParseContext {
                    roster,
                    ..Default::default()
                },
            )
            .unwrap();
            if budget == 1_000_000 {
                let ParsedInput::BassAckwardsPrd { end_result, .. } = &parsed else {
                    panic!("budget fixture must be a native PRD");
                };
                // Each of 16 planned calls includes the blinded goal bound
                // (twice its JSON bytes). The cold likely forecast uses that
                // bound / 4 at the fixture's $5/M input price, not actual tokens
                // or charges; templates, schemas and output add to the forecast.
                let input_only_lower_bound_micros =
                    super::bounds::blinded(end_result).div_ceil(4) * 16 * 5;
                assert!(
                    input_only_lower_bound_micros > u64::try_from(budget).unwrap(),
                    "the original must exceed the likely budget before refusal is asserted: lower_bound_micros={input_only_lower_bound_micros}, budget_micros={budget}"
                );
            }
            let input = UserMessageInput {
                message_id: MessageId::new(),
                text: Text::new(text).unwrap(),
                quote: None,
                reply_to: None,
                tournament_entry_tokens: None,
            };
            let request = if route == "user_message" {
                Request::UserMessage {
                    input,
                    preconfirmed: false,
                    parsed,
                }
            } else {
                Request::FreshMessage { input, parsed }
            };
            let outcome = router.process(request, None).unwrap();
            let result = outcome.result;
            if let Some(plan) = outcome
                .events
                .iter()
                .find_map(|event| match &event.content {
                    EnvelopePayload::ContestPreflight(plan) => Some(plan),
                    _ => None,
                })
            {
                assert!(
                    matches!(&result, RequestResult::Rejected { .. }),
                    "{route}/{context}/{budget} must exercise refusal; published plan likely={} reserved={} cap={} calls={}",
                    plan.estimate.estimated_usd,
                    plan.estimate.reserved_usd,
                    plan.settings["remainingBudgetCapMicros"],
                    plan.estimate.model_calls,
                );
                assert!(outcome.events.iter().any(|event| matches!(&event.content, EnvelopePayload::ContestPreflightResult(result) if result.plan_id == plan.plan_id && result.contest_id == plan.contest_id && result.status == PreflightStatus::Rejected)), "published refused PRD preflight must have its durable rejection");
                let contest = plan.contest_id;
                let plan_id = plan.plan_id;
                router.store.call(move |db| {
                    let (active, pending, expires): (bool, Option<String>, Option<String>) = db.query_row("SELECT active,pending_request_json,expires_at FROM contests WHERE contest_id=?", [contest.to_string()], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)))?;
                    assert!(!active);
                    assert!(pending.is_none() && expires.is_none(), "retired PRD admission must leave no durable pending request or expiry: {pending:?}/{expires:?}");
                    let tx = db.transaction()?;
                    let mut group = squad_store::commit::CommitGroup::speculative(&tx)?;
                    let error = super::bass_ackwards_prd::resolve(&tx, &mut group, EventId::new(), contest, plan_id, true).unwrap_err();
                    assert_eq!(error.domain_code(), Some(ErrorCode::INVALID_STATE_TRANSITION));
                    Ok(())
                }).unwrap();
            }
            let RequestResult::Rejected { error, .. } = result else {
                panic!("{route}/{context}/{budget} should exercise admission refusal: {result:?}")
            };
            assert!(
                matches!(
                    error.code,
                    ErrorCode::CONTEXT_TOO_LARGE | ErrorCode::DAILY_MAX_REACHED
                ),
                "{error:?}"
            );
            let recovery = error
                .recovery
                .expect("direct PRD refusal must retain a checked recovery");
            let selected = recovery
                .options
                .iter()
                .filter(|option| option.selected)
                .collect::<Vec<_>>();
            assert_eq!(selected.len(), 1);
            assert_ne!(
                selected[0].action,
                RecoveryAction::Cancel,
                "a refusal must select a forward route"
            );
            if context == 128_000 {
                assert_eq!(
                    selected[0].action,
                    RecoveryAction::Submit,
                    "the direct context refusal must select an affordable checked submission"
                );
            }
            let mut checked = Vec::new();
            for (_, option) in recovery
                .options
                .iter()
                .enumerate()
                .filter(|(index, option)| {
                    option.action == RecoveryAction::Submit
                        && recovery.details["disabled"]
                            .get(index.to_string())
                            .is_none()
                })
            {
                let source: SavedFollowup =
                    serde_json::from_str(option.draft.as_deref().unwrap()).unwrap();
                assert_eq!(source.mode, FollowupMode::Prd);
                if human_review {
                    let source = source.clone();
                    let roster = router.roster.clone();
                    let bindings = router.bindings.clone();
                    router
                        .store
                        .call(move |db| {
                            let resolved =
                                followups::resolve(db, EventId::new(), source, &roster, &bindings)?;
                            let ParsedInput::BassAckwardsPrd { input, .. } =
                                resolved.parsed.unwrap()
                            else {
                                panic!("native PRD retry");
                            };
                            assert!(
                                input
                                    .variable_updates
                                    .iter()
                                    .any(|update| update.name == VariableName::PrdHumanReview
                                        && update.value == 1),
                                "refusal/recovery lost explicit human review: {input:?}"
                            );
                            Ok(())
                        })
                        .unwrap();
                }
                let quote = router
                    .process(
                        Request::FollowupQuote {
                            request_id: EventId::new(),
                            source: source.clone(),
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
                    panic!("checked submission must quote: {quote:?}")
                };
                assert!(estimate.reserved_usd <= estimate.remaining_usd);
                checked.push((option.selected, source, estimate.reserved_usd));
            }
            if error.code == ErrorCode::DAILY_MAX_REACHED {
                assert!(
                    checked
                        .iter()
                        .any(|(selected, source, _)| *selected && source.summary),
                    "the genuinely unaffordable original must retain an affordable selected summary"
                );
                assert!(
                    error.text.as_str().contains("requires up to $")
                        && error.text.as_str().contains("is available"),
                    "budget refusal must show required and available dollars: {}",
                    error.text
                );
                if let Some((_, _, selected_cost)) =
                    checked.iter().find(|(selected, _, _)| *selected)
                {
                    assert!(
                        checked
                            .iter()
                            .all(|(_, _, cost)| *selected_cost <= *cost + 1e-12),
                        "the budget default must be the cheapest checked submission: {checked:?}"
                    );
                } else {
                    assert!(
                        checked.is_empty(),
                        "a fitting checked submission must be selected"
                    );
                }
            }
            if let Some(disabled) = recovery.details["disabled"].as_object() {
                for (index, reason) in disabled {
                    let reason = reason.as_str().expect("disabled rows state a plain reason");
                    assert!(!reason.trim().is_empty());
                    let option = &recovery.options[index.parse::<usize>().unwrap()];
                    assert!(!option.selected);
                    assert!(
                        option.label.contains(reason),
                        "disabled reason must be visible"
                    );
                }
            }
            if let Some((_, source, _)) = checked.into_iter().find(|(selected, _, _)| *selected) {
                let start = router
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
                    !matches!(start, RequestResult::Rejected { .. }),
                    "the exact checked quote must start: {start:?}"
                );
                if human_review {
                    router.store.call(|db| {
                        let raw: String = db.query_row("SELECT body FROM bass_ackwards_prd_records WHERE record_key='setup' ORDER BY rowid DESC LIMIT 1", [], |row| row.get(0))?;
                        let setup: squad_protocol::bass_ackwards_prd::BassAckwardsPrdSetup = serde_json::from_str(&raw)?;
                        assert!(setup.human_review, "started PRD must retain its human checkpoint");
                        assert_eq!(setup.today.as_deref(), Some("One working service and a tested backup."));
                        Ok(())
                    }).unwrap();
                }
            }
        }
    }
}

#[test]
fn replaced_retry_wrapper_cannot_revive_its_still_valid_canonical_source() {
    let store = squad_store::Store::open(":memory:").unwrap();
    let roster: Vec<MemberNick> = (0..3)
        .map(|n| format!("member{n}").parse().unwrap())
        .collect();
    let original = message("@all $bass_ackwards_prd A bounded service".into());
    let original_id = original.base.id;
    let canonical = saved(original_id, &roster, FollowupMode::Prd, false);
    let wrapper = message(format!(
        "{}{}",
        followup::SAVED_FOLLOWUP_PREFIX,
        serde_json::to_string(&canonical).unwrap()
    ));
    let wrapper_id = wrapper.base.id;
    let retry = saved(wrapper_id, &roster, FollowupMode::RepeatOriginal, true);
    let code=store.call(move|db| {
        let tx=db.transaction()?;
        let mut group=squad_store::commit::CommitGroup::speculative(&tx)?;
        group.push(&tx,original)?;
        group.push(&tx,wrapper)?;
        let work=WorkId::new();
        tx.execute("INSERT INTO work(work_id,kind,target,context_id,trigger_event_seq,trigger_event_id,message_id,in_reply_to_message_id,status,epoch,runnable) VALUES (?,'reply','member0','member0',1,?,?,?,'completed',1,0)",rusqlite::params![work.to_string(),original_id.to_string(),MessageId::new().to_string(),original_id.to_string()])?;
        tx.execute("INSERT INTO superseded VALUES (?,?,'member0',?,?,?,2)",rusqlite::params![wrapper_id.to_string(),MessageId::new().to_string(),MessageId::new().to_string(),work.to_string(),MessageId::new().to_string()])?;
        tx.execute("UPDATE room_meta SET next_event_seq=3",[])?;
        tx.execute("UPDATE events SET commit_size=2",[])?;
        tx.commit()?;
        assert!(squad_store::events::by_id(db,original_id)?.is_some());
        assert!(followups::normalize_prd_source(db,canonical,&roster).is_ok());
        Ok(followups::normalize_prd_source(db,retry,&roster).err().and_then(|error|error.domain_code()))
    }).unwrap();
    assert_eq!(code, Some(ErrorCode::INVALID_REFERENCE));
}

#[test]
fn paid_native_prd_budget_recovery_selects_free_members_and_free_frozen_judge() {
    free_budget_recovery_case(false);
}

#[test]
fn free_prd_judge_uses_a_large_selected_member_instead_of_tiny_unused_free_seat() {
    free_budget_recovery_case(true);
}

fn free_budget_recovery_case(tiny_unused_seat: bool) {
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
            ("SQUAD_DAILY_MAX_USD".into(), "1".into()),
        ]),
    )
    .unwrap();
    let store = squad_store::Store::open(":memory:").unwrap();
    let mut roster: Vec<MemberNick> = ["paid0", "paid1", "paid2", "free0", "free1", "free2"]
        .into_iter()
        .map(|nick| nick.parse().unwrap())
        .collect();
    if tiny_unused_seat {
        roster.push("tiny_free".parse().unwrap());
    }
    let bindings: BTreeMap<String, ExecutorBinding> = roster
        .iter()
        .map(|nick| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{nick}")).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new("fixture/expensive_judge").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    let models = bindings.clone();
    store
        .call(move |db| {
            for (nick, binding) in models {
                let (context, pricing) = if nick == "tiny_free" {
                    (8192, "{\"prompt\":\"0\",\"completion\":\"0\"}")
                } else if nick.starts_with("free") {
                    (262_144, "{\"prompt\":\"0\",\"completion\":\"0\"}")
                } else {
                    (1_000_000, "{\"prompt\":\"0.001\",\"completion\":\"0.002\"}")
                };
                db.execute(
                    "INSERT INTO catalog VALUES (?,?,65536,?,'[]',?)",
                    rusqlite::params![
                        binding.model.as_str(),
                        context,
                        pricing,
                        chrono::Utc::now().to_rfc3339()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let mut router =
        super::Router::new(store, roster.clone(), bindings.clone(), 1_000_000).unwrap();
    router.engine_config = Some(config);
    let text = "@paid0 @paid1 @paid2 $bass_ackwards_prd A bounded service with authentication and tested restores.\n--\nOne working service.";
    let parsed = parse(
        text,
        &parser::SubmissionMeta::default(),
        &parser::ParseContext {
            roster,
            ..Default::default()
        },
    )
    .unwrap();
    let result = router
        .process(
            Request::FreshMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new(text).unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                parsed,
            },
            None,
        )
        .unwrap()
        .result;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("expensive native PRD must expose budget recovery: {result:?}")
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    let recovery = error.recovery.unwrap();
    let selected = recovery
        .options
        .iter()
        .find(|option| option.selected)
        .unwrap();
    assert_eq!(selected.action, RecoveryAction::Submit);
    let source: SavedFollowup = serde_json::from_str(selected.draft.as_deref().unwrap()).unwrap();
    assert!(source.prd_free_roster);
    assert_eq!(source.participants.len(), 3);
    assert!(
        source
            .participants
            .iter()
            .all(|nick| nick.as_str().starts_with("free"))
    );
    for (index, option) in recovery
        .options
        .iter()
        .enumerate()
        .filter(|(index, option)| {
            option.action == RecoveryAction::Submit
                && recovery.details["disabled"]
                    .get(index.to_string())
                    .is_none()
        })
    {
        let candidate: SavedFollowup =
            serde_json::from_str(option.draft.as_deref().unwrap()).unwrap();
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
            panic!("enabled row {index} must quote: {quote:?}")
        };
        assert!(estimate.reserved_usd >= 0.);
        if option.selected {
            assert_eq!(estimate.reserved_usd, 0.);
        }
    }
    let quote = router
        .process(
            Request::FollowupQuote {
                request_id: EventId::new(),
                source: source.clone(),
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
        panic!("free source quote failed: {quote:?}")
    };
    assert_eq!(estimate.reserved_usd, 0.);
    let start = router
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
        matches!(start, RequestResult::Accepted { .. }),
        "the checked zero-cost source must start: {start:?}"
    );
    assert_eq!(
        router.engine_bindings(),
        bindings,
        "free PRD overlay must preserve all room bindings"
    );
    let frozen=router.store.call(move|db| {
        let contest:String=db.query_row("SELECT contest_id FROM contests WHERE kind='bass_ackwards_prd' AND active=1 ORDER BY rowid DESC LIMIT 1",[],|row|row.get(0))?;
        let setup=squad_store::bass_ackwards_prd::setup(db,contest.parse().unwrap())?;
        let (context,pricing):(i64,String)=db.query_row("SELECT context_length,pricing_json FROM catalog WHERE slug=?",[setup.models["judge"].model.as_str()],|row|Ok((row.get(0)?,row.get(1)?)))?;
        Ok((setup,serde_json::from_str::<serde_json::Value>(&pricing)?,context))
    }).unwrap();
    assert!(pricing_is_free(&frozen.1));
    assert!(
        frozen.2 >= 262_144,
        "an unused tiny free seat must not become the frozen judge"
    );
    assert_eq!(frozen.0.participants, source.participants);
    assert_ne!(frozen.0.models["judge"].model, bindings["judge"].model);
}

#[test]
fn paid_prd_budget_recovery_checks_cheaper_room_spares_when_current_roster_has_three() {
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
            ("SQUAD_DAILY_MAX_USD".into(), "5".into()),
        ]),
    )
    .unwrap();
    let store = squad_store::Store::open(":memory:").unwrap();
    let roster: Vec<MemberNick> = [
        "expensive0",
        "expensive1",
        "expensive2",
        "cheap0",
        "cheap1",
        "cheap2",
    ]
    .into_iter()
    .map(|nick| nick.parse().unwrap())
    .collect();
    let bindings: BTreeMap<String, ExecutorBinding> = roster
        .iter()
        .map(|nick| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{nick}")).unwrap(),
                    effort: ReasoningEffort::Low,
                },
            )
        })
        .chain(std::iter::once((
            "judge".into(),
            ExecutorBinding {
                model: Text::new("fixture/paid_judge").unwrap(),
                effort: ReasoningEffort::Low,
            },
        )))
        .collect();
    let models = bindings.clone();
    store
        .call(move |db| {
            for (nick, binding) in models {
                let pricing = if nick.starts_with("expensive") {
                    "{\"prompt\":\"0.001\",\"completion\":\"0.002\"}"
                } else {
                    "{\"prompt\":\"0.00000001\",\"completion\":\"0.00000002\"}"
                };
                db.execute(
                    "INSERT INTO catalog VALUES (?,1000000,65536,?,'[]',?)",
                    rusqlite::params![
                        binding.model.as_str(),
                        pricing,
                        chrono::Utc::now().to_rfc3339()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let mut router =
        super::Router::new(store, roster.clone(), bindings.clone(), 5_000_000).unwrap();
    router.engine_config = Some(config);
    let text = "@expensive0 @expensive1 @expensive2 $bass_ackwards_prd A bounded service with authentication and tested restores.";
    let parsed = parse(
        text,
        &parser::SubmissionMeta::default(),
        &parser::ParseContext {
            roster,
            ..Default::default()
        },
    )
    .unwrap();
    let result = router
        .process(
            Request::FreshMessage {
                input: UserMessageInput {
                    message_id: MessageId::new(),
                    text: Text::new(text).unwrap(),
                    quote: None,
                    reply_to: None,
                    tournament_entry_tokens: None,
                },
                parsed,
            },
            None,
        )
        .unwrap()
        .result;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("the expensive three-member PRD must expose budget recovery: {result:?}")
    };
    assert_eq!(error.code, ErrorCode::DAILY_MAX_REACHED);
    let recovery = error.recovery.unwrap();
    let selected = recovery
        .options
        .iter()
        .find(|option| option.selected)
        .unwrap();
    assert_eq!(selected.action, RecoveryAction::Submit);
    let selected_source: SavedFollowup =
        serde_json::from_str(selected.draft.as_deref().unwrap()).unwrap();
    assert_eq!(selected_source.participants.len(), 3);
    assert!(
        selected_source
            .participants
            .iter()
            .all(|nick| nick.as_str().starts_with("cheap")),
        "room spares must replace the expensive current roster: {selected_source:?}"
    );
    assert!(
        !selected_source.prd_free_roster,
        "these cheaper alternatives still have paid catalog prices"
    );
    let mut checked_prices = Vec::new();
    for (index, option) in recovery
        .options
        .iter()
        .enumerate()
        .filter(|(index, option)| {
            option.action == RecoveryAction::Submit
                && recovery.details["disabled"]
                    .get(index.to_string())
                    .is_none()
        })
    {
        let source: SavedFollowup = serde_json::from_str(option.draft.as_deref().unwrap()).unwrap();
        let quote = router
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source,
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
            panic!("enabled row {index} must quote: {quote:?}")
        };
        assert!(estimate.reserved_usd > 0. && estimate.reserved_usd <= estimate.remaining_usd);
        checked_prices.push((option.selected, estimate.reserved_usd));
    }
    let selected_price = checked_prices
        .iter()
        .find(|(selected, _)| *selected)
        .unwrap()
        .1;
    assert!(
        checked_prices
            .iter()
            .all(|(_, price)| selected_price <= *price + 1e-12)
    );
    let start = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: selected_source,
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        !matches!(start, RequestResult::Rejected { .. }),
        "the cheapest checked paid source must admit: {start:?}"
    );
    assert_eq!(router.engine_bindings(), bindings);
}
// Summary uses 1,200-word documents with a 110K member; explicit staging uses
// 600. A retained 45K-byte starting point makes summary fail that member's
// must-have step while smaller stages still fit. The matching large room
// spare also fits. Thus candidate ordering, rather than blanket refusal or
// budget ordering, determines which checked context recovery Enter selects.
#[test]
fn context_recovery_prefers_larger_same_price_room_members_before_staging_alone() {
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
            ("SQUAD_DAILY_MAX_USD".into(), "200".into()),
        ]),
    )
    .unwrap();
    let store = squad_store::Store::open(":memory:").unwrap();
    let roster: Vec<MemberNick> = ["member0", "member1", "member2", "large_spare"]
        .into_iter()
        .map(|nick| nick.parse().unwrap())
        .collect();
    let participants = roster[..3].to_vec();
    let bindings: BTreeMap<String, ExecutorBinding> = roster
        .iter()
        .map(|nick| {
            (
                nick.to_string(),
                ExecutorBinding {
                    model: Text::new(format!("fixture/{nick}")).unwrap(),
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
    let today = "A".repeat(45_000);
    let setup = envelope(
        EventId::new(),
        Actor::System,
        vec![Recipient::Me],
        EnvelopePayload::BassAckwardsPrdSetup(ContestSetup {
            contest_id: ContestId::new(),
            kind: ContestKind::BassAckwardsPrd,
            script_version: Text::new("fixture").unwrap(),
            participants: participants.clone(),
            source_event_ids: vec![],
            settings: serde_json::json!({
                "endResult":"A bounded service with authentication and tested restores.",
                "today":today,
            }),
        }),
    );
    let question = setup.base.id;
    let models = bindings.clone();
    store.call(move|db| {
        let tx=db.transaction()?;
        let mut group=squad_store::commit::CommitGroup::speculative(&tx)?;
        group.push(&tx,setup)?;
        for (nick,binding) in models {
            let context=if nick=="member0" {110_000} else {1_000_000};
            tx.execute("INSERT INTO catalog VALUES (?,?,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)",
                rusqlite::params![binding.model.as_str(),context,chrono::Utc::now().to_rfc3339()])?;
        }
        tx.execute("UPDATE room_meta SET next_event_seq=2",[])?;
        tx.commit()?;
        Ok(())
    }).unwrap();
    let mut router = super::Router::new(store, roster, bindings.clone(), 200_000_000).unwrap();
    router.engine_config = Some(config);
    let result = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: saved(question, &participants, FollowupMode::Prd, false),
            },
            None,
        )
        .unwrap()
        .result;
    let RequestResult::Rejected { error, .. } = result else {
        panic!("the original full PRD must exercise context recovery: {result:?}")
    };
    assert_eq!(error.code, ErrorCode::CONTEXT_TOO_LARGE);
    let recovery = error.recovery.unwrap();
    let candidates = recovery
        .options
        .iter()
        .enumerate()
        .filter_map(|(index, option)| {
            if option.action != RecoveryAction::Submit {
                return None;
            }
            let source: SavedFollowup =
                serde_json::from_str(option.draft.as_deref().unwrap()).unwrap();
            Some((index, option, source))
        })
        .collect::<Vec<_>>();
    let summary = candidates
        .iter()
        .find(|(_, _, source)| {
            source.summary && !source.prd_staged && source.participants == participants
        })
        .expect("plain summary remains an explicit checked alternative");
    let reason = recovery.details["disabled"]
        .get(summary.0.to_string())
        .and_then(|reason| reason.as_str())
        .expect("plain summary must fail the 110K member");
    assert!(!reason.is_empty() && summary.1.label.contains(reason));
    let staged = candidates
        .iter()
        .find(|(_, _, source)| source.prd_staged && source.participants == participants)
        .expect("staging alone remains offered");
    let larger = candidates
        .iter()
        .find(|(_, _, source)| {
            source.participants.len() == 3
                && source
                    .participants
                    .iter()
                    .any(|nick| nick.as_str() == "large_spare")
                && !source
                    .participants
                    .iter()
                    .any(|nick| nick.as_str() == "member0")
        })
        .expect("larger same-price room replacement must be offered");
    for (index, _, source) in [staged, larger] {
        assert!(
            recovery.details["disabled"]
                .get(index.to_string())
                .is_none(),
            "both contenders must fit, making this an ordering regression"
        );
        let quote = router
            .process(
                Request::FollowupQuote {
                    request_id: EventId::new(),
                    source: source.clone(),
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
            panic!("checked contender must quote: {quote:?}")
        };
        assert!(estimate.reserved_usd <= estimate.remaining_usd);
    }
    assert!(!staged.1.selected);
    assert!(
        larger.1.selected,
        "after summary fails, Enter must prefer checked larger room members before staging on the limiting member"
    );
    assert_eq!(
        recovery
            .options
            .iter()
            .filter(|option| option.selected)
            .count(),
        1
    );
    let selected = larger.2.clone();
    let start = router
        .process(
            Request::FollowupStart {
                request_id: EventId::new(),
                source: selected.clone(),
            },
            None,
        )
        .unwrap()
        .result;
    assert!(
        matches!(
            start,
            RequestResult::Accepted { .. } | RequestResult::PendingConfirmation { .. }
        ),
        "the selected checked configuration must admit: {start:?}"
    );
    assert_eq!(router.engine_bindings(), bindings);
    let frozen=router.store.call(move|db| {
        let contest:String=db.query_row("SELECT contest_id FROM contests WHERE kind='bass_ackwards_prd' ORDER BY rowid DESC LIMIT 1",[],|row|row.get(0))?;
        squad_store::bass_ackwards_prd::setup(db,contest.parse().unwrap())
    }).unwrap();
    assert_eq!(frozen.participants, selected.participants);
    assert_eq!(frozen.today.as_deref(), Some(today.as_str()));
}
