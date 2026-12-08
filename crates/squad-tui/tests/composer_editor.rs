//! Round-2 composer behaviour: Up/Down history, paste routing, readline keys.
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Terminal,
    backend::TestBackend,
    layout::{Rect, Size},
};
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
                tournament_entry_tokens: None,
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
    assert_eq!(
        state.text(),
        "",
        "past the newest entry the empty draft returns"
    );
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

fn composer_with(app: &mut App, text: &str) {
    app.input.apply(A::Insert(text.into())).unwrap();
}

#[test]
fn paste_with_search_open_fills_the_query_and_leaves_the_draft_alone() {
    let mut a = app();
    composer_with(&mut a, "keep this draft");
    key(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
    assert!(a.search_open);
    paste(&mut a, "DNS");
    assert_eq!(a.search.query, "DNS");
    assert_eq!(a.input.text(), "keep this draft");
    press(&mut a, KeyCode::Esc);
    assert!(!a.search_open);
    assert_eq!(a.input.text(), "keep this draft");
}

#[test]
fn paste_into_a_single_line_search_turns_newlines_into_spaces() {
    let mut a = app();
    key(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
    paste(&mut a, "one\ntwo\r\nthree\rfour");
    assert_eq!(a.search.query, "one two three four");
    assert_eq!(a.input.text(), "");
}

#[test]
fn paste_into_the_export_path_editor_is_literal_and_single_line() {
    let mut a = app();
    composer_with(&mut a, "draft");
    a.export_path = Some(InputState::new());
    paste(&mut a, "notes/a\nb.md");
    assert_eq!(a.export_path.as_ref().unwrap().text(), "notes/a b.md");
    assert_eq!(a.input.text(), "draft");
}

#[test]
fn paste_into_the_help_filter_opens_it_and_spares_the_draft() {
    let mut a = app();
    composer_with(&mut a, "draft");
    press(&mut a, KeyCode::F(1));
    paste(&mut a, "rank\nmode");
    let help = a.help.as_ref().unwrap();
    assert!(help.filtering);
    assert_eq!(help.filter, "rank mode");
    assert_eq!(a.input.text(), "draft");
    key(&mut a, KeyCode::Char('x'), KeyModifiers::NONE);
    assert_eq!(
        a.help.as_ref().unwrap().filter,
        "rank modex",
        "typing continues the same filter"
    );
}

#[test]
fn help_filter_outranks_search_and_composer_for_paste() {
    let mut a = app();
    key(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
    press(&mut a, KeyCode::F(1));
    paste(&mut a, "topic");
    assert_eq!(a.help.as_ref().unwrap().filter, "topic");
    assert_eq!(a.search.query, "");
    assert_eq!(a.input.text(), "");
}

#[test]
fn paste_with_nothing_else_focused_still_reaches_the_composer_verbatim() {
    let mut a = app();
    paste(&mut a, "line one\nline two");
    assert_eq!(a.input.text(), "line one\nline two");
}

fn search_app(text: &str) -> App {
    use squad_tui::fx::{FeedOrigin, FxQueue};
    let mut a = app();
    a.session.reduce(
        squad_protocol::FeedItem::Committed(sent(text, 1)),
        FeedOrigin::Replay,
        Duration::ZERO,
        &mut FxQueue::new(),
    );
    key(&mut a, KeyCode::Char('f'), KeyModifiers::CONTROL);
    a
}

#[test]
fn no_match_line_names_the_query_and_the_hint_lists_every_navigation_key() {
    let mut a = search_app("nothing relevant here");
    type_text(&mut a, "dns");
    assert_eq!(a.search.status(), "No matches for \"dns\" · edit or Esc");
    let screen = render(&mut a);
    assert!(
        screen.contains("No matches for \"dns\" · edit or Esc"),
        "{screen}"
    );
    assert!(screen.contains("Enter/Down Next"), "{screen}");
    assert!(screen.contains("Up/Shift+Enter Prev"), "{screen}");
    assert_eq!(a.input.text(), "");
}

#[test]
fn down_and_shift_enter_step_through_matches() {
    let mut a = search_app("dns one dns two dns three");
    type_text(&mut a, "dns");
    assert_eq!(a.search.matches.len(), 3);
    let at = |a: &App| a.search.current.unwrap();
    let start = at(&a);
    press(&mut a, KeyCode::Down);
    assert_eq!(at(&a), (start + 1) % 3);
    key(&mut a, KeyCode::Enter, KeyModifiers::SHIFT);
    assert_eq!(at(&a), start);
    press(&mut a, KeyCode::Enter);
    assert_eq!(at(&a), (start + 1) % 3);
    press(&mut a, KeyCode::Up);
    assert_eq!(at(&a), start);
}

fn editor(text: &str) -> InputState {
    let mut state = InputState::new();
    state.apply(A::Insert(text.into())).unwrap();
    state.cursor_in(Rect::new(0, 0, 60, 6));
    state
}

#[test]
fn ctrl_w_deletes_the_previous_word() {
    let mut a = app();
    composer_with(&mut a, "alpha beta  gamma");
    key(&mut a, KeyCode::Char('w'), KeyModifiers::CONTROL);
    assert_eq!(a.input.text(), "alpha beta  ");
    key(&mut a, KeyCode::Char('w'), KeyModifiers::CONTROL);
    assert_eq!(a.input.text(), "alpha ");
    let mut state = editor("one\ntwo");
    state.apply(A::DeleteWord).unwrap();
    assert_eq!(state.text(), "one\n");
}

#[test]
fn ctrl_k_kills_to_the_end_of_the_line_and_joins_at_line_end() {
    let mut a = app();
    composer_with(&mut a, "first line\nsecond");
    for _ in 0..3 {
        key(&mut a, KeyCode::Left, KeyModifiers::NONE);
    }
    key(&mut a, KeyCode::Char('k'), KeyModifiers::CONTROL);
    assert_eq!(a.input.text(), "first line\nsec");
    let mut state = editor("ab\ncd");
    state.apply(A::Up(false)).unwrap();
    state.apply(A::Home(false)).unwrap();
    state.apply(A::Right(false)).unwrap();
    state.apply(A::KillToEnd).unwrap();
    assert_eq!(state.text(), "a\ncd");
    state.apply(A::KillToEnd).unwrap();
    assert_eq!(state.text(), "acd", "at a line end the newline goes");
}

#[test]
fn ctrl_e_goes_to_line_end_and_ctrl_a_still_selects_the_whole_draft() {
    let mut a = app();
    composer_with(&mut a, "one two");
    key(&mut a, KeyCode::Home, KeyModifiers::NONE);
    assert_eq!(a.input.cursor(), 0);
    key(&mut a, KeyCode::Char('e'), KeyModifiers::CONTROL);
    assert_eq!(a.input.cursor(), "one two".len());
    key(&mut a, KeyCode::Char('a'), KeyModifiers::CONTROL);
    assert_eq!(a.input.selection(), Some(0.."one two".len()));
}

#[test]
fn shift_end_selects_to_line_end_while_plain_end_preserves_the_draft_cursor() {
    let mut a = app();
    composer_with(&mut a, "one two");
    key(&mut a, KeyCode::Home, KeyModifiers::NONE);
    key(&mut a, KeyCode::End, KeyModifiers::NONE);
    assert_eq!(a.input.cursor(), 0);
    assert_eq!(a.input.selection(), None);
    key(&mut a, KeyCode::End, KeyModifiers::SHIFT);
    assert_eq!(a.input.cursor(), "one two".len());
    assert_eq!(a.input.selection(), Some(0.."one two".len()));
    key(&mut a, KeyCode::Char('x'), KeyModifiers::NONE);
    assert_eq!(a.input.text(), "x");
}
