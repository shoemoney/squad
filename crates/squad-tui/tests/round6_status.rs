use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_tui::session::RoomPort;
use squad_tui::{app::App, fx::TerminalCaps};
use std::time::Duration;
fn make_app() -> App {
    let mut app = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    app.guided.screen = None;
    app
}
fn press(app: &mut App, code: KeyCode) {
    app.handle(
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
        Duration::ZERO,
    );
}
fn draw(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}
#[test]
fn status_details_scroll_to_last_wrapped_line_and_back() {
    let mut app = make_app();
    app.transient = Some(format!(
        "Full error\n{}\nLAST DETAIL",
        "a long provider notice with words to wrap at the viewport width. ".repeat(100)
    ));
    assert!(!draw(&mut app).contains("LAST DETAIL"));
    press(&mut app, KeyCode::End);
    let after_end = draw(&mut app);
    assert!(after_end.contains("LAST DETAIL"));
    assert!(after_end.contains("PgUp/PgDn"));
    press(&mut app, KeyCode::Home);
    assert!(!draw(&mut app).contains("LAST DETAIL"));
    press(&mut app, KeyCode::Esc);
    assert!(app.transient.is_none());
}
#[test]
fn readable_quiet_text_never_uses_terminal_dim() {
    use squad_tui::{
        fx::{ColorTier, ThemeMode},
        theme::Theme,
    };
    for mode in [ThemeMode::Dark, ThemeMode::Mono] {
        let theme = Theme::with_mode(ColorTier::TrueColor, mode);
        assert!(
            !theme
                .quiet_chrome()
                .add_modifier
                .contains(ratatui::style::Modifier::DIM)
        );
    }
}

#[tokio::test]
async fn transport_failures_keep_their_cause_after_restore() {
    use squad_protocol::*;
    use squad_tui::session::FakeRoom;
    for (status, code, headline, repair) in [
        (
            Some(401),
            ErrorCode::PROVIDER_ERROR,
            "OpenRouter rejected the key (401)",
            "key",
        ),
        (
            Some(429),
            ErrorCode::PROVIDER_ERROR,
            "Rate limited (429)",
            "retry-after",
        ),
        (
            None,
            ErrorCode::RATE_LIMITED,
            "Rate limited (429)",
            "retry-after",
        ),
        (
            Some(504),
            ErrorCode::PROVIDER_ERROR,
            "The model timed out (504)",
            "later",
        ),
        (
            None,
            ErrorCode::PROVIDER_NETWORK_ERROR,
            "The connection dropped",
            "connection",
        ),
    ] {
        let room = FakeRoom::default();
        let id = ContestId::new();
        let work = WorkId::new();
        let error:ErrorPayload=serde_json::from_value(serde_json::json!({"code":code,"text":"fixture transport failure","retryable":false,"workId":work,"contestId":id,"providerStatus":status})).unwrap();
        room.commit(
            Actor::System,
            EnvelopePayload::WorkState(WorkStateEvent {
                work_id: work,
                trigger_event_id: EventId::new(),
                target: Target::Judge,
                context_id: ContextId("main".into()),
                attempt: 1,
                status: WorkStatus::Failed,
                error: Some(error),
                debate_id: None,
                case_id: None,
                contest_id: Some(id),
            }),
        );
        let mut app = make_app();
        app.session.restore(room.state().await);
        let (cause, recovery) = app.session.provider_failure_summary(id).unwrap();
        assert_eq!(cause, headline);
        assert!(recovery.contains(repair));
    }
}

