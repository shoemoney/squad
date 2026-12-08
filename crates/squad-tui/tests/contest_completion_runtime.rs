#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;

use fake_openrouter::*;
use serde_json::{Value, json};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_tui::{
    composed::Composed,
    fx::{ColorTier, FeedOrigin, FxQueue, Palette},
    room_adapter::{history, snapshot},
    session::{RoomPort, Session},
};
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        let user = body["messages"][1]["content"].as_str().unwrap();
        if body["response_format"]["json_schema"]["name"] == "forecast_response" {
            let data = serde_json::Deserializer::from_str(
                user.split("Authorized input: ").nth(1).unwrap(),
            )
            .into_iter::<Value>()
            .next()
            .unwrap()
            .unwrap();
            let output = if user.contains("Freeze a forecast") {
                json!({"question":data["question"],"resolutionCriteria":"Public production release","resolutionDate":"2027-12-31","resolutionSource":"Official release notes","voidRule":"Void if project ceases","forecastable":true,"reason":"Dated observable event"})
            } else if user.contains("Independently forecast") {
                json!({"probabilityPct":50,"baseRate":{"referenceClass":"Comparable launches","ratePct":25},"factors":[{"direction":"up","text":"Team staffed"},{"direction":"down","text":"No external validation"},{"direction":"up","text":"Working prototype"}],"rationale":"Evidence is mixed"})
            } else if user.contains("Revise your own") {
                json!({"probabilityPct":55,"changeReason":"Peer reasons persuaded me","citedLabels":data["labels"].as_array().unwrap().iter().take(1).cloned().collect::<Vec<_>>()})
            } else {
                json!({"cruxes":[{"text":"Readiness","higherLabels":[data["labels"][0].clone()],"lowerLabels":[data["labels"][1].clone()]}],"signposts":[{"observable":"Public beta","direction":"up","byWhen":"2027-06-30"}],"sharedAssumptions":["The project continues"],"weakEvidence":["No verified reference class"]})
            };
            return streaming(&output.to_string(), "stop").set_delay(Duration::from_millis(100));
        }
        let input = user
            .char_indices()
            .filter(|(_, c)| *c == '{')
            .find_map(|(i, _)| {
                serde_json::Deserializer::from_str(&user[i..])
                    .into_iter::<Value>()
                    .next()
                    .and_then(Result::ok)
                    .filter(|v| {
                        v.get("step").is_some()
                            || v.get("vectors").is_some()
                            || v.get("lens").is_some()
                    })
            });
        let Some(input) = input else {
            return streaming("BASELINE output", "stop");
        };
        let output = if input.get("step").is_some() {
            match input["step"].as_str().unwrap() {
                "cases" => {
                    json!({"cases":[{"localId":"a","kind":"typical","input":"Explain a queue","expect":["Useful answer"],"mustNot":[]},{"localId":"b","kind":"edge","input":"Explain overload","expect":["Concise answer"],"mustNot":[]}],"criteria":[{"localId":"r","name":"Correctness","description":"Address the question"},{"localId":"s","name":"Conciseness","description":"Avoid padding"}]})
                }
                "freeze" => {
                    let cases: Vec<_> = input["proposals"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .take(3)
                        .flat_map(|p| {
                            [
                                format!("{}:a", p["label"].as_str().unwrap()),
                                format!("{}:b", p["label"].as_str().unwrap()),
                            ]
                        })
                        .collect();
                    let dropped: Vec<_> = input["proposals"].as_array().unwrap().iter().skip(3).flat_map(|p| [json!({"caseRef":format!("{}:a",p["label"].as_str().unwrap()),"why":"duplicate"}),json!({"caseRef":format!("{}:b",p["label"].as_str().unwrap()),"why":"duplicate"})]).collect();
                    json!({"cases":cases,"dropped":dropped,"rubric":[{"name":"Correctness","description":"Address the question","sourceRefs":["P1:r"]},{"name":"Conciseness","description":"Avoid padding","sourceRefs":["P1:s"]}]})
                }
                "score" => {
                    json!({"cases":input["cases"].as_array().unwrap().iter().map(|c| json!({"caseLabel":c["caseLabel"],"outputs":c["outputs"].as_array().unwrap().iter().map(|o| json!({"label":o["label"],"scores":[{"criterion":"Correctness","score":4},{"criterion":"Conciseness","score":4}],"note":"Fully satisfies requested behavior"})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
                }
                stage => panic!("unexpected Tune stage {stage}"),
            }
        } else if input.get("lens").is_some() {
            let vector = |id: &str, diversity: bool| json!({"localId":id,"title":"Unbounded access","targetQuote":"All requests are accepted without authentication.","exploit":"An outsider submits arbitrary requests.","severity":"high","likelihood":"likely","blastRadius":"All stored data","diversity":diversity});
            json!({"vectors":[vector("a",false),vector("b",true)]})
        } else if input.get("tallies").is_some() {
            json!({"findings":[{"findingId":"f1","title":"Unauthenticated arbitrary requests","sourceVectorIds":input["vectors"].as_array().unwrap().iter().map(|v|v["vectorId"].clone()).collect::<Vec<_>>(),"severity":"high","likelihood":"likely","exploit":"Any outsider submits requests.","blastRadius":"All stored data","mitigation":"Authenticate and authorize each request.","rebuttalStatus":"survived","residual":"Credentials may still be abused.","challengeRejection":null}],"killedNotes":[]})
        } else {
            json!({"verdicts":input["vectors"].as_array().unwrap().iter().map(|v|json!({"vectorId":v["vectorId"],"verdict":"holds","reason":"Authentication is explicitly absent.","duplicateOf":null,"defeatingQuote":null})).collect::<Vec<_>>(),"additions":[]})
        };
        streaming(&output.to_string(), "stop")
    }
}

async fn open_paid_room(threshold: f64) -> (tempfile::TempDir, RoomHandle, FakeOpenRouter) {
    let dir = tempfile::tempdir().unwrap();
    let options = config::LoadOptions {
        env_file: None,
        data_dir: Some(dir.path().join("data")),
        working_dir: dir.path().into(),
        config_dir: None,
        default_data_dir: dir.path().join("data"),
    };
    let mut config = SquadConfig::load_with_env(
        &options,
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
    )
    .unwrap();
    config.agents = (0..6)
        .map(|i| config::AgentConfig {
            nick: format!("member{i}").parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: format!("PERSONA_{i}"),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 150.;
    config.budget.debate_confirm_usd = threshold;
    let fake = FakeOpenRouter::start().await;
    let models = config.agents.iter().map(|a| a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id| json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
    fake.catalog(json!({"data":models})).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Answers)
        .mount(&fake.server)
        .await;
    let room = RoomHandle::open_with_client(
        config,
        "main",
        OpenMode::Interactive,
        squad_agents::openrouter::OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap(),
    )
    .await
    .unwrap();
    (dir, room, fake)
}

#[tokio::test]
async fn tournament_enter_cancels_before_provider_work() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend};
    use squad_tui::{app::App, fx::TerminalCaps};

    let limit = 4.0;
    let (_dir, room, fake) = open_paid_room(limit).await;
    let posts = || async {
        fake.server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| request.method == "POST")
            .count()
    };
    let startup_posts = posts().await;
    for guided in [false, true] {
        let size = (120, 36).into();
        let mut app = App::new(TerminalCaps::resolve(|_| None, false, size).unwrap());
        app.viewport_size = size;
        app.confirmation_limit_usd = limit;
        app.guided.enabled = guided;
        app.session
            .restore(snapshot(&room.state().await, history(&room).await.unwrap()));
        let meta = SubmissionMeta::default();
        let context = &app.session.snapshot.context;
        let parsed = parse("@all $tournament Design a queue", &meta, context).unwrap();
        let result = room
            .submit(
                Request::from_parsed_with_context(EventId::new(), parsed, &meta, context, false)
                    .unwrap(),
            )
            .await;
        let RequestResult::PendingConfirmation {
            preflight: PendingPreflight::Contest(plan),
            ..
        } = &result
        else {
            panic!("expected Tournament preflight: {result:?}");
        };
        let ceiling = plan.settings["worstCaseUsd"].as_f64().unwrap();
        assert!(
            plan.estimate.reserved_usd < limit && ceiling > limit,
            "{plan:?}"
        );
        let expected = (plan.contest_id, plan.plan_id);
        app.acknowledge(result);
        let mut terminal = Terminal::new(TestBackend::new(size.width, size.height)).unwrap();
        terminal
            .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
            .unwrap();
        let visible: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        if guided {
            assert!(
                visible.contains("> 4/q Cancel") && visible.contains("3/t/T"),
                "{visible}"
            );
        } else {
            let worst = squad_protocol::human_money::usd(
                ceiling,
                squad_protocol::human_money::Rounding::Up,
            );
            assert!(
                visible.contains(&format!("worst case {worst}"))
                    && visible.contains("Enter: Back")
                    && visible.contains("Y Run"),
                "{visible}"
            );
        }
        app.handle(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Duration::ZERO,
        );
        let request = app.pending.take().expect("Enter cancels the quoted plan");
        assert!(
            matches!(&request, Request::ContestCancel { contest_id, plan_id, .. }
            if (*contest_id, *plan_id) == expected)
        );
        assert!(matches!(
            room.submit(request).await,
            RequestResult::Accepted { .. }
        ));
    }
    room.shutdown().await.unwrap();
    assert_eq!(
        posts().await,
        startup_posts,
        "Tournament review issued a POST"
    );
}

#[tokio::test]
async fn tournament_rematch_reviews_keep_provider_idle_until_explicit_approval() {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend};
    use squad_tui::{
        app::App,
        fx::TerminalCaps,
        now_what::{Action, ResultPlan},
        session::LifecycleStatus,
    };

    for recovery in [false, true] {
        let (dir, room, fake) = open_paid_room(4.0).await;
        let store = squad_store::Store::open(dir.path().join("data/squad.db")).unwrap();
        let question = EventId::new();
        let original_contest = ContestId::new();
        let brief = "Design a bounded queue";
        store
            .commit(
                question,
                "fixture".into(),
                "saved-rematch-brief".into(),
                move |tx, group| {
                    group.push(
                        tx,
                        ProducerEnvelope {
                            base: EnvelopeBase {
                                version: 1,
                                id: question,
                                room_id: MainRoom::Main,
                                correlation_id: question,
                                causation_id: None,
                                sender: Actor::Me,
                                recipients: vec![Recipient::Me],
                                created_at: group.accepted_at,
                            },
                            content: EnvelopePayload::UserMessage(UserMessage {
                                input: UserMessageInput {
                                    message_id: question.to_string().parse().unwrap(),
                                    text: Text::new(brief).unwrap(),
                                    quote: None,
                                    reply_to: None,
                                    tournament_entry_tokens: None,
                                },
                                body: brief.into(),
                                resolved_quotes: vec![],
                                debate_id: None,
                                case_id: None,
                                contest_id: Some(original_contest),
                            }),
                        },
                    )?;
                    Ok(group.accepted(question))
                },
            )
            .unwrap();
        let saved_question = store
            .call(move |db| Ok(squad_store::events::by_id(db, question)?.unwrap()))
            .unwrap();
        let counts = || {
            store
                .call(|db| {
                    Ok((
                        db.query_row("SELECT COUNT(*) FROM events", [], |r| r.get::<_, i64>(0))?,
                        db.query_row("SELECT COUNT(*) FROM work", [], |r| r.get::<_, i64>(0))?,
                    ))
                })
                .unwrap()
        };
        let posts = || async {
            fake.server
                .received_requests()
                .await
                .unwrap()
                .iter()
                .filter(|request| request.method == "POST")
                .count()
        };
        let initial_counts = counts();
        let initial_posts = posts().await;
        for explicit in [false, true] {
            let size = (120, 36).into();
            let mut app = App::new(TerminalCaps::resolve(|_| None, false, size).unwrap());
            app.viewport_size = size;
            app.guided.enabled = false;
            app.guided.screen = None;
            app.confirmation_limit_usd = 100.0;
            app.session
                .restore(snapshot(&room.state().await, history(&room).await.unwrap()));
            if app
                .session
                .snapshot
                .events
                .iter()
                .all(|event| event.base.id != question)
            {
                app.session.snapshot.events.push(saved_question.clone());
            }
            let roster = app.session.snapshot.context.roster.clone();
            let source = SavedFollowup {
                mode: FollowupMode::TournamentRematch,
                question,
                plan: None,
                final_entries: vec![],
                findings: vec![],
                participants: roster.clone(),
                leader: roster.first().cloned(),
                summary: false,
                prd_staged: false,
                prd_free_roster: false,
            };
            app.now_what.result = Some(ResultPlan {
                repeat: Some(source.clone()),
                chain: None,
                id: original_contest,
                kind: ContestKind::Tournament,
                question: brief.into(),
                rematch_prompt: brief.into(),
                rematch_command: None,
                plan: Some("Use a bounded queue".into()),
                action: None,
                champion: roster.first().map(ToString::to_string),
                members: roster.iter().map(ToString::to_string).collect(),
                saved: Some(squad_tui::save::SavedResult {
                    path: dir.path().join("saved-plan.md"),
                    markdown: "Use a bounded queue".into(),
                    acknowledgement: "saved".into(),
                }),
                root: None,
                findings: None,
                status: LifecycleStatus::Complete,
                error: None,
                can_save: true,
            });
            app.rebuild_now_what();
            let shortcut = app
                .now_what
                .menu
                .as_ref()
                .unwrap()
                .options
                .iter()
                .find(|option| option.action == Action::Rematch)
                .unwrap()
                .key;
            let handle = |app: &mut App, code| {
                app.handle(
                    Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                    Duration::ZERO,
                )
            };
            let preview =
                app.followup_preview(app.now_what.result.as_ref().unwrap(), Action::Rematch);
            assert!(preview.is_ok(), "{preview:?}");
            handle(&mut app, KeyCode::Char(shortcut));
            let Some(request) = app.pending.take() else {
                panic!(
                    "no Rematch quote: notice={:?}, error={:?}, selected={:?}, free={}",
                    app.notice,
                    app.session.error_payload,
                    app.now_what.confirmation,
                    app.free_room()
                );
            };
            let quote = room.submit(request).await;
            let RequestResult::Internal(InternalResult::FollowupQuote {
                estimate,
                approval: Some(authority),
            }) = &quote
            else {
                panic!("expected an authoritative Rematch quote: {quote:?}");
            };
            let authority = authority.clone();
            let tournament = authority.tournament.as_ref().expect("Tournament ceiling");
            assert!(
                estimate.reserved_usd < 4.0 && tournament.worst_case_usd > 4.0,
                "{quote:?}"
            );
            assert!(
                tournament.confirmation_required
                    && tournament.worst_case_usd < app.confirmation_limit_usd
            );
            let ceiling = squad_protocol::human_money::usd(
                tournament.worst_case_usd,
                squad_protocol::human_money::Rounding::Up,
            );
            app.acknowledge(quote);
            if recovery {
                let mut error = squad_core::router::error(
                    ErrorCode::DAILY_MAX_REACHED,
                    "Choose a saved option",
                );
                error.recovery = Some(RecoveryDecision {
                    options: vec![
                        RecoveryOption {
                            key: "1".into(),
                            label: "Run the quoted rematch".into(),
                            selected: true,
                            action: RecoveryAction::Submit,
                            draft: Some(serde_json::to_string(&source).unwrap()),
                            entry_tokens: None,
                        },
                        RecoveryOption {
                            key: "q".into(),
                            label: "Back to the saved result".into(),
                            selected: false,
                            action: RecoveryAction::Cancel,
                            draft: None,
                            entry_tokens: None,
                        },
                    ],
                    details: json!({"preStart":true,"savedFollowup":true,"stageQuoteApprovals":{"1":authority}}),
                });
                app.session.error_payload = Some(error);
            }
            let mut terminal = Terminal::new(TestBackend::new(size.width, size.height)).unwrap();
            terminal
                .draw(|frame| squad_tui::ui::render(&mut app, frame, Duration::ZERO))
                .unwrap();
            let visible: String = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(visible.contains(&format!("at most {ceiling}")), "{visible}");
            assert!(visible.contains("(recommended)"), "{visible}");
            let key = if explicit {
                KeyCode::Char(if recovery { '1' } else { 'y' })
            } else {
                KeyCode::Enter
            };
            handle(&mut app, key);
            assert_eq!(
                counts(),
                initial_counts,
                "the review may not record an approval or queue work"
            );
            assert_eq!(posts().await, initial_posts);
            if explicit {
                let request = app
                    .pending
                    .take()
                    .expect("the shown quote accepts explicit approval");
                assert!(matches!(&request,
                    Request::FollowupApprove { quote_request_id, fingerprint, source: actual, .. }
                        if *quote_request_id == authority.quote_request_id
                            && *fingerprint == authority.fingerprint && *actual == source
                ));
                let admitted = room.submit(request).await;
                assert!(
                    matches!(admitted, RequestResult::Accepted { .. }),
                    "{admitted:?}"
                );
                assert!(counts().1 > initial_counts.1);
            } else {
                assert!(app.pending.is_none(), "Enter queued {:?}", app.pending);
            }
        }
        room.shutdown().await.unwrap();
    }
}

async fn completes_in_timeline(kind: ContestKind, command: &str, summary: &str, early_case: bool) {
    let (_dir, room, fake) = open_paid_room(0.).await;
    let mut feed = RoomPort::subscribe(&room, None).unwrap();
    let mut session = Session::default();
    session.restore(snapshot(&room.state().await, history(&room).await.unwrap()));
    let meta = SubmissionMeta::default();
    let parsed = parse(command, &meta, &session.snapshot.context).unwrap();
    let result = room
        .submit(
            Request::from_parsed_with_context(
                EventId::new(),
                parsed,
                &meta,
                &session.snapshot.context,
                false,
            )
            .unwrap(),
        )
        .await;
    let RequestResult::PendingConfirmation {
        preflight: PendingPreflight::Contest(plan),
        ..
    } = result
    else {
        panic!("expected exact contest review: {result:?}");
    };
    assert_eq!(plan.kind, kind);
    assert!(fake.captured_bodies().await.is_empty());
    let result = room
        .submit(Request::ContestConfirm {
            request_id: EventId::new(),
            contest_id: plan.contest_id,
            plan_id: plan.plan_id,
        })
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    let mut queue = FxQueue::new();
    let mut composed = Composed::default();
    let palette = Palette::new(ColorTier::TrueColor);
    let mut saw_active = false;
    let mut interactive = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap(),
    );
    let mut active_phases = std::collections::BTreeSet::new();
    let id = squad_test_support::timeout(
        Duration::from_secs(25),
        "contest_completion_runtime.rs::completes_in_timeline",
        async {
            loop {
                let delivery = feed.recv().await.unwrap();
                let terminal = match &delivery.item {
                    FeedItem::Committed(e) => match &e.content {
                        EnvelopePayload::ForecastState(s)
                            if s.state == forecast::ForecastStatus::Complete =>
                        {
                            Some(s.contest_id)
                        }
                        EnvelopePayload::TuneState(s) if s.state == tune::TuneStatus::Complete => {
                            Some(s.contest_id)
                        }
                        EnvelopePayload::BlowItUpState(s)
                            if s.state == blow_it_up::BlowItUpStatus::Complete =>
                        {
                            Some(s.contest_id)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                interactive.session.reduce(
                    delivery.item.clone(),
                    delivery.origin,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
                let active = interactive.session.active_contest()
                    || interactive.session.contests.values().any(|c| {
                        c.state
                            .as_ref()
                            .is_some_and(squad_tui::session::contest_active)
                    });
                if active && interactive.cost_review().is_none() {
                    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
                    active_phases.insert(format!("{:?}", interactive.session.contests));
                    for code in [KeyCode::F(8), KeyCode::Esc] {
                        interactive.handle(
                            Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                            Duration::ZERO,
                        );
                    }
                    assert!(!interactive.participant_details);
                    assert!(
                        interactive.pending.is_none(),
                        "dismissal must not submit a stop during real provider work"
                    );
                    assert!(interactive.stop_confirmation.is_none());
                    for code in [KeyCode::Esc, KeyCode::Esc] {
                        interactive.handle(
                            Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
                            Duration::ZERO,
                        );
                    }
                    assert!(
                        matches!(interactive.pending, Some(Request::Stop { .. })),
                        "real active mode must require two Escape presses"
                    );
                    interactive.pending = None;
                    interactive.awaiting_ack = false;
                    interactive.notice = None;
                    interactive.stop_confirmation = None;
                }
                session.reduce(delivery.item, delivery.origin, Duration::ZERO, &mut queue);
                saw_active |= active;
                // Exercise the same cached composition as the running room on every delivery.
                composed.prepare(&session, 120, &palette);
                if let Some(id) = terminal {
                    break id;
                }
            }
        },
    )
    .await
    .unwrap_or_else(|timeout| {
        panic!(
            "{timeout}; contest did not reach COMPLETE: {:?}; error: {:?}",
            session.contests, session.last_error
        )
    });
    assert!(room.state().await.active_contest.is_none());
    assert!(
        room.export(
            if kind == ContestKind::Forecast {
                ExportScope::Forecast
            } else if kind == ContestKind::Tune {
                ExportScope::Tune
            } else {
                ExportScope::BlowItUp
            },
            Some(id)
        )
        .await
        .unwrap()
        .contains(summary)
    );
    let events = history(&room).await.unwrap();
    assert!(
        kind == ContestKind::Forecast
            || events.iter().any(
                |e| matches!(&e.content, EnvelopePayload::CaseOpened(c) if c.contest_id == Some(id))
            ),
        "fixture must exercise internal judge cases"
    );
    if early_case {
        assert_early_case(&events, snapshot(&room.state().await, vec![]), id);
    }
    assert_timeline(&session, &mut composed, id, summary, &palette);
    assert!(saw_active, "contest never appeared active");
    assert!(
        active_phases.len() >= 2,
        "must exercise early and later live states"
    );
    if kind == ContestKind::Forecast {
        for phase in ["Framing", "Explaining"] {
            assert!(
                active_phases.iter().any(|state| state.contains(phase)),
                "missing live {phase} state"
            );
        }
    }
    let mut restored = Session::default();
    restored.restore(snapshot(&room.state().await, events));
    assert_timeline(&restored, &mut Composed::default(), id, summary, &palette);
    room.shutdown().await.unwrap();
}

fn assert_timeline(
    session: &Session,
    composed: &mut Composed,
    id: ContestId,
    summary: &str,
    palette: &Palette,
) {
    composed.prepare(session, 120, palette);
    let card = composed
        .transcript
        .message(id.to_string().parse().unwrap())
        .expect("contest timeline card");
    let text = format!(
        "{}\n{}",
        card.source,
        card.widget_rows
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert!(text.contains(summary), "missing report: {text}");
    assert!(!session.active_contest(), "COMPLETE contest still active");
    assert!(
        session
            .cases
            .values()
            .all(|c| c.opened.contest_id != Some(id)),
        "internal judge case still awaiting ruling"
    );
}

#[tokio::test]
async fn tune_complete_clears_judging_and_renders_report() {
    completes_in_timeline(
        ContestKind::Tune,
        "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
        "Nothing to fix",
        false,
    )
    .await;
}

#[tokio::test]
async fn blow_it_up_complete_clears_judging_and_renders_report() {
    completes_in_timeline(
        ContestKind::BlowItUp,
        "@all $blow_it_up ```All requests are accepted without authentication.```",
        "Unauthenticated arbitrary requests",
        false,
    )
    .await;
}

#[tokio::test]
async fn tune_case_before_first_state_is_hidden() {
    completes_in_timeline(
        ContestKind::Tune,
        "$TUNE_GENERATIONS=1 @all $tune PROMPT answer clearly\n--\nprovide helpful concise answers",
        "Nothing to fix",
        true,
    )
    .await;
}

#[tokio::test]
async fn blow_it_up_case_before_first_state_is_hidden() {
    completes_in_timeline(
        ContestKind::BlowItUp,
        "@all $blow_it_up ```All requests are accepted without authentication.```",
        "Unauthenticated arbitrary requests",
        true,
    )
    .await;
}

fn assert_early_case(
    events: &[CommittedEnvelope],
    mut authoritative: squad_tui::session::RoomSnapshot,
    id: ContestId,
) {
    let early = events
        .iter()
        .find(|e| {
            matches!(&e.content,
        EnvelopePayload::CaseOpened(c) if c.contest_id == Some(id))
        })
        .unwrap()
        .clone();
    let state = events
        .iter()
        .find(|e| match &e.content {
            EnvelopePayload::TuneState(s) => s.contest_id == id,
            EnvelopePayload::BlowItUpState(s) => s.contest_id == id,
            _ => false,
        })
        .unwrap()
        .clone();
    let mut ordinary = early.clone();
    ordinary.base.id = EventId::new();
    let EnvelopePayload::CaseOpened(c) = &mut ordinary.content else {
        unreachable!()
    };
    c.case_id = CaseId::new();
    c.contest_id = None;
    let ordinary_id = c.case_id;
    let mut ordered = vec![ordinary, early, state];
    // Persist precisely the problematic ordering for restore's sequence sort.
    for (i, event) in ordered.iter_mut().enumerate() {
        event.commit.seq = Cursor::new(i as i64 + 1).unwrap();
    }
    let mut session = Session::default();
    let mut queue = FxQueue::new();
    let mut composed = Composed::default();
    let palette = Palette::new(ColorTier::TrueColor);
    let EnvelopePayload::CaseOpened(internal) = &ordered[1].content else {
        unreachable!()
    };
    let internal_id = internal.case_id.to_string().parse().unwrap();
    for event in &ordered {
        session.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut queue,
        );
        composed.prepare(&session, 120, &palette);
    }
    composed.prepare(&session, 120, &palette);
    assert!(
        composed.transcript.message(internal_id).is_none(),
        "cached internal card survived owner state"
    );
    let check = |session: &Session| {
        assert!(
            session
                .cases
                .values()
                .all(|c| c.opened.contest_id != Some(id)),
            "case opened before owner state remains awaiting ruling"
        );
        assert!(
            session.cases.contains_key(&ordinary_id),
            "ordinary case must remain visible"
        );
    };
    check(&session);
    let mut replay = Session::default();
    for event in &ordered {
        replay.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Replay,
            Duration::ZERO,
            &mut queue,
        );
    }
    check(&replay);
    authoritative.events = ordered;
    let mut restored = Session::default();
    restored.restore(authoritative.clone());
    check(&restored);
    // An authoritative active owner can also be the only source of its state.
    authoritative.context.active_contest = session.snapshot.context.active_contest.clone();
    authoritative.events.pop();
    restored.restore(authoritative);
    check(&restored);
}

#[tokio::test]
async fn forecast_live_framing_and_later_phases_dismiss_f8_without_stopping() {
    completes_in_timeline(
        ContestKind::Forecast,
        "@all $forecast Will we launch by 2027-12-31?",
        "Readiness",
        false,
    )
    .await;
}
