use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::{FeedOrigin, FxQueue, TerminalCaps},
    session::Session,
};
use std::time::Duration;
fn app() -> App {
    let mut a = App::new(TerminalCaps::resolve(|_| None, false, (80, 24).into()).unwrap());
    a.guided.screen = None;
    a.fx.set_level(squad_tui::fx::FxLevel::Off);
    a
}
fn at(seconds: u64) -> DateTime {
    "2026-12-02T07:22:00Z".parse::<DateTime>().unwrap() + Duration::from_secs(seconds)
}
fn commit(s: &mut Session, payload: EnvelopePayload, seconds: u64) -> EventId {
    let id = EventId::new();
    s.reduce(
        FeedItem::Committed(CommittedEnvelope {
            base: EnvelopeBase {
                version: 1,
                id,
                room_id: MainRoom::Main,
                correlation_id: id,
                causation_id: None,
                sender: Actor::System,
                recipients: vec![Recipient::Me],
                created_at: at(seconds),
            },
            commit: CommitFields {
                seq: Cursor::new(s.snapshot.events.len() as i64 + 1).unwrap(),
                accepted_at: at(seconds),
                commit_index: 0,
                commit_size: 1,
            },
            content: payload,
        }),
        FeedOrigin::Live,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    id
}
fn state(id: ContestId, phase: TournamentStatus, version: u64, replay: u8) -> EnvelopePayload {
    EnvelopePayload::TournamentState(TournamentState {
        contest_id: id,
        state: phase,
        state_version: version,
        round: 2,
        replay,
        survivors: vec!["ernie".parse().unwrap(), "super".parse().unwrap()],
        eliminated: vec![],
        terminal_reason: None,
    })
}
fn work(
    id: WorkId,
    contest: Option<ContestId>,
    target: Target,
    status: WorkStatus,
) -> WorkStateEvent {
    WorkStateEvent {
        work_id: id,
        trigger_event_id: EventId::new(),
        target,
        context_id: ContextId("main".into()),
        attempt: 1,
        status,
        error: None,
        debate_id: None,
        case_id: None,
        contest_id: contest,
    }
}
fn capture(a: &mut App, name: &str) -> String {
    let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
    t.draw(|f| squad_tui::ui::render(a, f, Duration::ZERO))
        .unwrap();
    capture_buffer(t.backend().buffer(), name)
}
fn capture_buffer(b: &ratatui::buffer::Buffer, name: &str) -> String {
    let text = (0..24)
        .map(|y| (0..80).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    if let Ok(dir) = std::env::var("SQUAD_CHAIN_B_CAPTURES") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.txt"), &text).unwrap();
    }
    text
}
fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
}
#[test]
fn run08_round_two_answer_replay_retires_old_judge_clock() {
    let mut a = app();
    let id = ContestId::new();
    let judge = WorkId::new();
    let ernie = WorkId::new();
    commit(
        &mut a.session,
        state(id, TournamentStatus::Judging, 6, 0),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::WorkState(work(judge, Some(id), Target::Judge, WorkStatus::Running)),
        0,
    );
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 2 min".parse().unwrap(),
            work_id: Some(judge),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 7, 1),
        97,
    );
    commit(
        &mut a.session,
        EnvelopePayload::WorkState(work(
            ernie,
            Some(id),
            Target::Member("ernie".parse().unwrap()),
            WorkStatus::Running,
        )),
        97,
    );
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 10 min".parse().unwrap(),
            work_id: Some(ernie),
            debate_id: None,
            case_id: None,
            contest_id: Some(id),
        }),
        97,
    );
    let hint = a.session.provider_wait_hint(at(98)).unwrap();
    assert!(
        hint.starts_with("Revising · 0 of 2 in · 0:01 / 10 min"),
        "{hint}"
    );
    assert!(!a.session.work_in_flight(judge));
    assert!(!a.session.provider_limit_details().contains("2 min"));
    assert!(!hint.contains("judge:"));
    // Render uses wall time, so rebase both clocks without changing their order.
    let shift: Duration = std::time::SystemTime::now()
        .duration_since(at(98).into())
        .unwrap();
    let mut snapshot = a.session.snapshot.clone();
    for e in &mut snapshot.events {
        e.base.created_at += shift;
    }
    a.session = Session::default();
    a.session.restore(snapshot);
    let screen = capture(&mut a, "answer-replay");
    assert!(screen.contains("Revising") && screen.contains("of 2 in"));
    assert!(!screen.contains("judge: this attempt"));
    assert!(!screen.contains("ernie: this attempt"));
    commit(
        &mut a.session,
        state(id, TournamentStatus::Failed, 8, 1),
        99,
    );
    assert!(a.session.provider_wait_hint(at(100)).is_none());
    capture(&mut a, "settled-tournament");
}
#[test]
fn work_cards_never_regress_to_running_within_a_settled_attempt() {
    use squad_tui::widgets::contest_status::WorkCard;
    for terminal in [
        WorkStatus::Completed,
        WorkStatus::Failed,
        WorkStatus::Cancelled,
    ] {
        let mut w = work(WorkId::new(), None, Target::Judge, terminal);
        let card = WorkCard::from_event(&w);
        w.status = WorkStatus::Running;
        assert!(!card.accepts(&WorkCard::from_event(&w)));
        w.attempt += 1;
        assert!(card.accepts(&WorkCard::from_event(&w)));
    }
}
// Execute the advertised path rather than merely recognizing its key names.
fn follow_retry_hint(a: &mut App) {
    assert!(a.session.transcript.cards.values().any(|c| {
        c.text
            .contains("From Input: F6, then ↑/↓ to this reply, then t")
    }));
    assert!(a.focus_input);
    press(a, KeyCode::F(6), KeyModifiers::NONE);
    assert!(!a.focus_input);
    for _ in 0..a.session.snapshot.context.records.len() + 1 {
        if a.msg_focus
            .and_then(|id| a.session.snapshot.context.record(id))
            .and_then(|r| r.message_id)
            .and_then(|id| a.session.transcript.cards.get(&id))
            .is_some_and(|c| c.work_id.is_some_and(|w| a.session.can_retry(w)))
        {
            break;
        }
        press(a, KeyCode::Up, KeyModifiers::NONE);
    }
    press(a, KeyCode::Char('t'), KeyModifiers::NONE);
    assert!(
        matches!(a.pending, Some(Request::Retry { .. })),
        "{:?}",
        a.notice
    );
}
#[test]
fn visible_retry_hint_works_for_every_provider_failure_live_and_resumed() {
    for code in [
        ErrorCode::PROVIDER_ERROR,
        ErrorCode::RATE_LIMITED,
        ErrorCode::PROVIDER_TIMEOUT,
        ErrorCode::PROVIDER_NETWORK_ERROR,
    ] {
        for resumed in [false, true] {
            let mut a = app();
            let id = WorkId::new();
            let mut w = work(
                id,
                None,
                Target::Member("ernie".parse().unwrap()),
                WorkStatus::Failed,
            );
            w.error=Some(serde_json::from_value(serde_json::json!({"code":code,"text":"Fixture provider failed","retryable":true,"workId":id,"providerStatus":429})).unwrap());
            commit(&mut a.session, EnvelopePayload::WorkState(w), 0);
            if resumed {
                let snapshot = a.session.snapshot.clone();
                a.session.restore(snapshot);
            }
            capture(
                &mut a,
                if resumed {
                    "retry-resumed"
                } else {
                    "retry-live"
                },
            );
            follow_retry_hint(&mut a);
        }
    }
}

