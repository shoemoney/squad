#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use fake_openrouter::*;
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_tui::{actions, room_adapter::snapshot, session::Session};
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
