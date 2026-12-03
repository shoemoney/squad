//! Every saved PRD route must apply the same explicit material choices.
use squad_core::router::{envelope, followups};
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
        "typed_setup",
        "repeat_setup",
        "repeat_raw_message",
        "repeat_admitted_followup",
        "repeat_refused_setup",
    ] {
        for (summary, staged) in [(false, false), (true, false), (false, true), (true, true)] {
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
            let goal = "Retain durable requirements and bounded rollout. ".repeat(2000);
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
            let models = bindings.clone();
            store.call(move |db| {
                let tx=db.transaction()?;
                let mut group=squad_store::commit::CommitGroup::speculative(&tx)?;
                for event in [setup,raw,admitted,refused] { group.push(&tx,event)?; }
                for binding in models.values() {
                    tx.execute("INSERT INTO catalog VALUES (?,64000,65536,'{\"prompt\":\"0\",\"completion\":\"0\"}','[]',?)",rusqlite::params![binding.model.as_str(),chrono::Utc::now().to_rfc3339()])?;
                }
                tx.execute("UPDATE room_meta SET next_event_seq=5",[])?;
                tx.execute("UPDATE events SET commit_size=4",[])?;
                tx.commit()?;
                Ok(())
            }).unwrap();
            let (question, mode) = match route {
                "typed_setup" => (setup_id, FollowupMode::Prd),
                "repeat_setup" => (setup_id, FollowupMode::RepeatOriginal),
                "repeat_raw_message" => (raw_id, FollowupMode::RepeatOriginal),
                "repeat_admitted_followup" => (admitted_id, FollowupMode::RepeatOriginal),
                _ => (refused_id, FollowupMode::RepeatOriginal),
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
                        today: actual_today,
                        ..
                    } = resolved.parsed.unwrap()
                    else {
                        panic!("{route} did not resolve to PRD")
                    };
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
    for route in ["user_message", "fresh_message"] {
        for (context, budget) in [(32_000_i64, 200_000_000_i64), (1_000_000, 1_000_000)] {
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
            store.call(move|db| {
                for binding in models.values() {
                    db.execute("INSERT INTO catalog VALUES (?,?,65536,'{\"prompt\":\"0.000001\",\"completion\":\"0.000002\"}','[]',?)",rusqlite::params![binding.model.as_str(),context,chrono::Utc::now().to_rfc3339()])?;
                }
                Ok(())
            }).unwrap();
            let mut router =
                squad_core::router::Router::new(store, roster.clone(), bindings, budget).unwrap();
            router.engine_config = Some(config);
            let text = format!(
                "@all $bass_ackwards_prd {}\n--\nOne working service and a tested backup.",
                "Retain requirements and bound rollout. ".repeat(100)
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
            let result = router.process(request, None).unwrap().result;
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
                let RequestResult::Internal(InternalResult::FollowupQuote { estimate }) = quote
                else {
                    panic!("checked submission must quote: {quote:?}")
                };
                assert!(estimate.reserved_usd <= estimate.remaining_usd);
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
                break;
            }
        }
    }
}