#[path = "support/visible_hints.rs"]
mod visible_hints;
#[test]
fn room_footer_hints_work_in_idle_running_and_failed_states() {
    for phase in 0..3 {
        let make = || {
            let mut a = app();
            if phase > 0 {
                let mut w = work(
                    WorkId::new(),
                    None,
                    Target::Member("ernie".parse().unwrap()),
                    if phase == 1 {
                        WorkStatus::Running
                    } else {
                        WorkStatus::Failed
                    },
                );
                if phase == 2 {
                    w.error=Some(serde_json::from_value(serde_json::json!({"code":"PROVIDER_ERROR","text":"Fixture failure","retryable":true,"workId":w.work_id})).unwrap());
                }
                commit(&mut a.session, EnvelopePayload::WorkState(w), 0);
            }
            a
        };
        visible_hints::assert_visible_keys_work(
            make,
            &[
                ("Ctrl+F".into(), KeyCode::Char('f'), KeyModifiers::CONTROL),
                ("F6".into(), KeyCode::F(6), KeyModifiers::NONE),
                ("F1".into(), KeyCode::F(1), KeyModifiers::NONE),
                ("Ctrl+C".into(), KeyCode::Char('c'), KeyModifiers::CONTROL),
                ("Ctrl+P".into(), KeyCode::Char('p'), KeyModifiers::CONTROL),
            ],
        );
    }
}
#[test]
fn limits_notice_alone_never_keeps_a_live_timer() {
    let mut a = app();
    commit(
        &mut a.session,
        EnvelopePayload::SystemNotice(SystemNotice {
            code: "PROVIDER_LIMITS".parse().unwrap(),
            text: "each model has up to 2 min".parse().unwrap(),
            work_id: Some(WorkId::new()),
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
        0,
    );
    assert!(a.session.provider_wait_hint(at(98)).is_none());
}

#[test]
fn replay_and_terminal_tournament_entries_stop_waiting() {
    let mut a = app();
    let id = ContestId::new();
    commit(
        &mut a.session,
        EnvelopePayload::TournamentSetup(TournamentSetup {
            entry_tokens: None,
            jury: TournamentJury::Judge,
            contest_id: id,
            prompt_message_id: MessageId::new(),
            prompt: "Choose a reliable queue".into(),
            entrants: vec!["ernie".parse().unwrap(), "super".parse().unwrap()],
            judge_model: "fixture/judge".into(),
            total_rounds: 1,
        }),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 1, 0),
        0,
    );
    commit(
        &mut a.session,
        state(id, TournamentStatus::Answering, 2, 1),
        1,
    );
    let rounds = &a.session.tournaments[&id].rounds;
    assert!(
        rounds[0]
            .entries
            .iter()
            .all(|e| e.status == "did not finish")
    );
    assert!(rounds[1].entries.iter().all(|e| e.status == "waiting"));
    commit(
        &mut a.session,
        state(id, TournamentStatus::Stopped, 3, 1),
        2,
    );
    assert!(
        a.session.tournaments[&id]
            .rounds
            .iter()
            .flat_map(|r| &r.entries)
            .all(|e| e.status == "did not finish")
    );
    let screen = capture(&mut a, "settled-entries");
    assert!(!screen.contains("waiting"));
}
