#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_tui::{
    actions,
    fx::{FeedOrigin, FxQueue},
    room_adapter::snapshot,
    session::Session,
};
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};
struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        if body["model"] == "fixture/judge" {
            if body["messages"].to_string().contains("Score round ") {
                tied_round_score("alpha", "beta")
            } else {
                let scores = ["alpha", "beta"].map(|nick| serde_json::json!({"nick":nick,"criteria":(["fit","feasibility","originality","survivedAttacks"].map(|id|serde_json::json!({"criterionId":id,"score":5,"reasoning":"Supported"})))}));
                structured_judge(
                    serde_json::json!({"winner":"alpha","scores":scores,"reasoning":"Tie breaker","whatToStealFromLoser":[],"tallyOverrideReason":null}),
                )
            }
        } else {
            streaming("Use a bounded queue and backpressure.", "stop")
        }
    }
}
async fn events(room: &RoomHandle) -> Vec<CommittedEnvelope> {
    room.page_events(None, 500).await.unwrap()
}
async fn wait_for(room: &RoomHandle, kind: &str) {
    squad_test_support::timeout(
        Duration::from_secs(10),
        "m4a_conversation_audit.rs::wait_for",
        async {
            loop {
                if events(room)
                    .await
                    .iter()
                    .any(|e| serde_json::to_value(&e.content).unwrap()["kind"] == kind)
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        },
    )
    .await
    .unwrap();
}
async fn send(room: &RoomHandle, text: &str) -> RequestResult {
    let snap = snapshot(&room.state().await, events(room).await);
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(text, &meta, &snap.context).unwrap();
    room.submit(
        Request::from_parsed_with_context(EventId::new(), parsed, &meta, &snap.context, false)
            .unwrap(),
    )
    .await
}
#[tokio::test]
async fn question_first_chat_pick_preflight_debate_verdict_and_restart() {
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
    config.agents = (0..2)
        .map(|i| config::AgentConfig {
            nick: if i == 0 { "alpha" } else { "beta" }.parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: format!("PERSONA_{i}"),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 20.;
    config.budget.debate_confirm_usd = 0.;
    let fake = FakeOpenRouter::start().await;
    let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
    fake.catalog(serde_json::json!({"data":models})).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Answers)
        .mount(&fake.server)
        .await;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        squad_agents::openrouter::OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap(),
    )
    .await
    .unwrap();
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(
            |key| (key == "SQUAD_FX").then(|| "off".into()),
            true,
            (120, 40).into(),
        )
        .unwrap(),
    );
    let result = send(&room, "@all $debate $ROUNDS=1 Compare queue designs").await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    wait_for(&room, "contest.pick_requested").await;
    app.session
        .restore(snapshot(&room.state().await, events(&room).await));
    assert!(app.session.pick.is_some());
    assert_eq!(
        app.session
            .transcript
            .cards
            .values()
            .filter(|c| c.complete)
            .count(),
        3
    );
    app.input
        .apply(squad_tui::widgets::input::EditorAction::Insert(
            "@alpha @beta".into(),
        ))
        .unwrap();
    app.submit();
    let request = app.pending.take().unwrap();
    assert!(matches!(request, Request::ContestPick { .. }));
    let pending = room.submit(request).await;
    let RequestResult::PendingConfirmation { ref preflight, .. } = pending else {
        panic!("{pending:?}")
    };
    let plan = preflight.clone();
    app.acknowledge(pending);
    assert!(app.input.text().is_empty(), "submitted text leaves the box");
    let view = squad_tui::widgets::preflight::PreflightView {
        plan: plan.clone(),
        pending: false,
    };
    assert!(view.text().contains("1 round-scoring judge calls"));
    assert_eq!(view.model_calls(), 4);
    assert!(matches!(
        room.submit(actions::preflight(&plan, true)).await,
        RequestResult::Accepted { .. }
    ));
    wait_for(&room, "verdict").await;
    let all = events(&room).await;
    assert_verdict_only_settles_its_case(&all);
    let mut live = Session::default();
    let mut cues = FxQueue::new();
    for event in &all {
        live.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Live,
            Duration::ZERO,
            &mut cues,
        );
    }
    assert!(live.pick.is_none());
    assert_eq!(live.cases.len(), 1);
    assert_debate_case_settled(&live);
    let debate = live.debates.values().next().unwrap();
    assert_eq!(debate.state.state, DebateStatus::Completed);
    assert_eq!(
        debate
            .rounds
            .iter()
            .filter(|r| matches!(r.scoring, squad_tui::widgets::debate::Scoring::Accepted(_)))
            .count(),
        1
    );
    let count = cues.len();
    for event in &all {
        live.reduce(
            FeedItem::Committed(event.clone()),
            FeedOrigin::Replay,
            Duration::ZERO,
            &mut cues,
        );
    }
    assert_eq!(count, cues.len());
    let id = debate_id(&live);
    let markdown = room.export(ExportScope::Debate, Some(id)).await.unwrap();
    assert!(markdown.contains("Tie breaker"));
    let mut restored = Session::default();
    restored.restore(snapshot(&room.state().await, all));
    assert_eq!(restored.debates[&id].state, live.debates[&id].state);
    assert_eq!(restored.cases.len(), 1);
    assert_debate_case_settled(&restored);
    assert!(restored.pick.is_none());
    room.shutdown().await.unwrap();
}
fn assert_verdict_only_settles_its_case(events: &[CommittedEnvelope]) {
    let opened = events
        .iter()
        .find(|event| matches!(event.content, EnvelopePayload::CaseOpened(_)))
        .unwrap()
        .clone();
    let verdict = events
        .iter()
        .find(|event| matches!(event.content, EnvelopePayload::Verdict(_)))
        .unwrap()
        .clone();
    let EnvelopePayload::CaseOpened(original) = &opened.content else {
        unreachable!()
    };
    let original_id = original.case_id;
    let mut sibling = opened.clone();
    sibling.base.id = EventId::new();
    let EnvelopePayload::CaseOpened(other) = &mut sibling.content else {
        unreachable!()
    };
    other.case_id = CaseId::new();
    other.judge_invocation_id = EventId::new();
    let sibling_id = other.case_id;
    let events = vec![opened, sibling, verdict.clone()];
    for restored in [false, true] {
        let mut session = Session::default();
        if restored {
            session.restore(squad_tui::session::RoomSnapshot {
                events: events.clone(),
                ..Default::default()
            });
        } else {
            for event in &events {
                session.reduce(
                    FeedItem::Committed(event.clone()),
                    FeedOrigin::Live,
                    Duration::ZERO,
                    &mut FxQueue::new(),
                );
            }
        }
        assert_eq!(session.cases.len(), 2);
        assert_eq!(
            session.cases[&original_id].original_verdict,
            Some(verdict.base.id)
        );
        assert_eq!(session.cases[&sibling_id].original_verdict, None);
    }
}
fn assert_debate_case_settled(session: &Session) {
    use ratatui::{buffer::Buffer, layout::Rect};
    use squad_tui::fx::{ColorTier, Palette};
    for case in session.cases.values() {
        assert!(case.original_verdict.is_some());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 120, 40));
        squad_tui::widgets::case::render(
            case,
            buffer.area,
            &mut buffer,
            &Palette::new(ColorTier::TrueColor),
        );
        let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("Accepted verdict"), "{text}");
        assert!(!text.contains("awaiting ruling"), "{text}");
    }
}
fn debate_id(session: &Session) -> ContestId {
    *session.debates.keys().next().unwrap()
}

