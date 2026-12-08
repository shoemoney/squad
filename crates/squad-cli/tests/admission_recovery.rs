//! Enter-only recovery uses the real picker rules, retained guided draft and core admission.
#[path = "../../squad-agents/tests/support/fake_openrouter.rs"]
mod fake_openrouter;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use fake_openrouter::*;
use squad_agents::openrouter::OpenRouterClient;
use squad_core::{
    ping::{PingReport, PingResult},
    room::RoomHandle,
};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    guided::{Door, Screen},
    wizard::Picker,
};
use std::{collections::BTreeMap, time::Duration};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path},
};

fn key(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, (100, 30).into()).unwrap())
}
fn picker(count: usize) -> Picker {
    let candidates = (0..count)
        .map(|i| roster::PickerCandidate {
            id: format!("fixture/model{i}"),
            nick: format!("member{i}"),
            free: true,
            note: None,
            order: i as u32,
            hidden: false,
        })
        .collect();
    let models = (0..count)
        .map(|i| PingResult {
            model: format!("fixture/model{i}"),
            nick: format!("member{i}"),
            free: true,
            price_known: true,
            ok: true,
            detail: "Working offline model".into(),
            response: None,
            latency_ms: 1,
            cached_age_seconds: None,
            readiness: Some(squad_core::ping::readiness::Check {
                status: squad_core::ping::readiness::Readiness::Ready,
                reason: "Offline role check passed".into(),
                catalog_version: "fixture".into(),
                checked_at: 0,
            }),
        })
        .collect();
    let mut picker = Picker::new(
        candidates,
        PingReport {
            models,
            notice: None,
        },
        true,
    );
    picker.checked = (0..count).map(|i| i < 3).collect();
    picker
}
#[tokio::test]
async fn negotiate_and_probe_enter_recovery_runs_only_with_a_fourth_working_model() {
    for mode in ["$negotiate", "$probe"] {
        for available in [3, 4] {
            let dir = tempfile::tempdir().unwrap();
            let mut config = SquadConfig::load_with_env(
                &config::LoadOptions {
                    env_file: None,
                    data_dir: Some(dir.path().join("data")),
                    working_dir: dir.path().into(),
                    config_dir: None,
                    default_data_dir: dir.path().join("data"),
                },
                &BTreeMap::from([("OPENROUTER_API_KEY".into(), "fake-admission-key".into())]),
            )
            .unwrap();
            config.ping.enabled = false;
            config.agents = (0..3)
                .map(|i| config::AgentConfig {
                    nick: format!("member{i}").parse().unwrap(),
                    model: format!("fixture/model{i}"),
                    persona: "Offline member".into(),
                    reasoning_effort: None,
                })
                .collect();
            config.judge.model = "fixture/judge".into();
            let fake = FakeOpenRouter::start().await;
            let models = (0..available).map(|i|format!("fixture/model{i}")).chain(std::iter::once("fixture/judge".into())).map(|id|serde_json::json!({"id":id,"context_length":1000000,"top_provider":{"max_completion_tokens":65536},"supported_parameters":["reasoning","response_format","structured_outputs"],"pricing":{"prompt":"0","completion":"0"}})).collect::<Vec<_>>();
            fake.catalog(serde_json::json!({"data":models})).await;
            Mock::given(method("POST"))
                .and(path("/api/v1/chat/completions"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .insert_header("content-type", "text/event-stream")
                        .set_body_string("data: [DONE]\n\n")
                        .set_delay(Duration::from_secs(2)),
                )
                .mount(&fake.server)
                .await;
            let client = || OpenRouterClient::new(&fake.base_url(), "fake-admission-key").unwrap();
            let room = RoomHandle::open_with_client(
                config.clone(),
                "main",
                OpenMode::Interactive,
                client(),
            )
            .await
            .unwrap();
            let mut initial = app();
            initial.session.snapshot =
                squad_tui::room_adapter::snapshot(&room.state().await, vec![]);
            let brief = if mode == "$negotiate" {
                "Reliable delivery\n--\nSupplier needs cash"
            } else {
                "Investigate the supplied service plan"
            };
            initial.guided.screen =
                Some(Screen::Participants(Door::Break, mode.into(), brief.into()));
            key(&mut initial, KeyCode::Enter);
            assert!(initial.picker_requested && initial.quit && initial.pending.is_none());
            let draft = squad_tui::room_adapter::RoomDraft::capture(&initial);
            let mut selected = picker(available);
            squad_cli::wizard::prepare_participant_recovery(&mut selected, 4);
            if available == 3 {
                assert!(
                    selected.message.contains("No fourth working model"),
                    "{}",
                    selected.message
                );
                assert!(selected.message.contains("Esc to return"));
                assert!(squad_cli::wizard::participant_recovery_selection(&selected, 4).is_err());
                let mut returned = app();
                returned.session.snapshot = initial.session.snapshot.clone();
                draft.restore(&mut returned);
                assert!(returned.input.text().contains(brief));
                key(&mut returned, KeyCode::Esc);
                assert!(returned.pending.is_none() && !returned.picker_requested);
                assert!(!matches!(
                    returned.guided.screen,
                    Some(Screen::Participants(..))
                ));
                assert_eq!(
                    fake.server
                        .received_requests()
                        .await
                        .unwrap()
                        .iter()
                        .filter(|r| r.method == "POST")
                        .count(),
                    0
                );
                room.shutdown().await.unwrap();
                continue;
            }
            assert!(squad_cli::wizard::participant_recovery_selection(&selected, 4).is_ok());
            room.shutdown().await.unwrap();
            config.agents = selected
                .results
                .iter()
                .zip(&selected.checked)
                .filter(|(_, checked)| **checked)
                .map(|(r, _)| config::AgentConfig {
                    nick: r.nick.parse().unwrap(),
                    model: r.model.clone(),
                    persona: "Offline member".into(),
                    reasoning_effort: None,
                })
                .collect();
            assert_eq!(config.agents.len(), 4);
            let reopened = RoomHandle::open_with_client(
                config.clone(),
                "main",
                OpenMode::Interactive,
                client(),
            )
            .await
            .unwrap();
            let mut recovered = app();
            recovered.session.snapshot =
                squad_tui::room_adapter::snapshot(&reopened.state().await, vec![]);
            draft.restore(&mut recovered);
            for _ in 0..3 {
                if recovered.pending.is_some() {
                    break;
                }
                key(&mut recovered, KeyCode::Enter);
            }
            let request = recovered
                .pending
                .take()
                .unwrap_or_else(|| panic!("{mode}: {:?}", recovered.notice));
            let result = reopened.submit(request).await;
            assert!(
                matches!(result, RequestResult::Accepted { .. }),
                "{mode}: {result:?}"
            );
            let db = rusqlite::Connection::open(config.data_dir.join("squad.db")).unwrap();
            tokio::time::timeout(Duration::from_secs(10), async {
                loop {
                    let started: bool = db
                        .query_row("SELECT EXISTS(SELECT 1 FROM attempts)", [], |r| r.get(0))
                        .unwrap();
                    if started {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            })
            .await
            .expect("Enter-only recovery must reach a running contest");
            assert!(
                db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM contests WHERE active=1)",
                    [],
                    |r| r.get::<_, bool>(0)
                )
                .unwrap()
            );
            reopened
                .submit(Request::Stop {
                    request_id: EventId::new(),
                    target: None,
                })
                .await;
            reopened.shutdown().await.unwrap();
        }
    }
}