#[tokio::test]
async fn voting_row_uses_committed_ballot_counts_and_current_attempt_clock() {
    use squad_protocol::*;
    use squad_tui::{
        session::FakeRoom,
        widgets::tournament::{Entrant, Round, TournamentView},
    };
    let room = FakeRoom::default();
    let id = ContestId::new();
    let work = WorkId::new();
    room.commit(
        Actor::System,
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: work,
            trigger_event_id: EventId::new(),
            target: Target::Judge,
            context_id: ContextId("main".into()),
            attempt: 1,
            status: WorkStatus::Running,
            error: None,
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
    );
    room.commit(
        Actor::System,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 2 min".parse().unwrap(),
            work_id: Some(work),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
    );
    for voter in ["m0", "m1", "m2"] {
        room.commit(
            Actor::System,
            EnvelopePayload::ContestReport(ContestReport {
                contest_id: id,
                step_id: StepId::new(),
                artifact_event_ids: vec![],
                skipped_work_ids: vec![],
                data: serde_json::json!({
                    "round": 1,
                    "replay": 0,
                    "peerBallot": { "voter": voter, "ranking": [] }
                }),
            }),
        );
    }
    let mut app = make_app();
    app.session.restore(room.state().await);
    app.session.tournaments.insert(
        id,
        TournamentView {
            state: "JUDGING".into(),
            judge_model: "peers".into(),
            current_round: 1,
            entrants: (0..5)
                .map(|i| Entrant {
                    nick: format!("m{i}"),
                    ..Default::default()
                })
                .collect(),
            rounds: vec![Round {
                number: 1,
                ..Default::default()
            }],
            ..Default::default()
        },
    );
    let line = app
        .session
        .provider_wait_hint(std::time::SystemTime::now().into())
        .unwrap();
    assert!(
        line.starts_with("Voting: 3 of 5 in · this vote 0:00 / 2 min"),
        "{line}"
    );
}

#[tokio::test]
async fn assignment_failure_counts_retry_and_replacement_notice_have_separate_rows() {
    use squad_protocol::*;
    use squad_tui::session::FakeRoom;
    let room = FakeRoom::default();
    let id = ContestId::new();
    let ids: Vec<_> = (0..4).map(|_| WorkId::new()).collect();
    room.commit(
        Actor::System,
        EnvelopePayload::ContestStep(ContestStep {
            contest_id: id,
            step_id: StepId::new(),
            ordinal: 1,
            script_version: Text::new("v1").unwrap(),
            move_name: ContestMove::Fanout,
            inputs: vec![],
            assignments: ids
                .iter()
                .enumerate()
                .map(|(i, work)| ContestAssignment {
                    target: Target::Member(format!("m{i}").parse().unwrap()),
                    context_id: ContextId("main".into()),
                    payload_refs: vec![],
                    work_id: Some(*work),
                })
                .collect(),
        }),
    );
    let error: ErrorPayload = serde_json::from_value(serde_json::json!({
        "code":"PROVIDER_ERROR", "text":"fixture failure", "retryable":true,
        "contestId":id,"workId":ids[0]
    }))
    .unwrap();
    let event = |attempt, status, error| {
        EnvelopePayload::WorkState(WorkStateEvent {
            work_id: ids[0],
            trigger_event_id: EventId::new(),
            target: Target::Member("m0".parse().unwrap()),
            context_id: ContextId("main".into()),
            attempt,
            status,
            error,
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        })
    };
    room.commit(
        Actor::System,
        event(1, WorkStatus::Failed, Some(error.clone())),
    );
    room.commit(Actor::System, EnvelopePayload::Error(error.clone()));
    let mut app = make_app();
    app.session.restore(room.state().await);
    app.session.note_result(&RequestResult::Rejected {
        request_id: EventId::new(),
        error,
    });
    assert!(
        app.session
            .last_error
            .as_ref()
            .unwrap()
            .contains("1/4 assignments failed")
    );
    app.session.phase_notice = Some((id, "Now running replacement member".into()));
    let screen = draw(&mut app);
    assert!(screen.contains("Now running replacement member"));
    assert!(
        app.status_notices.iter().any(|notice| {
            notice.contains("1/4 assignments failed")
                || notice.contains("1 of 4 assignments failed")
        }),
        "phase notice and failure notice must be separate rows: {:?}",
        app.status_notices
    );
    room.commit(Actor::System, event(2, WorkStatus::Running, None));
    let committed = room.state().await.events.last().unwrap().clone();
    app.session.reduce(
        FeedItem::Committed(committed),
        squad_tui::fx::FeedOrigin::Live,
        Duration::ZERO,
        &mut squad_tui::fx::FxQueue::new(),
    );
    assert!(app.session.last_error.is_none());
    app.session.last_error = Some("old failure".into());
    app.session.begin_request(&Request::Retry {
        request_id: EventId::new(),
        work_id: ids[0],
    });
    assert!(app.session.last_error.is_none());
}
