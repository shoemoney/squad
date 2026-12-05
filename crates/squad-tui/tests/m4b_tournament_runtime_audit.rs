#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
#[path = "../../squad-core/tests/room_support.rs"]
mod support;
use ratatui::{Terminal, backend::TestBackend};
use squad_core::room::RoomHandle;
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    session::{RoomPort, Session},
    ui,
};
use std::time::Duration;
use wiremock::{
    Mock, Request as HttpRequest, Respond, ResponseTemplate,
    matchers::{method, path},
};

struct Answers;
impl Respond for Answers {
    fn respond(&self, r: &HttpRequest) -> ResponseTemplate {
        let body: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let system = body["messages"][0]["content"].as_str().unwrap();
        if system.contains("summoned judge") {
            let user = body["messages"][1]["content"].as_str().unwrap();
            let data = user
                .split("Tournament prompt and anonymized answers, supplied as evidence:\n")
                .nth(1)
                .unwrap()
                .trim_start();
            let data = serde_json::Deserializer::from_str(data)
                .into_iter::<serde_json::Value>()
                .next()
                .unwrap()
                .unwrap();
            fake_openrouter::structured_judge(
                serde_json::json!({"ranking":data["entries"].as_array().unwrap().iter().enumerate().map(|(i,e)|serde_json::json!({"label":e["label"],"score":10_usize.saturating_sub(i).max(1),"critique":"A concrete, supported proposal"})).collect::<Vec<_>>()}),
            )
        } else {
            fake_openrouter::raw_sse(fake_openrouter::stream_body_chunked(
                "A bounded queue with backpressure.",
                "stop",
                8,
            ))
        }
    }
}

#[tokio::test]
async fn fake_provider_tournament_reaches_the_static_tui_and_exports_the_same_champion() {
    let root = tempfile::tempdir().unwrap();
    let mut config = support::config4(root.path());
    for index in 4..12 {
        let mut agent = config.agents[0].clone();
        agent.nick = support::nick(&format!("m{index}"));
        config.agents.push(agent);
    }
    config.budget.debate_confirm_usd = 10_000.;
    let server = support::server().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(Answers)
        .mount(&server)
        .await;
    let room = RoomHandle::open_with_client(
        config.clone(),
        "main",
        OpenMode::Interactive,
        support::client(&server),
    )
    .await
    .unwrap();
    let context = parser::ParseContext {
        roster: config
            .agents
            .iter()
            .map(|agent| agent.nick.clone())
            .collect(),
        ..Default::default()
    };
    let meta = parser::SubmissionMeta::default();
    let parsed = parse(
        "@all $tournament Design a reliable queue. @judge",
        &meta,
        &context,
    )
    .unwrap();
    let result = room
        .submit(Request::from_parsed(EventId::new(), parsed, &meta, false).unwrap())
        .await;
    assert!(
        matches!(result, RequestResult::Accepted { .. }),
        "{result:?}"
    );
    squad_test_support::timeout(Duration::from_secs(45), "m4b_tournament_runtime_audit.rs::fake_provider_tournament_reaches_the_static_tui_and_exports_the_same_champion", async {
        loop {
            let events = support::page_all(&room, 256).await;
            let state = room.state().await;
            if events
                .iter()
                .any(|e| matches!(e.content, EnvelopePayload::TournamentChampion(_)))
                && state.active_contest.is_none()
            {
                assert_eq!(events.iter().filter(|event| matches!(event.content, EnvelopePayload::TournamentEntry(_))).count(), 77);
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    room.shutdown().await.unwrap();
    let room = RoomHandle::open_with_client(
        config,
        "main",
        OpenMode::Interactive,
        support::client(&server),
    )
    .await
    .unwrap();
    let mut session = Session::default();
    session.full_log_path = Some(room.full_log_path());
    let reopened = RoomPort::state(&room).await;
    assert_eq!(
        reopened
            .events
            .iter()
            .filter(|event| matches!(event.content, EnvelopePayload::TournamentEntry(_)))
            .count(),
        2
    );
    session.restore(reopened);
    assert!(!session.active_contest());
    let (id, view) = session.tournaments.iter().next().unwrap();
    assert_eq!(view.rounds.len(), 11);
    let champion = view.champion.as_ref().unwrap();
    let markdown = room
        .export(ExportScope::Tournament, Some(*id))
        .await
        .unwrap();
    assert!(markdown.contains(champion));
    assert!(markdown.contains("A concrete, supported proposal"));
    assert!(markdown.contains("Attempt 1 · finish reason: stop"));
    for size in [(120, 40), (80, 24)] {
        let mut app = App::new(
            TerminalCaps::resolve(
                |k| (k == "SQUAD_FX").then(|| "off".into()),
                false,
                size.into(),
            )
            .unwrap(),
        );
        app.session.full_log_path = Some(room.full_log_path());
        app.session.restore(RoomPort::state(&room).await);
        let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
        terminal
            .draw(|f| ui::render(&mut app, f, Duration::ZERO))
            .unwrap();
        assert_eq!(app.fx.active_count(), 0);
        assert!(
            app.session
                .tournaments
                .values()
                .any(|v| v.champion.as_ref() == Some(champion))
        );
        assert!(app.composed.transcript.total_rows() > 0);
    }
    room.shutdown().await.unwrap();
}
