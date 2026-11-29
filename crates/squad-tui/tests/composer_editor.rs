//! Round-2 composer behaviour: Up/Down history, paste routing, readline keys.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, layout::{Rect, Size}};
use squad_protocol::*;
use squad_tui::{
    app::App,
    fx::TerminalCaps,
    session::RoomSnapshot,
    widgets::input::{EditorAction as A, InputState},
};
use std::time::Duration;

fn app() -> App {
    App::new(TerminalCaps::resolve(|_| None, false, Size::new(120, 36)).unwrap())
}
fn key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    app.handle(Event::Key(KeyEvent::new(code, modifiers)), Duration::ZERO);
}
fn press(app: &mut App, code: KeyCode) {
    key(app, code, KeyModifiers::NONE);
}
fn render(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
    terminal
        .draw(|f| squad_tui::ui::render(app, f, Duration::ZERO))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(120)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, KeyCode::Char(c));
    }
}
fn paste(app: &mut App, text: &str) {
    app.handle(Event::Paste(text.into()), Duration::ZERO);
}
fn sent(text: &str, seq: i64) -> CommittedEnvelope {
    let id = MessageId::new();
    CommittedEnvelope {
        commit: CommitFields {
            seq: Cursor::new(seq).unwrap(),
            accepted_at: std::time::SystemTime::now().into(),
            commit_index: 0,
            commit_size: 1,
        },
        base: EnvelopeBase {
            version: 1,
            id: EventId::new(),
            room_id: MainRoom::Main,
            correlation_id: EventId::new(),
            causation_id: None,
            sender: Actor::Me,
            recipients: vec![Recipient::Me],
            created_at: std::time::SystemTime::now().into(),
        },
        content: EnvelopePayload::UserMessage(UserMessage {
            input: UserMessageInput {
                message_id: id,
                text: Text::new(text).unwrap(),
                quote: None,
                reply_to: None,
            },
            body: text.into(),
            resolved_quotes: vec![],
            debate_id: None,
            case_id: None,
            contest_id: None,
        }),
    }
}

fn history_state() -> InputState {
    let mut state = InputState::new();
    for text in ["first", "second"] {
        state.apply(A::Insert(text.into())).unwrap();
        state.accept_submission();
    }
    state.cursor_in(Rect::new(0, 0, 40, 4));
    state
}

#[test]
fn plain_up_on_an_empty_draft_recalls_and_down_goes_forward() {
    let mut state = history_state();
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.text(), "second");
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.text(), "first");
    state.apply(A::Down(false)).unwrap();
    assert_eq!(state.text(), "second");
    state.apply(A::Down(false)).unwrap();
    assert_eq!(state.text(), "", "past the newest entry the empty draft returns");
}

#[test]
fn up_recalls_from_the_first_line_of_a_draft_and_down_restores_it() {
    let mut state = history_state();
    state.apply(A::Insert("half typed".into())).unwrap();
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.text(), "second");
    state.apply(A::Down(false)).unwrap();
    assert_eq!(state.text(), "half typed");
}

#[test]
fn multiline_drafts_move_between_lines_before_history() {
    let mut state = history_state();
    state.apply(A::Insert("one\ntwo\nthree".into())).unwrap();
    state.cursor_in(Rect::new(0, 0, 40, 8));
    state.apply(A::Up(false)).unwrap();
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.text(), "one\ntwo\nthree", "still on the draft");
    state.apply(A::Up(false)).unwrap();
    assert_eq!(state.text(), "second", "first line: now recall");
}

#[test]
fn shift_up_selects_instead_of_recalling_and_down_without_browsing_is_inert() {
    let mut state = history_state();
    state.apply(A::Insert("draft".into())).unwrap();
    state.apply(A::Up(true)).unwrap();
    assert_eq!(state.text(), "draft");
    state.apply(A::Down(false)).unwrap();
    assert_eq!(state.text(), "draft");
}

#[test]
fn alt_up_and_alt_down_still_recall() {
    let mut a = app();
    a.input.apply(A::Insert("alpha".into())).unwrap();
    a.input.accept_submission();
    render(&mut a);
    key(&mut a, KeyCode::Up, KeyModifiers::ALT);
    assert_eq!(a.input.text(), "alpha");
    key(&mut a, KeyCode::Down, KeyModifiers::ALT);
    assert_eq!(a.input.text(), "");
}

#[test]
fn history_survives_resume_from_the_sessions_own_sent_messages() {
    let mut a = app();
    a.session.restore(RoomSnapshot {
        events: vec![
            sent("@all older question", 1),
            sent("@all newer question", 2),
        ],
        ..Default::default()
    });
    render(&mut a);
    press(&mut a, KeyCode::Up);
    assert_eq!(a.input.text(), "@all newer question");
    render(&mut a);
    press(&mut a, KeyCode::Up);
    assert_eq!(a.input.text(), "@all older question");
    render(&mut a);
    press(&mut a, KeyCode::Down);
    assert_eq!(a.input.text(), "@all newer question");
}

#[test]
fn only_the_humans_own_messages_become_history() {
    let mut a = app();
    let mut member = sent("a model said this", 2);
    member.base.sender = Actor::Member(Nick::new("alice").unwrap());
    a.session.restore(RoomSnapshot {
        events: vec![sent("mine", 1), member],
        ..Default::default()
    });
    render(&mut a);
    press(&mut a, KeyCode::Up);
    assert_eq!(a.input.text(), "mine");
}