/// Admit and cancel real M5 fixture plans in the binding D71 order. Actual mode
/// result payloads remain covered by their dedicated widget/runtime suites.
#[tokio::test]
async fn d71_mode_fixtures_restore_preflight_and_cancel_in_order() {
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
    config.agents = (0..4)
        .map(|i| config::AgentConfig {
            nick: ["alpha", "beta", "gamma", "delta"][i].parse().unwrap(),
            model: format!("fixture/member{i}"),
            persona: format!("PERSONA_{i}"),
            reasoning_effort: None,
        })
        .collect();
    config.judge.model = "fixture/judge".into();
    config.budget.daily_max_usd = 100.;
    config.budget.debate_confirm_usd = 0.;
    let fake = FakeOpenRouter::start().await;
    let models=config.agents.iter().map(|a|a.model.clone()).chain(std::iter::once(config.judge.model.clone())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning"],"pricing":{"prompt":"0.000001","completion":"0.000002"}})).collect::<Vec<_>>();
    fake.catalog(serde_json::json!({"data":models})).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(Answers)
        .mount(&fake.server)
        .await;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        squad_agents::openrouter::OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap(),
    )
    .await
    .unwrap();

    assert!(matches!(
        send(&room, "@alpha Prepare a concrete queue plan").await,
        RequestResult::Accepted { .. }
    ));
    wait_for(&room, "message.final").await;
    let mut observed = vec![];
    for (kind, command) in [
        (
            ContestKind::Debate,
            "@alpha @beta $debate $ROUNDS=1 @judge Compare queues",
        ),
        (ContestKind::Grill, "@alpha $grill $GRILL_ROUNDS=1"),
        (ContestKind::Census, "@all $census Build a queue service."),
        (
            ContestKind::Crosscheck,
            "@all $crosscheck Maintain service.\n--\nKeep service available.",
        ),
        (ContestKind::Tournament, "@all $tournament Design a queue"),
        (
            ContestKind::Survey,
            "@all $survey Which checks improve reliability?",
        ),
        (
            ContestKind::Probe,
            "@all $probe Intermittent noise, fan ruled out, inspect indicator only",
        ),
    ] {
        let result = send(&room, command).await;
        let RequestResult::PendingConfirmation { preflight, .. } = result else {
            panic!("{kind:?}: {result:?}")
        };
        let mut session = Session::default();
        session.restore(snapshot(&room.state().await, events(&room).await));
        assert!(session.active_contest(), "{kind:?}");
        assert_eq!(session.snapshot.preflights.len(), 1, "{kind:?}");
        let view = squad_tui::widgets::preflight::PreflightView {
            plan: preflight.clone(),
            pending: false,
        };
        assert!(view.model_calls() > 0);
        assert!(
            view.text()
                .contains("▶ [Enter: Back (recommended)] · Y Run · Esc/n/q Back")
        );
        assert!(matches!(
            room.submit(actions::preflight(&preflight, false)).await,
            RequestResult::Accepted { .. }
        ));
        session.restore(snapshot(&room.state().await, events(&room).await));
        assert!(!session.active_contest(), "{kind:?}");
        assert!(session.snapshot.preflights.is_empty(), "{kind:?}");
        assert!(
            session
                .transcript
                .cards
                .values()
                .any(|card| card.text.contains("backpressure"))
        );
        observed.push(kind);
    }
    assert_eq!(
        observed,
        [
            ContestKind::Debate,
            ContestKind::Grill,
            ContestKind::Census,
            ContestKind::Crosscheck,
            ContestKind::Tournament,
            ContestKind::Survey,
            ContestKind::Probe
        ]
    );
    // Cancelled preflights never caused member/judge execution; only the seed chat did.
    assert_eq!(fake.captured_bodies().await.len(), 1);
    room.shutdown().await.unwrap();
}

#[path = "../../squad-core/tests/room_support.rs"]
mod mode_fixtures;

/// Reuse the shared room artifacts, varying only their terminal transitions.
/// ASSUMPTION: completed variants retain the fixtures' partial/skipped evidence;
/// completion describes the script outcome, not unanimous member participation.
#[tokio::test]
async fn d71_mode_fixtures_integrate_completed_results_in_order() {
    use mode_fixtures::*;
    use squad_tui::widgets::contest_status::RunOutcome;

    let root = tempfile::tempdir().unwrap();
    let launcher = Launcher::default();
    let (room, server) = open(root.path(), &launcher, OpenMode::OneShot).await;
    let mut fixtures = debate_fixture();
    fixtures.extend(tournament_grill_pick_fixture());
    fixtures.extend(new_modes_fixture());
    let order = [
        (ContestKind::Debate, CONTEST.parse::<ContestId>().unwrap()),
        (ContestKind::Grill, uuid(600).parse().unwrap()),
        (ContestKind::Census, uuid(800).parse().unwrap()),
        (ContestKind::Crosscheck, uuid(801).parse().unwrap()),
        (ContestKind::Tournament, uuid(500).parse().unwrap()),
        (ContestKind::Survey, uuid(802).parse().unwrap()),
        (ContestKind::Probe, uuid(803).parse().unwrap()),
    ];
    let mut live = Session::default();
    let mut cues = FxQueue::new();
    let mut completed = Vec::new();
    let mut result_events = Vec::new();
    for (kind, id) in order {
        let mut items = fixtures
            .iter()
            .filter(|(_, _, payload)| match payload {
                EnvelopePayload::DebateSetup(s) => s.debate_id == id,
                EnvelopePayload::DebateState(s) => s.debate_id == id,
                EnvelopePayload::DebateTurn(t) => t.debate_id == id,
                EnvelopePayload::DebateRoundScore(s) => s.debate_id == id,
                EnvelopePayload::Verdict(v) => v.debate_id == id,
                EnvelopePayload::ContestState(ContestState::Generic(s)) => s.contest_id == id,
                EnvelopePayload::ContestArtifact(a) => a.contest_id == id,
                EnvelopePayload::ContestReport(r) => r.contest_id == id,
                _ => false,
            })
            .cloned()
            .collect::<Vec<_>>();
        assert!(!items.is_empty(), "{kind:?} must reuse a shared fixture");
        if kind != ContestKind::Debate {
            let mut terminal = items
                .iter()
                .rev()
                .find_map(|(_, _, p)| match p {
                    EnvelopePayload::ContestState(ContestState::Generic(s)) => Some(s.clone()),
                    _ => None,
                })
                .unwrap();
            terminal.state_version += 1;
            terminal.status = Text::new("COMPLETED").unwrap();
            // Keep all original artifacts/reports, replacing the old terminal
            // state (or adding the missing terminal state for grill).
            items.retain(|(_, _, p)| {
                !matches!(p,
                EnvelopePayload::ContestState(ContestState::Generic(s))
                    if s.status.as_str() != "RUNNING")
            });
            items.push((
                Actor::System,
                vec![Recipient::Me],
                EnvelopePayload::ContestState(ContestState::Generic(terminal)),
            ));
        }
        let batch = commit_each(&launcher, items);
        let results = batch
            .iter()
            .filter(|event| {
                matches!(
                    event.content,
                    EnvelopePayload::Verdict(_)
                        | EnvelopePayload::ContestArtifact(_)
                        | EnvelopePayload::ContestReport(_)
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        assert!(
            !results.is_empty(),
            "{kind:?} needs completed result content"
        );
        result_events.extend(results);
        for event in batch {
            assert!(live.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Live,
                Duration::ZERO,
                &mut cues
            ));
        }
        completed.push((kind, id));
        let all = page_all(&room, 256).await;
        let mut restored = Session::default();
        restored.restore(snapshot(&room.state().await, all.clone()));
        // Check every prior result after each subsequent mode completes.
        for session in [&live, &restored] {
            assert_eq!(session.contests.len(), completed.len());
            assert!(!session.active_contest(), "{kind:?}");
            for (_, completed_id) in &completed {
                let view = &session.contests[completed_id];
                assert_eq!(view.outcome(), Some(RunOutcome::Complete));
                assert_eq!(view.report_header(), "Report complete");
            }
            for event in &result_events {
                match &event.content {
                    EnvelopePayload::Verdict(v) => {
                        assert_eq!(session.contests[&v.debate_id].verdict.as_ref(), Some(v));
                        assert!(
                            session
                                .snapshot
                                .context
                                .records
                                .iter()
                                .any(|record| record.event_id == event.base.id
                                    && record.content == v.verdict.verdict.reasoning)
                        );
                    }
                    EnvelopePayload::ContestArtifact(a) => {
                        assert_eq!(
                            session.contests[&a.contest_id]
                                .artifacts
                                .get(&event.base.id),
                            Some(a)
                        );
                    }
                    EnvelopePayload::ContestReport(r) => {
                        assert_eq!(
                            session.contests[&r.contest_id].reports.get(&event.base.id),
                            Some(r)
                        );
                    }
                    _ => unreachable!(),
                }
            }
            let debate = &session.debates[&order[0].1];
            assert_eq!(debate.state.state, DebateStatus::Completed);
            assert!(matches!(&debate.rounds[0].scoring,
                squad_tui::widgets::debate::Scoring::Accepted(score)
                    if score.scores.as_ref().unwrap()[&nick("a")].score == 9));
        }
        // The committed completion sequence is the D71 sequence, independent
        // of UUID/map sort order (tournament's UUID sorts before grill's).
        let integrated = live
            .snapshot
            .events
            .iter()
            .filter_map(|event| match &event.content {
                EnvelopePayload::DebateState(s) if s.state == DebateStatus::Completed => {
                    Some(s.debate_id)
                }
                EnvelopePayload::ContestState(ContestState::Generic(s))
                    if s.status.as_str() == "COMPLETED" =>
                {
                    Some(s.contest_id)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            integrated,
            completed.iter().map(|(_, id)| *id).collect::<Vec<_>>()
        );
        let cue_count = cues.len();
        for event in all {
            assert!(!live.reduce(
                FeedItem::Committed(event),
                FeedOrigin::Replay,
                Duration::ZERO,
                &mut cues
            ));
        }
        assert_eq!(cues.len(), cue_count);
        assert_eq!(
            live.contests[&id].artifacts.len(),
            restored.contests[&id].artifacts.len()
        );
        assert_eq!(
            live.contests[&id].reports.len(),
            restored.contests[&id].reports.len()
        );
    }
    assert_eq!(completed, order);
    assert!(
        server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.method.as_str() == "GET")
    );
    room.shutdown().await.unwrap();
}

#[tokio::test]
async fn input_channel_eof_durably_cancels_a_paid_call_without_resend() {
    use std::sync::Arc;
    let fake = FakeOpenRouter::start().await;
    fake.catalog(catalog()).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(delayed(Duration::from_secs(120)))
        .mount(&fake.server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let mut config = SquadConfig::load_with_env(
        &config::LoadOptions {
            env_file: None,
            data_dir: Some(dir.path().join("data")),
            working_dir: dir.path().into(),
            config_dir: None,
            default_data_dir: dir.path().join("data"),
        },
        &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-key".into())]),
    )
    .unwrap();
    config.agents.truncate(1);
    config.agents[0].nick = "alpha".parse().unwrap();
    config.agents[0].model = MODEL.into();
    config.judge.model = MODEL.into();
    config.budget.daily_max_usd = 20.;
    let open = || {
        RoomHandle::open_with_client(
            config.clone(),
            "main",
            OpenMode::Interactive,
            squad_agents::openrouter::OpenRouterClient::new(&fake.base_url(), "fake-key").unwrap(),
        )
    };
    let room = Arc::new(open().await.unwrap());
    assert!(matches!(
        send(&room, "@alpha Await EOF").await,
        RequestResult::Accepted { .. }
    ));
    squad_test_support::timeout(
        Duration::from_secs(5),
        "paid request reaches provider",
        async {
            while fake.captured_bodies().await.is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        },
    )
    .await
    .unwrap();
    let (tx, mut input) = tokio::sync::mpsc::channel(1);
    drop(tx);
    let mut app = squad_tui::app::App::new(
        squad_tui::fx::TerminalCaps::resolve(|_| None, true, (80, 24).into()).unwrap(),
    );
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    squad_tui::event_loop::run_with_clipboard(
        &mut app,
        room,
        &mut terminal,
        &mut input,
        &mut Vec::new(),
    )
    .await
    .unwrap();

    let reopened = open().await.unwrap();
    let entries = events(&reopened).await;
    assert!(entries.iter().any(|event| matches!(&event.content,
        EnvelopePayload::WorkState(work) if work.status == WorkStatus::Cancelled)));
    assert!(entries.iter().any(|event| matches!(&event.content,
        EnvelopePayload::UsageRecord(usage) if usage.outcome == UsageOutcome::Cancelled
            && usage.provider_metadata.get("resultUnknown") == Some(&serde_json::Value::Bool(true)))));
    assert!(!reopened.has_active_work().await.unwrap());
    reopened.shutdown().await.unwrap();
    assert_eq!(fake.captured_bodies().await.len(), 1);
}
